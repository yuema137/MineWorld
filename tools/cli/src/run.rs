//! `mineworld run` — a World Pack run headless, every seat driven by its resolved decision model, by
//! default the seeded paced rule (`ARC-27`, `ARC-84`).
//!
//! ```text
//! for each consult (t, k), in time order          seat k at genesis + k + m·PACE, and one world second
//!   then roster order                              after a fact addressed its Person (a reply consult,
//!                                                  ARC-392); a lockstep external seat also at
//!                                                  genesis + k + n·LOCKSTEP_STEP
//!     advance the world to t                       whatever was due fires first — walks among it:
//!                                                  movement strides every walker once a world second
//!                                                  (ARC-391), so no seat is asked for a stride
//!     observe(world, seat, t)                      the pack's own perception
//!     SeatModel::decide(Consult { seed, elapsed,   a pure function of its parameters, the seed, the time
//!       period: PACE, observation })               since its last deciding consult and the observation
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
//! With `--cognition -- CMD` (`ARC-383`), each seat assigned an out-of-process model is stepped at every step
//! instant through the cognition process instead (`crate::lockstep`, the host side in `run/host.rs`): the loop
//! waits for its `done`, so the history is also a function of the model's answers, never of their latency. A
//! handed-back instant runs the seat's fallback model here, at the same instant.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use mineworld_contracts::{
    ActionIntent, ActionResult, EntityId, EntityKey, EventEnvelope, SimDuration, WorldTime,
};
use mineworld_decision::{Lattice, SeatModel, Seed};
use mineworld_kernel::{Dispatched, KernelError, World};
use mineworld_needs::GivenMeals;
use mineworld_persistence::{
    Creation, Durability, JournalEntry, PersistError, PersistenceBackend, PersistentWorld,
    SqliteBackend, WorldInput, WorldRevision, format,
};
use mineworld_server::WorldInstanceId;
use mineworld_worldpack::{PackRoots, WorldPack};

use crate::attributes_sources;
use crate::decisions::{self, DecisionArgs};
use crate::lockstep::{self, hearing::Hearing};
use crate::perceive::PackPerception;
use crate::scheduled::{self, SeatSchedule};
use crate::{described, saved_genesis};

mod consult;
#[cfg(test)]
mod drive_tests;
mod host;
#[cfg(test)]
mod occasion_tests;
mod occasions;
mod schedule;
mod usual_meals;
use occasions::Occasions;
use schedule::{Beginning, ConsultSchedule, Going};

/// How often each seat is consulted: every fifteen simulated minutes. Ten in S7 (step-08 HD-2); raised
/// when the twelve-person town made one 300-day debug run take 77 s, under the rule that the pace
/// rises before the days fall (step-08 Q10, step-09 Q4; `DECISIONS.md` `ARC-27` note).
pub const PACE: SimDuration = SimDuration::from_seconds(900);

/// How often a lockstep **external** seat is stepped: every thirty simulated seconds, so that its cognition
/// process can answer a line within that (Q-MA3b-1). The default of `--step` (`ARC-341` note of 2026-12-13).
///
/// Not a walking cadence: walks take world time and are strided by movement (`ARC-391`). A divisor of
/// [`PACE`], so an external seat's step instants `genesis + k + n·LOCKSTEP_STEP` include its lattice
/// instants and, while there are fewer than `LOCKSTEP_STEP` seats, never meet another seat's.
pub const LOCKSTEP_STEP: SimDuration = SimDuration::from_seconds(30);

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
    /// `--usual-meals`: the usual meal times people begin with, stated when the save is
    /// created (`ARC-401`).
    pub usual_meals: Option<PathBuf>,
    /// Where the world's requirements are resolved (`ARC-54`). Never saved: a resume resolves again.
    pub roots: PackRoots,
    /// World seconds between a paced seat's consults (`--pace`, default [`PACE`]). A measurement knob for the
    /// FX-24 feasibility test (`ARC-69` item 11); a multiple of `step`. A run takes at most `pace − 1` seats.
    pub pace: SimDuration,
    /// World seconds between a lockstep external seat's steps (`--step`, default [`LOCKSTEP_STEP`]; `ARC-341`
    /// note of 2026-12-13). A divisor of `pace`; with an external seat a run takes at most `step − 1` seats, so
    /// seat instants never meet. Never saved, like `pace`: a resume is given the same value.
    pub step: SimDuration,
    /// `--lattice`: whether the seats consulted on what they perceive are also consulted every `pace`
    /// (`ARC-398`), instead of what their model says. Never saved, like `pace`.
    pub lattice: Option<Lattice>,
    /// `--decisions` and `--seat-model` (`ARC-84`). Never saved: a resume reads the list it is given.
    pub decisions: DecisionArgs,
    /// `--cognition -- CMD ARGS…`: the process that drives the external seats in lockstep (`ARC-383`). `None`:
    /// QS24-12 stands, and each external seat runs the end of its fallback chain.
    pub cognition: Option<Vec<String>>,
}

