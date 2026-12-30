//! The occasion loop on a real world (`pr-mt2-drive-occasions.md` T-8, T-10, T-2 in-process, `ARC-398`).
//!
//! In the crate rather than in `tests/`: the binary stops only at a midnight, and these stop anywhere. They drive
//! Market Town's eleven seats with a model of their own; `drive_tests` drives the bundled one on the same harness. [`Restless`] decides from its view alone —
//! where it is, whether it walks, who is there, how it feels, which shops are open — by a hash of it, so that every difference in
//! *when* a seat sees something becomes a different walk, and soon a different town.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::{Arc, Mutex};

use mineworld_contracts::{
    Action, ActionRecord, ActionRequest, Component, EntityId, EventEnvelope, Location, Observation,
    WorldTime,
};
use mineworld_conversation::{Talk, Utterance};
use mineworld_decision::{Consult, Lattice, ModelId, Occasions, PerHour, SeatModel, Seed, Takes};
use mineworld_movement::{Destination, Passages, WalkTo, Walking};
use mineworld_persistence::{Durability, PersistenceBackend, SqliteBackend, WorldRevision, format};
use mineworld_presence::audience::perceived_by;
use mineworld_presence::occasion::OccasionProvider;
use mineworld_test_support::Scratch;
use mineworld_worldpack::{PackRoots, WorldPack};
use serde_json::Value;

use super::schedule::{Beginning, ConsultSchedule, Going};
use super::{Begun, SeatSchedule, Tally, resolve_seats};
use mineworld_contracts::SimDuration;

const MARKET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");

/// Everybody but Otto, whom nobody drives.
const SEATS: usize = 11;

/// Four hours from 07:00: the shops open, the cast grows hungry, and a day's walks begin.
const SPAN: i64 = 4 * 3_600;

/// Twelve hours: shops close and feelings change besides, with nobody doing anything.
const DAYTIME: i64 = 12 * 3_600;

/// A model consulted on what its Person perceives, a pure function of a view without a clock.
pub(super) struct Restless {
    id: ModelId,
    /// The instants at which it asked for something, and for whom.
    walked: Mutex<Vec<(i64, EntityId)>>,
    /// Every consult it had: the instant and whose.
    asked: Mutex<Vec<(i64, EntityId)>>,
    /// The process dies at this consult.
    dies_at: Option<usize>,
}

impl Restless {
    pub(super) fn new(dies_at: Option<usize>) -> Arc<Self> {
        Arc::new(Self {
            id: ModelId::new("restless").expect("an id"),
            asked: Mutex::new(Vec::new()),
            walked: Mutex::new(Vec::new()),
            dies_at,
        })
    }

