//! Houses round a yard: people live in the houses, not in the yard (#1172,
//! `.structured-coding/plans/mvp0/pr-lakeside-homes.md` §§5, 7).
//!
//! Two worlds, one set of rules. `tests/worlds/ropewalk-homes` is made up for this test: three homes of three
//! sizes, for three, one and two people, their doors on three different sides. `worlds/lakeside` is the shipped
//! world, run from a scratch copy that begins in the evening. Nothing below knows a home's key, its size or how
//! many live in it; the yard is found as the place the homes' doors open onto.
//!
//! ```text
//! yard     what the homes open onto is outdoors and not `residential`; put there, everybody is refused `sleep`
//! room     put at home, the same people are accepted: each home is an indoor, `residential` place
//! nights   a run of whole days ends in the evening with every resident of those homes in their own; where
//!          the world has `sleep`, every sleep somebody chose is at their own home
//! ```

mod headless;
#[allow(dead_code)]
mod lakeside;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use headless::{Scratch, fresh};
use lakeside::history::{facts_of, of};
use lakeside::{edit, read_lf, read_world, run};
use mineworld_contracts::{
    ActionId, ActionIntent, ActionRecord, ActionResult, Rejection, WorldTime,
};
use mineworld_presence::PersonEnteredPlace;
use mineworld_sleep::Sleep;
use serde_json::Value;

const MADE_UP: &str = "tools/cli/tests/worlds/ropewalk-homes";
/// An hour at which every routine of both worlds has its owner at home.
const EVENING: &str = "22:30";

/// One world's houses round a yard, read from its own files.
struct Homes {
    /// The place the homes' doors open onto.
    yard: String,
    /// Each home that opens onto it, and who lives there.
    residents: BTreeMap<String, BTreeSet<String>>,
}