/// Runs the world and prints what happened.
pub fn run(request: &RunRequest) -> Result<(), String> {
    let started = Instant::now();
    let (pace, step) = (request.pace, request.step);
    let pack = WorldPack::read_with(&request.world, &request.roots).map_err(described)?;
    let seats = roster(&pack, pace, step)?;
    let days = i64::try_from(request.days)
        .ok()
        .filter(|days| *days >= 1 && days.checked_mul(DAY).is_some())
        .ok_or_else(|| format!("[mineworld] --days {} is out of range", request.days))?;
    let resolved = decisions::resolve(&pack, &request.decisions)?;
    // Each seat's scheduled acts, run before its model at lattice consults (`pr-scheduled-acts.md` §4.2).
    let mut schedules = scheduled::bands(&resolved);
    scheduled::check_pace(&resolved, &schedules, pace)?;
    // A pace longer than a seat's model allows would saturate its initiative chances (ARC-392, INV-RP-6).
    mineworld_decision::check_period(
        (0..seats.len()).filter_map(|k| Some(&**resolved.drives(k)?.model())),
        pace,
    )
    .map_err(|refused| format!("[mineworld] --pace {}: {refused}", pace.seconds()))?;
    let external = lockstep::externals(
        &pack,
        &resolved,
        request.cognition.is_some(),
        request.save.is_some(),
    )?;
    let round = rounds(&pack, seats.len(), &external, pace, step)?;

    let usual = request
        .usual_meals
        .as_deref()
        .map(|file| usual_meals::read(file, &seats))
        .transpose()?;
    let mut begun = Begun::new(&pack, request.save.as_deref(), usual.as_ref())?;
    let genesis = begun.genesis;
    // Each seat's model, in roster order — the order `seats` is in.
    let models = decisions::seat_models(&resolved, begun.driven.world());
    // The decisions clause only when a list is in effect: with none, the header is what it always was
    // (`MODULE_SPEC.md` §4.1 rule 7).
    let clause = if external.is_empty() {
        resolved.clause(decisions::RUN_HOSTS_NONE)
    } else {
        resolved.clause_with(|seat| format!("{} ({})", seat.chain[0], lockstep::HOSTED))
    };
    println!(
        "[mineworld] run {} ({}): seats {}; seed {}; to day {}; pace {}; {}{}",
        pack.name(),
        pack.id(),
        listed(&seats),
        request.seed,
        days,
        pace,
        begun.how,
        clause.unwrap_or_default(),
    );
    let observers = resolve_seats(&begun, &seats)?;
    rebuild_schedules(request.save.as_deref(), &begun, &observers, &mut schedules)?;
    let mut tally = Tally::new(&begun.began);
    // The host journal of fallback acts agrees with the save before anything is appended (MC-0, red team C1).
    if let Some(save) = request.save.as_deref() {
        lockstep::journal::reconcile(save, begun.next_action, external.is_empty())?;
    }
    let (mut hosting, restep_head) =
        open_hosting(request, &mut begun, &seats, &observers, &models, &external)?;
    let mut schedule = ConsultSchedule {
        seats: &seats,
        observers: &observers,
        models: &models,
        external: &external,
        genesis,
        end: genesis + days * DAY,
        days,
        seed: Seed::new(request.seed),
        pace,
        round,
        start: (genesis, 0),
    };
    let save = request.save.as_deref();
    let beginning = Beginning {
        save,
        lockstep: hosting.is_some(),
        restep_head,
        lattice: request.lattice,
        pack: &pack,
        providers: pack.occasion_providers(),
    };
    schedule.begin(&mut begun, &schedules, beginning)?;
    let mut going = Going {
        begun: &mut begun,
        tally: &mut tally,
        schedules: &mut schedules,
        next_day: schedule.first_day(),
    };
    schedule.run(&mut going, &mut hosting)?;
    let mut next_day = going.next_day;
    let fired = begun.advance_to(WorldTime::from_seconds(schedule.end))?;
    tally.facts(&fired);
    while next_day <= days {
        tally.day(next_day, begun.driven.revision());
        next_day += 1;
    }
    if let Some(hosting) = hosting {
        hosting.finish()?;
    }
    // A saved world's history includes what earlier invocations recorded, so it is read back whole.
    let saved = save.map(Fingerprint::of_save).transpose()?;
    let history = saved.as_ref().unwrap_or(&tally.history);
    tally.report(&seats, days, history, begun.how.starts_with("resumed"));
    // Whoever is asked at every change can walk without end between two places that do not serve them (#962). Seats
    // asked only on their lattice and when addressed, as `rule` is, are asked too seldom for that: no line for them.
    if begun.occasions.watching() {
        println!(
            "walks      {}",
            tally.walks(&seats, schedule.end - schedule.start.0)
        );
    }
    for (k, line) in begun.occasions.lines(pace) {
        println!("occasions  {}: {line}", seats[k]);
    }
    for line in attributes_sources::report_lines(&attributes_sources::sampled(&pack)?) {
        println!("sources    {line}");
    }
    println!("wall       {:.1} s", started.elapsed().as_secs_f64());
    Ok(())
}

