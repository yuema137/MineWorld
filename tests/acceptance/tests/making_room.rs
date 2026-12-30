//! A world of its own states how long its walkers wait for room and how often in a row (`ARC-427`), read off the disk
//! and walked in, with the packs a server runs. So it does how fast their own steps may carry them (`ARC-431`).
//!
//! ```text
//! Fjellstua   one room, 9 × 6 m. Gudrun walks at 600 mm/s from her `gait:`, everybody else at the world's 900.
//!             A walker waits 2 s for room and gives up after 12 waits in a row; the packs' defaults are 1 and 20.
//!             Nobody's own steps go faster than 1.5 times their walk, for 2 s at once; the defaults are 2.25 and 4
//! ```

use std::path::PathBuf;

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, EntityId, EntityKey, EntityType,
    Event, EventEnvelope, LocalPosition, Location, Millimetres, PlaceId, Rejection, WorldTime,
};
use mineworld_kernel::World;
use mineworld_movement::{Destination, Ended, Move, WalkEnded, WalkTo};
use mineworld_persistence::{Creation, Durability, PersistentWorld, SqliteBackend, verify};
use mineworld_presence::{Arrived, Presence, StoppedShort};
use mineworld_worldpack::{PackError, WorldPack};
use serde::Serialize;
use serde::de::DeserializeOwned;

struct Fjellstua {
    root: PathBuf,
    _guard: mineworld_test_support::Scratch,
}

const WAITS: &str = "make_room_wait_s: 2\n";
const WALKS: &str =
    "walking_speed_mm_s: 900\nwaits_max: 12\nfastest_to_walking_permille: 1500\nreach_seconds: 2\n";

impl Fjellstua {
    fn new(id: &str) -> Self {
        let guard = mineworld_test_support::scratch!(empty id);
        let world = Self {
            root: guard.path().to_path_buf(),
            _guard: guard,
        };
        world.write(
            "world.yaml",
            &format!(
                "world:\n  id: {id}\n  name: Fjellstua\nsystems:\n  - presence\n  - movement\n  - bodies\n\
                 places:\n  - stua\npopulation:\n  - gudrun\n  - halvor\n  - ingrid\nconfigure:\n  - movement\n  - bodies\n"
            ),
        );
        world.write(
            "places/stua.yaml",
            "tags: [stua]\nbody:\n  floor: { min: { x: 0, y: 0 }, max: { x: 9000, y: 6000 } }\n",
        );
        world.person("gudrun", (1_000, 3_000), "gait: { speed_mm_s: 600 }\n");
        world.person("halvor", (4_000, 3_000), "");
        world.person("ingrid", (1_000, 5_000), "");
        world.write("configure/bodies.yaml", WAITS);
        world.write("configure/movement.yaml", WALKS);
        world
    }

    fn person(&self, who: &str, (x, y): (i32, i32), more: &str) {
        self.write(
            &format!("people/{who}.yaml"),
            &format!(
                "tags: [guest]\nlocation:\n  place: stua\n  position: {{ x: {x}, y: {y} }}\n{more}"
            ),
        );
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.root.join(relative);
        std::fs::create_dir_all(path.parent().expect("a directory")).expect("writable");
        std::fs::write(path, contents).expect("a writable scratch file");
    }

    fn begin(&self) -> Begun {
        let pack = WorldPack::read(&self.root).expect("Fjellstua reads");
        let mut assembled = pack.assemble().expect("assembles");
        assembled
            .world
            .genesis(WorldTime::from_seconds(0), assembled.facts)
            .expect("begins");
        let id = |key: &str| assembled.ids[&EntityKey::new(key).expect("a key")];
        Begun {
            stua: PlaceId::new(id("stua"), EntityType::Place).expect("a place"),
            gudrun: id("gudrun"),
            halvor: id("halvor"),
            ingrid: id("ingrid"),
            tun: assembled
                .ids
                .get(&EntityKey::new("tun").expect("a key"))
                .copied(),
            world: assembled.world,
            requests: 0,
        }
    }
}

struct Begun {
    world: World,
    stua: PlaceId,
    gudrun: EntityId,
    halvor: EntityId,
    ingrid: EntityId,
    /// Outside the door, in the scene that has one.
    tun: Option<EntityId>,
    requests: u64,
}

fn read<E: Event + DeserializeOwned>(event: &EventEnvelope) -> Option<E> {
    let bytes = event.payload().payload_for::<E>().ok()?;
    Some(serde_json::from_slice(bytes).expect("the owner's encoding"))
}

impl Begun {
    fn at(&self, x: i32, y: i32) -> Location {
        Location::in_place(self.stua).with_local(LocalPosition::new(
            Millimetres::new(x),
            Millimetres::new(y),
            Millimetres::ZERO,
        ))
    }

