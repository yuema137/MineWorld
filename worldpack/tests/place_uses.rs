//! What people are told they can do at the places that are their own (`place-uses`, `ARC-417`), in worlds
//! loaded off the disk with the packs a server runs.
//!
//! ```text
//! AC-2  "I can sleep there" is said of a place exactly when a request to sleep there is not refused for
//!       the place, for every person and every place: Market Town, and a hamlet whose list turns the
//!       pack's own rule round, and one where people sleep only at their own home
//! AC-3  who is told what, where; and what goes when a pack is left out or disabled
//! ```

use std::path::{Path, PathBuf};

use mineworld_contracts::{
    ActionId, ActionIntent, ActionResult, EntityId, EntityKey, EntityType, Location, PersonId,
    PlaceId, Rejection, SystemId, WorldTime,
};
use mineworld_kernel::World;
use mineworld_presence::{PerceptionProvider, PlaceUses, arrival, observe};
use mineworld_worldpack::{PackRoots, WorldPack};

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const SLEEP: &str = "I can sleep there";
const WORK: &str = "I work there";

fn key(value: &str) -> EntityKey {
    EntityKey::new(value).expect("a legal authoring key")
}

fn market_town() -> WorldPack {
    read(&Path::new(REPOSITORY).join("worlds/market-town"))
}

fn read(world: &Path) -> WorldPack {
    let roots = PackRoots::new(
        vec![
            PathBuf::from(REPOSITORY).join("entities"),
            PathBuf::from(REPOSITORY).join("presentation/mineworld-default"),
        ],
        None,
    )
    .expect("the repository's pack roots exist");
    WorldPack::read_with(world, &roots).expect("the world reads")
}

/// A hamlet with a flat (`residential`) and a park, and Ann, whose home is the flat and whose evening is
/// in the park; it enables `systems` beside presence and movement.
struct Hamlet {
    root: PathBuf,
    _guard: mineworld_test_support::Scratch,
}

impl Hamlet {
    fn new(id: &str, systems: &[&str], sleep: Option<&str>) -> Self {
        let guard = mineworld_test_support::scratch!(empty id);
        let hamlet = Self {
            root: guard.path().to_path_buf(),
            _guard: guard,
        };
        let listed: String = systems.iter().map(|each| format!("  - {each}\n")).collect();
        let configure = sleep.map_or("", |_| "configure:\n  - classes\n  - sleep\n");
        hamlet.write(
            "world.yaml",
            &format!(
                "world:\n  id: {id}\n  name: A Hamlet\nsystems:\n  - presence\n  - movement\n{listed}\
                 places:\n  - flat\n  - park\n  - lane\npopulation:\n  - ann\n{configure}"
            ),
        );
        hamlet.write("places/flat.yaml", "tags: [residential]\n");
        hamlet.write("places/park.yaml", "tags: [park]\n");
        hamlet.write("places/lane.yaml", "tags: [street]\n");
        let mut ann = "tags: [walker]\nlocation:\n  place: lane\n".to_owned();
        if systems.contains(&"home") {
            ann.push_str("home: { place: flat }\n");
        }
        if systems.contains(&"schedule") {
            ann.push_str(
                "routine:\n  - { from: \"08:00\", place: flat, label: home }\n  \
                 - { from: \"18:00\", place: park, label: walk }\n",
            );
        }
        hamlet.write("people/ann.yaml", &ann);
        if let Some(section) = sleep {
            hamlet.write("configure/sleep.yaml", section);
            hamlet.write(
                "configure/classes.yaml",
                "- { class: dwelling, of: place, tag: residential }\n\
                 - { class: bench-park, of: place, tag: park }\n",
            );
        }
        hamlet
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.root.join(relative);
        std::fs::create_dir_all(path.parent().expect("a directory")).expect("writable");
        std::fs::write(path, contents).expect("a writable scratch file");
    }

    fn pack(&self) -> WorldPack {
        WorldPack::read(&self.root).expect("the hamlet reads")
    }
}

/// The hamlet's list turned round: no sleeping at home, but on the park's bench.
const TURNED: &str = "rules:\n  - { action: sleep, place: dwelling, effect: forbid }\n  \
                      - { action: sleep, place: bench-park, effect: permit }\n";

