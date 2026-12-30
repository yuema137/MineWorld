//! The world thread: one loop, one world, and every access to it a message.
//!
//! This is the only code that touches a [`World`], and it is single-threaded by construction (see
//! [`crate::host`] for why a `World` cannot be anything else). It holds the things a running world
//! needs that the kernel deliberately does not own:
//!
//! ```text
//! the pacing         how fast a hosted world's seconds pass in real time: `time_scale` per wall
//!                    second. The world's own clock and schedule are the kernel's (S4); this only
//!                    says how far to advance them, on each tick and before each request
//! the allocator      the server allocates every ActionId, because a client has no allocator
//!                    (INV-6, FINDINGS.md F4)
//! a recent window    the facts perception may look back over; the durable log is the save's
//! the subscribers    one bounded channel per connected client
//! the seat table     who drives each seat (crate::seats), and the in-server controllers it binds,
//!                    consulted on each tick before the sweep (crate::hosted, ARC-42)
//! ```
//!
//! # A persisted world
//!
//! A world may have a save ([`HostedWorld::persisted`]). Then every request and every advance that
//! fired something is committed to it **before** the request is answered and before any observation
//! is swept, so a revision a client is told is a revision on disk (step-06 I-6). The world's
//! instance, its request identities and its clock resume from the save: the instance is the save's,
//! the allocator starts past every `ActionId` the journal holds, and the host's pacing starts from
//! the instant of the world's last revision — world time does not pass while no process hosts it
//! (step-06 §10.1 Q4). A save that can no longer be written stops the world: its thread ends, and
//! every later command is answered `world_stopped` (Q6).
//!
//! Nothing in this module decides whether an action is admissible, and nothing in it decides what
//! an observer may see. Those are the kernel's and the perception seam's, which is what keeps a
//! world rule out of the server (`ENGINEERING_RULES.md` §8). Nothing in it waits for a client or a
//! controller either: observations go out with `try_send`, and a hosted controller's `decide` is a
//! bounded synchronous call (step-12 I-11).

mod advance;
mod control;
mod delivery;
mod kept_words;
mod pacing;
mod status;
#[cfg(test)]
mod tests;
mod world;

pub(crate) use advance::{AdvanceRefusal, AdvanceRequest, AdvanceStatus};
pub(crate) use control::{ClockChange, ControlAnswer, ControlCommand};
pub(crate) use pacing::DAY_LENGTH_SCALE;

use std::sync::Arc;
use std::time::Instant;

use mineworld_contracts::{
    ActionIntent, ActionRequest, ActionResult, EntityId, EntityKey, EventEnvelope, EventId,
    WorldTime,
};
use tokio::sync::{mpsc, oneshot, watch};

use crate::admission::ResumeSecret;
use crate::host::{
    Binding, Command, HostConfig, HostError, Hosted, HostedWorld, SeatRoster, Seated, Submitted,
    SubscriptionId, SubscriptionIdSource,
};
use crate::hosted::{HostedAnswer, NextChange};
use crate::perception::{
    EventPerception, PerceivedHistory, Perception, PerceptionContext, RefusedRequest,
};
use crate::protocol::{ClockState, PerceivedJoin, Refusal, RefusalCode, WorldInstanceId};
use crate::seats::{JoinRequest, SeatTable};
use delivery::Subscriber;
use kept_words::KeptWords;
pub(crate) use kept_words::Words;
use mineworld_persistence::{AdvanceOutcome, OperationRecord, PacingChange};
use status::first_binding;
use world::{ActionIds, Failure, HostClock, TickStart, TickTimes};

