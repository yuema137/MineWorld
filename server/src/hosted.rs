//! In-server controllers: the seam a controller the server runs on the world thread is written to.
//!
//! ```text
//! --agent SEAT, --town    the composition root adapts a controller crate onto HostedController and
//!                         registers a factory per seat (HostedWorld::hosting)
//! the world thread        on every tick, consults each hosted seat whose instant is due: computes
//!                         that seat's observation through the same perception call a session gets,
//!                         asks `decide`, and submits the request through the session's own path
//! ```
//!
//! A hosted controller is not a privileged path. It skips the socket and nothing else: its request
//! meets the same actor check, receives a server-allocated `ActionId` and instant, and is journaled
//! before it is answered (`docs/DECISIONS.md` `ARC-42`). It is also not a client, and is not counted as
//! one.
//!
//! # Synchronous and bounded
//!
//! `decide` runs on the thread that owns the world, so it must return in microseconds and may not
//! block, wait or call out. A controller that needs to wait — a language model — connects as a
//! session over the protocol instead, so that the world never waits for it (`ARCHITECTURE.md` §9).
//!
//! The server names no controller crate: this trait is all it knows of one.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use mineworld_contracts::{ActionRequest, EntityId, EventEnvelope, WorldTime};
use mineworld_kernel::World;

use crate::host::Submitted;
use crate::protocol::{RefusalCode, WireObservation};

/// The instant a controller that waits on nothing but what it is told answers from
/// [`HostedController::next_consult`]: it is never consulted of its own accord.
pub const NEVER: WorldTime = WorldTime::from_seconds(i64::MAX);

/// When something a Person owns, perceives or is offered next changes with time alone, strictly after an
/// instant: the host-only scheduling channel of the world's System Packs (`ARC-398`), as the composition root
/// supplies it ([`HostedWorld::changing`](crate::HostedWorld::changing)). Never disclosed.
pub type NextChange = Box<dyn Fn(&World, EntityId, WorldTime) -> Option<WorldTime>>;

/// A controller the server runs on the world thread, driving one seat's Person.
pub trait HostedController: 'static {
    /// The first world instant strictly after `after` at which this controller wants to be consulted.
    ///
    /// A paced controller answers from its lattice; a reactive one answers `after` plus one second,
    /// that is, every second the clock moves; one that waits to be told answers [`NEVER`].
    fn next_consult(&self, after: WorldTime) -> WorldTime;

    /// What the Person attempts, from its own observation only (`INV-13`) — or nothing, which is the
    /// usual answer. Never given a world handle.
    fn decide(&mut self, observation: &WireObservation) -> Option<ActionRequest>;

    /// What became of the request [`decide`](Self::decide) just returned. Default: nothing to do.
    fn answered(&mut self, _answer: &HostedAnswer) {}

    /// The host changed the time scale while the world runs (`ARC-69` item 2). `pending` is the instant
    /// the server has moved this controller's pending consult to; from it on, [`next_consult`](Self::next_consult)
    /// answers at `scale`. Required: a controller that ignored a rescale would keep its old cadence silently.
    fn rescaled(&mut self, pending: WorldTime, scale: NonZeroU32);

    /// A fact the seat's Person, `observer`, perceives, told as it is recorded: judged by the same event
    /// perception the `perceived` stream uses (`ARC-43`). `Some(at)` asks for an extra consult at `at`, a
    /// world instant after the fact's: a *reply consult* (`ARC-392`). Whether a fact calls for one is the
    /// controller's to say, so the server learns no conversation vocabulary. Default: never.
    fn heard(&mut self, _observer: EntityId, _fact: &EventEnvelope) -> Option<WorldTime> {
        None
    }

    /// Whether the controller is also consulted at each instant something its Person owns, perceives or is
    /// offered changes with time alone ([`NextChange`], `ARC-398`). Default: no.
    fn notices_changes(&self) -> bool {
        false
    }

    /// The consult the server is about to ask for is one it holds for this controller: a reply consult (`heard`),
    /// or a change with time (`notices_changes`). The slot is the one owner of owed replies (`ARC-392`), so a
    /// controller learns of one only here, just before its `decide`. Default: nothing to do.
    fn replying(&mut self) {}
}

