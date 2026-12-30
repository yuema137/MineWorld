//! A world of its own states how much its walkers keep of what they came up against, and how far somebody has to move
//! before the way counts as open again (`ARC-432`), read off the disk with the packs a server runs.
//!
//! ```text
//! Skarvøy   a hall, 9 × 6 m, with doors to three small rooms of one guest each. Ragnhild walks at 700 mm/s from her `gait:`.
//!           The world keeps 2 barred ways and 1 cause of each, and 120 mm are a shift; the packs' defaults are 32, 8 and 50
//! ```

use std::path::PathBuf;

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, EntityId, EntityKey, EntityType,
    EventEnvelope, LocalPosition, Location, Millimetres, PlaceId, WorldTime,
};
use mineworld_movement::{Barred, Destination, Move, WalkEnded, WalkTo, WayCleared};
use mineworld_persistence::{Creation, Durability, PersistentWorld, SqliteBackend, verify};
use mineworld_presence::{Presence, StoppedShort};
use mineworld_worldpack::WorldPack;
use serde::Serialize;
use serde_json::Value;

const ROOMS: [(&str, &str, i32); 3] = [
    ("bod", "arne", 1_500),
    ("loft", "sigrid", 4_500),
    ("kott", "tormod", 7_500),
];

struct Skarvoy {
    root: PathBuf,
    _guard: mineworld_test_support::Scratch,
    pack: WorldPack,
}

fn write(root: &std::path::Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    std::fs::create_dir_all(path.parent().expect("a directory")).expect("writable");
    std::fs::write(path, contents).expect("a writable scratch file");
}

fn person(root: &std::path::Path, who: &str, place: &str, (x, y): (i32, i32), more: &str) {
    write(
        root,
        &format!("people/{who}.yaml"),
        &format!(
            "tags: [guest]\nlocation:\n  place: {place}\n  position: {{ x: {x}, y: {y} }}\n{more}"
        ),
    );
}

impl Skarvoy {
    fn new(id: &str) -> Self {
        let guard = mineworld_test_support::scratch!(empty id);
        let root = guard.path().to_path_buf();
        let mut hall = "tags: [hall]\nbody:\n  floor: { min: { x: 0, y: 0 }, max: { x: 9000, y: 6000 } }\npassages:\n"
            .to_owned();
        for (room, guest, x) in ROOMS {
            hall += &format!(
                "  - to: {room}\n    here: {{ x: {x}, y: 5600 }}\n    there: {{ x: 1500, y: 400 }}\n"
            );
            write(
                &root,
                &format!("places/{room}.yaml"),
                "tags: [closet]\nbody:\n  floor: { min: { x: 0, y: 0 }, max: { x: 3000, y: 3000 } }\n  occupancy: 1\n",
            );
            person(&root, guest, room, (1_500, 1_500), "");
        }
        write(&root, "places/sal.yaml", &hall);
        person(
            &root,
            "ragnhild",
            "sal",
            (1_000, 3_000),
            "gait: { speed_mm_s: 700 }\n",
        );
        person(&root, "eivind", "sal", (4_000, 3_000), "");
        write(
            &root,
            "world.yaml",
            &format!(
                "world:\n  id: {id}\n  name: Skarvøy\nsystems:\n  - presence\n  - movement\n  - bodies\n\
                 places:\n  - sal\n  - bod\n  - loft\n  - kott\n\
                 population:\n  - ragnhild\n  - eivind\n  - arne\n  - sigrid\n  - tormod\nconfigure:\n  - movement\n"
            ),
        );
        write(
            &root,
            "configure/movement.yaml",
            "waits_max: 10\nbarred: { entries: 2, causes: 1, named_places: 1, shift_mm: 120 }\n",
        );
        let pack = WorldPack::read(&root).expect("Skarvøy reads");
        Self {
            root,
            _guard: guard,
            pack,
        }
    }

    fn file(&self) -> PathBuf {
        self.root.join("save")
    }