    fn ask<A: Action + Serialize>(&mut self, who: EntityId, action: &A) {
        let answered = self.answer(who, action);
        assert!(
            matches!(answered, ActionResult::Accepted { .. }),
            "{answered:?}"
        );
    }

    /// The code of the System that refuses `action`.
    fn refused<A: Action + Serialize>(&mut self, who: EntityId, action: &A) -> String {
        match self.answer(who, action) {
            ActionResult::Rejected(Rejection::System { code, .. }) => code.as_str().to_owned(),
            other => panic!("not refused by a System: {other:?}"),
        }
    }

    fn answer<A: Action + Serialize>(&mut self, who: EntityId, action: &A) -> ActionResult {
        self.requests += 1;
        let payload = serde_json::to_vec(action).expect("encodes");
        let now = self.world.now();
        let intent = ActionIntent::new(
            ActionId::from_raw(self.requests),
            who,
            ActionRecord::new::<A>(payload),
            now,
        );
        let answered = self.world.dispatch(&intent, now).expect("answers");
        answered.result().clone()
    }

    fn walk(&mut self, who: EntityId, to: Location) {
        self.ask(who, &WalkTo::new(Destination::Place(to)));
    }

    fn second(&mut self) -> Vec<EventEnvelope> {
        let next = WorldTime::from_seconds(self.world.now().seconds() + 1);
        self.world.advance_to(next).expect("goes on").into_events()
    }

    fn point(&self, who: EntityId) -> (i32, i32) {
        let presence = self.world.components().get::<Presence>(who);
        let local = presence
            .and_then(|at| at.location().local())
            .expect("stands somewhere");
        (local.x().value(), local.y().value())
    }
}

/// Whether `events` hold a walk of `who` that ended, and how.
fn ended(events: &[EventEnvelope], who: EntityId) -> Option<Ended> {
    events
        .iter()
        .filter_map(read::<WalkEnded>)
        .find(|ended| ended.person().entity_id() == who)
        .map(|ended| ended.outcome())
}

fn stopped(events: &[EventEnvelope], who: EntityId) -> Option<StoppedShort> {
    events
        .iter()
        .filter_map(read::<StoppedShort>)
        .find(|stopped| stopped.person().entity_id() == who)
}

/// Halvor stands in Gudrun's way. She stands for the two seconds this world states, then walks on past him.
#[test]
fn a_walker_waits_as_long_as_the_world_says() {
    let mut world = Fjellstua::new("fjellstua-waits").begin();
    let (gudrun, halvor, to) = (world.gudrun, world.halvor, world.at(8_000, 3_000));
    world.walk(gudrun, to);
    let mut stood = Vec::new();
    let mut went = false;
    for _ in 0..40 {
        let (before, theirs) = (world.point(gudrun), world.point(halvor));
        let events = world.second();
        let stands = world.point(gudrun) == before;
        if world.point(halvor) != theirs {
            let aside = events
                .iter()
                .filter_map(read::<Arrived>)
                .any(|arrived| arrived.person().entity_id() == halvor);
            assert!(aside, "Halvor makes room in one step");
            let until = stopped(&events, gudrun).and_then(|stopped| stopped.waits_until());
            let now = world.world.now().seconds();
            assert_eq!(until.map(WorldTime::seconds), Some(now + 2));
            assert!(stood.is_empty(), "Halvor is asked once");
            stood.push(stands);
        } else if !stood.is_empty() && !went {
            went = !stands;
            stood.push(stands);
        }
        if let Some(ended) = ended(&events, gudrun) {
            assert_eq!(ended, Ended::Arrived);
            // She stands in the second in which he goes and in the next one, and walks in the third.
            assert_eq!(stood, [true, true, false]);
            return;
        }
    }
    panic!("Gudrun never arrives: {:?}", world.point(gudrun));
}

/// Halvor, steered step by step, steps back in front of Gudrun every second. She never gets by, and gives up after the
/// twelve waits this world states.
#[test]
fn a_walk_that_never_gets_by_ends_after_as_many_waits_as_the_world_says() {
    let mut world = Fjellstua::new("fjellstua-gives-up").begin();
    let (gudrun, halvor, to) = (world.gudrun, world.halvor, world.at(8_000, 3_000));
    world.walk(gudrun, to);
    let mut waits = 0;
    for _ in 0..60 {
        let (x, _) = world.point(gudrun);
        if waits > 0 {
            let back = world.at(x + 700, 3_000);
            world.ask(halvor, &Move::new(back));
        }
        let events = world.second();
        if let Some(ended) = ended(&events, gudrun) {
            assert_eq!(ended, Ended::Stalled);
            assert_eq!(waits, 12);
            return;
        }
        if stopped(&events, gudrun).is_some_and(|stopped| stopped.waits_until().is_some()) {
            waits += 1;
        } else {
            assert_eq!(waits, 0, "every second counts once she waits");
        }
    }
    panic!("Gudrun still walks after {waits} waits");
}