/// What a controller is bound with: the instant it is bound at, and the time scale in force then. A
/// seat released after a live rescale is rebound at the scale in force, not the one at the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostedBinding {
    /// The world instant the controller is bound at.
    pub at: WorldTime,
    /// World seconds per wall second in force at the binding.
    pub scale: NonZeroU32,
    /// Whether a connection has driven this seat since the server started: this controller then acts in the
    /// place of whoever left (`ARC-407`). Host state, so a restarted server does not know of earlier ones.
    pub joined: bool,
}

/// What became of a hosted controller's request: exactly what a session would have been told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostedAnswer {
    /// The world considered it: the identity the server allocated, and the world's answer.
    Answered(Submitted),
    /// It was refused before the world considered it — an actor that is not this seat's Person, or a
    /// world that cannot go on.
    Refused(RefusalCode),
}

/// Builds a seat's controller, bound as its [`HostedBinding`] says: at the server's start, and every
/// time the seat returns to its controller after a person drove it. A controller is always built
/// afresh, never resumed from memory (`PROTOCOL.md` §4.2).
pub type HostedFactory = Box<dyn Fn(HostedBinding) -> Box<dyn HostedController>>;

/// A seat's bound controller and the instant it is next due.
pub(crate) struct HostedSlot {
    controller: Box<dyn HostedController>,
    /// The controller's own next consult, from [`HostedController::next_consult`].
    next: WorldTime,
    /// The reply consults the controller asked for when told facts ([`HostedController::heard`]), not yet held
    /// (`ARC-392`).
    replies: BTreeSet<WorldTime>,
    /// The next change with time alone, for a controller that notices them (`ARC-398`).
    change: Option<WorldTime>,
    /// Whether `change` must be asked for again: facts were recorded, or it came due.
    stale: bool,
}

impl HostedSlot {
    /// A controller built from `factory`, bound as `binding` says.
    pub(crate) fn bind(factory: &HostedFactory, binding: HostedBinding) -> Self {
        let at = binding.at;
        let controller = factory(binding);
        let next = controller.next_consult(at);
        Self {
            stale: controller.notices_changes(),
            controller,
            next,
            replies: BTreeSet::new(),
            change: None,
        }
    }

    /// When this controller is next due: its own next consult, or an earlier one held for it.
    pub(crate) fn next(&self) -> WorldTime {
        self.held().map_or(self.next, |held| held.min(self.next))
    }

    /// The earliest consult held for the controller: a reply consult, or a change with time.
    fn held(&self) -> Option<WorldTime> {
        self.replies
            .first()
            .copied()
            .into_iter()
            .chain(self.change)
            .min()
    }

    /// Facts were recorded: what changes next with time may no longer be what it was.
    pub(crate) fn touched(&mut self) {
        self.stale = self.controller.notices_changes();
    }

    /// Asks `next` for the next change again when it may have moved. One already due by `now` stays held.
    pub(crate) fn refresh(&mut self, now: WorldTime, next: impl FnOnce() -> Option<WorldTime>) {
        if self.stale && self.change.is_none_or(|change| change > now) {
            self.stale = false;
            self.change = next();
            debug_assert!(
                self.change.is_none_or(|change| change > now),
                "a change with time after {} was answered {:?}",
                now.seconds(),
                self.change
            );
        }
    }

    /// Asks the controller. A reply consult is spent; the controller's own chain moves past `now` only when
    /// this consult was that chain's. The chain starts from the instant this consult was **due**, never from
    /// the tick's reading (`ARC-69` item 3): in-server instants do not follow tick jitter. A consult that was
    /// missed — the clock moved faster than the ticks — is skipped, never queued.
    pub(crate) fn decide(
        &mut self,
        observation: &WireObservation,
        now: WorldTime,
    ) -> Option<ActionRequest> {
        let due = self.next();
        if self.held().is_some_and(|held| held <= due) {
            self.controller.replying();
        }
        let request = self.controller.decide(observation);
        self.pass(now);
        request
    }

    /// Spends the consult that is due, as [`decide`](Self::decide) does after asking.
    pub(crate) fn pass(&mut self, now: WorldTime) {
        let due = self.next();
        self.replies.retain(|reply| *reply > due);
        if self.change.is_some_and(|change| change <= due) {
            self.change = None;
            self.stale = true;
        }
        if self.next <= due {
            let mut next = self.strictly_after(self.next);
            while next <= now {
                next = self.strictly_after(next);
            }
            self.next = next;
        }
    }

