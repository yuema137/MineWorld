//! `mineworld run` — a World Pack run headless, every seat driven by its resolved decision model, by
//! default the seeded paced rule (`ARC-27`, `ARC-84`).
//!
//! ```text
//! for each consult (t, k), in time order          seat k at genesis + k + m·PACE, at
//!   then roster order                              genesis + k + n·RUN_STEP while its person walks, and
//!                                                  one world second after a fact addressed its Person
//!                                                  (a reply consult, ARC-392)
//!     advance the world to t                       whatever was due fires first
//!     observe(world, seat, t)                      the pack's own perception
//!     SeatModel::decide(Consult { seed, elapsed,   a pure function of its parameters, the seed, the time
//!       period: PACE, observation })               since its last deciding consult and the observation;
//!       or ::step(…)                               between them only the walk's next stride
//!     ActionIntent::allocate(request, id, t)       the server's step, with this run's allocator
//!     dispatch(intent, t)                          journaled first when the world is saved
//! ```
//!
//! Why not the server: a hosted world's time follows the wall clock and its observations are
//! delivered by `try_send` to tasks, so which observation a controller decides on is a matter of
//! timing (step-08 §2.3). This loop is synchronous, on one thread, and calls only what the server
//! calls — so everything it prints before the `wall` line, and everything it saves, is a function of
//! the pack, the seed, the age and the code (step-08 I-2).
//!
//! With `--cognition -- CMD` (`ARC-383`), each seat assigned an out-of-process model is stepped at every stride
//! instant through the cognition process instead (`crate::lockstep`, the host side in `run/host.rs`): the loop
//! waits for its `done`, so the history is also a function of the model's answers, never of their latency. A
//! handed-back instant runs the seat's fallback model here, at the same instant.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use mineworld_contracts::{
    ActionId, ActionIntent, ActionResult, EntityId, EntityKey, EventEnvelope, PersonId,
    SimDuration, WorldTime,
};
use mineworld_decision::{SeatModel, Seed};
use mineworld_kernel::{Dispatched, KernelError, World};
use mineworld_movement::is_walking;
use mineworld_persistence::{
    Creation, Durability, JournalEntry, PersistError, PersistenceBackend, PersistentWorld,
    SqliteBackend, WorldInput, WorldRevision, format,
};
use mineworld_presence::{PerceptionProvider, observe};
use mineworld_server::WorldInstanceId;
use mineworld_worldpack::{PackRoots, WorldPack};

use crate::decisions::{self, DecisionArgs};
use crate::lockstep::{self, hearing::Hearing};
use crate::scheduled::{self, SeatSchedule};
use crate::{described, saved_genesis};

mod host;
mod replies;
use host::RunHost;
use replies::{Position, Replies};

/// How often each seat is consulted: every fifteen simulated minutes. Ten in S7 (step-08 HD-2); raised
/// when the twelve-person town made one 300-day debug run take 77 s, under the rule that the pace
/// rises before the days fall (step-08 Q10, step-09 Q4; `DECISIONS.md` `ARC-27` note).
pub const PACE: SimDuration = SimDuration::from_seconds(900);

/// How often a walking seat is asked for the next stride of its walk: every thirty simulated seconds.
///
/// Notional: `run` has no time scale and no wall clock, so its stride cadence is a choice, not a speed
/// (`step-19-time-weather.md` §4.6; `step-11-bodies.md` SD-N15). A divisor of [`PACE`], so seat `k`'s
/// step instants `genesis + k + n·RUN_STEP` include its lattice instants and, while there are fewer
/// than `RUN_STEP` seats, never meet another seat's (`DECISIONS.md` `ARC-27` note, 2026-10-09).
///
/// The default of `--stride` (`ARC-341`): a larger world passes a larger divisor of its pace, which
/// raises the seat cap to one less than that stride.
pub const RUN_STEP: SimDuration = SimDuration::from_seconds(30);

/// A simulated day, in seconds: the command's unit, never the kernel's (`INV-12`).
const DAY: i64 = 86_400;

/// The width of an activity bucket in the summary, in days: the unit step-08 I-9 is checked in.
const BUCKET_DAYS: i64 = 30;