/// The world, and everything the server holds around it.
pub(crate) struct WorldRuntime {
    world: Hosted,
    perception: Box<dyn Perception>,
    /// The packs' host-only scheduling channel, when the composition root supplies one (`ARC-398`).
    changes: Option<NextChange>,
    /// Who learns of each recorded fact (`ARC-43`), asked at record time.
    audience: Box<dyn EventPerception>,
    /// Where a `perceived` backfill is read, off this thread; `None` keeps no history.
    history: Option<Arc<dyn PerceivedHistory>>,
    /// The newest fact the world has recorded, which a joining connection's live stream follows.
    head: Option<EventId>,
    seats: SeatRoster,
    /// Who drives each seat. Its only writer is this thread (step-12 I-3).
    table: SeatTable,
    /// Which world this is: the save's, for a persisted world; allocated once, here, otherwise.
    /// Reported unchanged to every client and every status answer (`AC-15`, `MVP.md` §9.1).
    instance: WorldInstanceId,
    config: Arc<HostConfig>,
    clock: HostClock,
    actions: ActionIds,
    subscriptions: SubscriptionIdSource,
    subscribers: Vec<Subscriber>,
    /// How the newest facts were worded for everybody who ever asked for the `perceived` stream (#1091).
    words: KeptWords,
    /// The facts perception may look back over, oldest first.
    recent: Vec<EventEnvelope>,
    /// Observations dropped because a client was not reading. Counted rather than waited on.
    dropped: u64,
    /// Learned facts dropped from a full per-connection queue before a frame carried them.
    events_dropped: u64,
    /// The most perceived facts any one connection has had waiting at once — reported on the shutdown
    /// line, against `perceived_backlog` (pr-ca13 §6.1).
    perceived_peak: usize,
    /// Dispatches and advances that ended in a `KernelError` — a system breaking its own contract.
    faults: u64,
    /// Set when the save could not be written. The loop ends after the command that found it.
    stopped: Option<String>,
    ticks: TickTimes,
    /// The host clock's state as every session reads it: written on each pause and resume, newest
    /// wins (`PROTOCOL.md` §5.9).
    announced: watch::Sender<ClockState>,
    /// Every host operation's records, the save's first (`ARC-374`).
    operations: Vec<OperationRecord>,
    /// The single-player advance that runs now, if one does (`runtime/advance.rs`).
    advancing: Option<advance::Running>,
    /// This thread's own command channel, for an advance's next slice (N2-I12). Weak, so it never keeps the
    /// channel open; `None` for a runtime the tests drive by hand.
    continuation: Option<mpsc::WeakSender<Command>>,
}

impl WorldRuntime {
    pub(crate) fn new(hosted: HostedWorld, config: Arc<HostConfig>) -> Result<Self, HostError> {
        Self::new_at(hosted, config, Instant::now())
    }

    /// [`new`](Self::new) with the host clock started at the wall instant `wall`: the entry the tests drive
    /// with an injected clock. A persisted world's start is journaled here, before the first command
    /// (`ARC-69` item 6); a save that cannot take the record does not start.
    pub(crate) fn new_at(
        hosted: HostedWorld,
        config: Arc<HostConfig>,
        wall: Instant,
    ) -> Result<Self, HostError> {
        let (instance, now, journal, operations) = match &hosted.world {
            Hosted::Ephemeral(_) => (
                WorldInstanceId::allocate(),
                config.epoch,
                Vec::new(),
                Vec::new(),
            ),
            Hosted::Persisted(world) => (
                WorldInstanceId::from_raw(world.instance()),
                world.world().now(),
                world.host_records().map_err(HostError::build)?,
                world.operations().map_err(HostError::build)?,
            ),
        };
        let start = pacing::resolve(config.time_scale, &journal, now);
        let epoch = start.at;
        println!("[world] time scale {} ({})", start.scale, start.source);
        let bound = first_binding(&hosted.world, epoch);
        let clock = HostClock::new(epoch, start.scale, wall);
        let table = SeatTable::new(
            hosted.seats.iter().cloned(),
            hosted.hosted,
            config.hold,
            bound,
            clock.scale(),
        )
        .with_budget(config.request_budget);
        // The kernel's next event identity, read once: the facts before it — genesis included —
        // were recorded before this host, and a perceived stream's live part starts after them.
        let next_event = hosted.world.world().schedule_snapshot().next_event;
        let head = next_event
            .checked_sub(1)
            .filter(|last| *last > 0)
            .map(EventId::from_raw);
        let (announced, _) = watch::channel(ClockState {
            at: clock.now_at(wall),
            time_scale: clock.scale().get(),
            paused: clock.paused(),
        });
        let mut runtime = Self {
            world: hosted.world,
            perception: hosted.perception,
            changes: hosted.changes,
            audience: hosted.events,
            history: hosted.history,
            head,
            seats: hosted.seats,
            table,
            instance,
            clock,
            announced,
            actions: ActionIds::starting_at(hosted.first_action),
            subscriptions: SubscriptionIdSource::new(),
            subscribers: Vec::new(),
            words: KeptWords::at_most(config.words_kept),
            recent: hosted.recent,
            dropped: 0,
            events_dropped: 0,
            perceived_peak: 0,
            faults: 0,
            stopped: None,
            ticks: TickTimes::default(),
            config,
            operations,
            advancing: None,
            continuation: None,
        };
        if matches!(runtime.world, Hosted::Persisted(_)) {
            runtime
                .journal(
                    PacingChange::Started {
                        scale: start.scale,
                        paused: false,
                    },
                    start.at,
                )
                .map_err(HostError::build)?;
        }
        // An advance the previous process never ended is interrupted; nothing resumes (`ARC-374`).
        runtime.close_interrupted().map_err(HostError::build)?;
        Ok(runtime)
    }

