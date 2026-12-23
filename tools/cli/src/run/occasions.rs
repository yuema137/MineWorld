//! What `mineworld run` consults a seat on besides its lattice (`DECISIONS.md` `ARC-392`, `ARC-398`;
//! `pr-mt2-drive-occasions.md` D-MT2-6).
//!
//! ```text
//! an Addressed seat   told       a fact that addresses its Person: a reply consult at occasion_instant
//! a Perceived seat    told       every fact its Person perceives (presence's audience rule), one second after it
//!                     changed    the next instant at which something the Person owns, perceives or is offered
//!                                changes with time alone: the minimum over the packs' OccasionProviders
//!                     first      genesis + k, whatever the lattice
//!                     act due    the start of each scheduled act's window
//!
//! hear(facts)         every fact the world records, as it is recorded
//! refresh(world)      the pending `changed` of every Perceived seat, asked again after facts were recorded, and
//!                     of one seat after its own came due — never after a lattice consult, whose instants would
//!                     otherwise leak into the answers (cadence invariance)
//! first / take        the earliest occasion owed, in (instant, roster) order; the one owed at a position
//! asks                what a consult is for: the perception latency (below)
//! recall / settle     a resumed run's state, recomputed from the save alone
//! ```
//!
//! # Perception latency
//!
//! A fact recorded at `t` reaches a Perceived seat's decision at `t + 1`, under every cadence. So a consult at
//! `t` that comes after a fact its Person perceived at `t` is not made when only the lattice or the channel
//! called for it: the consult at `t + 1`, which that fact owes, is the one. A consult an *earlier* fact owes at
//! `t` is made — its instant is the world's, not the cadence's, and somebody walking in view states a fact
//! every second (`ARC-391`), so deferring it would leave everybody who watches unable to act.
//!
//! # Host-only
//!
//! The channel's instants decide when a seat is consulted and nothing else: no Observation, journal row or
//! printed line carries one. The report counts occasions by kind.
//!
//! An external lockstep seat triggers in its own process, at its steps (`ARC-383`, Q-MA3b-1): of all this it has
//! only `changed`, a step at the instant its Person's state changes, where it is shown the new state and nothing
//! else (D-MT2-7). A seat whose chain ends at `none` and which nobody hosts is never consulted.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use mineworld_contracts::{EntityId, EventEnvelope, EventId, SimDuration, WorldTime};
use mineworld_decision::{Lattice, SeatModel, occasion_instant, occasion_lookback};
use mineworld_kernel::WorldRead;
use mineworld_presence::audience::{Whereabouts, admits};
use mineworld_presence::occasion::{OccasionProvider, next_occasion};

/// Where a consult falls in `run`'s order: its instant, then its seat's roster index.
pub(super) type Position = (i64, usize);

/// Why a seat is owed a consult at one position. Occasions at one position are one consult.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Owed {
    /// A fact told its Person something.
    pub(super) told: bool,
    /// Something changes with time alone.
    pub(super) changed: bool,
    /// The seat's first instant in the world.
    pub(super) first: bool,
    /// A scheduled act's window opens.
    pub(super) act_due: bool,
}

impl Owed {
    const TOLD: Self = Self {
        told: true,
        ..Self::NONE
    };
    const CHANGED: Self = Self {
        changed: true,
        ..Self::NONE
    };
    const FIRST: Self = Self {
        first: true,
        ..Self::NONE
    };
    const ACT_DUE: Self = Self {
        act_due: true,
        ..Self::NONE
    };
    const NONE: Self = Self {
        told: false,
        changed: false,
        first: false,
        act_due: false,
    };

    fn and(self, other: Self) -> Self {
        Self {
            told: self.told || other.told,
            changed: self.changed || other.changed,
            first: self.first || other.first,
            act_due: self.act_due || other.act_due,
        }
    }

    fn any(self) -> bool {
        self != Self::NONE
    }
}

/// What one consult asks: the seat's scheduled acts, its model, both, or (neither) nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Asks {
    pub(super) band: bool,
    pub(super) model: bool,
}