/// What `run` was asked.
pub struct RunRequest {
    pub world: PathBuf,
    pub seed: u64,
    pub days: u64,
    pub save: Option<PathBuf>,
    /// Where the world's requirements are resolved (`ARC-54`). Never saved: a resume resolves again.
    pub roots: PackRoots,
    /// World seconds between a paced seat's consults (`--pace`, default [`PACE`]). A measurement knob for the
    /// FX-24 feasibility test (`ARC-69` item 11); a multiple of `stride`.
    pub pace: SimDuration,
    /// World seconds between a walking seat's stride consults (`--stride`, default [`RUN_STEP`];
    /// `ARC-341`). A divisor of `pace`; a run takes at most `stride − 1` seats, so seat instants never
    /// meet. Never saved, like `pace`: a resume is given the same value.
    pub stride: SimDuration,
    /// `--decisions` and `--seat-model` (`ARC-84`). Never saved: a resume reads the list it is given.
    pub decisions: DecisionArgs,
    /// `--cognition -- CMD ARGS…`: the process that drives the external seats in lockstep (`ARC-383`). `None`:
    /// QS24-12 stands, and each external seat runs the end of its fallback chain.
    pub cognition: Option<Vec<String>>,
}

/// Runs the world and prints what happened.
pub fn run(request: &RunRequest) -> Result<(), String> {
    let started = Instant::now();
    let pace = request.pace;
    let stride = request.stride;
    if stride.seconds() < 1
        || pace.seconds() < stride.seconds()
        || pace.seconds() % stride.seconds() != 0
    {
        return Err(format!(
            "[mineworld] --pace {} is not a multiple of RUN_STEP {}: a run's stride rounds fall on the pace's \
             lattice only in whole rounds",
            pace.seconds(),
            stride.seconds(),
        ));
    }
    let pack = WorldPack::read_with(&request.world, &request.roots).map_err(described)?;
    let seats: Vec<EntityKey> = pack.seats().iter().cloned().collect();
    if seats.is_empty() {
        return Err(format!(
            "[mineworld] {} offers no seat, so nothing in it would act",
            pack.id()
        ));
    }
    if i64::try_from(seats.len()).unwrap_or(i64::MAX) >= stride.seconds() {
        return Err(format!(
            "[mineworld] {} offers {} seats; a headless run consults at most {} (one per second of \
             its stride cadence, RUN_STEP {}); pass --stride with a larger divisor of the pace",
            pack.id(),
            seats.len(),
            stride.seconds() - 1,
            stride,
        ));
    }
    let days = i64::try_from(request.days)
        .ok()
        .filter(|days| *days >= 1 && days.checked_mul(DAY).is_some())
        .ok_or_else(|| format!("[mineworld] --days {} is out of range", request.days))?;
    // Each seat's model, in roster order — the order `seats` is in. `None`: a chain ending at `none`.
    let resolved = decisions::resolve(&pack, &request.decisions)?;
    let models: Vec<Option<Arc<dyn SeatModel>>> = (0..seats.len())
        .map(|k| resolved.drives(k).map(|drives| Arc::clone(drives.model())))
        .collect();
    // Each seat's scheduled acts, run before its model at lattice consults (`pr-scheduled-acts.md` §4.2).
    let mut schedules = scheduled::bands(&resolved);
    scheduled::check_pace(&resolved, &schedules, pace)?;
    // A pace longer than a seat's model allows would saturate its initiative chances (ARC-392, INV-RP-6).
    mineworld_decision::check_period(models.iter().flatten().map(|model| &**model), pace)
        .map_err(|refused| format!("[mineworld] --pace {}: {refused}", pace.seconds()))?;
    let external = lockstep::externals(
        &pack,
        &resolved,
        request.cognition.is_some(),
        request.save.is_some(),
    )?;

    let mut begun = Begun::new(&pack, request.save.as_deref())?;
    let genesis = begun.genesis;
    let end = genesis + days * DAY;
    // The decisions clause only when a list is in effect: with none, the header is what it always was
    // (`MODULE_SPEC.md` §4.1 rule 7).
    println!(
        "[mineworld] run {} ({}): seats {}; seed {}; to day {}; pace {}; {}{}",
        pack.name(),
        pack.id(),
        listed(&seats),
        request.seed,
        days,
        pace,
        begun.how,
        if external.is_empty() {
            resolved.clause(decisions::RUN_HOSTS_NONE)
        } else {
            resolved.clause_with(|seat| format!("{} ({})", seat.chain[0], lockstep::HOSTED))
        }
        .unwrap_or_default(),
    );

    let observers: Vec<EntityId> = seats
        .iter()
        .map(|seat| {
            begun
                .driven
                .world()
                .read()
                .resolve_key(seat)
                .map_err(|error| format!("[mineworld] seat {seat}: {error}"))
        })
        .collect::<Result<_, _>>()?;
    let persons: Vec<Option<PersonId>> = observers
        .iter()
        .map(|observer| person_of(begun.driven.world(), *observer))
        .collect();
    // A resumed save's acts already submitted, from its journal, so a resumed run equals an uninterrupted one
    // (D-SA-1).
    if let (Some(save), true, true) = (
        &request.save,
        begun.how.starts_with("resumed"),
        schedules.iter().any(Option::is_some),
    ) {
        let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(stopped)?;
        scheduled::rebuild(&backend, &observers, |k, record, at| {
            if let Some(schedule) = schedules[k].as_mut() {
                schedule.record(record, at);
            }
        })
        .map_err(stopped)?;
    }
    let seed = Seed::new(request.seed);
    let mut tally = Tally::new(&begun.began);
    let mut restep_head = false;
    let mut hosting = match (&request.cognition, &request.save) {
        (Some(command), Some(save)) if !external.is_empty() => {
            let (hosting, hearing) = lockstep::open(
                command,
                save,
                begun.newest_fact()?,
                external
                    .iter()
                    .map(|&k| (k, seats[k].clone(), observers[k])),
                stride,
            )?;
            begun.hearing = Some(hearing);
            // A request of an external seat at the head: that seat's step may have stopped before its consult (a
            // model that failed past its retries), so its instant is stepped again; the cognition process answers an
            // instant it already served `done` and changes nothing.
            restep_head = begun
                .head_actor
                .is_some_and(|actor| external.iter().any(|&k| observers[k] == actor));
            Some(hosting)
        }
        _ => None,
    };
    let seat_count = i64::try_from(seats.len()).unwrap_or(i64::MAX);
    let start = start_position(&begun, &observers, restep_head);
    // Reply consults for the seats this loop consults itself (ARC-392); a resume recomputes what is owed.
    begun.replies = Replies::new(
        (0..seats.len())
            .map(|k| {
                let lockstep = hosting.is_some() && external.contains(&k);
                let model = models[k].as_ref().filter(|_| !lockstep)?;
                Some((observers[k], Arc::clone(model)))
            })
            .collect(),
    );
    if let (Some(save), true) = (&request.save, begun.how.starts_with("resumed")) {
        let facts = facts_since(save, Replies::look_back_from(start, pace))?;
        begun.replies.resumed(facts, start, genesis, pace);
    }
    let mut next_day = ((start.0 - genesis) / DAY + 1).max(1);
    // Rounds of the stride: every pace / stride-th round is the lattice (ARC-27 note, 2026-10-09).
    let per_pace = pace.seconds() / stride.seconds();
    let first_round = ((start.0 - genesis - seat_count) / stride.seconds()).max(0);
    let looping = Looping {
        seats: &seats,
        observers: &observers,
        models: &models,
        genesis,
        end,
        days,
        seed,
        pace,
        stride,
    };
    'rounds: for round in first_round.. {
        let lattice = round % per_pace == 0;
        for (k, (seat, observer)) in seats.iter().zip(&observers).enumerate() {
            let at = instant(
                genesis,
                i64::try_from(k).unwrap_or(0),
                round,
                stride.seconds(),
            );
            // The reply consults ordered before this one go first, in time order, ties by roster (ARC-392).
            looping.replies_before(
                (at.min(end), k),
                start,
                &mut begun,
                &mut tally,
                &mut schedules,
                &mut next_day,
            )?;
            if at >= end {
                break 'rounds;
            }
            let hosted = hosting.as_ref().is_some_and(|_| external.contains(&k));
            // A seat whose fallback chain ends at `none` is never consulted, unless the cognition process hosts it.
            if models[k].is_none() && !hosted {
                continue;
            }
            // A reply consult owed at this very consult is this consult (ARC-392).
            let reply = !hosted && begun.replies.take((at, k));
            // Between lattice instants only a walker is consulted, or a seat owed a reply. A Walking is created
            // only by a request, so a seat not walking now is not walking at `at`, and its clock need not move.
            // An external seat in lockstep is stepped at every stride instant (Q-MA3b-1).
            if (at, k) < start
                || (!lattice && !reply && !hosted && !walking(&begun.driven, persons[k]))
            {
                continue;
            }
            looping.days_to(at, &begun, &tally, &mut next_day);
            let fired = begun.advance_to(WorldTime::from_seconds(at))?;
            tally.facts(&fired);
            if let (true, Some(hosting)) = (hosted, &mut hosting) {
                let bucket = (at - genesis) / (BUCKET_DAYS * DAY);
                let mut host = RunHost {
                    begun: &mut begun,
                    tally: &mut tally,
                    seat,
                    bucket,
                    schedule: schedules[k].as_mut(),
                };
                let handed_back = hosting.step(&mut host, (k, seat, *observer), at)?;
                // A handback runs the fallback at this same instant, exactly as for a rule seat (§4.3).
                if !handed_back || !(lattice || walking(&begun.driven, persons[k])) {
                    continue;
                }
            }
            let Some(model) = &models[k] else {
                continue;
            };
            let kind = match (lattice, reply) {
                (true, _) => Kind::Lattice,
                (false, true) => Kind::Reply,
                // A reaction during the advance may have ended the walk.
                (false, false) if !walking(&begun.driven, persons[k]) => continue,
                (false, false) => Kind::Stride,
            };
            // An external seat's fallback is told one pace: the cognition process, not this loop, tracks it.
            let elapsed = if hosted {
                pace
            } else {
                begun.replies.elapsed(k, at, pace)
            };
            let consult = Consult {
                seat,
                k,
                observer: *observer,
                at,
                kind,
                elapsed,
                bucket: (at - genesis) / (BUCKET_DAYS * DAY),
                stride,
            };
            consult.run(
                &**model,
                schedules[k].as_mut(),
                seed,
                pace,
                &mut begun,
                &mut tally,
            )?;
        }
    }
    let fired = begun.advance_to(WorldTime::from_seconds(end))?;
    tally.facts(&fired);
    while next_day <= days {
        tally.day(next_day, begun.driven.revision());
        next_day += 1;
    }
    if let Some(hosting) = hosting {
        hosting.finish()?;
    }

    // A saved world's history includes what earlier invocations recorded, so it is read back whole.
    let saved = match &request.save {
        None => None,
        Some(save) => Some(Fingerprint::of_save(save)?),
    };
    let history = saved.as_ref().unwrap_or(&tally.history);
    tally.report(&seats, days, history, begun.how.starts_with("resumed"));
    println!("wall       {:.1} s", started.elapsed().as_secs_f64());
    Ok(())
}