    /// The loop. Blocking, because this thread is not part of the async runtime: it owns a world
    /// and answers messages about it.
    pub(crate) fn run(mut self, mut commands: mpsc::Receiver<Command>) {
        while let Some(command) = commands.blocking_recv() {
            match command {
                Command::Status(reply) => {
                    let _ = reply.send(self.summary());
                }
                Command::Join {
                    request,
                    perceived,
                    reply,
                } => {
                    let _ = reply.send(self.join(&request, perceived));
                }
                // `seated` (the connection's streams) is dropped after the departure is recorded.
                Command::Leave(seated, departure) => self.depart(seated.subscription(), departure),
                Command::Lag(seated) => self.lag(seated.subscription()),
                Command::Submit {
                    subscription,
                    observer,
                    request,
                    reply,
                } => {
                    let answer = self.submit(subscription, observer, *request);
                    let _ = reply.send(answer);
                }
                Command::Sweep => self.tick(),
                Command::AdvanceSlice(operation) => self.advance_slice(operation),
                Command::Control { command, reply } => {
                    let _ = reply.send(self.control(command));
                }
                Command::Shutdown(done) => {
                    self.end_advance(AdvanceOutcome::Stopped, None);
                    self.checkpoint();
                    // After the checkpoint, with the clock's reading now: the instant a restart resumes no
                    // earlier than (`ARC-69` item 8).
                    let now = self.clock.now();
                    self.journal_or_stop(PacingChange::Stopped, now);
                    println!("{}", self.ticks.report());
                    println!(
                        "[world] perceived backlog peak {} of {}",
                        self.perceived_peak, self.config.perceived_backlog
                    );
                    let _ = done.send(());
                    break;
                }
            }
            if let Some(cause) = &self.stopped {
                eprintln!("[world] stopped: the save can no longer be written ({cause})");
                break;
            }
        }
    }

    /// On a clean shutdown, writes a snapshot at the head so the next start re-executes nothing —
    /// when the clock still stands at the head's instant (`PersistentWorld::checkpoint`).
    fn checkpoint(&mut self) {
        if let Hosted::Persisted(world) = &mut self.world
            && let Err(error) = world.checkpoint()
        {
            eprintln!("[world] the shutdown checkpoint was not written: {error}");
        }
    }