/// Every point Gudrun and Halvor stand at while she walks past him, saved after every second. With `cut`, the world is
/// closed after that many seconds and opened again. Beside it, the seconds in which she waits.
fn saved(name: &str, cut: Option<usize>) -> (Vec<[(i32, i32); 2]>, Vec<usize>) {
    let room = Fjellstua::new(name);
    let pack = WorldPack::read(&room.root).expect("reads");
    let assembled = pack.assemble().expect("assembles");
    let id = |key: &str| assembled.ids[&EntityKey::new(key).expect("a key")];
    let (gudrun, halvor) = (id("gudrun"), id("halvor"));
    let stua = PlaceId::new(id("stua"), EntityType::Place).expect("a place");
    let at = |x: i32| {
        let point = LocalPosition::new(
            Millimetres::new(x),
            Millimetres::new(3_000),
            Millimetres::ZERO,
        );
        Location::in_place(stua).with_local(point)
    };
    let file = room.root.join("save");
    let start = WorldTime::from_seconds(0);
    let creation = Creation {
        instance: 427,
        pack: name.to_owned(),
        at: start,
        facts: assembled.facts,
    };
    let backend = SqliteBackend::create(&file, Durability::ProcessCrash).expect("creates");
    let (mut world, _) =
        PersistentWorld::create(Box::new(backend), assembled.world, creation).expect("begins");
    let walk = serde_json::to_vec(&WalkTo::new(Destination::Place(at(8_000)))).expect("encodes");
    let intent = ActionIntent::new(
        ActionId::from_raw(1),
        gudrun,
        ActionRecord::new::<WalkTo>(walk),
        start,
    );
    let _ = world.dispatch(&intent, start).expect("answers");
    let open = || Box::new(SqliteBackend::open(&file, Durability::ProcessCrash).expect("opens"));
    let (mut trail, mut waits) = (Vec::new(), Vec::new());
    for second in 0..18 {
        // The state itself is saved, so that a world opened again reads it and does not work it out from the facts.
        let _ = world.checkpoint().expect("saves");
        if cut == Some(second) {
            drop(world);
            let composed = pack.compose().expect("composes").world;
            world = PersistentWorld::resume(open(), composed)
                .expect("opens again")
                .0;
        }
        let next = WorldTime::from_seconds(i64::try_from(second).expect("small") + 1);
        let moved = world.advance_to(next).expect("goes on");
        if stopped(moved.events(), gudrun).is_some_and(|stopped| stopped.waits_until().is_some()) {
            waits.push(second);
        }
        trail.push([gudrun, halvor].map(|who| {
            let presence = world.world().components().get::<Presence>(who);
            let local = presence
                .and_then(|at| at.location().local())
                .expect("stands");
            (local.x().value(), local.y().value())
        }));
    }
    drop(world);
    let composed = pack.compose().expect("composes").world;
    let _ = verify(open().as_ref(), composed).expect("replays from the first fact");
    (trail, waits)
}

/// Closed and opened again before, while and after she waits for room: the same steps in the same seconds.
#[test]
fn a_world_closed_while_somebody_waits_goes_on_the_same() {
    let (expected, waits) = saved("fjellstua-whole", None);
    assert_eq!(waits.len(), 2, "located: she waits two seconds: {waits:?}");
    for cut in waits[0]..=waits[1] + 1 {
        assert_eq!(
            saved(&format!("fjellstua-cut-{cut}"), Some(cut)),
            (expected.clone(), waits.clone()),
            "closed after {cut} seconds"
        );
    }
}

