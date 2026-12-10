//! The default worlds' homes (HOME-b; `.structured-coding/plans/research-use/pr-home-pack.md` §12,
//! the operator's ruling Q5; `docs/decisions/ARC-388.md`).
//!
//! Each of the three real World Packs that enable `home` is loaded off the disk through the real loader
//! and kernel, and every person's home is read back through `home`'s own read API from the world that
//! came out. The expected values come from elsewhere: the place of the person's routine segment
//! labelled `home`, read from the person file's YAML (a free-text label no pack interprets), the
//! place's tags as the world records them, and the list of people without a home, stated here as §12
//! rules it.
//!
//! ```text
//! every_resident_lives_where_their_routine_says_home   social-cafe, market-town, lakeside
//! ```
//!
//! A home is not required to be `residential` by the loader (Q7); in the default worlds it is, and
//! that consistency is this content test's, not the pack's.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use mineworld_contracts::{EntityKey, EntityType, PersonId, PlaceId, Tag, WorldTime};
use mineworld_home::home_of;
use mineworld_worldpack::{PackRoots, WorldPack};

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

/// The worlds that enable `home`, each with its people who have none (§12): the wanderer is passing
/// through; in Lakeside everybody lives somewhere.
const WORLDS: [(&str, &[&str]); 3] = [
    ("social-cafe", &["wanderer"]),
    ("market-town", &["wanderer"]),
    ("lakeside", &[]),
];

/// The visitor's routine ends at their lodging with the label `stay`, not `home` (Q5): for them, that
/// segment names the home.
const LODGERS: [&str; 1] = ["visitor"];

fn key(value: &str) -> EntityKey {
    EntityKey::new(value).expect("a legal authoring key")
}

/// The place of the person file's routine segment labelled `home` (or `stay`, for a lodger), read from
/// the YAML text, never from the loaded world.
fn routine_home(file: &Path, lodger: bool) -> Option<String> {
    let text = std::fs::read_to_string(file).expect("the person file reads");
    let value: serde_json::Value = serde_saphyr::from_str(&text).expect("the person file parses");
    let label = if lodger { "stay" } else { "home" };
    let segments = value.get("routine")?.as_array()?;
    let mut found = segments
        .iter()
        .filter(|segment| segment.get("label").and_then(|l| l.as_str()) == Some(label))
        .filter_map(|segment| segment.get("place").and_then(|p| p.as_str()))
        .collect::<BTreeSet<_>>();
    assert!(
        found.len() <= 1,
        "{}: routine segments labelled {label} name several places: {found:?}",
        file.display()
    );
    found.pop_first().map(str::to_owned)
}

fn check(world: &str, homeless: &[&str]) -> Vec<String> {
    let root = Path::new(REPOSITORY).join("worlds").join(world);
    let roots = PackRoots::new(
        vec![
            PathBuf::from(REPOSITORY).join("entities"),
            PathBuf::from(REPOSITORY).join("presentation/mineworld-default"),
        ],
        None,
    )
    .expect("the repository's pack roots exist");
    let pack = WorldPack::read_with(&root, &roots).expect("the repository's own World Pack reads");
    let loaded = pack
        .load(WorldTime::EPOCH)
        .expect("the repository's own World Pack loads");
    let read = loaded.world().read();
    let residential = Tag::new("residential").expect("a legal tag");
    let place_key = |id: PlaceId| -> String {
        pack.places()
            .keys()
            .find(|k| loaded.id(k) == Some(id.entity_id()))
            .map(|k| k.as_str().to_owned())
            .unwrap_or_else(|| format!("<unauthored {id:?}>"))
    };

    let mut failures = Vec::new();
    let mut without = Vec::new();
    for person in pack.people().keys() {
        let id = PersonId::new(loaded.id(person).expect("resolves"), EntityType::Person)
            .expect("a person");
        let file = root
            .join("people")
            .join(format!("{}.yaml", person.as_str()));
        let lodger = LODGERS.contains(&person.as_str());
        let Some(home) = home_of(&read, id) else {
            without.push(person.as_str().to_owned());
            continue;
        };
        let home_key = place_key(home);
        match routine_home(&file, lodger) {
            Some(routine) if routine != home_key => failures.push(format!(
                "{world}/{person}: home is {home_key}, the routine's {} part is at {routine}",
                if lodger { "stay" } else { "home" },
                person = person.as_str(),
            )),
            Some(_) => {}
            None => failures.push(format!(
                "{world}/{person}: has a home ({home_key}) but no routine part names one",
                person = person.as_str(),
            )),
        }
        let tags = read
            .entity(home.entity_id())
            .expect("the home exists")
            .tags()
            .clone();
        if !tags.contains(&residential) {
            failures.push(format!(
                "{world}/{person}: home {home_key} is not tagged residential: {tags:?}",
                person = person.as_str(),
            ));
        }
    }
    let expected: Vec<String> = homeless
        .iter()
        .map(|k| key(k).as_str().to_owned())
        .collect();
    if without != expected {
        failures.push(format!(
            "{world}: the people without a home are {without:?}, §12 rules {expected:?}"
        ));
    }
    failures
}

/// AC-H5: in every world that enables `home`, each person's recorded home is the place their routine
/// calls home (the visitor's `stay`), that place is tagged `residential`, and the people without a home
/// are exactly the ones §12 names.
#[test]
fn every_resident_lives_where_their_routine_says_home() {
    let failures: Vec<String> = WORLDS
        .iter()
        .flat_map(|(world, homeless)| check(world, homeless))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
