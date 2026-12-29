//! Only people take part in a fact (`ARC-43`'s note), in the worlds that are not Market Town: Lakeside, whose people
//! fish, hold, give and eat, and Social Café. Market Town's own runs ask the same in `market::market_lives`.

mod headless;
mod market;

use std::collections::BTreeSet;
use std::path::Path;

use headless::{PACK, Tables, fresh, mineworld, stderr};
use market::only_people_take_part;
use mineworld_contracts::{EntityId, EntityType, EventEnvelope, WorldTime};
use mineworld_packages::PackRoots;
use mineworld_worldpack::WorldPack;

const LAKESIDE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/lakeside");
const ENTITIES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../entities");
const DEPICTION: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../presentation/mineworld-default"
);

/// The people of `pack`, as the pack itself declares them, and every fact of its first three days.
fn lived(pack: &str, roots: &[&str], name: &str) -> (BTreeSet<EntityId>, Vec<EventEnvelope>) {
    let found = PackRoots::new(roots.iter().map(Into::into).collect(), None).expect("roots");
    let loaded = WorldPack::read_with(Path::new(pack), &found)
        .expect("the World Pack reads")
        .load(WorldTime::EPOCH)
        .expect("it loads");
    let people = loaded
        .ids()
        .values()
        .copied()
        .filter(|id| {
            let read = loaded.world().read();
            read.entity(*id)
                .is_some_and(|entity| entity.entity_type() == EntityType::Person)
        })
        .collect();
    let save = fresh(name);
    let mut arguments = vec!["run", pack, "--headless", "--seed", "7", "--days", "3"];
    arguments.extend(["--save", save.to_str().expect("a printable path")]);
    for root in roots {
        arguments.extend(["--packs", root]);
    }
    let output = mineworld(&arguments);
    assert!(output.status.success(), "{}", stderr(&output));
    let facts = Tables::read(&save)
        .facts
        .iter()
        .map(|(_, bytes)| mineworld_persistence::format::decode(bytes, "fact").expect("decodes"))
        .collect();
    (people, facts)
}

/// How many facts of `kind` the run holds.
fn count(facts: &[EventEnvelope], kind: &str) -> usize {
    facts
        .iter()
        .filter(|fact| fact.event_type().as_str() == kind)
        .count()
}

#[test]
fn only_people_take_part_in_lakeside() {
    let (people, facts) = lived(LAKESIDE, &[ENTITIES, DEPICTION], "participants-lakeside");
    for kind in ["stocked", "items-consumed", "spoke"] {
        assert!(count(&facts, kind) > 0, "no {kind} to read");
    }
    only_people_take_part(&people, &facts);
}

#[test]
fn only_people_take_part_in_social_cafe() {
    let (people, facts) = lived(PACK, &[], "participants-cafe");
    for kind in ["arrived", "spoke"] {
        assert!(count(&facts, kind) > 0, "no {kind} to read");
    }
    only_people_take_part(&people, &facts);
}