/// People sleep at their own home only (`own_home_only`, `ARC-416`).
const OWN_HOME_ONLY: &str = "parameters:\n  - { own_home_only: true }\n";

/// A world begun with some of its people put elsewhere than their files say.
struct Begun {
    at: WorldTime,
    world: World,
    providers: Vec<Box<dyn PerceptionProvider>>,
    ids: std::collections::BTreeMap<EntityKey, EntityId>,
}

impl Begun {
    fn new(pack: &WorldPack, at: WorldTime, moved: &[(&EntityKey, &EntityKey)]) -> Self {
        let mut assembled = pack.assemble().expect("assembles");
        for (person, place) in moved {
            let person =
                PersonId::new(assembled.ids[*person], EntityType::Person).expect("a person");
            let place = PlaceId::new(assembled.ids[*place], EntityType::Place).expect("a place");
            let fact = arrival(&assembled.world.read(), person, Location::in_place(place));
            assembled.facts.push(fact.expect("admitted"));
        }
        assembled
            .world
            .genesis(at, assembled.facts)
            .expect("begins");
        Self {
            at,
            world: assembled.world,
            providers: assembled.providers,
            ids: assembled.ids,
        }
    }

    /// Begun at midnight; `places` puts each named person at the named place first.
    fn with(pack: &WorldPack, places: &[(&str, &str)]) -> Self {
        Self::at_hour(0, pack, places)
    }

    fn at_hour(hour: i64, pack: &WorldPack, places: &[(&str, &str)]) -> Self {
        let keys: Vec<(EntityKey, EntityKey)> =
            places.iter().map(|(who, to)| (key(who), key(to))).collect();
        let moved: Vec<(&EntityKey, &EntityKey)> = keys.iter().map(|(a, b)| (a, b)).collect();
        Self::new(pack, WorldTime::from_seconds(hour * 3_600), &moved)
    }

    fn disable(mut self, system: &'static str) -> Self {
        self.world
            .disable(&SystemId::from_static(system))
            .expect("nothing enabled needs it");
        self
    }

    fn providers(&self) -> Vec<&dyn PerceptionProvider> {
        self.providers.iter().map(AsRef::as_ref).collect()
    }

    /// What `observer` is told of `subject`'s places: (place key, sentences), by place key.
    fn told(&self, observer: &str, subject: &str) -> Vec<(String, Vec<String>)> {
        let seen = observe(
            &self.world,
            self.ids[&key(observer)],
            self.at,
            &self.providers(),
        );
        let Some(entity) = seen.entity(self.ids[&key(subject)]) else {
            return Vec::new();
        };
        let mut told: Vec<(String, Vec<String>)> = entity
            .components()
            .iter()
            .filter_map(|record| record.payload_for::<PlaceUses>().ok())
            .flat_map(|payload| {
                let uses: PlaceUses = serde_json::from_value(payload.clone()).expect("decodes");
                uses.0
            })
            .map(|each| {
                let place = each.place.entity_id();
                let name = self.ids.iter().find(|(_, id)| **id == place);
                (
                    name.expect("an authored place").0.as_str().to_owned(),
                    each.uses.into_iter().map(|each| each.words).collect(),
                )
            })
            .collect();
        told.sort();
        told
    }

    /// What `person` is told about themself.
    fn own(&self, person: &str) -> Vec<(String, Vec<String>)> {
        self.told(person, person)
    }
}

fn told(expected: &[(&str, &str)]) -> Vec<(String, Vec<String>)> {
    expected
        .iter()
        .map(|(place, words)| ((*place).to_owned(), vec![(*words).to_owned()]))
        .collect()
}