    /// Seats a connection, or refuses it.
    ///
    /// Three kinds of refusal, and the difference matters: an unknown seat is the client asking for
    /// something the roster does not offer; a seat whose key this world cannot resolve is a fault in
    /// the world's own composition; and a seat somebody else holds is the seat table's answer
    /// (`PROTOCOL.md` §4.2). A granted seat changes no world state: binding is host state (`ARC-40`).
    fn join(
        &mut self,
        request: &JoinRequest,
        perceived: Option<PerceivedJoin>,
    ) -> Result<Seated, Refusal> {
        let seat = &request.seat;
        if self.refused_by_advance(None) {
            return Err(advance::in_progress());
        }
        if !self.seats.contains(seat) {
            return Err(Refusal::new(RefusalCode::UnknownSeat)
                .detail("this world offers no such seat; GET /status lists the seats it has"));
        }
        let observer = self.observer_of(seat)?;
        // Check 4a (S27-a): a seat grant admits only the seats it names. Before the seat table is
        // asked, so a refused grant displaces nobody and the connection may join again.
        if !request.rights.names(seat) {
            return Err(Refusal::new(RefusalCode::NotGranted)
                .detail("this credential does not admit this seat"));
        }
        // Before the seat table is asked, so that a cursor this world cannot serve grants nothing.
        let start = self.perceived_start(perceived, observer)?;
        let resume = ResumeSecret::generate()
            .map_err(|error| Refusal::new(RefusalCode::DispatchFailed).detailed(error))?;
        let subscription = self.subscriptions.allocate();
        let granted = self.table.join(
            request,
            subscription,
            resume.clone(),
            Instant::now(),
            self.clock.now(),
        )?;
        // The connection that held the seat is unbound before the new one is seated: never two.
        if let Some((displaced, reason)) = granted.displaced {
            self.release(displaced, reason);
        }

        if start.is_some() {
            self.words.follow(observer);
        }
        let (sender, receiver) = mpsc::channel(self.config.observation_backlog);
        let (released, on_release) = oneshot::channel();
        self.subscribers.push(Subscriber::new(
            (subscription, request.session),
            observer,
            (sender, released),
            start.as_ref().map(|start| start.head),
        ));
        let binding = Binding {
            took_over: granted.took_over,
            resume,
            hold_seconds: u32::try_from(self.config.hold.as_secs()).unwrap_or(u32::MAX),
            keyframe_every: self.config.keyframe_every,
        };
        let summary = self.summary();
        Ok(Seated::new(
            seat.clone(),
            observer,
            summary,
            subscription,
            (receiver, on_release, self.announced.subscribe()),
            binding,
            start,
        ))
    }

    fn observer_of(&self, seat: &EntityKey) -> Result<EntityId, Refusal> {
        self.world
            .world()
            .read()
            .resolve_key(seat)
            .map_err(|error| Refusal::new(RefusalCode::SeatNotInWorld).detailed(error))
    }

    /// A session's request, at the host's instant; its facts are swept to every client at once.
    /// On a connection's behalf, the dispatched request becomes its `acted_through` before any
    /// observation reflecting it is computed.
    ///
    /// While the host has paused the clock it is refused before anything is allocated: no
    /// `ActionId`, no journal entry, nothing half-done (`PROTOCOL.md` §5.9). So is a connection's
    /// request beyond its seat's budget (§8, `ARC-97`), after the pause check, so a paused world
    /// takes no token. A library caller with no subscription, and an in-server controller (which
    /// calls `submit_at`), have no budget.
    fn submit(
        &mut self,
        subscription: Option<SubscriptionId>,
        observer: EntityId,
        request: ActionRequest,
    ) -> Result<Submitted, Refusal> {
        if self.refused_by_advance(subscription) {
            return Err(advance::in_progress());
        }
        if self.clock.paused() {
            return Err(Refusal::new(RefusalCode::Paused).detail(
                "the host has paused the world's clock; submit again after a clock frame says \
                 paused: false",
            ));
        }
        if let Some(subscription) = subscription
            && let Err(wait) = self.table.spend(subscription, Instant::now())
        {
            return Err(Refusal::new(RefusalCode::RateLimited)
                .retry_after(wait)
                .detail("this seat has sent more requests than the host allows; submit again after retry_after_ms"));
        }
        // During an advance the sleeper acts at the boundary the advance has reached (N2-I12).
        let at = if self.advancing.is_some() {
            self.world.world().now()
        } else {
            self.clock.now()
        };
        let (submitted, recorded) = self.submit_at(observer, request, at)?;
        if let Some(subscription) = subscription {
            self.acted(subscription, submitted.action_id());
        }
        // Straight away rather than at the next tick, so that the facts a request caused reach
        // every client entitled to them without waiting out the cadence.
        if recorded {
            self.sweep();
        }
        Ok(submitted)
    }

