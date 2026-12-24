//! Who drives each seat: the binding state machine, and its only writer (`PROTOCOL.md` §4.2).
//!
//! ```text
//! free        nobody drives the Person
//! hosted      an in-server controller drives it
//! connected   one connection drives it
//! held        its connection dropped; nobody drives it until `until` or the resume comes back
//! ```
//!
//! Every transition here is **host state**: none is journaled, none states a fact, none moves the
//! world's revision (`docs/DECISIONS.md` `ARC-40`). The table touches no world and no socket. It is
//! owned by the world thread, which is the only caller, so there is one writer of bindings and two
//! controllers can never drive one seat (step-12 I-3). Time is injected — a wall-clock `Instant` for
//! holds, a `WorldTime` for binding a controller — so every transition is testable with no thread.
//!
//! The table also keeps each seat's request bucket (`docs/DECISIONS.md` `ARC-97`, `DEP-57`), keyed by
//! seat rather than by binding so that no transition refills it. It is host state too, never saved.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};

use governor::clock::Clock;
use governor::middleware::NoOpMiddleware;
use governor::state::{InMemoryState, NotKeyed};
use governor::{Quota, RateLimiter};
use mineworld_contracts::{EntityId, EntityKey, EventEnvelope, WorldTime};
use serde::Serialize;

use crate::admission::{OfferedResume, ResumeSecret, SeatRights};
use crate::host::{RequestBudget, SubscriptionId};
use crate::hosted::{HostedBinding, HostedFactory, HostedSlot, NEVER};
use crate::protocol::{ClosingReason, Refusal, RefusalCode, SessionId, TookOver};

/// What a connection asks for when it joins: a seat, and how it means to take it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinRequest {
    /// The seat, by the authoring key of its Person.
    pub seat: EntityKey,
    /// Take the seat from another connection, or from a dropped one's hold (`join.take_over`).
    pub take_over: bool,
    /// The secret of an earlier binding of this seat, to re-take it (`join.resume`).
    pub resume: Option<OfferedResume>,
    /// Which connection is asking.
    pub session: SessionId,
    /// What the credential the connection was admitted with allows: seat names and a take-over
    /// right, never the credential itself (`PROTOCOL.md` §§4.1, 4.2).
    pub rights: SeatRights,
}

impl JoinRequest {
    /// A plain join with every right the invite has: no takeover, no resume.
    pub const fn plain(seat: EntityKey, session: SessionId) -> Self {
        Self {
            seat,
            take_over: false,
            resume: None,
            session,
            rights: SeatRights::Any,
        }
    }
}

/// How a connection ended, which decides what becomes of its seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Departure {
    /// It said `leave`, or the server closed it: the seat returns to its default at once.
    Left,
    /// Its socket ended without a word: the seat is held for the server's hold.
    Dropped,
}

/// One seat's binding.
enum Binding {
    Free,
    Hosted(HostedSlot),
    Connected(Connected),
    Held(Held),
}

struct Connected {
    subscription: SubscriptionId,
    /// Which connection, for the admin surface (`PROTOCOL.md` §11).
    session: SessionId,
    resume: ResumeSecret,
}

/// One seat as the admin surface reports it (`GET /admin/seats`, `PROTOCOL.md` §11.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SeatReport {
    /// The seat.
    pub seat: EntityKey,
    /// Who drives it.
    #[serde(flatten)]
    pub state: SeatState,
}

/// Who drives a seat, as the admin surface reports it. Names no player and no secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum SeatState {
    /// Nobody.
    Free,
    /// An in-server controller.
    Hosted,
    /// One connection.
    Connected {
        /// Which.
        session: SessionId,
    },
    /// Nobody, until the hold ends or the resume returns.
    Held {
        /// Wall seconds until the hold ends, rounded up.
        seconds_left: u64,
    },
}

/// What a release came to (`POST /admin/seats/{seat}/release`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Released {
    /// Whether the seat changed: it was connected or held.
    pub(crate) released: bool,
    /// The connection that held it, now to be closed `kicked`.
    pub(crate) displaced: Option<SubscriptionId>,
}

struct Held {
    until: Instant,
    resume: ResumeSecret,
}