impl Asks {
    pub(super) const NOTHING: Self = Self {
        band: false,
        model: false,
    };
    /// A lattice consult of an Addressed seat, or of a hosted seat's fallback: the scheduled acts, else the model.
    pub(super) const LATTICE: Self = Self {
        band: true,
        model: true,
    };
}

/// What a seat is consulted on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Listens {
    /// [`mineworld_decision::Occasions::Addressed`].
    Addressed,
    /// [`mineworld_decision::Occasions::Perceived`].
    Perceived,
    /// An external seat's: what changes with time alone; its own process triggers on the rest.
    Changes,
}

/// One seat of the run.
pub(super) struct Seat {
    observer: EntityId,
    /// The model `run` asks; none for a seat the cognition process hosts.
    model: Option<Arc<dyn SeatModel>>,
    listens: Listens,
    lattice: bool,
    /// The instants its scheduled acts' windows open.
    acts: Vec<i64>,
    /// The last instant its Person perceived a fact at (Perceived seats only).
    told_at: Option<i64>,
    /// The pending answer of the channel, strictly after the last instant it was asked at.
    changes: Option<i64>,
    /// Whether the channel must be asked again.
    stale: bool,
    /// The last instant the model was asked at.
    decided: Option<i64>,
    counts: Counts,
}

impl Seat {
    /// `observer`'s seat, driven by `model`; `lattice` overrides a Perceived model's own choice.
    pub(super) fn new(
        observer: EntityId,
        model: Arc<dyn SeatModel>,
        lattice: Option<Lattice>,
        acts: Vec<i64>,
    ) -> Self {
        let perceived = model.occasions() == mineworld_decision::Occasions::Perceived;
        // Only a Perceived model may do without: an Addressed one takes its initiative on the lattice.
        let lattice = !perceived || lattice.unwrap_or_else(|| model.lattice()) == Lattice::On;
        let listens = if perceived {
            Listens::Perceived
        } else {
            Listens::Addressed
        };
        Self {
            model: Some(model),
            lattice,
            acts,
            ..Self::listening(observer, listens)
        }
    }

    /// `observer`'s seat, hosted by the cognition process.
    pub(super) fn external(observer: EntityId) -> Self {
        Self::listening(observer, Listens::Changes)
    }

    fn listening(observer: EntityId, listens: Listens) -> Self {
        Self {
            observer,
            model: None,
            listens,
            lattice: false,
            acts: Vec::new(),
            told_at: None,
            changes: None,
            stale: listens != Listens::Addressed,
            decided: None,
            counts: Counts::default(),
        }
    }

    fn perceives(&self) -> bool {
        self.listens == Listens::Perceived
    }
}

/// The consults of one seat in this invocation, by what called for them. One consult may count under several.
#[derive(Debug, Clone, Copy, Default)]
struct Counts {
    lattice: u64,
    told: u64,
    changed: u64,
    first: u64,
    act_due: u64,
    deferred: u64,
    refused: u64,
}

/// The occasions owed and each seat's last deciding consult.
#[derive(Default)]
pub(super) struct Occasions {
    /// Each seat, in roster order; `None` for one nobody consults.
    seats: Vec<Option<Seat>>,
    /// The consults owed, in `run`'s order; the channel's answers are kept per seat until they come due.
    pending: BTreeMap<Position, Owed>,
    /// Where everybody is, folded fact by fact (Perceived seats only).
    whereabouts: Whereabouts,
    providers: Vec<Box<dyn OccasionProvider>>,
}

impl Occasions {
    /// For these seats, in roster order, before the consult at `start` of a world that began at `genesis`:
    /// each Perceived seat's first consult and the windows of its scheduled acts, those not yet behind.
    pub(super) fn new(
        seats: Vec<Option<Seat>>,
        providers: Vec<Box<dyn OccasionProvider>>,
        whereabouts: Whereabouts,
        genesis: i64,
        start: Position,
    ) -> Self {
        let mut occasions = Self {
            seats,
            pending: BTreeMap::new(),
            whereabouts,
            providers,
        };
        let mut owed = Vec::new();
        for (k, seat) in occasions.noticing() {
            if !seat.perceives() {
                continue;
            }
            owed.push(((genesis + i64::try_from(k).unwrap_or(0), k), Owed::FIRST));
            owed.extend(seat.acts.iter().map(|at| ((*at, k), Owed::ACT_DUE)));
        }
        for (position, why) in owed.into_iter().filter(|(position, _)| *position >= start) {
            occasions.owe(position, why);
        }
        occasions
    }