/// For every person and place of `pack`: (place, person, whether `sleep` says one can sleep there while the
/// person is somewhere else, whether a request made there is not refused for the place). The whole town is
/// put into another place to ask, and into the place itself to be judged.
fn said_and_judged(pack: &WorldPack) -> Vec<(String, String, bool, bool)> {
    let mut rows = Vec::new();
    for at in pack.places().keys() {
        let elsewhere = pack.places().keys().find(|each| *each != at);
        let elsewhere = elsewhere.expect("a second place");
        let all_at = |place| -> Begun {
            let moved: Vec<_> = pack.people().keys().map(|person| (person, place)).collect();
            Begun::new(pack, WorldTime::EPOCH, &moved)
        };
        let (away, mut begun) = (all_at(elsewhere), all_at(at));
        let place = PlaceId::new(begun.ids[at], EntityType::Place).expect("a place");
        for (index, person) in pack.people().keys().enumerate() {
            let actor = begun.ids[person];
            assert_eq!(away.ids[person], actor, "one pack allocates one way");
            let read = away.world.read();
            let said = away
                .providers
                .iter()
                .flat_map(|provider| provider.uses(&read, actor, place))
                .filter(|each| each.words() == SLEEP)
                .count();
            assert!(said <= 1, "{person} is told once of {at}");
            let request: ActionIntent = ActionIntent::new(
                ActionId::from_raw(index as u64 + 1),
                actor,
                serde_json::from_value(serde_json::json!({
                    "action_type": "sleep",
                    "payload": serde_json::to_vec(&serde_json::json!({ "for": 60 })).expect("encodes"),
                }))
                .expect("a request a client could send"),
                WorldTime::EPOCH,
            );
            let answer = begun
                .world
                .dispatch(&request, WorldTime::EPOCH)
                .expect("answers");
            let judged = match answer.result() {
                ActionResult::Rejected(Rejection::PermissionDenied) => false,
                ActionResult::Accepted { .. } => true,
                other => panic!("{person} at {at}: neither yes nor no to the place: {other:?}"),
            };
            rows.push((at.to_string(), person.to_string(), said == 1, judged));
        }
    }
    rows
}

/// Compares the two and returns the places of which it is said to anybody.
fn agreed(pack: &WorldPack) -> std::collections::BTreeSet<String> {
    let rows = said_and_judged(pack);
    assert_eq!(rows.len(), pack.people().len() * pack.places().len());
    let differing: Vec<_> = rows.iter().filter(|row| row.2 != row.3).collect();
    assert!(
        differing.is_empty(),
        "said and judged differ: {differing:?}"
    );
    rows.into_iter()
        .filter(|row| row.2)
        .map(|row| row.0)
        .collect()
}

#[test]
fn what_is_said_about_sleeping_is_what_a_request_is_told() {
    assert_eq!(agreed(&market_town()), ["apartments".to_owned()].into());
}

/// The same in a town that tools/worldgen made: `tests/test_town_real.py` there generates it and runs this.
#[test]
#[ignore = "opt-in: needs a generated town (MINEWORLD_GENERATED_TOWN)"]
fn it_is_so_in_a_generated_town() {
    let town = std::env::var_os("MINEWORLD_GENERATED_TOWN").expect("the town's directory");
    let pack = read(Path::new(&town));
    let homes = agreed(&pack);
    println!(
        "{} people, {} places",
        pack.people().len(),
        pack.places().len()
    );
    assert!(homes.len() > 1, "a town of several homes: {homes:?}");
}

#[test]
fn a_town_whose_list_turns_the_rule_round_is_told_the_turned_rule() {
    let systems = ["home", "schedule", "sleep"];
    let plain = Hamlet::new("hamlet-plain", &systems, None);
    assert_eq!(agreed(&plain.pack()), ["flat".to_owned()].into());
    let turned = Hamlet::new("hamlet-turned", &systems, Some(TURNED));
    assert_eq!(agreed(&turned.pack()), ["park".to_owned()].into());
    // And she hears it of her own day's place, not of her home.
    let ann = Begun::with(&turned.pack(), &[]);
    assert_eq!(ann.own("ann"), told(&[("park", SLEEP)]));
}

/// Somebody else's home is nobody's to sleep in under `own_home_only`, and nobody is told otherwise: the loft
/// is a home (`residential`) and the place of Ann's evening, and hers is the flat.
#[test]
fn somebody_elses_home_is_not_told_of_where_people_sleep_only_at_their_own() {
    let lodge = |id: &str, sleep| {
        let hamlet = Hamlet::new(id, &["home", "schedule", "sleep"], sleep);
        for (file, from, to) in [
            ("world.yaml", "  - lane\n", "  - lane\n  - loft\n"),
            ("people/ann.yaml", "place: park", "place: loft"),
        ] {
            let written = std::fs::read_to_string(hamlet.root.join(file)).expect("written");
            assert!(written.contains(from), "{file}: {written}");
            hamlet.write(file, &written.replace(from, to));
        }
        hamlet.write("places/loft.yaml", "tags: [residential]\n");
        hamlet
    };
    for (id, sleep, homes) in [
        ("hamlet-any-home", None, &["flat", "loft"][..]),
        ("hamlet-own-home", Some(OWN_HOME_ONLY), &["flat"]),
    ] {
        let hamlet = lodge(id, sleep);
        let expected: Vec<_> = homes.iter().map(|home| (*home, SLEEP)).collect();
        assert_eq!(
            agreed(&hamlet.pack()),
            homes.iter().map(|home| (*home).to_owned()).collect(),
            "{id}"
        );
        let ann = Begun::with(&hamlet.pack(), &[]);
        assert_eq!(ann.own("ann"), told(&expected), "{id}");
    }
}