/// Seat `k`'s instant in round `round`: `genesis + k + round·stride`.
const fn instant(genesis: i64, k: i64, round: i64, stride: i64) -> i64 {
    genesis + k + round * stride
}

/// Which consult this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// On the lattice: the scheduled acts, else `decide`, and the next stride when `decide` answers nothing
    /// for a walker (step-11 N-D13). A reply consult owed at the same instant is this one.
    Lattice,
    /// A reply consult one world second after a fact addressed the seat (`ARC-392`): `decide`, then the
    /// stride, never the scheduled acts, which run on the lattice only (`pr-scheduled-acts.md` §4.2).
    Reply,
    /// Between lattice instants, for a walker: only the next stride (SD-N15, SD-N16).
    Stride,
}

/// One consult of one seat at one instant: observe, ask the controller, dispatch what it asked.
struct Consult<'a> {
    seat: &'a EntityKey,
    /// The seat's roster index.
    k: usize,
    observer: EntityId,
    at: i64,
    kind: Kind,
    /// The world time since the seat's last deciding consult (`Consult::elapsed`, `ARC-392`).
    elapsed: SimDuration,
    bucket: i64,
    /// The run's stride cadence (`--stride`, `ARC-341`), told to the model as `Consult::stride`.
    stride: SimDuration,
}