fn document(file: &Path) -> Value {
    serde_saphyr::from_str(&read_lf(file)).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// Every file of a world's `folder`, by key.
fn documents(world: &Path, folder: &str) -> BTreeMap<String, Value> {
    std::fs::read_dir(world.join(folder))
        .expect("the folder lists")
        .map(|entry| entry.expect("an entry").path())
        .map(|file| {
            let key = file.file_stem().and_then(|stem| stem.to_str());
            (key.expect("a key").to_owned(), document(&file))
        })
        .collect()
}

/// The place most homes open onto, and the homes that do.
fn homes_of(world: &Path) -> Homes {
    let mut living: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (person, file) in documents(world, "people") {
        if let Some(home) = file["home"]["place"].as_str() {
            living.entry(home.to_owned()).or_default().insert(person);
        }
    }
    let places = documents(world, "places");
    let mut onto: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for home in living.keys() {
        for passage in places[home]["passages"].as_array().into_iter().flatten() {
            let to = passage["to"].as_str().expect("a key").to_owned();
            onto.entry(to).or_default().push(home.clone());
        }
    }
    let (yard, homes) = onto
        .into_iter()
        .max_by_key(|(_, homes)| homes.len())
        .expect("a home with a door");
    Homes {
        yard,
        residents: homes
            .into_iter()
            .map(|home| (home.clone(), living[&home].clone()))
            .collect(),
    }
}

fn tags(world: &Path, place: &str) -> BTreeSet<String> {
    document(&world.join("places").join(format!("{place}.yaml")))["tags"]
        .as_array()
        .expect("tags")
        .iter()
        .map(|tag| tag.as_str().expect("a tag").to_owned())
        .collect()
}

/// A scratch copy of `world` that begins at [`EVENING`], with `sleep` when it has none and `with_sleep`.
fn copy(name: &str, world: &Path, with_sleep: bool) -> Scratch {
    let folder = world.file_name().and_then(|folder| folder.to_str());
    let scratch = fresh(name).within(folder.expect("a folder name"));
    lakeside::copy_dir(world, &scratch);
    let manifest = scratch.join("world.yaml");
    let text = read_lf(&manifest);
    let begins = text.lines().find(|line| line.starts_with("begins:"));
    edit(
        &manifest,
        begins.expect("the world says when it begins"),
        &format!("begins: \"{EVENING}\""),
    );
    if with_sleep && !text.lines().any(|line| line == "  - sleep") {
        edit(&manifest, "  - home\n", "  - home\n  - sleep\n");
    }
    scratch
}

/// Each person who lives round the yard, one at a time, begins at the first door of the place `place_of` names
/// and asks to sleep there; who was accepted.
fn who_may_sleep(
    world: &Path,
    homes: &Homes,
    place_of: impl Fn(&str) -> String,
) -> BTreeSet<String> {
    let mut accepted = BTreeSet::new();
    for (home, people) in &homes.residents {
        for person in people {
            let file = world.join("people").join(format!("{person}.yaml"));
            let text = read_lf(&file);
            std::fs::write(&file, standing_at(world, &text, &place_of(home))).expect("writes");
            if may_sleep(world, person) {
                accepted.insert(person.clone());
            }
            std::fs::write(&file, text).expect("writes");
        }
    }
    accepted
}

/// A person's file with its `location` block replaced: at the first door of `place`, a point of its floor
/// where a person can stand.
fn standing_at(world: &Path, text: &str, place: &str) -> String {
    let door =
        &document(&world.join("places").join(format!("{place}.yaml")))["passages"][0]["here"];
    let mut lines: Vec<&str> = text.lines().collect();
    let first = lines
        .iter()
        .position(|line| *line == "location:")
        .expect("a location");
    let more = lines[first + 1..]
        .iter()
        .take_while(|line| line.starts_with(' '))
        .count();
    let block = format!(
        "location: {{ place: {place}, position: {{ x: {}, y: {} }} }}",
        door["x"], door["y"]
    );
    lines.splice(first..=first + more, [block.as_str()]);
    lines.join("\n") + "\n"
}

/// Whether the world, just loaded, accepts that `person` goes to sleep where they stand.
fn may_sleep(world: &Path, person: &str) -> bool {
    let at = WorldTime::EPOCH;
    let mut loaded = read_world(world)
        .load(at)
        .unwrap_or_else(|error| panic!("{}: {error}", world.display()));
    let (_, id) = loaded
        .ids()
        .iter()
        .find(|(key, _)| key.as_str() == person)
        .expect("the person");
    let intent = ActionIntent::new(
        ActionId::from_raw(1),
        *id,
        ActionRecord::new::<Sleep>(serde_json::to_vec(&Sleep::new(60)).expect("encodes")),
        at,
    );
    let answer = loaded.world_mut().dispatch(&intent, at).expect("answered");
    match answer.result() {
        ActionResult::Accepted { .. } => true,
        ActionResult::Rejected(Rejection::PermissionDenied) => false,
        other => panic!("{person}: {other:?}"),
    }
}

/// The rules of the file's head for one world. `days`: how long it runs before the evening that is looked at.
fn people_live_in_the_houses(name: &str, world: &Path, days: u64) {
    let homes = homes_of(world);
    println!("{name}: round {}: {:?}", homes.yard, homes.residents);
    assert!(
        homes.residents.len() >= 2,
        "{name}: several homes round one yard"
    );

    let yard = tags(world, &homes.yard);
    assert!(
        yard.contains("outdoor"),
        "{name}: the yard is outdoors: {yard:?}"
    );
    assert!(
        !yard.contains("residential"),
        "{name}: nobody lives in the yard: {yard:?}"
    );
    for home in homes.residents.keys() {
        let room = tags(world, home);
        assert!(
            room.contains("residential") && room.contains("indoor"),
            "{name}: {home} is a room to live in: {room:?}"
        );
    }

    let all: BTreeSet<String> = homes.residents.values().flatten().cloned().collect();
    let out = copy(&format!("homes-yard-{name}"), world, true);
    assert_eq!(
        who_may_sleep(&out, &homes, |_| homes.yard.clone()),
        BTreeSet::new(),
        "{name}: nobody may sleep in the yard"
    );
    let home = copy(&format!("homes-room-{name}"), world, true);
    assert_eq!(
        who_may_sleep(&home, &homes, |home| home.to_owned()),
        all,
        "{name}: everybody may sleep at home"
    );

    everybody_is_home_in_the_evening(name, world, &homes, days);
}

fn everybody_is_home_in_the_evening(name: &str, world: &Path, homes: &Homes, days: u64) {
    let lived = copy(&format!("homes-lived-{name}"), world, false);
    let save = fresh(&format!("homes-save-{name}"));
    let printed = run(&lived, lakeside::SEED, days, Some(&save));
    assert!(printed.contains("faults     0"), "{name}: {printed}");
    let loaded = read_world(&lived).load(WorldTime::EPOCH).expect("it loads");
    let keys: BTreeMap<String, String> = loaded
        .ids()
        .iter()
        .map(|(key, id)| (id.to_string(), key.as_str().to_owned()))
        .collect();
    let facts = facts_of(&save);
    let mut stands: BTreeMap<String, String> = BTreeMap::new();
    let mut chosen: BTreeMap<String, u32> = BTreeMap::new();
    for fact in &facts {
        if of(fact, "person-entered-place") {
            let entered: PersonEnteredPlace =
                serde_json::from_slice(fact.payload().payload()).expect("presence's encoding");
            stands.insert(
                keys[&entered.person().entity_id().to_string()].clone(),
                keys[&entered.place().entity_id().to_string()].clone(),
            );
        }
        if of(fact, "fell-asleep") {
            let fell: Value = serde_json::from_slice(fact.payload().payload()).expect("JSON");
            let key = |field: &str| keys[fell[field]["entity"].as_str().expect("an id")].clone();
            let (person, place) = (key("person"), key("place"));
            assert!(
                fell["how"] == "overcome"
                    || homes
                        .residents
                        .get(&place)
                        .is_none_or(|who| who.contains(&person)),
                "{name}: {person} went to bed in {place}, which is not their home"
            );
            assert_ne!(place, homes.yard, "{name}: {person} slept in the yard");
            *chosen.entry(person).or_default() += 1;
        }
    }
    for (home, people) in &homes.residents {
        for person in people {
            assert_eq!(
                stands.get(person),
                Some(home),
                "{name}: at {EVENING} on day {days}, {person} is at home"
            );
        }
    }
    let sleeps = read_lf(&lived.join("world.yaml"))
        .lines()
        .any(|line| line == "  - sleep");
    assert!(
        !sleeps
            || homes
                .residents
                .values()
                .flatten()
                .all(|who| chosen.contains_key(who)),
        "{name}: everybody went to bed: {chosen:?}"
    );
}

#[test]
fn a_made_up_court_with_homes_for_three_one_and_two() {
    let world: PathBuf = lakeside::repository(MADE_UP);
    let homes = homes_of(&world);
    let sizes: BTreeSet<usize> = homes.residents.values().map(BTreeSet::len).collect();
    assert_eq!(sizes, BTreeSet::from([1, 2, 3]), "homes of three sizes");
    people_live_in_the_houses("ropewalk-homes", &world, 5);
}

#[test]
fn lakeside_s_villagers_live_in_the_cottages_and_not_in_their_yard() {
    people_live_in_the_houses("lakeside", &lakeside::lakeside(), 30);
}