    /// The seats the channel is asked for.
    fn noticing(&self) -> impl Iterator<Item = (usize, &Seat)> {
        self.seats
            .iter()
            .enumerate()
            .filter_map(|(k, seat)| Some((k, seat.as_ref()?)))
            .filter(|(_, seat)| seat.listens != Listens::Addressed)
    }

    /// Whether any seat is consulted at instants only the world decides: the loop then steps the world from one
    /// scheduled instant to the next, so that no consult is already past when it is called for.
    pub(super) fn watching(&self) -> bool {
        self.noticing().next().is_some()
    }

    /// Whether any seat's model is consulted on what its Person perceives.
    pub(super) fn perceiving(&self) -> bool {
        self.noticing().any(|(_, seat)| seat.perceives())
    }

    fn owe(&mut self, position: Position, why: Owed) {
        let owed = self.pending.entry(position).or_default();
        *owed = owed.and(why);
    }

    /// Owes the consults these facts call for, as the world records them.
    pub(super) fn hear(&mut self, facts: &[EventEnvelope]) {
        for fact in facts {
            for position in self.told(fact) {
                self.owe(position, Owed::TOLD);
            }
        }
        if !facts.is_empty() {
            for seat in self.seats.iter_mut().flatten() {
                seat.stale = seat.listens != Listens::Addressed;
            }
        }
    }

    /// The consults `fact` calls for, noting who perceived it.
    fn told(&mut self, fact: &EventEnvelope) -> Vec<Position> {
        self.whereabouts.apply(fact);
        let mut positions = Vec::new();
        for (k, seat) in self.seats.iter_mut().enumerate() {
            let Some(seat) = seat else { continue };
            let Some(model) = &seat.model else { continue };
            if seat.listens == Listens::Perceived {
                if !admits(&self.whereabouts, fact, seat.observer) {
                    continue;
                }
                seat.told_at = Some(fact.at().seconds());
            }
            if let Some(at) = occasion_instant(&**model, seat.observer, fact) {
                positions.push((at.seconds(), k));
            }
        }
        positions
    }

    /// Asks the channel again for every seat whose pending answer may no longer stand. `now` is the instant
    /// the world stands at; an answer that has come due and is not yet taken stays owed.
    ///
    /// # Errors
    ///
    /// A provider answered an instant that is not after `now`, against its contract: a defect of its pack.
    pub(super) fn refresh(&mut self, world: &WorldRead<'_>, now: i64) -> Result<(), String> {
        let providers: Vec<&dyn OccasionProvider> =
            self.providers.iter().map(AsRef::as_ref).collect();
        let mut due = Vec::new();
        for (k, seat) in self.seats.iter_mut().enumerate() {
            let Some(seat) = seat.as_mut().filter(|seat| seat.stale) else {
                continue;
            };
            seat.stale = false;
            if let Some(at) = seat.changes.filter(|at| *at <= now) {
                due.push((at, k));
            }
            seat.changes = asked(&providers, world, seat.observer, now)?;
        }
        for position in due {
            self.owe(position, Owed::CHANGED);
        }
        Ok(())
    }

    /// The seat at `position` is stepped again: its step there may have been at a change with time, which no
    /// round of the loop would come back to.
    pub(super) fn step_again(&mut self, position: Position) {
        self.owe(position, Owed::CHANGED);
    }

    /// The earliest consult owed.
    pub(super) fn first(&self) -> Option<Position> {
        let changes = self
            .noticing()
            .filter_map(|(k, seat)| Some((seat.changes?, k)))
            .min();
        let pending = self.pending.keys().next().copied();
        [changes, pending].into_iter().flatten().min()
    }