impl Consult<'_> {
    fn run(
        &self,
        model: &dyn SeatModel,
        schedule: Option<&mut SeatSchedule>,
        seed: Seed,
        pace: SimDuration,
        begun: &mut Begun,
        tally: &mut Tally,
    ) -> Result<(), String> {
        let at = WorldTime::from_seconds(self.at);
        let borrowed: Vec<&dyn PerceptionProvider> =
            begun.providers.iter().map(AsRef::as_ref).collect();
        let seen = observe(begun.driven.world(), self.observer, at, &borrowed);
        tally.consults += 1;
        // `elapsed` is the answer window and the initiative exposure; the pace is the lattice period, the
        // look-ahead of condition rungs (ARC-392).
        let asked = mineworld_decision::Consult {
            seed,
            elapsed: self.elapsed,
            period: pace,
            stride: self.stride,
            observation: &seen,
        };
        if self.kind != Kind::Stride {
            begun.replies.decided(self.k, self.at);
        }
        // On the lattice a seat with scheduled acts runs its band first (§4.2); strides are the model's alone.
        let decided = match (&schedule, self.kind) {
            (Some(schedule), Kind::Lattice) => {
                schedule
                    .band
                    .consult(model, &asked, true, &schedule.submitted)
                    .0
            }
            (_, Kind::Lattice | Kind::Reply) => model.decide(&asked).or_else(|| model.step(&asked)),
            (_, Kind::Stride) => model.step(&asked),
        };
        let Some(decided) = decided else {
            return Ok(());
        };
        let action = decided.payload().action_type().as_str().to_owned();
        let intent = ActionIntent::allocate(decided, ActionId::from_raw(begun.next_action), at);
        begun.next_action += 1;
        let dispatched = begun.dispatch(&intent, at)?;
        // Journaled whatever the world answered, so submitted as the journal will say on resume (D-SA-1).
        if let Some(schedule) = schedule {
            schedule.record(intent.payload(), at);
        }
        match dispatched {
            Some(dispatched) => tally.answered(self.seat, self.bucket, &action, &dispatched),
            None => tally.faults += 1,
        }
        Ok(())
    }
}