    /// Allocates identity for one request and dispatches it at `at` — the one authority path, for a
    /// session and for an in-server controller alike (step-12 I-8). Returns whether it recorded facts.
    ///
    /// The actor check is here rather than in the transport on purpose: it is an authority rule
    /// (`NETWORKING.md` §2 — a client may act, and may not assert), so it must hold for everything
    /// that reaches the world, not only for what arrives over a WebSocket.
    fn submit_at(
        &mut self,
        observer: EntityId,
        request: ActionRequest,
        at: WorldTime,
    ) -> Result<(Submitted, bool), Refusal> {
        if request.actor() != observer {
            return Err(Refusal::new(RefusalCode::ActorNotObserver).detail(
                "a client may only ask the world to act as its own observer; the actor of this \
                 request is somebody else",
            ));
        }
        let Some(action_id) = self.actions.allocate() else {
            return Err(Refusal::new(RefusalCode::DispatchFailed)
                .detail("this world has exhausted its request identities"));
        };
        // What a refusal's wording needs of the request, kept before the intent takes it (`ARC-396`).
        let refused = (
            request.action_type().clone(),
            request.target(),
            serde_json::from_slice::<serde_json::Value>(request.payload().payload()).ok(),
        );
        let intent = ActionIntent::allocate(request, action_id, at);

        // Whatever was due by now happens first: it was scheduled before this request arrived, and
        // the kernel refuses a request that would overtake it (`ScheduledWorkDue`).
        if let Err(failure) = self.advance(at) {
            return Err(self.refusal(failure));
        }

        match self.world.dispatch(&intent, at) {
            Ok(dispatched) => {
                // What the request deferred is already in the world's schedule (S4); it fires when
                // the world is advanced to its instant, at a later tick or a later request.
                let (result, events, _deferred) = dispatched.into_parts();
                let recorded = !events.is_empty();
                self.remember(events);
                let wording = match &result {
                    ActionResult::Rejected(rejection) => {
                        let context =
                            PerceptionContext::new(self.world.world(), observer, at, &self.recent);
                        let request = RefusedRequest {
                            action_type: &refused.0,
                            target: refused.1,
                            payload: refused.2.as_ref(),
                        };
                        self.perception.word_refusal(&context, rejection, request)
                    }
                    ActionResult::Accepted { .. } | ActionResult::Unavailable => None,
                };
                Ok((Submitted::new(action_id, result).worded(wording), recorded))
            }
            Err(failure) => Err(self.refusal(failure)),
        }
    }

    /// The refusal a client is sent for an input that did not complete — and the bookkeeping that
    /// goes with it: a fault is counted, a save that cannot be written stops the world.
    fn refusal(&mut self, failure: Failure) -> Refusal {
        match failure {
            Failure::Fault(error) => {
                // `kernel/src/dispatch.rs`: an `Err` out of dispatch is a bug in a system rather
                // than a rejected request. The world is not torn down over it — other clients are
                // connected to it — but it is counted and reported rather than swallowed.
                self.faults += 1;
                eprintln!("[world] a system broke its own contract: {error}");
                Refusal::new(RefusalCode::DispatchFailed).detailed(error)
            }
            Failure::Stopped(cause) => {
                let refusal = Refusal::new(RefusalCode::WorldStopped).detail(cause.clone());
                self.stopped = Some(cause);
                refusal
            }
        }
    }

    /// Moves the world to `at`, firing whatever was scheduled up to it, and keeps the facts that
    /// produced for perception.
    fn advance(&mut self, at: WorldTime) -> Result<(), Failure> {
        let advanced = self.world.advance_to(at)?;
        self.remember(advanced.into_events());
        Ok(())
    }