/// The pack's seats, refused when the cadence cannot place them: the pace must be whole lockstep steps, and a run
/// takes at most `pace − 1` seats so that in-process seats' lattice instants never meet (`ARC-341` note of
/// 2026-12-13).
fn roster(
    pack: &WorldPack,
    pace: SimDuration,
    step: SimDuration,
) -> Result<Vec<EntityKey>, String> {
    if step.seconds() < 1 || pace.seconds() < step.seconds() || pace.seconds() % step.seconds() != 0
    {
        return Err(format!(
            "[mineworld] --pace {} is not a multiple of --step {}: an external seat's steps fall on the pace's \
             lattice only in whole steps",
            pace.seconds(),
            step.seconds(),
        ));
    }
    let seats: Vec<EntityKey> = pack.seats().iter().cloned().collect();
    if seats.is_empty() {
        return Err(format!(
            "[mineworld] {} offers no seat, so nothing in it would act",
            pack.id()
        ));
    }
    if i64::try_from(seats.len()).unwrap_or(i64::MAX) >= pace.seconds() {
        return Err(format!(
            "[mineworld] {} offers {} seats; a headless run consults at most {} (one per second of \
             its pace {}); pass a larger --pace",
            pack.id(),
            seats.len(),
            pace.seconds() - 1,
            pace,
        ));
    }
    Ok(seats)
}

/// The period of the consult rounds: the pace when every seat is in-process, which is consulted on its lattice
/// only (movement walks its walks, `ARC-391`); the lockstep step when the cognition process hosts a seat, which is
/// stepped at every step instant (Q-MA3b-1), the lattice being every `pace / step`-th round. With such seats a run
/// takes at most `step − 1` seats, so that their step instants never meet (`ARC-341`).
fn rounds(
    pack: &WorldPack,
    seats: usize,
    external: &[usize],
    pace: SimDuration,
    step: SimDuration,
) -> Result<SimDuration, String> {
    if external.is_empty() {
        return Ok(pace);
    }
    if i64::try_from(seats).unwrap_or(i64::MAX) >= step.seconds() {
        return Err(format!(
            "[mineworld] {} offers {seats} seats; with seats in lockstep a headless run consults at most {} (one \
             per second of the lockstep step, LOCKSTEP_STEP {}); pass --step with a larger divisor of the pace",
            pack.id(),
            step.seconds() - 1,
            step,
        ));
    }
    Ok(step)
}

/// Each seat's entity, in roster order.
fn resolve_seats(begun: &Begun, seats: &[EntityKey]) -> Result<Vec<EntityId>, String> {
    seats
        .iter()
        .map(|seat| {
            begun
                .driven
                .world()
                .read()
                .resolve_key(seat)
                .map_err(|error| format!("[mineworld] seat {seat}: {error}"))
        })
        .collect()
}

/// A resumed save's acts already submitted, from its journal, so a resumed run equals an uninterrupted one
/// (D-SA-1).
fn rebuild_schedules(
    save: Option<&Path>,
    begun: &Begun,
    observers: &[EntityId],
    schedules: &mut [Option<SeatSchedule>],
) -> Result<(), String> {
    let (Some(save), true, true) = (
        save,
        begun.how.starts_with("resumed"),
        schedules.iter().any(Option::is_some),
    ) else {
        return Ok(());
    };
    let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(stopped)?;
    scheduled::rebuild(&backend, observers, |k, record, at| {
        if let Some(schedule) = schedules[k].as_mut() {
            schedule.record(record, at);
        }
    })
    .map_err(stopped)
}