/// What every consult of one invocation shares, for the consults the loop makes outside its rounds.
struct Looping<'a> {
    seats: &'a [EntityKey],
    observers: &'a [EntityId],
    models: &'a [Option<Arc<dyn SeatModel>>],
    genesis: i64,
    end: i64,
    days: i64,
    seed: Seed,
    pace: SimDuration,
    stride: SimDuration,
}

impl Looping<'_> {
    /// Prints each day's line once the loop reaches its first instant.
    fn days_to(&self, at: i64, begun: &Begun, tally: &Tally, next_day: &mut i64) {
        while *next_day <= self.days && self.genesis + *next_day * DAY <= at {
            tally.day(*next_day, begun.driven.revision());
            *next_day += 1;
        }
    }

    /// Runs every reply consult owed before `position`, in order. One owed before this invocation's `start`
    /// was run by the invocation that recorded its fact; one at or after the end is the next invocation's.
    fn replies_before(
        &self,
        position: Position,
        start: Position,
        begun: &mut Begun,
        tally: &mut Tally,
        schedules: &mut [Option<SeatSchedule>],
        next_day: &mut i64,
    ) -> Result<(), String> {
        while let Some((at, k)) = begun.replies.next_before(position) {
            if (at, k) < start || at >= self.end {
                continue;
            }
            let Some(model) = &self.models[k] else {
                continue;
            };
            self.days_to(at, begun, tally, next_day);
            let fired = begun.advance_to(WorldTime::from_seconds(at))?;
            tally.facts(&fired);
            let consult = Consult {
                seat: &self.seats[k],
                k,
                observer: self.observers[k],
                at,
                kind: Kind::Reply,
                elapsed: begun.replies.elapsed(k, at, self.pace),
                bucket: (at - self.genesis) / (BUCKET_DAYS * DAY),
                stride: self.stride,
            };
            consult.run(
                &**model,
                schedules[k].as_mut(),
                self.seed,
                self.pace,
                begun,
                tally,
            )?;
        }
        Ok(())
    }
}

/// Where this invocation's first consult falls (step-08 HD-7, `ARC-392`). A request at the save's head was its
/// seat's consult, so the consults after it at that instant, in roster order, are still to come — or, for an
/// external seat whose step may have stopped before its consult, that seat's own step again (`ARC-383`).
/// Anything else at the head leaves its whole instant to be consulted.
fn start_position(begun: &Begun, observers: &[EntityId], restep_head: bool) -> Position {
    let head_seat = begun
        .head_actor
        .and_then(|actor| observers.iter().position(|observer| *observer == actor));
    match head_seat {
        // `begun.start` is the instant after the head's when the head was a request.
        Some(k) => (begun.start - 1, if restep_head { k } else { k + 1 }),
        None => (begun.start, 0),
    }
}

/// A save's facts recorded at or after `from`, in log order: what a resume recomputes its reply consults from.
fn facts_since(save: &Path, from: i64) -> Result<Vec<EventEnvelope>, String> {
    let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(stopped)?;
    let mut kept = Vec::new();
    // Streamed, one sealed block at a time (`ARC-89`); only the tail is kept.
    for fact in backend.facts_after(None).map_err(stopped)? {
        let fact: EventEnvelope =
            format::decode(&fact.map_err(stopped)?.bytes, "fact").map_err(stopped)?;
        if fact.at().seconds() >= from {
            kept.push(fact);
        }
    }
    Ok(kept)
}

/// The seat's entity as a person, if it is one: only a person can walk.
fn person_of(world: &World, observer: EntityId) -> Option<PersonId> {
    let entity = world.read().entity(observer)?;
    PersonId::new(observer, entity.entity_type()).ok()
}

/// Whether the seat's person is on a walk, by movement's own answer (`is_walking`); never, in a world
/// without movement, whose `Walking` table does not exist.
fn walking(driven: &Driven, person: Option<PersonId>) -> bool {
    person.is_some_and(|person| is_walking(&driven.world().read(), person))
}

/// The world as it stands before the first consult of this invocation, and where to begin.
struct Begun {
    driven: Driven,
    providers: Vec<Box<dyn PerceptionProvider>>,
    /// The world's genesis instant, in seconds: the origin of the pace schedule and of days.
    genesis: i64,
    /// The first instant this invocation may consult at (step-08 HD-7).
    start: i64,
    next_action: u64,
    /// The genesis facts, when this invocation began the world.
    began: Vec<EventEnvelope>,
    how: String,
    /// The actor of the request at the save's head, when the head was one: a resumed external seat's step there may
    /// have stopped before its consult, and is stepped again (`ARC-383`).
    head_actor: Option<EntityId>,
    /// What each external seat perceived, when the cognition process hosts them (`run --cognition`).
    pub(crate) hearing: Option<Hearing>,
    /// The reply consults the recorded facts owe (`ARC-392`): told every fact as it is recorded.
    replies: Replies,
}

