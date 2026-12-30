//! A street of homes, for who may sleep where (LT-s): people with a home, people who share one, and one
//! with none.
//!
//! ```text
//! ash-flat   residential   home of ann and bea
//! birch-flat residential   home of ben
//! loft       residential   nobody's home
//! cabin      cabin         home of dee, and not tagged residential
//! street     street        every other place opens onto it
//! cy         has no home; ben carries the tag `boarder`
//! ```

use mineworld_contracts::Rejection;
use mineworld_home::{HomeSystem, Housed};

use super::*;

/// Every place, with its tag.
const PLACES: [(&str, &str); 5] = [
    ("street", "street"),
    ("ash-flat", "residential"),
    ("birch-flat", "residential"),
    ("loft", "residential"),
    ("cabin", "cabin"),
];

/// Every person, with their home.
const PEOPLE: [(&str, Option<&str>); 5] = [
    ("ann", Some("ash-flat")),
    ("bea", Some("ash-flat")),
    ("ben", Some("birch-flat")),
    ("cy", None),
    ("dee", Some("cabin")),
];

/// `configure/sleep.yaml` with the rule on everywhere and nothing else said.
pub const OWN_HOME_ONLY: &str = r#"{ "parameters": [ { "own_home_only": true } ] }"#;

/// The refusal of a bed in somebody else's home.
pub fn not_my_home() -> Rejection {
    Rejection::System {
        code: mineworld_sleep::NOT_MY_HOME,
        detail: None,
    }
}

/// The packs of this world: those of every test world, and `home`.
pub fn composed() -> (World, Vec<Box<dyn PerceptionProvider>>) {
    let (mut world, mut providers) = super::compose(true);
    world.install(HomeSystem).expect("home");
    providers.push(Box::new(HomeSystem));
    (world, providers)
}

/// The street of homes, with `home` installed and `sleep` configured by `section` with `classes` (JSON
/// renderings of the two files; [`None`] writes no file). Everyone begins in the street but those `at`
/// puts elsewhere.
pub fn assemble(section: Option<(&str, &str)>, at: &[(&str, &'static str)]) -> Assembled {
    let (mut world, providers) = composed();
    let mut create = |key: &str, entity_type, tag: Option<&str>| {
        world
            .create_authored_entity(
                EntityKey::new(key).expect("a key"),
                entity_type,
                Tags::new(tag.map(|tag| Tag::new(tag).expect("a tag"))),
                None,
            )
            .expect("created")
    };
    let places: BTreeMap<&'static str, PlaceId> = PLACES
        .into_iter()
        .map(|(key, tag)| {
            let place = create(key, EntityType::Place, Some(tag));
            (
                key,
                PlaceId::new(place, EntityType::Place).expect("a place"),
            )
        })
        .collect();
    let people: BTreeMap<&'static str, EntityId> = PEOPLE
        .into_iter()
        .map(|(key, _)| {
            let tag = (key == "ben").then_some("boarder");
            (key, create(key, EntityType::Person, tag))
        })
        .collect();

    let mut facts: Vec<Emission> = (1..)
        .zip(PLACES.into_iter().skip(1))
        .map(|(door, (key, _))| {
            passage(
                places["street"],
                Some(local(door * 3_000, 0)),
                places[key],
                Some(local(0, 2_000)),
            )
        })
        .collect();
    for (index, (key, home)) in (1..).zip(PEOPLE) {
        let person = PersonId::new(people[key], EntityType::Person).expect("a person");
        let place = at
            .iter()
            .find(|(who, _)| *who == key)
            .map_or("street", |(_, place)| *place);
        facts.push(
            arrival(
                &world.read(),
                person,
                super::at(places[place], index * 1_000, 1_000),
            )
            .expect("admitted"),
        );
        if let Some(home) = home {
            facts.push(Housed::new(person, places[home]).emission());
        }
    }
    facts.extend(section.map(|(section, classes)| configured(section, classes)));
    Assembled {
        world,
        providers,
        places,
        people,
        facts,
    }
}

/// [`assemble`], begun.
pub fn town(section: Option<(&str, &str)>, at: &[(&str, &'static str)]) -> Town {
    Town::begin(assemble(section, at))
}

/// Why `who` is not offered `A` with no target, or [`None`] when it is available. Panics when it is not
/// listed at all.
pub fn offer_refusal<A: Action>(town: &Town, who: &str) -> Option<Rejection> {
    town.observation(who)
        .affordances()
        .iter()
        .find(|offer| *offer.action_type() == A::ACTION_TYPE)
        .unwrap_or_else(|| panic!("{who} is offered {}", A::ACTION_TYPE))
        .unavailable_reason()
        .cloned()
}
