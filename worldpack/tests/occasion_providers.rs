//! `WorldPack::occasion_providers` on real worlds (`ARC-398`; red team on #871, nit 1): the list a host schedules
//! its seats from is the enabled packs of the installed set's `occasions` line, and each of them answers from the
//! loaded world. An empty or short list would be silent: seats would only be consulted later than they should.

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_presence::OccasionProvider;
use mineworld_presence::occasion::next_occasion;
use mineworld_schedule::Agenda;
use mineworld_worldpack::{LoadedWorld, WorldPack};

fn world(name: &str) -> (WorldPack, LoadedWorld) {
    let root = format!("{}/../worlds/{name}", env!("CARGO_MANIFEST_DIR"));
    let pack = WorldPack::read(&root).expect("the shipped pack reads");
    let loaded = pack.load(WorldTime::EPOCH).expect("the shipped pack loads");
    (pack, loaded)
}

/// Per person of the pack: the earliest answer, and when the first part of their day ends.
fn answers(pack: &WorldPack, loaded: &LoadedWorld) -> Vec<(Option<WorldTime>, Option<WorldTime>)> {
    let providers = pack.occasion_providers();
    let providers: Vec<&dyn OccasionProvider> =
        providers.iter().map(|provider| &**provider).collect();
    let read = loaded.world().read();
    let people: Vec<EntityId> = pack
        .people()
        .keys()
        .map(|key| loaded.id(key).expect("a loaded person"))
        .collect();
    people
        .into_iter()
        .map(|person| {
            (
                next_occasion(&providers, &read, person, WorldTime::EPOCH),
                read.component::<Agenda>(person).map(Agenda::until),
            )
        })
        .collect()
}

/// conversation, group-activity and schedule. Nobody has spoken or been invited, so the day alone answers.
#[test]
fn social_cafes_providers_name_the_next_part_of_each_day() {
    let (pack, loaded) = world("social-cafe");
    assert_eq!(pack.occasion_providers().len(), 3);
    let answers = answers(&pack, &loaded);
    assert!(answers.iter().any(|(_, part)| part.is_some()));
    for (next, part) in answers {
        assert_eq!(next, part);
    }
}

/// Those three with economy, sleep and needs, whose hours and felt words change before some day's next part.
#[test]
fn market_towns_providers_include_the_packs_it_adds() {
    let (pack, loaded) = world("market-town");
    assert_eq!(pack.occasion_providers().len(), 6);
    let answers = answers(&pack, &loaded);
    assert!(answers.iter().all(|(next, _)| next.is_some()));
    assert!(answers.iter().any(|(next, part)| next < part));
}