/// A granted join: what changed hands, and which older connection, if any, must now be closed. (Not
/// a seat grant, which is a credential: `crate::admission::SeatGrant`.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct JoinGranted {
    pub(crate) took_over: TookOver,
    pub(crate) displaced: Option<(SubscriptionId, ClosingReason)>,
}

/// Every seat's binding.
pub(crate) struct SeatTable {
    seats: BTreeMap<EntityKey, Binding>,
    factories: BTreeMap<EntityKey, HostedFactory>,
    hold: Duration,
    /// The time scale in force: what a controller built now is bound with (`ARC-69` item 2).
    scale: NonZeroU32,
    /// The per-seat request budget, if the host set one (`ARC-97`).
    budget: Option<RequestBudget>,
    /// Each seat's bucket, made on its first spend. Keyed by seat and kept outside [`Binding`], so no
    /// join, departure, kick, release, hold or expiry refills it.
    buckets: BTreeMap<EntityKey, Bucket>,
    /// The seats a connection has driven since the table was made ([`HostedBinding::joined`]).
    joined: BTreeSet<EntityKey>,
}

/// One seat's token bucket: a `governor` GCRA limiter (`DEP-57`) whose clock is the instant the seat
/// table was handed, so the bucket never reads a clock of its own. `governor` is named nowhere else.
struct Bucket {
    now: Rc<Cell<Instant>>,
    limiter: Limiter,
}

type Limiter = RateLimiter<NotKeyed, InMemoryState, TableClock, NoOpMiddleware<Instant>>;

/// The wall instant the table was given, as `governor` reads time.
#[derive(Clone)]
struct TableClock(Rc<Cell<Instant>>);

impl Clock for TableClock {
    type Instant = Instant;

    fn now(&self) -> Instant {
        self.0.get()
    }
}

impl Bucket {
    fn new(budget: RequestBudget, now: Instant) -> Self {
        let cell = Rc::new(Cell::new(now));
        let quota = Quota::per_second(budget.per_second).allow_burst(budget.burst);
        Self {
            limiter: RateLimiter::direct_with_clock(quota, TableClock(Rc::clone(&cell))),
            now: cell,
        }
    }

    /// Takes one request at `now`, or says how long until one is available.
    fn spend(&self, now: Instant) -> Result<(), Duration> {
        // The wall clock never runs backwards; an earlier instant is read as the latest one seen.
        self.now.set(self.now.get().max(now));
        self.limiter
            .check()
            .map_err(|not_until| not_until.wait_time_from(self.now.get()))
    }
}

impl SeatTable {
    /// Every seat at its default, with controllers bound at `at` and the scale `scale`.
    pub(crate) fn new(
        seats: impl IntoIterator<Item = EntityKey>,
        factories: BTreeMap<EntityKey, HostedFactory>,
        hold: Duration,
        at: WorldTime,
        scale: NonZeroU32,
    ) -> Self {
        let mut table = Self {
            seats: BTreeMap::new(),
            factories,
            hold,
            scale,
            budget: None,
            buckets: BTreeMap::new(),
            joined: BTreeSet::new(),
        };
        for seat in seats {
            let default = table.default(&seat, at);
            table.seats.insert(seat, default);
        }
        table
    }

    /// The same table, bounding each seat's requests by `budget` (`None`: no budget).
    pub(crate) const fn with_budget(mut self, budget: Option<RequestBudget>) -> Self {
        self.budget = budget;
        self
    }

    /// One request on behalf of `subscription` at the wall instant `now` (`PROTOCOL.md` §8): taken
    /// from the bucket of the seat it is connected to, or refused with how long until the bucket has
    /// one. With no budget, or no seat connected to `subscription` (nothing seated can act), it is
    /// allowed.
    pub(crate) fn spend(
        &mut self,
        subscription: SubscriptionId,
        now: Instant,
    ) -> Result<(), Duration> {
        let Some(budget) = self.budget else {
            return Ok(());
        };
        let Some(seat) = self.seat_of(subscription) else {
            return Ok(());
        };
        self.buckets
            .entry(seat)
            .or_insert_with(|| Bucket::new(budget, now))
            .spend(now)
    }