/// The cognition process for the external seats, when `--cognition` hosts any (`ARC-383`), and whether the save's
/// head was an external seat's request: that seat's step may have stopped before its consult (a model that failed
/// past its retries), so it is stepped again; the cognition process answers an instant it already served `done`
/// and changes nothing.
fn open_hosting(
    request: &RunRequest,
    begun: &mut Begun,
    seats: &[EntityKey],
    observers: &[EntityId],
    models: &[Option<Arc<dyn SeatModel>>],
    external: &[usize],
) -> Result<(Option<lockstep::Hosting>, bool), String> {
    let (Some(command), Some(save)) = (&request.cognition, &request.save) else {
        return Ok((None, false));
    };
    if external.is_empty() {
        return Ok((None, false));
    }
    let (hosting, hearing) = lockstep::open(
        command,
        save,
        begun.newest_fact()?,
        external
            .iter()
            .map(|&k| {
                // The model `run` drives the seat with after a handback, named in the host journal (MC-0).
                let fallback = models[k]
                    .as_ref()
                    .map_or_else(|| "none".to_owned(), |model| model.id().to_string());
                let seat = lockstep::journal::HostedSeat {
                    seat: seats[k].clone(),
                    entity: observers[k],
                    fallback,
                };
                (k, seat)
            })
            .collect(),
        begun.next_action,
        request.step,
        // ARC-396's history rule: a fact is worded only when its reader learns it with the world as it was at the
        // fact. A run that just began the world hands the cognition process the genesis it recorded, with the world
        // right after it; a resumed run's catch-up is history, unworded, as the server's backfill and `perceived` are.
        (!begun.began.is_empty()).then(|| {
            (
                begun.driven.world(),
                &begun.perception as &dyn mineworld_server::Perception,
            )
        }),
    )?;
    begun.hearing = Some(hearing);
    let restep_head = begun
        .head_actor
        .is_some_and(|actor| external.iter().any(|&k| observers[k] == actor));
    Ok((Some(hosting), restep_head))
}

/// Seat `k`'s instant in round `round`: `genesis + k + round·period`.
const fn instant(genesis: i64, k: i64, round: i64, period: i64) -> i64 {
    genesis + k + round * period
}

/// The world as it stands before the first consult of this invocation, and where to begin.
struct Begun {
    driven: Driven,
    /// What its observers perceive and how its packs word it (`ARC-396`): one value for every consult path.
    perception: PackPerception,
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
    /// The consults the recorded facts and passing time owe (`ARC-392`, `ARC-398`): told every fact as it is
    /// recorded.
    occasions: Occasions,
}

impl Begun {
    /// Advances the world, and lets the external seats hear what fired.
    fn advance_to(&mut self, at: WorldTime) -> Result<Vec<EventEnvelope>, String> {
        let fired = self.driven.advance_to(at)?;
        if let Some(hearing) = &mut self.hearing {
            hearing.record(&fired, self.driven.world(), &self.perception)?;
        }
        self.occasions.hear(&fired);
        Ok(fired)
    }

    /// Asks the host-only channel again where its answers may no longer stand.
    fn refresh_occasions(&mut self) -> Result<(), String> {
        let world = self.driven.world();
        self.occasions.refresh(&world.read(), world.now().seconds())
    }

