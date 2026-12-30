//! The one seam the server needs from a world: what each observer perceives.
//!
//! `docs/ARCHITECTURE.md` §6 and `contracts/src/observation.rs` both state whose decision this is:
//! *which* facts a world exposes belongs to the perception systems a world enables, not to the
//! kernel and certainly not to a transport. And the kernel's `System` trait has no hook that
//! produces an [`Observation`](mineworld_contracts::Observation) — its four methods are `install`,
//! `validate`, `resolve` and `react`.
//!
//! So hosting a world needs exactly one seam, and this is it. The server asks; something a world
//! was assembled with answers. The transport computes no perception of its own, which is what
//! keeps a world rule out of the renderer-facing layer (`ENGINEERING_RULES.md` §8).
//!
//! # The default exposes nothing, and that is the safe direction
//!
//! [`PerceivesNothing`] answers with an empty observation. A world with no perception system is a
//! world whose observers perceive nothing — not a world that leaks everything — because
//! `Observation::new`'s own documentation names an empty observation as the safe starting point and
//! `INV-13` requires that what is exposed be added deliberately.

use std::fmt;
use std::ops::ControlFlow;
use std::sync::atomic::AtomicBool;

use mineworld_contracts::{
    EntityId, EventEnvelope, EventId, Observation, Rejection, Wording, WorldTime,
};
use mineworld_kernel::{World, WorldRead};
pub use mineworld_sdk::wording::RefusedRequest;

use crate::protocol::WireObservation;

/// What one perception decision is made against.
///
/// Read-only by construction: it carries a `&World`, and [`World`] has no `&self` method that
/// changes anything — every component write goes through a system holding its own write token
/// (`INV-7`), and there is no interior mutability anywhere in the kernel. So producing an
/// observation cannot change the world, for the same reason a system's `validate` cannot.
///
/// # Why the whole world rather than a [`WorldRead`]
///
/// A perception system's answer includes **affordances**, and an affordance depends on two different
/// things: where everybody is, which is state, and whether this world still *provides* the action,
/// which is the system registry's answer. `mineworld_presence::observe` therefore takes a `&World`,
/// and its own documentation says why — that check has to be the kernel's route map rather than a
/// list kept in a perception implementation, so that disabling a pack removes its affordances from
/// every observation in the world with no edit anywhere (`AC-2`).
///
/// A context carrying only the stores would force every perception implementation to keep its own
/// copy of the route map, which is the one thing it must not do. [`PerceptionContext::read`] is still
/// here for an implementation that needs nothing but state.
pub struct PerceptionContext<'a> {
    world: &'a World,
    observer: EntityId,
    at: WorldTime,
    recent_events: &'a [EventEnvelope],
}

impl<'a> PerceptionContext<'a> {
    /// Assembles the context for one observer at one instant.
    pub const fn new(
        world: &'a World,
        observer: EntityId,
        at: WorldTime,
        recent_events: &'a [EventEnvelope],
    ) -> Self {
        Self {
            world,
            observer,
            at,
            recent_events,
        }
    }

    /// The world, read-only — including its composition, which is what an affordance needs.
    pub const fn world(&self) -> &'a World {
        self.world
    }

    /// The world's state, as the same view a system's `validate` is handed.
    pub fn read(&self) -> WorldRead<'a> {
        self.world.read()
    }

    /// Whose observation is being produced.
    pub const fn observer(&self) -> EntityId {
        self.observer
    }

    /// The instant it is being produced for.
    pub const fn at(&self) -> WorldTime {
        self.at
    }

    /// The facts the world has recorded recently, newest last, as the log entries they are.
    ///
    /// Log entries, not perceived events: deciding which of these this observer is entitled to —
    /// from each event's declared `Visibility` — is exactly the judgement this seam exists to ask
    /// for. Handing them straight to a client would be the omniscience `INV-13` forbids.
    ///
    /// The window is bounded, because a running server holds no durable log: the event log is S5's.
    pub const fn recent_events(&self) -> &'a [EventEnvelope] {
        self.recent_events
    }
}

/// What a world hands its observers.
///
/// Implemented by a perception system's adapter — PR 05a's `PresenceSystem` is the first one — and
/// by test stubs. Not `Send`, and it does not need to be: a perception implementation is built
/// inside the world's own thread, together with the world it perceives, and never crosses a thread
/// boundary (see [`WorldHost::spawn`](crate::WorldHost::spawn)).
pub trait Perception: 'static {
    /// The observation this observer is entitled to, and nothing else — its affordances worded by the
    /// packs that provide them when the world's packs word offers (`ARC-396`).
    fn observe(&self, context: &PerceptionContext<'_>) -> WireObservation;

    /// The owning pack's wording of `fact` for the context's observer (`ARC-396`), read against the
    /// world as it is at the context's instant. Presentation only: it changes no fact. By default, and
    /// in a world whose packs word nothing, `None`.
    fn word_fact(&self, context: &PerceptionContext<'_>, fact: &EventEnvelope) -> Option<Wording> {
        let _ = (context, fact);
        None
    }

    /// The resolving pack's wording of a refusal of the context observer's own `request`
    /// (`ARC-396`). By default `None`.
    fn word_refusal(
        &self,
        context: &PerceptionContext<'_>,
        rejection: &Rejection,
        request: RefusedRequest<'_>,
    ) -> Option<Wording> {
        let _ = (context, rejection, request);
        None
    }
}

/// A world whose observers perceive nothing: the default, and the safe one.
#[derive(Debug, Clone, Copy, Default)]
pub struct PerceivesNothing;

impl Perception for PerceivesNothing {
    fn observe(&self, context: &PerceptionContext<'_>) -> WireObservation {
        Observation::new(context.observer(), context.at())
    }
}