    /// The seat connected to `subscription`, if any.
    fn seat_of(&self, subscription: SubscriptionId) -> Option<EntityKey> {
        self.seats.iter().find_map(|(seat, binding)| match binding {
            Binding::Connected(connected) if connected.subscription == subscription => {
                Some(seat.clone())
            }
            _ => None,
        })
    }

    /// The binding a seat returns to: its controller, built afresh at `at` with the scale in force, or nobody.
    fn default(&self, seat: &EntityKey, at: WorldTime) -> Binding {
        self.factories.get(seat).map_or(Binding::Free, |factory| {
            let binding = HostedBinding {
                at,
                scale: self.scale,
                joined: self.joined.contains(seat),
            };
            Binding::Hosted(HostedSlot::bind(factory, binding))
        })
    }

    /// The host changed the scale at world instant `at`, from `from` to `to` (`ARC-69` item 2): every
    /// hosted seat's pending consult is rescheduled, and its controller told, in this one command. A
    /// seat's controller built later is bound at `to`.
    pub(crate) fn rescale(&mut self, at: WorldTime, from: NonZeroU32, to: NonZeroU32) {
        self.scale = to;
        for binding in self.seats.values_mut() {
            if let Binding::Hosted(slot) = binding {
                slot.rescale(at, from, to);
            }
        }
    }

    /// Decides a join (`PROTOCOL.md` §4.2's rules, in order) and, if granted, binds the seat to
    /// `subscription` with the fresh secret `resume`. `now` is the wall clock, `at` the world's.
    pub(crate) fn join(
        &mut self,
        request: &JoinRequest,
        subscription: SubscriptionId,
        resume: ResumeSecret,
        now: Instant,
        at: WorldTime,
    ) -> Result<JoinGranted, Refusal> {
        self.expire_seat(&request.seat, now, at);
        let binding = self
            .seats
            .get(&request.seat)
            .ok_or_else(|| Refusal::new(RefusalCode::UnknownSeat))?;
        let grant = decide(binding, request)?;
        self.joined.insert(request.seat.clone());
        self.seats.insert(
            request.seat.clone(),
            Binding::Connected(Connected {
                subscription,
                session: request.session,
                resume,
            }),
        );
        Ok(grant)
    }

    /// A connection ended. Its seat is held or returned to its default; a connection that no longer
    /// holds a seat — it was taken over or superseded — changes nothing. Returns the seat, if any.
    pub(crate) fn depart(
        &mut self,
        subscription: SubscriptionId,
        departure: Departure,
        now: Instant,
        at: WorldTime,
    ) -> Option<EntityKey> {
        let seat = self.seat_of(subscription)?;
        let next = match departure {
            Departure::Dropped if !self.hold.is_zero() => {
                let Some(Binding::Connected(connected)) = self.seats.remove(&seat) else {
                    unreachable!("the seat was just found connected");
                };
                Binding::Held(Held {
                    until: now + self.hold,
                    resume: connected.resume,
                })
            }
            Departure::Dropped | Departure::Left => self.default(&seat, at),
        };
        self.seats.insert(seat.clone(), next);
        Some(seat)
    }

    /// Returns every seat whose hold has ended to its default.
    pub(crate) fn expire(&mut self, now: Instant, at: WorldTime) {
        let ended: Vec<EntityKey> = self
            .seats
            .iter()
            .filter(|(_, binding)| matches!(binding, Binding::Held(held) if held.until <= now))
            .map(|(seat, _)| seat.clone())
            .collect();
        for seat in ended {
            self.expire_seat(&seat, now, at);
        }
    }

    fn expire_seat(&mut self, seat: &EntityKey, now: Instant, at: WorldTime) {
        if matches!(self.seats.get(seat), Some(Binding::Held(held)) if held.until <= now) {
            let default = self.default(seat, at);
            self.seats.insert(seat.clone(), default);
        }
    }