    fn begin(&self) -> Day {
        let assembled = self.pack.assemble().expect("assembles");
        let ids = assembled
            .ids
            .iter()
            .map(|(key, id)| (key.as_str().to_owned(), *id))
            .collect();
        let creation = Creation {
            instance: 432,
            pack: "skarvoy".to_owned(),
            at: WorldTime::from_seconds(0),
            facts: assembled.facts,
        };
        let backend =
            SqliteBackend::create(&self.file(), Durability::ProcessCrash).expect("creates");
        let (world, _) =
            PersistentWorld::create(Box::new(backend), assembled.world, creation).expect("begins");
        Day {
            world,
            ids,
            requests: 0,
            facts: Vec::new(),
        }
    }

    fn open(&self) -> Box<SqliteBackend> {
        Box::new(SqliteBackend::open(&self.file(), Durability::ProcessCrash).expect("opens"))
    }

    fn again(&self, mut day: Day) -> Day {
        let composed = self.pack.compose().expect("composes").world;
        drop(day.world);
        day.world = PersistentWorld::resume(self.open(), composed)
            .expect("opens again")
            .0;
        day
    }
}

struct Day {
    world: PersistentWorld,
    ids: std::collections::BTreeMap<String, EntityId>,
    requests: u64,
    facts: Vec<EventEnvelope>,
}

impl Day {
    fn id(&self, key: &str) -> EntityId {
        self.ids[key]
    }

    fn place(&self, key: &str) -> PlaceId {
        PlaceId::new(self.id(key), EntityType::Place).expect("a place")
    }

    fn hall(&self, (x, y): (i32, i32)) -> Location {
        Location::in_place(self.place("sal")).with_local(LocalPosition::on_ground(
            Millimetres::new(x),
            Millimetres::new(y),
        ))
    }

    fn point(&self, who: &str) -> (i32, i32) {
        let presence = self
            .world
            .world()
            .components()
            .get::<Presence>(self.id(who));
        let local = presence.and_then(|there| there.location().local());
        let local = local.expect("stands");
        (local.x().value(), local.y().value())
    }

    fn ask<A: Action + Serialize>(&mut self, who: &str, action: &A) {
        self.requests += 1;
        let now = self.world.world().now();
        let intent = ActionIntent::new(
            ActionId::from_raw(self.requests),
            self.id(who),
            ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes")),
            now,
        );
        let answered = self.world.dispatch(&intent, now).expect("answers");
        assert!(
            matches!(answered.result(), ActionResult::Accepted { .. }),
            "{who}: {:?}",
            answered.result()
        );
        self.facts.extend(answered.events().iter().cloned());
    }

    fn step(&mut self, who: &str, to: (i32, i32)) {
        self.ask(who, &Move::new(self.hall(to)));
        assert_eq!(self.point(who), to);
    }

    /// One second. What it recorded is added to `facts`.
    fn second(&mut self) -> Vec<EventEnvelope> {
        let next = WorldTime::from_seconds(self.world.world().now().seconds() + 1);
        let facts = self.world.advance_to(next).expect("goes on");
        self.facts.extend(facts.events().iter().cloned());
        facts.events().to_vec()
    }

    fn told<E: mineworld_contracts::Event>(&self) -> Vec<Value> {
        self.facts
            .iter()
            .filter_map(|fact| fact.payload().payload_for::<E>().ok())
            .map(|bytes| serde_json::from_slice(bytes).expect("the owner's encoding"))
            .collect()
    }

    /// The ways kept as barred for Ragnhild.
    fn barred(&self) -> Vec<Value> {
        let kept = self
            .world
            .world()
            .components()
            .get::<Barred>(self.id("ragnhild"));
        let kept = kept.map(|kept| serde_json::to_value(kept).expect("encodes"));
        kept.and_then(|kept| kept.as_array().cloned())
            .unwrap_or_default()
    }

    fn leads_to(&self) -> Vec<String> {
        let name = |way: &Value| {
            let to = &way["destination"]["place"]["place"]["entity"];
            let found = self
                .ids
                .iter()
                .find(|(_, id)| serde_json::to_value(id).expect("encodes") == *to);
            found.expect("one of ours").0.clone()
        };
        self.barred().iter().map(name).collect()
    }
}