    /// Everything owed exactly at `position`, taken: one consult.
    pub(super) fn take(&mut self, position: Position) -> Owed {
        let mut owed = self.pending.remove(&position).unwrap_or_default();
        let (at, k) = position;
        if let Some(seat) = self.seats.get_mut(k).and_then(Option::as_mut)
            && seat.changes == Some(at)
        {
            seat.changes = None;
            seat.stale = true;
            owed = owed.and(Owed::CHANGED);
        }
        owed
    }

    /// Whether seat `k` is consulted where it is owed `owed` and the rounds' lattice falls or does not.
    pub(super) fn calls(&self, k: usize, lattice: bool, owed: Owed) -> bool {
        let seat = self.seats.get(k).and_then(Option::as_ref);
        seat.is_some_and(|seat| owed.any() || (lattice && seat.lattice))
    }

    /// What seat `k`'s consult at `at` asks, given what it is owed there and whether the lattice falls there
    /// (`lattice`), once the world has reached `at`. Counts it, or the consult the perception latency puts off.
    ///
    /// An Addressed seat: its scheduled acts on the lattice only (`pr-scheduled-acts.md` §4.2), its model at
    /// either. A Perceived seat: its scheduled acts whenever it is consulted — between two occasions it is
    /// offered nothing new, so a lattice consult adds nothing — and its model unless only an act's window
    /// opened, or a fact perceived at `at` puts the consult off to `at + 1`.
    pub(super) fn asks(&mut self, k: usize, at: i64, owed: Owed, lattice: bool) -> Asks {
        let Some(seat) = self.seats.get_mut(k).and_then(Option::as_mut) else {
            return Asks::NOTHING;
        };
        let lattice = lattice && seat.lattice;
        let mut asks = Asks {
            band: lattice,
            model: true,
        };
        if seat.perceives() {
            let put_off = seat.told_at == Some(at);
            asks.model = owed.told || owed.first || ((owed.changed || lattice) && !put_off);
            asks.band = asks.model || owed.act_due;
            if (owed.changed || lattice) && !asks.model {
                seat.counts.deferred += 1;
            }
        }
        if asks != Asks::NOTHING {
            let counts = &mut seat.counts;
            counts.lattice += u64::from(lattice);
            counts.told += u64::from(owed.told);
            counts.changed += u64::from(owed.changed);
            counts.first += u64::from(owed.first);
            counts.act_due += u64::from(owed.act_due);
        }
        asks
    }

    /// The world time since seat `k`'s model was last asked, at `at`: one `pace` for its first.
    pub(super) fn elapsed(&self, k: usize, at: i64, pace: SimDuration) -> SimDuration {
        self.seats
            .get(k)
            .and_then(Option::as_ref)
            .and_then(|seat| seat.decided)
            .map_or(pace, |last| SimDuration::from_seconds(at - last))
    }

    /// An external seat was stepped because its Person's state changed.
    pub(super) fn stepped(&mut self, k: usize) {
        if let Some(seat) = self.seats.get_mut(k).and_then(Option::as_mut) {
            seat.counts.changed += 1;
        }
    }

    /// The world refused, or could not make sense of, a request of seat `k`.
    pub(super) fn refused(&mut self, k: usize) {
        if let Some(seat) = self.seats.get_mut(k).and_then(Option::as_mut) {
            seat.counts.refused += 1;
        }
    }

    /// Seat `k`'s model was asked at `at`.
    pub(super) fn decided(&mut self, k: usize, at: i64) {
        if let Some(seat) = self.seats.get_mut(k).and_then(Option::as_mut) {
            seat.decided = Some(at);
        }
    }

    /// A resumed run's last deciding consults on the lattice, before the save's facts are recalled (N1).
    pub(super) fn resume(&mut self, start: Position, genesis: i64, pace: SimDuration) {
        for (k, seat) in self.seats.iter_mut().enumerate() {
            if let Some(seat) = seat.as_mut().filter(|seat| seat.lattice) {
                seat.decided = last_lattice_before(start, genesis, k, pace.seconds());
            }
        }
        self.whereabouts = Whereabouts::new();
    }