/// Which recorded facts each observer learns of (`docs/DECISIONS.md` `ARC-43`).
///
/// A second seam beside [`Perception`], because it is a different kind of judgement: an observation
/// is a pure read of the world at one instant, while who learns of a fact depends on where people
/// were *when it was recorded* — a fold that must see every fact, in log order, as it happens. The
/// world thread calls [`EventPerception::record`] for each new fact and then asks
/// [`EventPerception::admits`] for every connected observer, before the next fact is recorded.
///
/// Built on the world's thread with the world it judges, like [`Perception`], so it need not be
/// `Send`. The server names no perception system: a composition root adapts one onto this.
pub trait EventPerception: 'static {
    /// Advances the judgement past `fact`, which the world has just recorded.
    fn record(&mut self, fact: &EventEnvelope);

    /// Whether `observer` learns of `fact`, judged right after it was recorded.
    fn admits(&self, fact: &EventEnvelope, observer: EntityId) -> bool;
}

/// A world whose observers learn of no fact: the default, and the safe direction, as
/// [`PerceivesNothing`] is for observations.
#[derive(Debug, Clone, Copy, Default)]
pub struct PerceivesNoEvents;

impl EventPerception for PerceivesNoEvents {
    fn record(&mut self, _fact: &EventEnvelope) {}

    fn admits(&self, _fact: &EventEnvelope, _observer: EntityId) -> bool {
        false
    }
}

/// Where a `perceived` backfill comes from: the facts an observer learned before it joined
/// (`PROTOCOL.md` §5.8).
///
/// Read off the world's thread — on a blocking task of a connection's own — because a long world's
/// history is hundreds of thousands of facts and the world must never wait for it (step-12 I-11). So,
/// unlike the two seams above, it is `Send + Sync`: it holds no world, only the means to read a
/// history (a persisted world's save) and the same judgement [`EventPerception`] makes live, so that
/// a resumed stream and a live one agree.
///
/// A read **pushes** each fact into the caller's sink rather than returning them all (pr-ca13 §3.4):
/// the caller sends the backfill as it is read, and holds a bounded part of it at any time.
pub trait PerceivedHistory: Send + Sync + 'static {
    /// Offers `each` the facts with an identity in `(since, through]` that `observer` learned of,
    /// oldest first — every one, from the world's first fact when `since` is `None`.
    ///
    /// The read ends [`ReadEnd::Stopped`] as soon as `each` answers [`ControlFlow::Break`], or as soon
    /// as `stop` is found set. `stop` is checked on **every fact the read folds**, whether the observer
    /// learned of it or not: a read whose first learned fact lies near the end of a long history calls
    /// `each` for none of the facts before it, and must still stop promptly (pr-ca13 §3.3).
    ///
    /// # Errors
    ///
    /// [`HistoryUnavailable`] when the history cannot be read, with where it failed when that is known;
    /// whatever `each` was offered before stays offered.
    fn perceived(
        &self,
        observer: EntityId,
        since: Option<EventId>,
        through: EventId,
        stop: &AtomicBool,
        each: &mut dyn FnMut(EventEnvelope) -> ControlFlow<()>,
    ) -> Result<ReadEnd, HistoryUnavailable>;

    /// Opens the history and reads one fact, then lets go of it: the fact `at`, or the first fact when
    /// `at` is `None` (pr-ca13 §3.1 step 3). With `at`, it is the probe of a position an earlier read
    /// failed at (§3.5), and costs the read of the part of the history that holds it, not a fold.
    ///
    /// # Errors
    ///
    /// [`HistoryUnavailable`] when the history cannot be opened, or that fact cannot be read.
    fn verify(&self, at: Option<EventId>) -> Result<(), HistoryUnavailable>;
}

/// How a read of a history ended, when it did not fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadEnd {
    /// Every fact through `through` was offered.
    Completed,
    /// The reader broke off — its sink answered `Break`, or its stop flag was set. Nothing is wrong
    /// with the history.
    Stopped,
}

/// A history that could not be read, why, and where when the history knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryUnavailable {
    cause: String,
    at: Option<EventId>,
}

impl HistoryUnavailable {
    /// A history that could not be read, for `cause`.
    pub fn new(cause: impl Into<String>) -> Self {
        Self {
            cause: cause.into(),
            at: None,
        }
    }

    /// The same failure, found at the fact `at` — the fact that could not be read.
    #[must_use]
    pub const fn at(mut self, at: EventId) -> Self {
        self.at = Some(at);
        self
    }

    /// Why the history could not be read.
    pub fn cause(&self) -> &str {
        &self.cause
    }

    /// The fact the read failed at, when the history knows it.
    pub const fn position(&self) -> Option<EventId> {
        self.at
    }
}

impl fmt::Display for HistoryUnavailable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.cause)
    }
}

impl std::error::Error for HistoryUnavailable {}

/// Installing the two seams above on a world to host (beside the seams, rather than in `host.rs`).
impl crate::host::HostedWorld {
    /// Declares which recorded facts this world's observers learn of (`ARC-43`). Without it they
    /// learn of none: `observation.events` stays empty and the `perceived` stream carries nothing.
    #[must_use]
    pub fn perceiving_events(mut self, events: impl EventPerception) -> Self {
        self.events = Box::new(events);
        self
    }

    /// Declares where a `perceived` backfill is read from (`PROTOCOL.md` §5.8). Without it the world
    /// serves the stream only from a connection's join on, and answers an older cursor
    /// `cursor_unavailable`.
    #[must_use]
    pub fn with_history(mut self, history: impl PerceivedHistory) -> Self {
        self.history = Some(std::sync::Arc::new(history));
        self
    }
}