/// Three rooms are full. She knows of the last two, because this world keeps two; and the guest who comes out of one opens
/// that one only.
#[test]
fn as_many_ways_are_kept_as_the_world_says() {
    let mut day = Skarvoy::new("skarvoy-full").begin();
    for (room, ..) in ROOMS {
        let to = Destination::Place(Location::in_place(day.place(room)));
        day.ask("ragnhild", &WalkTo::new(to));
        while day.told::<WalkEnded>().len() < day.requests as usize {
            assert!(day.world.world().now().seconds() < 120, "still walking");
            day.second();
        }
    }
    assert_eq!(day.leads_to(), ["loft", "kott"]);
    let out = Destination::Place(Location::in_place(day.place("sal")));
    day.ask("sigrid", &WalkTo::new(out));
    for _ in 0..10 {
        day.second();
    }
    assert_eq!(day.leads_to(), ["kott"]);
    assert_eq!(day.told::<WayCleared>().len(), 1);
}

/// Eivind, steered step by step, steps back in front of her every second until she gives up; then he shifts by 100 mm of
/// his own, and two seconds later by 30 more. Beside what is kept each second, how often she was told that the way is clear.
fn shut_out(id: &str, cut: Option<usize>) -> Vec<(Vec<Value>, usize)> {
    let world = Skarvoy::new(id);
    let mut day = world.begin();
    let to = day.hall((8_000, 3_000));
    day.ask("ragnhild", &WalkTo::new(Destination::Place(to)));
    let mut trail = Vec::new();
    let mut since = None;
    let mut blocking = false;
    for second in 0..40 {
        if cut == Some(second) {
            day = world.again(day);
        }
        let (x, y) = day.point("eivind");
        match since {
            None if blocking => {
                let (hers, _) = day.point("ragnhild");
                let front = day.hall((hers + 700, 3_000));
                day.ask("eivind", &Move::new(front));
            }
            Some(3) => day.step("eivind", (x + 100, y)),
            Some(5) => day.step("eivind", (x + 30, y)),
            _ => {}
        }
        // The state itself is saved here, so that a world opened again reads it and does not work it out from the facts.
        // It answers no in a second in which nothing has happened yet.
        let _ = day.world.checkpoint().expect("saves");
        let facts = day.second();
        since = since.map(|since: usize| since + 1);
        for fact in &facts {
            blocking |= fact.payload().payload_for::<StoppedShort>().is_ok();
            if fact.payload().payload_for::<WalkEnded>().is_ok() {
                since = Some(0);
            }
        }
        trail.push((day.barred(), day.told::<WayCleared>().len()));
        if since == Some(8) {
            break;
        }
    }
    drop(day);
    let composed = world.pack.compose().expect("composes").world;
    let _ = verify(world.open().as_ref(), composed).expect("replays from the first fact");
    trail
}

#[test]
fn a_shift_is_as_long_as_the_world_says() {
    let trail = shut_out("skarvoy-shift", None);
    let kept = trail.iter().filter(|(barred, _)| barred.len() == 1).count();
    assert_eq!(kept, 6, "until he has shifted by 120 mm: {trail:?}");
    let (last, told) = trail.last().expect("seconds");
    assert!(last.is_empty());
    assert_eq!(*told, 1);
    let named = trail.iter().find_map(|(barred, _)| barred.first());
    let by = named.expect("kept")["by"].as_array().expect("causes").len();
    assert_eq!(by, 1);
}

/// Closed and opened again in any second, she knows the same.
#[test]
fn a_world_closed_and_opened_again_keeps_it() {
    let whole = shut_out("skarvoy-whole", None);
    for cut in 1..whole.len() {
        assert_eq!(
            shut_out(&format!("skarvoy-cut-{cut}"), Some(cut)),
            whole,
            "closed after {cut} seconds"
        );
    }
}
