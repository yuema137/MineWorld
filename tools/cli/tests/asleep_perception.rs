//! What a sleeper learns, through the real binary (`docs/decisions/ARC-408.md`; `pr-asleep-perception.md` T1, T5, T9),
//! in `tests/worlds/sleep-home`, a world of the tests with its own people, homes and instants: no bundled one.
//!
//! ```text
//! three nights   everybody's `mineworld perceived` equals a second derivation from the log, which reads each fact's
//!                audience literally and closes a person's senses from their `alarm-set` to their `woke`; and it holds
//!                back what the rule before would have told them
//! resumed        the state read off the world that the save resumes into equals the one folded from its facts, while
//!                somebody sleeps
//! old save       one from before the rule prints what it printed: a sleep in it says nothing of closed senses
//! ```
//!
//! The oracle shares no code with `audience.rs` or `sleep`: it reads the wire of the facts.

mod headless;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use headless::{Tables, fresh, mineworld, stderr, stdout};
use mineworld_contracts::{EntityId, EventEnvelope, PlaceId, Visibility, WorldTime};
use mineworld_persistence::{Durability, PersistentWorld, SqliteBackend, format};
use mineworld_presence::Presence;
use mineworld_presence::audience::Whereabouts;
use mineworld_worldpack::WorldPack;
use serde_json::Value;

const WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/sleep-home");
const PEOPLE: [&str; 3] = ["ann", "ben", "cy"];
/// A save of a bundled world from before the rule, with people asleep in it.
const OLD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/visitor-in-flats/market-town"
);
const OLD_WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");

fn run(save: &Path, days: &str) {
    let save = save.to_str().expect("a path");
    let output = mineworld(&[
        "run",
        WORLD,
        "--headless",
        "--seed",
        "7",
        "--days",
        days,
        "--save",
        save,
    ]);
    assert!(output.status.success(), "run failed: {}", stderr(&output));
}

fn facts_of(save: &Path) -> Vec<EventEnvelope> {
    Tables::read(save)
        .facts
        .iter()
        .map(|(_, bytes)| format::decode(bytes, "fact").expect("a fact"))
        .collect()
}

fn ids(world: &str) -> BTreeMap<String, EntityId> {
    WorldPack::read(world)
        .expect("reads")
        .load(WorldTime::EPOCH)
        .expect("loads")
        .ids()
        .iter()
        .map(|(key, id)| (key.as_str().to_owned(), *id))
        .collect()
}

/// `mineworld perceived` for `person`: the ids of the facts it prints.
fn perceived(world: &str, save: &Path, person: &str) -> Vec<u64> {
    let save = save.to_str().expect("a path");
    let output = mineworld(&["perceived", world, "--save", save, "--person", person]);
    assert!(output.status.success(), "{}", stderr(&output));
    stdout(&output)
        .lines()
        .map(|line| {
            line.split(' ')
                .next()
                .and_then(|id| id.parse().ok())
                .unwrap_or_else(|| panic!("a line beginning with an event id: {line}"))
        })
        .collect()
}

fn body(fact: &EventEnvelope) -> Value {
    serde_json::from_slice(fact.payload().payload()).unwrap_or(Value::Null)
}

/// Which facts `person` learned, from the audience of each read literally, and which the rule of before would have told
/// them besides.
fn learned(log: &[EventEnvelope], person: EntityId) -> (Vec<u64>, BTreeMap<u64, String>) {
    let me = serde_json::to_value(person).expect("an id");
    let mine = |body: &Value| body["person"]["entity"] == me;
    let mut here: Option<PlaceId> = None;
    let mut closed = false;
    let mut told = Vec::new();
    let mut held_back = BTreeMap::new();
    for fact in log {
        let kind = fact.event_type().as_str();
        let said = body(fact);
        match kind {
            "arrived" if mine(&said) => {
                here = serde_json::from_value(said["location"]["place"].clone()).ok();
                assert!(here.is_some(), "{said}");
            }
            "alarm-set" if mine(&said) => closed = said["senses_closed"] == true,
            "woke" if mine(&said) => closed = false,
            _ => {}
        }
        let named = fact.subjects().contains(&person) || fact.participants().contains(&person);
        let (before, now) = match fact.visibility() {
            Visibility::Public => (true, named || !closed),
            Visibility::Participants => {
                let part = fact.participants().contains(&person);
                (part, part)
            }
            Visibility::Entities(set) => (set.contains(&person), set.contains(&person)),
            Visibility::Place(place) => {
                let present = here == Some(*place);
                (named || present, named || (present && !closed))
            }
            Visibility::SystemInternal => (false, false),
        };
        if now {
            told.push(fact.id().raw());
        } else if before {
            held_back.insert(fact.id().raw(), kind.to_owned());
        }
    }
    (told, held_back)
}