    /// The operator removes a connection (`PROTOCOL.md` §11.2): the seat bound to `session` returns to
    /// its default at once, **with no hold**, and its secret dies with the binding. Returns the
    /// subscription to close and the seat, or `None` when that session holds no seat.
    pub(crate) fn kick(
        &mut self,
        session: SessionId,
        at: WorldTime,
    ) -> Option<(SubscriptionId, EntityKey)> {
        let (seat, subscription) = self
            .seats
            .iter()
            .find_map(|(seat, binding)| match binding {
                Binding::Connected(connected) if connected.session == session => {
                    Some((seat.clone(), connected.subscription))
                }
                _ => None,
            })?;
        let default = self.default(&seat, at);
        self.seats.insert(seat.clone(), default);
        Some((subscription, seat))
    }

    /// The operator returns a seat to its default (`PROTOCOL.md` §11.2). A connected seat's
    /// connection is to be closed; a held seat's secret dies; a free or hosted seat is left as it is
    /// — no controller is rebuilt. `None` for a seat the roster does not offer.
    pub(crate) fn release(&mut self, seat: &EntityKey, at: WorldTime) -> Option<Released> {
        let displaced = match self.seats.get(seat)? {
            Binding::Free | Binding::Hosted(_) => {
                return Some(Released {
                    released: false,
                    displaced: None,
                });
            }
            Binding::Connected(connected) => Some(connected.subscription),
            Binding::Held(_) => None,
        };
        let default = self.default(seat, at);
        self.seats.insert(seat.clone(), default);
        Some(Released {
            released: true,
            displaced,
        })
    }

    /// Every seat's binding, in key order, as the admin surface reports it at the wall instant `now`.
    pub(crate) fn report(&self, now: Instant) -> Vec<SeatReport> {
        self.seats
            .keys()
            .filter_map(|seat| self.state_of(seat, now))
            .collect()
    }

    /// One seat's report, or `None` for a seat the roster does not offer.
    pub(crate) fn state_of(&self, seat: &EntityKey, now: Instant) -> Option<SeatReport> {
        let state = match self.seats.get(seat)? {
            Binding::Free => SeatState::Free,
            Binding::Hosted(_) => SeatState::Hosted,
            Binding::Connected(connected) => SeatState::Connected {
                session: connected.session,
            },
            Binding::Held(held) => SeatState::Held {
                seconds_left: held
                    .until
                    .saturating_duration_since(now)
                    .as_millis()
                    .div_ceil(1_000)
                    .try_into()
                    .unwrap_or(u64::MAX),
            },
        };
        Some(SeatReport {
            seat: seat.clone(),
            state,
        })
    }

    /// The hosted seats due by `now`, in instant order and then seat order: the order the runtime consults
    /// them in, one [`first_due`](Self::first_due) at a time.
    #[cfg(test)]
    pub(crate) fn due(&self, now: WorldTime) -> Vec<(WorldTime, EntityKey)> {
        let mut due: Vec<(WorldTime, EntityKey)> = self
            .seats
            .iter()
            .filter_map(|(seat, binding)| match binding {
                Binding::Hosted(slot) if slot.next() <= now => Some((slot.next(), seat.clone())),
                _ => None,
            })
            .collect();
        due.sort();
        due
    }

    /// The connection driving `seat`, if one does.
    pub(crate) fn connection_of(&self, seat: &EntityKey) -> Option<SubscriptionId> {
        match self.seats.get(seat) {
            Some(Binding::Connected(connected)) => Some(connected.subscription),
            _ => None,
        }
    }

    /// Whether any seat but `seat` is connected, or held for a connection that dropped: a decision session
    /// a single-player advance must not run past (pr-nightlife N2-I3). Free and hosted seats are not.
    pub(crate) fn another_driven(&self, seat: &EntityKey) -> bool {
        self.seats.iter().any(|(other, binding)| {
            other != seat && matches!(binding, Binding::Connected(_) | Binding::Held(_))
        })
    }

    /// The earliest instant any hosted seat is next due, if any seat is hosted. Reads only.
    pub(crate) fn earliest_due(&self) -> Option<WorldTime> {
        self.seats
            .values()
            .filter_map(|binding| match binding {
                Binding::Hosted(slot) => Some(slot.next()),
                _ => None,
            })
            .filter(|next| *next != NEVER)
            .min()
    }