    /// One fact of the save, in log order from the first: a consult is owed when the fact asks for it at or
    /// after `start`, and done when before; each seat's last deciding consult is the later of its last lattice
    /// instant before `start` and the last a fact called for.
    ///
    /// A consult that asked for nothing leaves no journal row, and none is needed: everything here is a
    /// function of the pack, the pace and the facts. `from` is [`Occasions::look_back_from`]; a fact of the
    /// world's genesis (up to `began`) told a Perceived seat nothing, for it was before its first consult.
    pub(super) fn recall(
        &mut self,
        fact: &EventEnvelope,
        start: Position,
        from: i64,
        began: Option<EventId>,
    ) {
        if fact.at().seconds() < from {
            self.whereabouts.apply(fact);
            return;
        }
        let genesis = began.is_some_and(|last| fact.id() <= last);
        for position in self.told(fact) {
            let (at, k) = position;
            let Some(seat) = self.seats[k].as_mut() else {
                continue;
            };
            if genesis && seat.perceives() {
                seat.told_at = None;
                continue;
            }
            if position >= start {
                self.owe(position, Owed::TOLD);
            } else if seat.decided.is_none_or(|last| last < at) {
                seat.decided = Some(at);
            }
        }
    }

    /// The channel's answers of a resumed run standing at `start`, recomputed from the save's state: the ones
    /// after it as after any instant, and one that comes due at `start`'s own instant, when the seat is still
    /// to be consulted there. A seat told a fact at that instant is not asked: the latency puts its consult off
    /// either way, and what it owns may have been written by that fact, so it has no state a second earlier to
    /// ask about (F-MT2-34). At the instant the world began (`genesis`)
    /// nothing comes due: what was so then changed for nobody, as in a run that was never interrupted.
    ///
    /// # Errors
    ///
    /// As [`Occasions::refresh`].
    pub(super) fn settle(
        &mut self,
        world: &WorldRead<'_>,
        start: Position,
        genesis: i64,
    ) -> Result<(), String> {
        let now = start.0;
        let providers: Vec<&dyn OccasionProvider> =
            self.providers.iter().map(AsRef::as_ref).collect();
        let mut due = Vec::new();
        for (k, seat) in self.noticing() {
            if now > genesis
                && (now, k) >= start
                && seat.told_at != Some(now)
                && asked(&providers, world, seat.observer, now - 1)? == Some(now)
            {
                due.push((now, k));
            }
        }
        for position in due {
            self.owe(position, Owed::CHANGED);
        }
        self.refresh(world, now)
    }

    /// The earliest instant a fact may have been recorded at and still bear on a resume at `start`: one pace
    /// (every seat's last lattice instant) and the look-back of a fact's consult before it, which reads the
    /// world's longest line (`longest_line`, the conversation pack's `max_line_duration`, CC-d) and never a
    /// constant.
    pub(super) fn look_back_from(
        start: Position,
        pace: SimDuration,
        longest_line: SimDuration,
    ) -> i64 {
        start.0 - pace.seconds() - occasion_lookback(longest_line).seconds()
    }

    /// One line per seat: what drives it, its lattice, and how often each kind of occasion called for a
    /// consult. Never an instant of the channel.
    pub(super) fn lines(&self, pace: SimDuration) -> impl Iterator<Item = (usize, String)> + '_ {
        self.seats.iter().enumerate().filter_map(move |(k, seat)| {
            let seat = seat.as_ref()?;
            let Some(model) = &seat.model else {
                return Some((k, format!("external: changed {}", seat.counts.changed)));
            };
            let lattice = if seat.lattice {
                format!("every {} s", pace.seconds())
            } else {
                "off".to_owned()
            };
            Some((
                k,
                format!("{} lattice {lattice}: {}", model.id(), seat.counts),
            ))
        })
    }
}

impl fmt::Display for Counts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "lattice {} told {} changed {} first {} act-due {} deferred {} refused {}",
            self.lattice,
            self.told,
            self.changed,
            self.first,
            self.act_due,
            self.deferred,
            self.refused
        )
    }
}