impl Begun {
    /// Advances the world, and lets the external seats hear what fired.
    fn advance_to(&mut self, at: WorldTime) -> Result<Vec<EventEnvelope>, String> {
        let fired = self.driven.advance_to(at)?;
        if let Some(hearing) = &mut self.hearing {
            hearing.record(&fired);
        }
        self.replies.hear(&fired);
        Ok(fired)
    }

    /// Dispatches, and lets the external seats hear what the request caused.
    fn dispatch(
        &mut self,
        intent: &ActionIntent,
        at: WorldTime,
    ) -> Result<Option<Dispatched>, String> {
        let dispatched = self.driven.dispatch(intent, at)?;
        if let (Some(hearing), Some(dispatched)) = (&mut self.hearing, &dispatched) {
            hearing.record(dispatched.events());
        }
        if let Some(dispatched) = &dispatched {
            self.replies.hear(dispatched.events());
        }
        Ok(dispatched)
    }

    /// The saved world's newest fact: where the save's history ends, for `hello.since`.
    pub(crate) fn newest_fact(&self) -> Result<Option<mineworld_contracts::EventId>, String> {
        match &self.driven {
            Driven::Memory(_) => Ok(None),
            Driven::Saved(world) => Ok(world
                .recent_facts(1)
                .map_err(stopped)?
                .last()
                .map(EventEnvelope::id)),
        }
    }
}

impl Begun {
    fn new(pack: &WorldPack, save: Option<&Path>) -> Result<Self, String> {
        // A world this run creates begins where its pack says (`ARC-371`); a resumed save keeps its own.
        let at = pack.begins();
        let Some(save) = save else {
            let loaded = pack.load(at).map_err(described)?;
            let began = loaded.genesis().to_vec();
            let running = loaded.into_running();
            return Ok(Self {
                driven: Driven::Memory(running.world),
                providers: running.providers,
                genesis: at.seconds(),
                start: at.seconds(),
                next_action: 1,
                began,
                how: "in memory".to_owned(),
                head_actor: None,
                hearing: None,
                replies: Replies::new(Vec::new()),
            });
        };
        let file = SqliteBackend::file(save).display().to_string();
        if !SqliteBackend::exists(save) {
            // The save is made only once the world has assembled and begun in memory (`ARC-370`).
            let assembled = pack.assemble().map_err(described)?;
            let (world, began) = PersistentWorld::create_with_backend(
                assembled.world,
                Creation {
                    instance: WorldInstanceId::allocate().raw(),
                    pack: pack.id().to_owned(),
                    at,
                    facts: assembled.facts,
                },
                || {
                    let backend = SqliteBackend::create(save, Durability::ProcessCrash)?;
                    Ok(Box::new(backend) as Box<dyn PersistenceBackend>)
                },
            )
            .map_err(stopped)?;
            return Ok(Self {
                driven: Driven::Saved(world),
                providers: assembled.providers,
                genesis: at.seconds(),
                start: at.seconds(),
                next_action: 1,
                began,
                how: format!("created {file}"),
                head_actor: None,
                hearing: None,
                replies: Replies::new(Vec::new()),
            });
        }

        let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(stopped)?;
        let genesis = genesis_instant(&backend)?;
        let head = backend.head().map_err(stopped)?;
        let head_actor = head_input(&backend, head)?;
        pack.check_configuration(&saved_genesis(&backend).map_err(stopped)?)
            .map_err(described)?;
        let composed = pack.compose().map_err(described)?;
        let (world, resumed) =
            PersistentWorld::resume(Box::new(backend), composed.world).map_err(stopped)?;
        let now = world.world().now().seconds();
        let next_action = world
            .highest_action_id()
            .map_err(stopped)?
            .map_or(1, |highest| highest + 1);
        Ok(Self {
            driven: Driven::Saved(world),
            providers: composed.providers,
            genesis,
            // A request at the head was that consult's; anything else leaves the head's instant to
            // be consulted (step-08 HD-7).
            start: if head_actor.is_some() { now + 1 } else { now },
            head_actor,
            next_action,
            began: Vec::new(),
            how: format!(
                "resumed {file} at revision {} (snapshot {} + {} re-executed)",
                resumed.head.raw(),
                resumed.snapshot.raw(),
                resumed.replayed,
            ),
            hearing: None,
            replies: Replies::new(Vec::new()),
        })
    }
}