#[test]
fn alice_is_told_of_her_home_and_her_cafe_wherever_she_is_not() {
    let town = market_town();
    let (home, work) = (("apartments", SLEEP), ("cafe", WORK));
    for (at, expected) in [
        ("park", vec![home, work]),
        ("apartments", vec![work]),
        ("cafe", vec![home]),
    ] {
        let begun = Begun::with(&town, &[("alice", at)]);
        assert_eq!(begun.own("alice"), told(&expected), "alice at the {at}");
    }
}

/// Bob shares her house and stands beside her; Wes is passing through: neither is told of hers, and she
/// is told nothing of theirs. Wes, who has no home, is told of the place his day ends at.
#[test]
fn a_housemate_and_a_bystander_are_told_nothing_of_hers() {
    let begun = Begun::with(
        &market_town(),
        &[("alice", "park"), ("bob", "park"), ("wanderer", "park")],
    );
    assert_eq!(begun.own("alice").len(), 2);
    for (observer, subject) in [
        ("bob", "alice"),
        ("wanderer", "alice"),
        ("alice", "bob"),
        ("alice", "wanderer"),
    ] {
        assert_eq!(begun.told(observer, subject), [], "{observer} of {subject}");
    }
    assert_eq!(begun.own("bob"), told(&[("apartments", SLEEP)]));
}

#[test]
fn somebody_without_a_home_is_told_of_the_place_of_their_night() {
    // The world begins at midnight here, in the part of his day that ends at The Flats.
    let begun = Begun::with(&market_town(), &[("wanderer", "park")]);
    assert_eq!(begun.own("wanderer"), told(&[("apartments", SLEEP)]));
}

/// The next part of the day is one's own place too: at 18:00 nothing else names The Flats for Wes, whose
/// part in force is the park until 21:00.
#[test]
fn the_place_of_the_next_part_of_the_day_is_told() {
    let begun = Begun::at_hour(18, &market_town(), &[("wanderer", "cafe")]);
    assert_eq!(begun.own("wanderer"), told(&[("apartments", SLEEP)]));
    assert_eq!(begun.disable("schedule").own("wanderer"), []);
}

/// Disabled in a running world, each pack takes its sentence with it. Her day names both places, so
/// `home` alone takes nothing until `schedule` is gone too.
#[test]
fn a_pack_disabled_in_a_running_world_takes_its_entries_along() {
    let begun = || Begun::with(&market_town(), &[("alice", "park")]);
    let (home, work) = (("apartments", SLEEP), ("cafe", WORK));
    assert_eq!(begun().disable("sleep").own("alice"), told(&[work]));
    assert_eq!(begun().disable("employment").own("alice"), told(&[home]));
    let without_schedule = begun().disable("schedule");
    assert_eq!(without_schedule.own("alice"), told(&[home, work]));
    assert_eq!(without_schedule.disable("home").own("alice"), told(&[work]));
}

/// Left out of the world altogether: the same.
#[test]
fn a_pack_left_out_takes_its_entries_along() {
    for (id, systems, expected) in [
        (
            "hamlet-both",
            &["home", "sleep"][..],
            &[("flat", SLEEP)][..],
        ),
        ("hamlet-homeless", &["sleep"], &[]),
        ("hamlet-sleepless", &["home"], &[]),
    ] {
        let hamlet = Hamlet::new(id, systems, None);
        let ann = Begun::with(&hamlet.pack(), &[]);
        assert_eq!(ann.own("ann"), told(expected), "{id}");
    }
}