    /// One tick of the host's cadence: holds that ended are released, due in-server controllers
    /// are consulted, the world's time catches up with the host's, and every client is shown what it
    /// may now perceive. Timed, for the operator's statistics.
    ///
    /// While the host has paused the clock, holds still end (they are wall time) and every client
    /// is still swept, but nobody is consulted and the world is not advanced: the town does not act
    /// and no Process wakes (`PROTOCOL.md` §5.9).
    fn tick(&mut self) {
        self.tick_at(Instant::now());
    }

    /// [`tick`](Self::tick) at the wall instant `started`: the one entry the tests drive with an injected
    /// wall clock (`ARC-42`, AC-TWc-2). The thread's CPU clock is read here, whichever wall instant is given.
    pub(crate) fn tick_at(&mut self, started: Instant) {
        let start = TickStart::at(started);
        let now = self.clock.now_at(started);
        // During an advance a sweep only sweeps: the advance alone consults and moves time (N2-I12).
        let running = !self.clock.paused() && self.advancing.is_none();
        self.table.expire(started, now);
        if running {
            self.step_to(now);
        }
        if self.stopped.is_none() {
            self.sweep();
            if self.advancing.is_some() {
                self.resume_after_sweep();
            }
        }
        self.ticks.record_since(&start);
    }

    /// Moves the world to `now` as a tick does: every in-server controller due by then is consulted, then the
    /// world catches up. One step for the ordinary tick and for each instant of an advance (N2-I5), so the two
    /// cannot drift apart.
    fn step_to(&mut self, now: WorldTime) {
        self.consult(now);
        if self.stopped.is_none()
            && let Err(failure) = self.advance(now)
        {
            // Counted and reported, or the world stopped; nobody is waiting for an answer.
            let _ = self.refusal(failure);
        }
        self.refresh_changes();
    }

    /// Asks the scheduling channel again for the hosted seats whose last answer may no longer stand.
    fn refresh_changes(&mut self) {
        let Some(changes) = &self.changes else {
            return;
        };
        let world = self.world.world();
        let now = world.now();
        self.table.refresh(now, |seat| {
            let person = world.read().resolve_key(seat).ok()?;
            changes(world, person, now)
        });
    }

    /// Consults every in-server controller due by `now`, in instant order then seat order, each at
    /// its own instant (or the world's, if a request already moved the world past it), through the
    /// same perception call and the same authority path a session's request takes. The earliest due
    /// consult is read again after each one, so a reply consult a fact asked for during this tick
    /// (`HostedController::heard`, `ARC-392`) runs at its own instant, in time order with the rest.
    fn consult(&mut self, now: WorldTime) {
        loop {
            self.refresh_changes();
            let Some((due, seat)) = self.table.first_due(now) else {
                return;
            };
            if self.stopped.is_some() {
                return;
            }
            let at = due.max(self.world.world().now());
            if let Err(failure) = self.advance(at) {
                let _ = self.refusal(failure);
                self.table.pass(&seat, now);
                continue;
            }
            let Ok(observer) = self.observer_of(&seat) else {
                // Never asked, but no longer due: the loop reads the earliest due consult again.
                self.table.pass(&seat, now);
                continue;
            };
            let context = PerceptionContext::new(self.world.world(), observer, at, &self.recent);
            let observation = self.perception.observe(&context);
            let Some(slot) = self.table.hosted_mut(&seat) else {
                continue;
            };
            let Some(request) = slot.decide(&observation, now) else {
                continue;
            };
            let answer = match self.submit_at(observer, request, at) {
                Ok((submitted, _)) => HostedAnswer::Answered(submitted),
                Err(refusal) => HostedAnswer::Refused(refusal.code()),
            };
            if let Some(slot) = self.table.hosted_mut(&seat) {
                slot.answered(&answer);
            }
        }
    }

    /// Judges each new fact for every connection as it is recorded (`ARC-43`), then keeps the
    /// newest facts for perception and forgets the rest.
    fn remember(&mut self, events: Vec<EventEnvelope>) {
        self.learn(&events);
        self.recent.extend(events);
        let limit = self.config.recent_events;
        if self.recent.len() > limit {
            self.recent.drain(..self.recent.len() - limit);
        }
    }
}