#[test]
fn a_sleeper_is_told_only_what_names_them_and_every_reader_agrees() {
    let save = fresh("asleep-perception");
    run(&save, "3");
    let facts = facts_of(&save);
    let ids = ids(WORLD);

    let mut held_back = BTreeSet::new();
    for person in PEOPLE {
        let (told, kept) = learned(&facts, ids[person]);
        assert_eq!(perceived(WORLD, &save, person), told, "{person}");
        held_back.extend(kept.into_values());
    }
    assert!(
        held_back.contains("arrived") && held_back.contains("woke"),
        "comings and goings, and other people's waking, went on beside sleepers: {held_back:?}"
    );

    // A live server seeds its state from the world a save resumes into. Stopped at 21:00 and later, with
    // somebody asleep at some of the instants, both readings give one state.
    let composed = WorldPack::read(WORLD)
        .expect("reads")
        .compose()
        .expect("composes");
    let backend = SqliteBackend::open(&save, Durability::ProcessCrash).expect("opens");
    let (mut world, _) =
        PersistentWorld::resume(Box::new(backend), composed.world).expect("the save resumes");
    let mut fold = Whereabouts::new();
    for fact in &facts {
        fold.apply(fact);
    }
    let people: Vec<EntityId> = world
        .world()
        .read()
        .components::<Presence>()
        .map(|(person, _)| person)
        .collect();
    let mut asleep = usize::from(people.iter().any(|person| !fold.senses_open(*person)));
    assert_eq!(fold, Whereabouts::from_world(&world.world().read()));
    for hour in 1..=48 {
        let at = WorldTime::from_seconds(world.world().now().seconds() + 3_600);
        for fact in world.advance_to(at).expect("advances").events() {
            fold.apply(fact);
        }
        assert_eq!(
            fold,
            Whereabouts::from_world(&world.world().read()),
            "hour {hour}"
        );
        asleep += usize::from(people.iter().any(|person| !fold.senses_open(*person)));
    }
    assert!(asleep > 0, "somebody slept at an instant that was compared");
}

/// A sleep recorded before the rule carries no word of closed senses, and its sleeper learned what was around them: the
/// offline reader still says so, whatever this build's default is.
#[test]
fn a_save_from_before_the_rule_prints_what_it_printed() {
    let save = fresh("asleep-perception-old");
    std::fs::create_dir_all(&save).expect("a directory");
    std::fs::copy(
        Path::new(OLD).join("world.sqlite"),
        save.join("world.sqlite"),
    )
    .expect("copied");
    let facts = facts_of(&save);
    let slept: BTreeSet<String> = facts
        .iter()
        .filter(|fact| fact.event_type().as_str() == "alarm-set")
        .map(|fact| body(fact)["person"]["entity"].to_string())
        .collect();
    let beside: BTreeMap<String, EntityId> = ids(OLD_WORLD)
        .into_iter()
        .filter(|(_, id)| slept.contains(&serde_json::to_string(id).expect("an id")))
        .collect();
    assert!(beside.len() >= 2, "people sleep in it: {beside:?}");
    for (key, id) in beside {
        let (told, held_back) = learned(&facts, id);
        assert!(held_back.is_empty(), "{key}: nothing is held back");
        assert_eq!(perceived(OLD_WORLD, &save, &key), told, "{key}");
    }
}