    /// The earliest hosted consult due by `now`: its instant and seat, ties in seat order — the order
    /// [`due`](Self::due) lists them in. Read again after each consult, so that a reply consult asked for
    /// during this tick runs at its own instant, in time order with the rest (`ARC-392`).
    pub(crate) fn first_due(&self, now: WorldTime) -> Option<(WorldTime, EntityKey)> {
        self.seats
            .iter()
            .filter_map(|(seat, binding)| match binding {
                Binding::Hosted(slot) if slot.next() <= now => Some((slot.next(), seat)),
                _ => None,
            })
            .min()
            .map(|(due, seat)| (due, seat.clone()))
    }

    /// Tells every hosted seat's controller of `fact` when its Person perceives it: `observer` resolves a
    /// seat's Person and `admits` is the event perception's verdict (`ARC-392`).
    pub(crate) fn hear(
        &mut self,
        fact: &EventEnvelope,
        observer: impl Fn(&EntityKey) -> Option<EntityId>,
        admits: impl Fn(EntityId) -> bool,
    ) {
        for (seat, binding) in &mut self.seats {
            let Binding::Hosted(slot) = binding else {
                continue;
            };
            // Whoever perceived it, it may move the instant this seat's Person next changes at.
            slot.touched();
            if let Some(person) = observer(seat)
                && admits(person)
            {
                slot.heard(person, fact);
            }
        }
    }

    /// Asks `next` when each hosted seat's Person next changes with time alone, for the controllers that notice
    /// and whose last answer may no longer stand (`ARC-398`). `now` is the world's instant.
    pub(crate) fn refresh(
        &mut self,
        now: WorldTime,
        next: impl Fn(&EntityKey) -> Option<WorldTime>,
    ) {
        for (seat, binding) in &mut self.seats {
            if let Binding::Hosted(slot) = binding {
                slot.refresh(now, || next(seat));
            }
        }
    }

    /// Moves `seat`'s due consult on without asking its controller: the world could not be brought to its
    /// instant, or its Person is not in the world. Otherwise [`first_due`](Self::first_due) would answer it
    /// again.
    pub(crate) fn pass(&mut self, seat: &EntityKey, now: WorldTime) {
        if let Some(slot) = self.hosted_mut(seat) {
            slot.pass(now);
        }
    }

    /// The controller bound to a seat, if an in-server controller drives it now.
    pub(crate) fn hosted_mut(&mut self, seat: &EntityKey) -> Option<&mut HostedSlot> {
        match self.seats.get_mut(seat) {
            Some(Binding::Hosted(slot)) => Some(slot),
            _ => None,
        }
    }
}

/// `PROTOCOL.md` §4.2's join rules over one seat's binding, in order.
fn decide(binding: &Binding, request: &JoinRequest) -> Result<JoinGranted, Refusal> {
    let granted = |took_over, displaced| {
        Ok(JoinGranted {
            took_over,
            displaced,
        })
    };
    if let Some(offered) = &request.resume {
        return match binding {
            Binding::Held(held) if held.resume.matches(offered) => granted(TookOver::Held, None),
            Binding::Connected(connected) if connected.resume.matches(offered) => granted(
                TookOver::Held,
                Some((connected.subscription, ClosingReason::Superseded)),
            ),
            _ => Err(Refusal::new(RefusalCode::InvalidResume)
                .detail("no hold of this seat matches that resume; join again without it")),
        };
    }
    match binding {
        Binding::Free => granted(TookOver::None, None),
        Binding::Hosted(_) => granted(TookOver::Hosted, None),
        // Rule 4's narrowing (S27-a): a grant without take-over displaces nobody.
        Binding::Connected(_) | Binding::Held(_)
            if request.take_over && !request.rights.may_take_over() =>
        {
            Err(Refusal::new(RefusalCode::NotGranted)
                .detail("this credential may not take a seat another player holds"))
        }
        Binding::Connected(connected) if request.take_over => granted(
            TookOver::Connection,
            Some((connected.subscription, ClosingReason::TakenOver)),
        ),
        Binding::Held(_) if request.take_over => granted(TookOver::Connection, None),
        Binding::Connected(_) | Binding::Held(_) => Err(Refusal::new(RefusalCode::SeatOccupied)
            .detail("another player holds this seat; join with take_over to take it")),
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod budget_tests;