    /// Tells the controller of a fact its Person perceives. A reply consult it asks for is held unless the
    /// controller's own next consult is at that very instant, which is then the reply consult too. One held behind an earlier consult of the chain stays held past it.
    pub(crate) fn heard(&mut self, observer: EntityId, fact: &EventEnvelope) {
        if let Some(at) = self.controller.heard(observer, fact)
            && at != self.next
        {
            self.replies.insert(at);
        }
    }

    /// The controller's [`next_consult`](HostedController::next_consult) after `after`. A controller that
    /// broke the trait's "strictly after" rule would spin [`decide`](Self::decide)'s loop on the world
    /// thread forever; in a debug build it panics here instead, naming the instant.
    fn strictly_after(&self, after: WorldTime) -> WorldTime {
        let next = self.controller.next_consult(after);
        debug_assert!(
            next > after,
            "a hosted controller's next_consult({}) answered {}, not strictly after it",
            after.seconds(),
            next.seconds()
        );
        next
    }

    /// Tells the controller what became of its request.
    pub(crate) fn answered(&mut self, answer: &HostedAnswer) {
        self.controller.answered(answer);
    }

    /// The host changed the scale at world instant `at` (`ARC-69` item 2), from `from` to `to`. A pending
    /// consult still in the future moves by the same wall wait, in the new world seconds:
    /// `at + ⌈(next − at)·to/from⌉`. A consult already due stays where it is. The controller is always told.
    pub(crate) fn rescale(&mut self, at: WorldTime, from: NonZeroU32, to: NonZeroU32) {
        if self.next > at && self.next != NEVER {
            let wait = i128::from(self.next.seconds()) - i128::from(at.seconds());
            let scaled =
                (wait * i128::from(to.get()) + i128::from(from.get()) - 1) / i128::from(from.get());
            let moved = i128::from(at.seconds()).saturating_add(scaled);
            self.next = WorldTime::from_seconds(i64::try_from(moved).unwrap_or(i64::MAX));
        }
        self.controller.rescaled(self.next, to);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn non_zero(value: u32) -> NonZeroU32 {
        NonZeroU32::new(value).expect("non-zero")
    }

    /// A controller whose cadence is a fixed period, which records the scale it was told of.
    struct Every {
        period: i64,
    }

    impl HostedController for Every {
        fn next_consult(&self, after: WorldTime) -> WorldTime {
            WorldTime::from_seconds(after.seconds() + self.period)
        }
        fn decide(&mut self, _observation: &WireObservation) -> Option<ActionRequest> {
            None
        }
        fn rescaled(&mut self, _pending: WorldTime, scale: NonZeroU32) {
            self.period = i64::from(scale.get());
        }
    }

    fn slot(period: i64, next: i64) -> HostedSlot {
        HostedSlot {
            controller: Box::new(Every { period }),
            next: WorldTime::from_seconds(next),
            replies: BTreeSet::new(),
            change: None,
            stale: false,
        }
    }

    /// SD-TWc-3: a pending consult in the future keeps its wall wait; `⌈·⌉` rounds it up in world seconds.
    #[test]
    fn a_pending_consult_keeps_its_wall_wait_across_a_rescale() {
        // 100 world s at 12× is 8⅓ wall s; at 24× that is 200 world s.
        let mut up = slot(12, 1_100);
        up.rescale(WorldTime::from_seconds(1_000), non_zero(12), non_zero(24));
        assert_eq!(up.next(), WorldTime::from_seconds(1_200));
        // 101 world s at 12× is 8.41 wall s; at 6× that is 50.5 world s, rounded up to 51.
        let mut down = slot(12, 1_101);
        down.rescale(WorldTime::from_seconds(1_000), non_zero(12), non_zero(6));
        assert_eq!(down.next(), WorldTime::from_seconds(1_051));
    }

    /// SD-TWc-3: a consult already due stays due; the controller is told the new scale all the same.
    #[test]
    fn a_consult_already_due_stays_due_and_the_controller_is_told() {
        let mut due = slot(12, 990);
        due.rescale(WorldTime::from_seconds(1_000), non_zero(12), non_zero(24));
        assert_eq!(due.next(), WorldTime::from_seconds(990));
        due.decide(&alone(), WorldTime::from_seconds(1_000));
        assert_eq!(
            due.next(),
            WorldTime::from_seconds(1_014),
            "from the instant it was due (990), one period at the new scale 24 is past now"
        );
    }

    /// SD-TWc-4: the next instant is the due instant plus whole periods, not the tick's reading plus one.
    #[test]
    fn a_missed_consult_skips_forward_from_the_instant_it_was_due() {
        let mut late = slot(5, 100);
        late.decide(&alone(), WorldTime::from_seconds(117));
        assert_eq!(
            late.next(),
            WorldTime::from_seconds(120),
            "due at 100, consulted at 117: the next is 120, not 122"
        );
    }

    /// A controller whose next consult is not strictly after the last panics in a debug build, rather
    /// than spinning the world thread in `decide`'s skip-forward loop.
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "not strictly after it")]
    fn a_controller_that_does_not_move_forward_panics_in_a_debug_build() {
        /// Breaks `next_consult`'s rule: it answers the instant it was given.
        struct Stuck;

        impl HostedController for Stuck {
            fn next_consult(&self, after: WorldTime) -> WorldTime {
                after
            }
            fn decide(&mut self, _observation: &WireObservation) -> Option<ActionRequest> {
                None
            }
            fn rescaled(&mut self, _pending: WorldTime, _scale: NonZeroU32) {}
        }

        let mut stuck = HostedSlot {
            controller: Box::new(Stuck),
            next: WorldTime::from_seconds(100),
            replies: BTreeSet::new(),
            change: None,
            stale: false,
        };
        stuck.decide(&alone(), WorldTime::from_seconds(117));
    }

    /// A lattice of `period` that asks for a reply consult one second after every fact it is told of.
    struct Replying {
        period: i64,
    }

    impl HostedController for Replying {
        fn next_consult(&self, after: WorldTime) -> WorldTime {
            WorldTime::from_seconds((after.seconds() / self.period + 1) * self.period)
        }
        fn decide(&mut self, _observation: &WireObservation) -> Option<ActionRequest> {
            None
        }
        fn rescaled(&mut self, _pending: WorldTime, _scale: NonZeroU32) {}
        fn heard(&mut self, _observer: EntityId, fact: &EventEnvelope) -> Option<WorldTime> {
            Some(WorldTime::from_seconds(fact.at().seconds() + 1))
        }
    }

    fn replying(next: i64) -> HostedSlot {
        HostedSlot {
            controller: Box::new(Replying { period: 60 }),
            next: WorldTime::from_seconds(next),
            replies: BTreeSet::new(),
            change: None,
            stale: false,
        }
    }

    fn fact(at: i64) -> EventEnvelope {
        use mineworld_contracts::{
            Causation, Event, EventId, EventRecord, EventSchemaVersion, EventTypeId, Provenance,
            SystemId, Visibility,
        };
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Said;
        impl Event for Said {
            const EVENT_TYPE: EventTypeId = EventTypeId::from_static("said");
            const OWNER: SystemId = SystemId::from_static("talkers");
            const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
        }
        EventEnvelope::new(
            EventId::from_raw(1),
            WorldTime::from_seconds(at),
            EventRecord::new::<Said>(b"{}".to_vec()),
            Causation::WorldGenesis,
            Visibility::Public,
            Provenance::new(SystemId::from_static("talkers")),
        )
    }

    fn at(seconds: i64) -> WorldTime {
        WorldTime::from_seconds(seconds)
    }

    /// ARC-392: a reply consult runs one second after the fact and is spent; the lattice is not moved by it.
    #[test]
    fn a_reply_consult_is_held_spent_and_leaves_the_lattice_alone() {
        let mut slot = replying(960);
        slot.heard(EntityId::from_raw(3), &fact(930));
        assert_eq!(
            slot.next(),
            at(931),
            "the reply consult, before the lattice"
        );
        slot.decide(&alone(), at(931));
        assert_eq!(
            slot.next(),
            at(960),
            "spent; the lattice instant is still owed"
        );
        slot.decide(&alone(), at(960));
        assert_eq!(slot.next(), at(1_020));
    }

    /// ARC-392: a reply owed at the lattice's own instant is that consult; one owed after a lattice consult that
    /// is still due stays held past it; of two, the earlier is held.
    #[test]
    fn a_reply_merges_with_the_lattice_at_one_instant_and_waits_behind_an_earlier_one() {
        let mut merged = replying(960);
        merged.heard(EntityId::from_raw(3), &fact(959));
        assert_eq!(merged.next(), at(960));
        merged.decide(&alone(), at(960));
        assert_eq!(
            merged.next(),
            at(1_020),
            "one consult at 960, nothing left owed"
        );

        let mut behind = replying(960);
        behind.heard(EntityId::from_raw(3), &fact(960));
        assert_eq!(
            behind.next(),
            at(960),
            "the lattice consult due at the fact's instant first"
        );
        behind.decide(&alone(), at(960));
        assert_eq!(behind.next(), at(961), "then the reply consult");

        let mut two = replying(960);
        two.heard(EntityId::from_raw(3), &fact(940));
        two.heard(EntityId::from_raw(3), &fact(930));
        assert_eq!(two.next(), at(931));
        two.decide(&alone(), at(931));
        assert_eq!(two.next(), at(941), "and the later one after it");
    }

    /// N5: the slot, the one owner of owed replies, tells the controller that a consult is a reply consult just
    /// before it, and only then: never at a lattice consult, and never for a reply it passed without asking.
    #[test]
    fn the_slot_tells_the_controller_of_a_reply_consult_and_only_of_one() {
        use std::cell::Cell;
        use std::rc::Rc;

        struct Told {
            told: Rc<Cell<u32>>,
        }
        impl HostedController for Told {
            fn next_consult(&self, after: WorldTime) -> WorldTime {
                WorldTime::from_seconds((after.seconds() / 60 + 1) * 60)
            }
            fn decide(&mut self, _observation: &WireObservation) -> Option<ActionRequest> {
                None
            }
            fn rescaled(&mut self, _pending: WorldTime, _scale: NonZeroU32) {}
            fn heard(&mut self, _observer: EntityId, fact: &EventEnvelope) -> Option<WorldTime> {
                Some(WorldTime::from_seconds(fact.at().seconds() + 1))
            }
            fn replying(&mut self) {
                self.told.set(self.told.get() + 1);
            }
        }

        let told = Rc::new(Cell::new(0));
        let mut slot = HostedSlot {
            controller: Box::new(Told {
                told: Rc::clone(&told),
            }),
            next: at(960),
            replies: BTreeSet::new(),
            change: None,
            stale: false,
        };
        slot.heard(EntityId::from_raw(3), &fact(930));
        slot.decide(&alone(), at(931));
        assert_eq!(told.get(), 1, "the reply consult at 931");
        slot.decide(&alone(), at(960));
        assert_eq!(told.get(), 1, "the lattice consult at 960 is no reply");
        slot.heard(EntityId::from_raw(3), &fact(990));
        slot.pass(at(991));
        slot.decide(&alone(), at(1_020));
        assert_eq!(
            told.get(),
            1,
            "a reply passed without asking is never told later"
        );
    }

    /// A controller that waits to be told, and notices what changes with time.
    struct Noticing;

    impl HostedController for Noticing {
        fn next_consult(&self, _after: WorldTime) -> WorldTime {
            NEVER
        }
        fn decide(&mut self, _observation: &WireObservation) -> Option<ActionRequest> {
            None
        }
        fn rescaled(&mut self, _pending: WorldTime, _scale: NonZeroU32) {}
        fn notices_changes(&self) -> bool {
            true
        }
    }

    /// ARC-398: the next change is held until it is due, asked for again only after facts or once it is spent,
    /// and never lost to facts recorded at its own instant; a controller that waits has no other consult.
    #[test]
    fn a_change_with_time_is_held_until_due_and_asked_for_again_after_facts() {
        let factory: HostedFactory = Box::new(|_| Box::new(Noticing));
        let binding = HostedBinding {
            at: at(100),
            scale: non_zero(1),
            joined: false,
        };
        let mut slot = HostedSlot::bind(&factory, binding);
        assert_eq!(slot.next(), NEVER);
        slot.refresh(at(100), || Some(at(400)));
        assert_eq!(slot.next(), at(400));
        slot.refresh(at(200), || panic!("nothing happened, so nothing is asked"));
        slot.touched();
        slot.refresh(at(250), || Some(at(300)));
        assert_eq!(slot.next(), at(300), "a fact moved it");
        slot.touched();
        slot.refresh(at(300), || Some(at(900)));
        assert_eq!(
            slot.next(),
            at(300),
            "due and not yet consulted: still owed"
        );
        slot.rescale(at(300), non_zero(1), non_zero(60));
        assert_eq!(slot.next(), at(300), "the world's instant, at any scale");
        slot.decide(&alone(), at(300));
        assert_eq!(slot.next(), NEVER);
        slot.refresh(at(300), || Some(at(900)));
        assert_eq!(slot.next(), at(900));
    }

    fn alone() -> WireObservation {
        use mineworld_contracts::{EntityId, Observation};
        Observation::new(EntityId::from_raw(3), WorldTime::EPOCH)
    }
}