    /// Dispatches, and lets the external seats hear what the request caused.
    fn dispatch(
        &mut self,
        intent: &ActionIntent,
        at: WorldTime,
    ) -> Result<Option<Dispatched>, String> {
        let dispatched = self.driven.dispatch(intent, at)?;
        if let (Some(hearing), Some(dispatched)) = (&mut self.hearing, &dispatched) {
            hearing.record(dispatched.events(), self.driven.world(), &self.perception)?;
        }
        if let Some(dispatched) = &dispatched {
            self.occasions.hear(dispatched.events());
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
    fn new(
        pack: &WorldPack,
        save: Option<&Path>,
        usual: Option<&GivenMeals>,
    ) -> Result<Self, String> {
        // A world this run creates begins where its pack says (`ARC-371`); a resumed save keeps its own.
        let at = pack.begins();
        let Some(save) = save else {
            let loaded = pack.load(at).map_err(described)?;
            let began = loaded.genesis().to_vec();
            let running = loaded.into_running();
            return Ok(Self {
                driven: Driven::Memory(running.world),
                perception: PackPerception::new(running.providers, running.wordings),
                genesis: at.seconds(),
                start: at.seconds(),
                next_action: 1,
                began,
                how: "in memory".to_owned(),
                head_actor: None,
                hearing: None,
                occasions: Occasions::default(),
            });
        };
        let file = SqliteBackend::file(save).display().to_string();
        if !SqliteBackend::exists(save) {
            // The save is made only once the world has assembled and begun in memory (`ARC-370`).
            let mut assembled = pack.assemble().map_err(described)?;
            if let Some(usual) = usual {
                let given = usual_meals::facts(usual, &assembled.world)?;
                assembled.facts.extend(given);
            }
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
                perception: PackPerception::new(assembled.providers, assembled.wordings),
                genesis: at.seconds(),
                start: at.seconds(),
                next_action: 1,
                began,
                how: format!("created {file}"),
                head_actor: None,
                hearing: None,
                occasions: Occasions::default(),
            });
        }

        let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(stopped)?;
        let genesis = genesis_instant(&backend)?;
        let head = backend.head().map_err(stopped)?;
        let head_actor = head_input(&backend, head)?;
        let begun_with = saved_genesis(&backend).map_err(stopped)?;
        pack.check_configuration(&begun_with).map_err(described)?;
        let composed = pack.compose().map_err(described)?;
        let (world, resumed) =
            PersistentWorld::resume(Box::new(backend), composed.world).map_err(stopped)?;
        if let Some(usual) = usual {
            usual_meals::same_as_begun(usual, world.world(), &begun_with)?;
        }
        let now = world.world().now().seconds();
        let next_action = world
            .highest_action_id()
            .map_err(stopped)?
            .map_or(1, |highest| highest + 1);
        Ok(Self {
            driven: Driven::Saved(world),
            perception: PackPerception::new(composed.providers, composed.wordings),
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
            occasions: Occasions::default(),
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

    /// The walks each person set out on in a day of the `seconds` this invocation ran, the most first.
    fn walks(&self, seats: &[EntityKey], seconds: i64) -> String {
        let of = |seat: &EntityKey| -> u64 {
            let mine = |key: &(i64, EntityKey, String)| key.1 == *seat && key.2 == "walk-to";
            let counts = self.activity.iter().filter(|(key, _)| mine(key));
            counts.map(|(_, count)| count).sum()
        };
        let mut walks: Vec<(u64, &EntityKey)> = seats.iter().map(|seat| (of(seat), seat)).collect();
        walks.sort_by_key(|(count, seat)| (std::cmp::Reverse(*count), *seat));
        let day = u64::try_from(DAY).expect("a day is positive");
        let ran = u64::try_from(seconds).unwrap_or(0).max(1);
        let each = walks.iter().map(|(count, seat)| {
            let tenths = count * day * 10 / ran;
            format!("{seat} {}.{}", tenths / 10, tenths % 10)
        });
        format!(
            "a day, the most first: {}",
            each.collect::<Vec<_>>().join(", ")
        )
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
                // `move` counts the requests that move a person: a `move`, or a `walk-to` (`ARC-391`: a walk's
                // strides are the world's, not requests), so "every seat moves" reads the same as before.
                line.push_str(&format!(
                    "  {seat} move {} talk {}",
                    count("move") + count("walk-to"),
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

    /// NW-10 at `ARC-391`'s caps: with the most seats `run` accepts — `pace − 1` when every seat is in-process
    /// (rounds of the pace), `step − 1` with a lockstep seat (rounds of the step) — a year of instants taken in
    /// the loop's order, rounds then seats, rises strictly, so the loop's order is time order; and every round
    /// that is the lattice puts seat `k` exactly at ARC-27's `genesis + k + m·PACE`.
    #[test]
    fn round_instants_never_coincide_and_contain_the_lattice() {
        let genesis = 1_000;
        assert_eq!(
            PACE.seconds() % LOCKSTEP_STEP.seconds(),
            0,
            "LOCKSTEP_STEP divides PACE"
        );
        for period in [PACE.seconds(), LOCKSTEP_STEP.seconds()] {
            let seats = period - 1;
            let per_pace = PACE.seconds() / period;
            let rounds = 365 * DAY / period;
            let mut previous = i64::MIN;
            let mut lattice = 0;
            for round in 0..rounds {
                for k in 0..seats {
                    let at = instant(genesis, k, round, period);
                    assert!(
                        at > previous,
                        "period {period}, round {round}, seat {k}: {at} after {previous}"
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
                "period {period}: every lattice instant was met"
            );
        }
    }
}