/// The instant a saved world began at: its genesis facts', or genesis's own journal row.
pub(crate) fn genesis_instant(backend: &SqliteBackend) -> Result<i64, String> {
    if let Some(first) = backend
        .facts_of(WorldRevision::GENESIS)
        .map_err(stopped)?
        .first()
    {
        let fact: EventEnvelope = format::decode(&first.bytes, "fact").map_err(stopped)?;
        return Ok(fact.at().seconds());
    }
    let first = backend
        .revisions_after(WorldRevision::from_raw(0))
        .map_err(stopped)?
        .next()
        .ok_or_else(|| "[mineworld] the save has no genesis".to_owned())?
        .map_err(stopped)?;
    let entry: JournalEntry = format::decode(&first.entry, "journal entry").map_err(stopped)?;
    Ok(entry.input.at().seconds())
}

/// The actor of the head revision's input, when it was a request.
fn head_input(backend: &SqliteBackend, head: WorldRevision) -> Result<Option<EntityId>, String> {
    if head == WorldRevision::GENESIS {
        return Ok(None);
    }
    let row = backend
        .revisions_after(WorldRevision::from_raw(head.raw() - 1))
        .map_err(stopped)?
        .next()
        .ok_or_else(|| "[mineworld] the save's head has no journal row".to_owned())?
        .map_err(stopped)?;
    let entry: JournalEntry = format::decode(&row.entry, "journal entry").map_err(stopped)?;
    Ok(match &entry.input {
        WorldInput::Dispatch { intent, .. } => Some(intent.actor()),
        _ => None,
    })
}

fn stopped(error: PersistError) -> String {
    format!("[mineworld] {error}")
}

/// The world, in memory or with its save.
enum Driven {
    Memory(World),
    Saved(PersistentWorld),
}

impl Driven {
    fn world(&self) -> &World {
        match self {
            Self::Memory(world) => world,
            Self::Saved(world) => world.world(),
        }
    }

    fn revision(&self) -> Option<u64> {
        match self {
            Self::Memory(_) => None,
            Self::Saved(world) => Some(world.revision().raw()),
        }
    }

    /// Advances the clock; a system's fault here stops the run, since nothing asked for it.
    fn advance_to(&mut self, at: WorldTime) -> Result<Vec<EventEnvelope>, String> {
        match self {
            Self::Memory(world) => world
                .advance_to(at)
                .map(mineworld_kernel::Advanced::into_events)
                .map_err(|error| format!("[mineworld] a system broke its own contract: {error}")),
            Self::Saved(world) => world
                .advance_to(at)
                .map(mineworld_kernel::Advanced::into_events)
                .map_err(stopped),
        }
    }

    /// Dispatches; `Ok(None)` is a system's fault, counted and survived as a server survives it;
    /// `Err` is a save that can no longer be written, which stops the run.
    fn dispatch(
        &mut self,
        intent: &ActionIntent,
        at: WorldTime,
    ) -> Result<Option<Dispatched>, String> {
        let fault = |error: KernelError| {
            eprintln!("[mineworld] a system broke its own contract: {error}");
        };
        match self {
            Self::Memory(world) => match world.dispatch(intent, at) {
                Ok(dispatched) => Ok(Some(dispatched)),
                Err(error) => {
                    fault(error);
                    Ok(None)
                }
            },
            Self::Saved(world) => match world.dispatch(intent, at) {
                Ok(dispatched) => Ok(Some(dispatched)),
                Err(PersistError::Kernel(error)) => {
                    fault(error);
                    Ok(None)
                }
                Err(other) => Err(stopped(other)),
            },
        }
    }
}

/// FNV-1a 64 over every fact's stored encoding, in `EventId` order — for a person to compare two
/// runs by eye. Not evidence of equality: tests compare the bytes themselves (step-08 §10.1 Q9).
struct Fingerprint {
    hash: u64,
    facts: u64,
}

impl Fingerprint {
    const fn new() -> Self {
        Self {
            hash: 0xcbf2_9ce4_8422_2325,
            facts: 0,
        }
    }

    fn add(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.hash ^= u64::from(*byte);
            self.hash = self.hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        self.facts += 1;
    }

    fn add_fact(&mut self, fact: &EventEnvelope) {
        // The same encoding a save stores (`mineworld_persistence::format::encode`).
        let bytes = format::encode(fact).expect("a fact encodes; it was just recorded");
        self.add(&bytes);
    }

    fn of_save(save: &Path) -> Result<Self, String> {
        let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(stopped)?;
        let mut fingerprint = Self::new();
        // Streamed, one sealed block at a time (`ARC-89`): the log is never held whole.
        for fact in backend.facts_after(None).map_err(stopped)? {
            fingerprint.add(&fact.map_err(stopped)?.bytes);
        }
        Ok(fingerprint)
    }
}