/// Halvor stands at the only door and wants out, like Gudrun, who set off first. He makes room, and keeps out of the
/// doorway for the two seconds this world lets her wait, instead of walking back into it.
#[test]
fn whoever_made_room_at_the_door_lets_the_other_go_first() {
    let room = Fjellstua::new("fjellstua-door");
    room.write(
        "world.yaml",
        "world:\n  id: fjellstua-door\n  name: Fjellstua\nsystems:\n  - presence\n  - movement\n  - bodies\n\
         places:\n  - stua\n  - tun\npopulation:\n  - gudrun\n  - halvor\n  - ingrid\nconfigure:\n  - movement\n  - bodies\n",
    );
    room.write("places/tun.yaml", "tags: [tun]\n");
    room.write(
        "places/stua.yaml",
        "tags: [stua]\nbody:\n  floor: { min: { x: 0, y: 0 }, max: { x: 9000, y: 6000 } }\n\
         passages:\n  - to: tun\n    here: { x: 8000, y: 400 }\n    there: { x: 0, y: 0 }\n",
    );
    room.person("gudrun", (7_600, 1_300), "gait: { speed_mm_s: 600 }\n");
    room.person("halvor", (8_000, 400), "");
    let mut world = room.begin();
    let (gudrun, halvor) = (world.gudrun, world.halvor);
    let tun = PlaceId::new(world.tun.expect("there is a tun"), EntityType::Place).expect("a place");
    world.walk(gudrun, Location::in_place(tun));
    world.walk(halvor, Location::in_place(tun));
    let (mut order, mut asked) = (Vec::new(), 0);
    for _ in 0..40 {
        let events = world.second();
        for (name, who) in [("gudrun", gudrun), ("halvor", halvor)] {
            if let Some(ended) = ended(&events, who) {
                assert_eq!(ended, Ended::Arrived, "{name}");
                order.push(name);
            }
        }
        asked += usize::from(
            stopped(&events, gudrun).is_some_and(|stopped| stopped.waits_until().is_some()),
        );
        if order.len() == 2 {
            assert_eq!(order, ["gudrun", "halvor"]);
            assert!(
                (2..=4).contains(&asked),
                "she waits once, two seconds: {asked}"
            );
            return;
        }
    }
    panic!("only {order:?} are out after 40 seconds; Gudrun waited {asked}");
}

/// Ingrid, who has no gait of her own, walks at the world's 900 mm/s.
#[test]
fn the_same_file_still_states_the_speed() {
    let mut world = Fjellstua::new("fjellstua-speed").begin();
    let (ingrid, to) = (world.ingrid, world.at(8_000, 5_000));
    world.walk(ingrid, to);
    world.second();
    assert_eq!(world.point(ingrid), (1_900, 5_000));
}

/// Steered step by step, Ingrid gets 2 000 + 2 × 900 × 1.5 = 4 700 mm in one instant and 1 350 mm more a second later; Gudrun,
/// who walks at 600, gets 2 000 + 2 × 900 = 3 800 and 900. One millimetre more is refused, and they stand.
#[test]
fn own_steps_carry_somebody_as_far_as_this_world_says() {
    let mut world = Fjellstua::new("fjellstua-pace").begin();
    for (who, y, whole, second) in [
        (world.ingrid, 5_000, [2_000, 2_000, 700], 1_350),
        (world.gudrun, 3_000, [1_000, 1_000, 1_800], 900),
    ] {
        // Clear of Halvor, who stands at (4 000, 3 000).
        let mut x = 1_000;
        let y = if who == world.gudrun {
            let aside = world.at(1_000, 1_000);
            world.ask(who, &Move::new(aside));
            for _ in 0..5 {
                world.second();
            }
            1_000
        } else {
            y
        };
        for step in whole {
            x += step;
            let to = world.at(x, y);
            world.ask(who, &Move::new(to));
        }
        let beyond = world.at(x + 1, y);
        assert_eq!(world.refused(who, &Move::new(beyond)), "too-fast");
        assert_eq!(world.point(who), (x, y));
        world.second();
        let beyond = world.at(x + second + 1, y);
        assert_eq!(world.refused(who, &Move::new(beyond)), "too-fast");
        let to = world.at(x + second, y);
        world.ask(who, &Move::new(to));
        assert_eq!(world.point(who), (x + second, y));
    }
}

/// A value out of bounds is refused where it is written, with the bounds; so is a key nobody knows.
#[test]
fn a_value_out_of_bounds_is_refused_by_name() {
    for (file, text, says) in [
        ("configure/bodies.yaml", "make_room_wait_s: 6\n", "0 … 5"),
        (
            "configure/bodies.yaml",
            "make_room_wait_s: -1\n",
            "make_room_wait_s",
        ),
        (
            "configure/bodies.yaml",
            "make_room_wait: 1\n",
            "make_room_wait_s",
        ),
        ("configure/movement.yaml", "waits_max: 9\n", "10 … 600"),
        ("configure/movement.yaml", "waits_max: 601\n", "10 … 600"),
        (
            "configure/movement.yaml",
            "fastest_to_walking_permille: 900\n",
            "1000 … 10000",
        ),
        ("configure/movement.yaml", "reach_seconds: 61\n", "1 … 60"),
    ] {
        let world = Fjellstua::new("fjellstua-refused");
        world.write(file, text);
        match WorldPack::read(&world.root) {
            Err(PackError::Malformed { path, detail, .. }) => {
                println!("{text:?}: {detail}");
                assert_eq!(path, world.root.join(file));
                assert!(detail.contains("line 1"), "{detail}");
                assert!(detail.contains(says), "{text:?}: {detail}");
            }
            other => panic!("{text:?}: expected Malformed, got {other:?}"),
        }
    }
}