    fn asked(&self) -> Vec<(i64, EntityId)> {
        self.asked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

/// How I feel, in words: the one part of my needs that has bands rather than numbers.
fn felt(seen: &Observation<Value>) -> String {
    let me = seen.entity(seen.observer());
    me.into_iter()
        .flat_map(|me| me.components())
        .filter_map(|record| record.payload().get("felt"))
        .map(Value::to_string)
        .collect()
}

/// Which shops say they are open: a sign the whole town sees turn at one instant, with no fact.
fn signs(seen: &Observation<Value>) -> Vec<bool> {
    let me = seen.entity(seen.observer());
    me.into_iter()
        .flat_map(|me| me.components())
        .filter(|record| record.component_type().as_str() == "shop-stock")
        .filter_map(|record| record.payload()["shops"].as_array())
        .flatten()
        .filter_map(|shop| shop["open"].as_bool())
        .collect()
}

impl SeatModel for Restless {
    fn id(&self) -> &ModelId {
        &self.id
    }

    fn decide(&self, consult: &Consult<'_>) -> Option<ActionRequest> {
        let seen = consult.observation;
        let me = seen.observer();
        {
            let mut asked = self.asked.lock().expect("no consult panicked before");
            asked.push((seen.at().seconds(), me));
            assert!(self.dies_at != Some(asked.len()), "the process dies here");
        }
        let walking = seen
            .entity(me)?
            .components()
            .iter()
            .any(|record| *record.component_type() == Walking::COMPONENT_TYPE);
        let offered = seen
            .affordances()
            .iter()
            .any(|offer| *offer.action_type() == WalkTo::ACTION_TYPE && offer.is_available());
        if walking || !offered {
            return None;
        }
        let here = seen.self_location()?.place();
        let doors: Vec<_> = seen
            .entity(here.entity_id())?
            .components()
            .iter()
            .filter(|record| *record.component_type() == Passages::COMPONENT_TYPE)
            .filter_map(|record| serde_json::from_value::<Passages>(record.payload().clone()).ok())
            .flat_map(|passages| passages.iter().map(|door| door.to()).collect::<Vec<_>>())
            .collect();
        let mut present: Vec<_> = seen
            .entities()
            .iter()
            .filter(|entity| entity.entity_type() == mineworld_contracts::EntityType::Person)
            .map(|entity| entity.id())
            .collect();
        present.sort_unstable();
        let mut view = DefaultHasher::new();
        (me, here, felt(seen), signs(seen), present).hash(&mut view);
        let view = view.finish();
        // Three views in four keep a person where they are.
        let door = doors.get(usize::try_from(view / 4).ok()? % doors.len().max(1))?;
        let to = WalkTo::new(Destination::Place(Location::in_place(*door)));
        view.is_multiple_of(4).then(|| {
            let mut walked = self.walked.lock().expect("no consult panicked before");
            walked.push((seen.at().seconds(), me));
            drop(walked);
            let payload = serde_json::to_vec(&to).expect("a walk encodes");
            ActionRequest::new(me, ActionRecord::new::<WalkTo>(payload))
        })
    }

    fn lines_counted(&self) -> usize {
        0
    }

    fn in_a_world(&self, _: SimDuration, _: &Takes<'_>) -> Option<Arc<dyn SeatModel>> {
        None
    }

    fn busiest_draw(&self) -> PerHour {
        PerHour::ZERO
    }

    fn addressed(&self, _observer: EntityId, _fact: &EventEnvelope) -> Option<WorldTime> {
        None
    }

    fn occasions(&self) -> Occasions {
        Occasions::Perceived
    }

    fn lattice(&self) -> Lattice {
        Lattice::Off
    }
}

/// Drives Market Town in `save` with `model` in every seat to `until` seconds after its genesis, resuming it
/// when it exists; the occasion lines.
fn driven(
    save: &Path,
    model: &Arc<Restless>,
    cadence: (i64, Lattice),
    until: i64,
) -> Result<Vec<String>, String> {
    let pack = WorldPack::read_with(Path::new(MARKET), &PackRoots::default())
        .map_err(|error| error.to_string())?;
    let seats: Vec<_> = pack.seats().iter().cloned().collect();
    let models: Vec<_> = seats
        .iter()
        .map(|_| Some(Arc::clone(model) as Arc<dyn SeatModel>))
        .collect();
    run_to(
        save,
        &pack,
        &models,
        pack.occasion_providers(),
        cadence,
        until,
    )
}

/// Runs `pack` in `save` to `until` seconds after its genesis with these models, in roster order, and this
/// channel, resuming the save when it exists; the occasion lines.
pub(super) fn run_to(
    save: &Path,
    pack: &WorldPack,
    models: &[Option<Arc<dyn SeatModel>>],
    providers: Vec<Box<dyn OccasionProvider>>,
    (pace, lattice): (i64, Lattice),
    until: i64,
) -> Result<Vec<String>, String> {
    let seats: Vec<_> = pack.seats().iter().cloned().collect();
    let mut schedules: Vec<Option<SeatSchedule>> = seats.iter().map(|_| None).collect();
    let mut begun = Begun::new(pack, Some(save))?;
    let observers = resolve_seats(&begun, &seats)?;
    let mut tally = Tally::new(&begun.began);
    let pace = SimDuration::from_seconds(pace);
    let genesis = begun.genesis;
    let mut schedule = ConsultSchedule {
        seats: &seats,
        observers: &observers,
        models,
        external: &[],
        genesis,
        end: genesis + until,
        days: 0,
        seed: Seed::new(1),
        pace,
        round: pace,
        start: (genesis, 0),
    };
    let beginning = Beginning {
        save: Some(save),
        lockstep: false,
        restep_head: false,
        lattice: Some(lattice),
        pack,
        providers,
    };
    schedule.begin(&mut begun, &schedules, beginning)?;
    let mut going = Going {
        begun: &mut begun,
        tally: &mut tally,
        schedules: &mut schedules,
        next_day: 1,
    };
    schedule.run(&mut going, &mut None)?;
    begun.advance_to(WorldTime::from_seconds(genesis + until))?;
    Ok(begun.occasions.lines(pace).map(|(_, line)| line).collect())
}

/// Every fact of a save, as stored.
pub(super) fn log(save: &Path) -> Vec<Vec<u8>> {
    let backend = SqliteBackend::open(save, Durability::ProcessCrash).expect("opens");
    backend
        .facts_after(None)
        .expect("reads")
        .map(|fact| fact.expect("reads").bytes)
        .collect()
}

pub(super) fn facts(log: &[Vec<u8>]) -> Vec<EventEnvelope> {
    log.iter()
        .map(|bytes| format::decode(bytes, "fact").expect("decodes"))
        .collect()
}

/// Fails with the first fact that differs, not with two megabytes of bytes.
pub(super) fn assert_same(log: &[Vec<u8>], of: &[Vec<u8>], what: &str) {
    let differs = log.iter().zip(of).position(|(one, other)| one != other);
    if let Some(at) = differs {
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        panic!(
            "{what}: fact {at} is {} and not {}",
            text(&log[at]),
            text(&of[at])
        );
    }
    assert_eq!(log.len(), of.len(), "{what}: how many facts");
}

pub(super) fn scratch(name: &str) -> Scratch {
    Scratch::absent(&std::env::temp_dir().to_string_lossy(), name)
}

/// The count after `name` in a line of the report, summed over the seats.
pub(super) fn count(lines: &[String], name: &str) -> u64 {
    lines
        .iter()
        .map(|line| {
            let counts = line.rsplit(": ").next().unwrap_or(line);
            let mut words = counts.split(' ').skip_while(|word| *word != name).skip(1);
            words
                .next()
                .and_then(|count| count.parse::<u64>().ok())
                .unwrap_or(0)
        })
        .sum()
}

/// T-8: with the lattice off, a seat is consulted at its first instant, one second after each fact it perceived,
/// and where the channel says something changes — and nowhere else.
#[test]
fn a_seat_is_consulted_one_second_after_each_fact_it_perceives() {
    let save = scratch("occasions-told");
    let model = Restless::new(None);
    let lines = driven(&save, &model, (900, Lattice::Off), DAYTIME).expect("runs");
    let facts = facts(&log(&save));
    let genesis = facts[0].at().seconds();
    // What was so before anybody was consulted told nobody anything.
    let began = SqliteBackend::open(&save, Durability::ProcessCrash)
        .and_then(|backend| backend.facts_of(WorldRevision::GENESIS))
        .expect("reads")
        .len();
    let began = Some(facts[began - 1].id());
    let asked = model.asked();
    let mut sorted = asked.clone();
    sorted.dedup();
    assert_eq!(sorted, asked, "occasions at one instant are one consult");
    let mut people: Vec<_> = asked.iter().map(|(_, who)| *who).collect();
    people.sort_unstable();
    people.dedup();
    assert_eq!(people.len(), SEATS);
    let mut unexplained = 0;
    for who in people {
        let mine: Vec<i64> = asked
            .iter()
            .filter(|(_, it)| *it == who)
            .map(|(at, _)| *at)
            .collect();
        let mut owed: Vec<i64> = perceived_by(&facts, who, began)
            .map(|fact| fact.at().seconds() + 1)
            .filter(|at| *at < genesis + DAYTIME)
            .collect();
        owed.dedup();
        for at in &owed {
            assert!(mine.contains(at), "{who:?} is not consulted at {at}");
        }
        unexplained += mine
            .iter()
            .filter(|at| owed.binary_search(at).is_err())
            .count();
    }
    assert!(
        lines
            .iter()
            .all(|line| line.starts_with("restless lattice off: lattice 0 told ")),
        "each line names what drives the seat and its lattice: {lines:?}"
    );
    let seats = u64::try_from(SEATS).expect("fits");
    assert!(count(&lines, "changed") > seats, "{lines:?}");
    assert_eq!(count(&lines, "first"), seats);
    assert_eq!(count(&lines, "lattice"), 0);
    assert_eq!(
        count(&lines, "refused"),
        0,
        "the model asks only for what is offered: {lines:?}"
    );
    // Whatever no fact explains is a first consult or a change with time alone.
    let others = count(&lines, "changed") + seats;
    assert!(
        u64::try_from(unexplained).expect("fits") <= others,
        "{unexplained} of at most {others}"
    );
}

/// T-10, I-MT2-4: the town is the same, to the byte, whatever the cadence. At 60 s every walker's strides land on
/// lattice instants, so without the perception latency this could not hold; the report shows it was needed.
#[test]
fn the_facts_do_not_depend_on_the_cadence() {
    let off = scratch("occasions-off");
    driven(&off, &Restless::new(None), (900, Lattice::Off), DAYTIME).expect("runs");
    let off = log(&off);
    assert!(off.len() > 500, "the town is busy: {} facts", off.len());
    for pace in [60, 300, 900] {
        let save = scratch(&format!("occasions-{pace}"));
        let lines =
            driven(&save, &Restless::new(None), (pace, Lattice::On), DAYTIME).expect("runs");
        assert_same(&log(&save), &off, &format!("lattice {pace}"));
        assert!(count(&lines, "lattice") > 0, "{lines:?}");
        if pace == 60 {
            assert!(count(&lines, "deferred") > 0, "{lines:?}");
        }
    }
}

/// T-2, I-MT2-6: killed at a consult — mid-walk, between two seats of one instant, on a deferred one's instant —
/// or stopped at an instant, and resumed, the town is the one never interrupted.
#[test]
fn a_resumed_run_is_the_uninterrupted_one() {
    // How many consults the uninterrupted run has under each cadence; its facts are the same under both.
    let cadences = [(60, Lattice::On), (900, Lattice::Off)];
    let uninterrupted = cadences.map(|cadence| {
        let save = scratch(&format!("occasions-whole-{}", cadence.0));
        let model = Restless::new(None);
        driven(&save, &model, cadence, SPAN).expect("runs");
        (cadence, model.asked().len(), log(&save))
    });
    let whole = &uninterrupted[0].2;
    for (cadence, consults, log_of) in &uninterrupted {
        assert_same(log_of, whole, &format!("uninterrupted at {cadence:?}"));
        for at in [
            1,
            2,
            12,
            13,
            41,
            42,
            consults / 3,
            consults / 2,
            consults - 5,
        ] {
            let save = scratch(&format!("occasions-killed-{}-{at}", cadence.0));
            let dying = Restless::new(Some(at));
            let died = std::panic::catch_unwind(|| driven(&save, &dying, *cadence, SPAN));
            assert!(died.is_err(), "it lived past consult {at}");
            driven(&save, &Restless::new(None), *cadence, SPAN).expect("resumes");
            let what = format!("{cadence:?}, killed at consult {at}");
            assert_same(&log(&save), whole, &what);
        }
    }
    for stop in [1, 5, 60, 61, 3_600, 3 * 3_600 + 7] {
        let save = scratch(&format!("occasions-stopped-{stop}"));
        let quiet = (900, Lattice::Off);
        driven(&save, &Restless::new(None), quiet, stop).expect("runs");
        driven(&save, &Restless::new(None), quiet, SPAN).expect("resumes");
        assert_same(&log(&save), whole, &format!("stopped at {stop}"));
    }
}

/// T-2, mutant M-9: two seats act at one instant only the channel named — a shop's sign turned — and the process
/// dies between them. The first one's request is saved; the second's consult is owed by nothing in the save, and
/// the resumed run must find it again by asking the channel.
#[test]
fn a_run_killed_between_two_seats_of_one_channel_instant_consults_the_second() {
    let quiet = (900, Lattice::Off);
    let save = scratch("occasions-shared-whole");
    let model = Restless::new(None);
    driven(&save, &model, quiet, DAYTIME).expect("runs");
    let whole = log(&save);
    let told: std::collections::BTreeSet<i64> = facts(&whole)
        .iter()
        .map(|fact| fact.at().seconds() + 1)
        .collect();
    let genesis = facts(&whole)[0].at().seconds();
    let walked = model.walked.lock().expect("lives").clone();
    let shared: Vec<(i64, EntityId)> = walked
        .windows(2)
        .filter(|pair| pair[0].0 == pair[1].0 && pair[0].0 > genesis + 60)
        .map(|pair| pair[1])
        .filter(|(at, _)| !told.contains(at))
        .collect();
    assert!(!shared.is_empty(), "nobody shares an instant: {walked:?}");
    let asked = model.asked();
    for second in shared.iter().take(3) {
        let consult = 1 + asked.iter().position(|it| it == second).expect("asked");
        let save = scratch(&format!("occasions-shared-{consult}"));
        let dying = Restless::new(Some(consult));
        let died = std::panic::catch_unwind(|| driven(&save, &dying, quiet, DAYTIME));
        assert!(died.is_err(), "it lived past consult {consult}");
        driven(&save, &Restless::new(None), quiet, DAYTIME).expect("resumes");
        let what = format!("killed before {second:?}, consult {consult}");
        assert_same(&log(&save), &whole, &what);
    }
}

/// A model that says something whenever it may, so that everybody waits for lines to end.
struct Talker {
    id: ModelId,
    said: Mutex<Vec<(i64, usize)>>,
    asked: Mutex<usize>,
    dies_at: Option<usize>,
}

impl Talker {
    fn new(dies_at: Option<usize>) -> Arc<Self> {
        Arc::new(Self {
            id: ModelId::new("talker").expect("an id"),
            said: Mutex::new(Vec::new()),
            asked: Mutex::new(0),
            dies_at,
        })
    }
}

impl SeatModel for Talker {
    fn id(&self) -> &ModelId {
        &self.id
    }

    fn decide(&self, consult: &Consult<'_>) -> Option<ActionRequest> {
        let seen = consult.observation;
        let nth = {
            let mut asked = self.asked.lock().expect("no consult panicked before");
            *asked += 1;
            *asked
        };
        assert!(self.dies_at != Some(nth), "the process dies here");
        let to = seen
            .affordances()
            .iter()
            .filter(|offer| *offer.action_type() == Talk::ACTION_TYPE && offer.is_available())
            .find_map(|offer| offer.target())?;
        let mut said = self.said.lock().expect("no consult panicked before");
        said.push((seen.at().seconds(), nth));
        let line =
            Utterance::new("Good morning to you, and to everybody at home.").expect("a line");
        let payload = serde_json::to_vec(&Talk::new(line)).expect("a line encodes");
        let record = ActionRecord::new::<Talk>(payload);
        Some(ActionRequest::new(seen.observer(), record).with_target(to))
    }

    fn lines_counted(&self) -> usize {
        0
    }

    fn in_a_world(&self, _: SimDuration, _: &Takes<'_>) -> Option<Arc<dyn SeatModel>> {
        None
    }

    fn busiest_draw(&self) -> PerHour {
        PerHour::ZERO
    }

    fn addressed(&self, _observer: EntityId, _fact: &EventEnvelope) -> Option<WorldTime> {
        None
    }

    fn occasions(&self) -> Occasions {
        Occasions::Perceived
    }

    fn lattice(&self) -> Lattice {
        Lattice::Off
    }
}

/// T-2, F-MT2-39: a line's end takes away who was speaking and states no fact. A process that dies at that very
/// instant leaves a save in which nothing shows that anything was due then, and the resumed run must still make
/// the consult: it asks the world as it stood a second before.
#[test]
fn a_run_killed_as_a_line_ends_still_consults_who_was_waiting() {
    const MINUTES: i64 = 5 * 60;
    let talk = |save: &Path, model: &Arc<Talker>| {
        let pack = WorldPack::read_with(Path::new(MARKET), &PackRoots::default()).expect("reads");
        let models: Vec<_> = (0..SEATS)
            .map(|_| Some(Arc::clone(model) as Arc<dyn SeatModel>))
            .collect();
        let quiet = (900, Lattice::Off);
        run_to(
            save,
            &pack,
            &models,
            pack.occasion_providers(),
            quiet,
            MINUTES,
        )
    };
    let save = scratch("occasions-lines-whole");
    let model = Talker::new(None);
    talk(&save, &model).expect("runs");
    let whole = log(&save);
    let told: std::collections::BTreeSet<i64> = facts(&whole)
        .iter()
        .map(|fact| fact.at().seconds() + 1)
        .collect();
    let genesis = facts(&whole)[0].at().seconds();
    let said = model.said.lock().expect("lives").clone();
    let at_an_end: Vec<usize> = said
        .iter()
        .filter(|(at, _)| *at > genesis + 60 && !told.contains(at))
        .map(|(_, nth)| *nth)
        .collect();
    assert!(at_an_end.len() > 10, "lines answer lines' ends: {said:?}");
    for nth in at_an_end.iter().step_by(at_an_end.len() / 5) {
        let save = scratch(&format!("occasions-lines-{nth}"));
        let dying = Talker::new(Some(*nth));
        let died = std::panic::catch_unwind(|| talk(&save, &dying));
        assert!(died.is_err(), "it lived past consult {nth}");
        talk(&save, &Talker::new(None)).expect("resumes");
        assert_same(&log(&save), &whole, &format!("killed at consult {nth}"));
    }
}