/// What this invocation did, counted.
struct Tally {
    consults: u64,
    faults: u64,
    recorded: u64,
    requests: BTreeMap<(String, String), u64>,
    by_type: BTreeMap<String, u64>,
    /// Accepted requests by (bucket, seat, action type).
    activity: BTreeMap<(i64, EntityKey, String), u64>,
    history: Fingerprint,
}

impl Tally {
    fn new(began: &[EventEnvelope]) -> Self {
        let mut tally = Self {
            consults: 0,
            faults: 0,
            recorded: 0,
            requests: BTreeMap::new(),
            by_type: BTreeMap::new(),
            activity: BTreeMap::new(),
            history: Fingerprint::new(),
        };
        tally.facts(began);
        tally
    }

    fn facts(&mut self, facts: &[EventEnvelope]) {
        for fact in facts {
            self.recorded += 1;
            *self
                .by_type
                .entry(fact.event_type().as_str().to_owned())
                .or_default() += 1;
            self.history.add_fact(fact);
        }
    }

    fn answered(&mut self, seat: &EntityKey, bucket: i64, action: &str, dispatched: &Dispatched) {
        let outcome = match dispatched.result() {
            ActionResult::Accepted { .. } => {
                *self
                    .activity
                    .entry((bucket, seat.clone(), action.to_owned()))
                    .or_default() += 1;
                "accepted".to_owned()
            }
            ActionResult::Rejected(reason) => format!("rejected {reason:?}"),
            ActionResult::Unavailable => "unavailable".to_owned(),
        };
        *self
            .requests
            .entry((action.to_owned(), outcome))
            .or_default() += 1;
        self.facts(dispatched.events());
    }

    fn day(&self, day: i64, revision: Option<u64>) {
        let revision = revision.map_or_else(|| "-".to_owned(), |revision| revision.to_string());
        println!("day {day}  revision {revision}  facts {}", self.recorded);
    }

    fn report(&self, seats: &[EntityKey], days: i64, history: &Fingerprint, resumed: bool) {
        let scope = if resumed { " (this invocation)" } else { "" };
        println!("consults   {}{scope}", self.consults);
        for ((action, outcome), count) in &self.requests {
            println!("requests   {action} {outcome} {count}");
        }
        for (event_type, count) in &self.by_type {
            println!("facts      {event_type} {count}");
        }
        let buckets = (days + BUCKET_DAYS - 1) / BUCKET_DAYS;
        for bucket in 0..buckets {
            let first = bucket * BUCKET_DAYS + 1;
            let last = ((bucket + 1) * BUCKET_DAYS).min(days);
            let mut line = format!("activity   days {first}-{last}");
            for seat in seats {
                let count = |action: &str| {
                    self.activity
                        .get(&(bucket, seat.clone(), action.to_owned()))
                        .copied()
                        .unwrap_or(0)
                };
                // `move` counts strides of either kind: a `move`, or the next stride of a walk
                // (step-11 N-D18), so "every seat moves" reads the same before and after walks.
                line.push_str(&format!(
                    "  {seat} move {} talk {}",
                    count("move") + count("walk-step"),
                    count("talk")
                ));
            }
            println!("{line}");
        }
        println!("faults     {}", self.faults);
        println!(
            "history    {} facts, fingerprint {:016x} (FNV-1a 64, for reading; not evidence)",
            history.facts, history.hash,
        );
    }
}

fn listed(seats: &[EntityKey]) -> String {
    seats
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// NW-10: with the most seats `run` accepts (29), a year of instants taken in the loop's order —
    /// rounds, then seats — rises strictly, so no two consults ever share an instant and the loop's
    /// order is time order; and every round that is the lattice puts seat `k` exactly at ARC-27's
    /// `genesis + k + m·PACE`.
    #[test]
    fn step_instants_never_coincide_and_contain_the_lattice() {
        let genesis = 1_000;
        let seats = RUN_STEP.seconds() - 1;
        let per_pace = PACE.seconds() / RUN_STEP.seconds();
        assert_eq!(
            PACE.seconds() % RUN_STEP.seconds(),
            0,
            "RUN_STEP divides PACE"
        );
        let rounds = 365 * DAY / RUN_STEP.seconds();
        let mut previous = i64::MIN;
        let mut lattice = 0;
        for round in 0..rounds {
            for k in 0..seats {
                let at = instant(genesis, k, round, RUN_STEP.seconds());
                assert!(
                    at > previous,
                    "round {round}, seat {k}: {at} after {previous}"
                );
                previous = at;
                if round % per_pace == 0 {
                    assert_eq!(at, genesis + k + (round / per_pace) * PACE.seconds());
                    lattice += 1;
                }
            }
        }
        assert_eq!(
            lattice,
            seats * 365 * DAY / PACE.seconds(),
            "every lattice instant was met"
        );
    }
}