/// What the channel answers for `person` after `after`, held to its contract.
fn asked(
    providers: &[&dyn OccasionProvider],
    world: &WorldRead<'_>,
    person: EntityId,
    after: i64,
) -> Result<Option<i64>, String> {
    let next = next_occasion(providers, world, person, WorldTime::from_seconds(after))
        .map(WorldTime::seconds);
    if next.is_some_and(|next| next <= after) {
        return Err(format!(
            "[mineworld] a System Pack broke its own contract: asked when {person:?}'s state next changes, it \
             answered an instant already past"
        ));
    }
    Ok(next)
}

/// Seat `k`'s last lattice instant `genesis + k + m·pace` (m ≥ 0) ordered before `start`, if any.
fn last_lattice_before(start: Position, genesis: i64, k: usize, pace: i64) -> Option<i64> {
    let offset = genesis + i64::try_from(k).ok()?;
    let (at, seat) = start;
    // The lattice consult at `at` itself is before `start` only when this seat comes earlier in the roster.
    let bound = if k < seat { at } else { at - 1 };
    (bound >= offset).then(|| offset + (bound - offset) / pace * pace)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::occasion_tests::Restless;

    /// P6: a fact perceived at the consult's own instant puts off what only the cadence or the channel called for,
    /// and never a first consult or one an earlier fact owes. The scheduled acts are judged when their window opens.
    #[test]
    fn only_a_consult_no_fact_and_no_beginning_owes_is_put_off() {
        let asks = |told_at: Option<i64>, owed: Owed, lattice: bool| {
            let me = EntityId::from_raw(3);
            let mut seat = Seat::new(me, Restless::new(None), Some(Lattice::On), Vec::new());
            seat.told_at = told_at;
            let mut occasions = Occasions {
                seats: vec![Some(seat)],
                ..Occasions::default()
            };
            occasions.asks(0, 100, owed, lattice).model
        };
        for (owed, lattice, put_off) in [
            (Owed::FIRST, false, false),
            (Owed::TOLD, false, false),
            (Owed::CHANGED, false, true),
            (Owed::NONE, true, true),
            (Owed::CHANGED.and(Owed::FIRST), true, false),
        ] {
            assert!(asks(Some(99), owed, lattice), "{owed:?}");
            assert_eq!(asks(Some(100), owed, lattice), !put_off, "{owed:?}");
        }
        assert!(
            !asks(None, Owed::ACT_DUE, false),
            "an act's window asks no model"
        );
    }

    #[test]
    fn the_last_lattice_instant_before_a_position_respects_the_roster_at_a_shared_instant() {
        // Seat 2's lattice: 1 002, 1 902, …
        assert_eq!(last_lattice_before((1_002, 3), 1_000, 2, 900), Some(1_002));
        assert_eq!(last_lattice_before((1_002, 2), 1_000, 2, 900), None);
        assert_eq!(last_lattice_before((1_002, 1), 1_000, 2, 900), None);
        assert_eq!(last_lattice_before((1_903, 0), 1_000, 2, 900), Some(1_902));
        assert_eq!(last_lattice_before((1_902, 0), 1_000, 2, 900), Some(1_002));
    }

    /// CC-d c3 (M-12): a resume at any instant from a line's start to its end still reads the line, for every
    /// line the world allows — up to the slowest configured rates' 240 s — at a short pace. A constant look-back
    /// (31 s, say) loses the reply owed to a line longer than the pace plus that constant.
    #[test]
    fn the_look_back_reaches_every_line_whose_reply_is_still_owed() {
        let pace = SimDuration::from_seconds(60);
        for longest in [75, 240] {
            let longest_line = SimDuration::from_seconds(longest);
            for duration in 1..=longest {
                let said_at = 10_000;
                for start in (said_at + 1)..=(said_at + duration) {
                    assert!(
                        Occasions::look_back_from((start, 0), pace, longest_line) <= said_at,
                        "a {duration} s line said at {said_at}, resumed at {start}, longest {longest}"
                    );
                }
            }
        }
    }
}
