//! AD-b (`action-duration` D-AD-2): a meal occupies world time. The first eat or drink starts one
//! `meal` Process; a later one during it adds its item and extends it to its instant plus 20 min
//! (food) or 10 min (drink); at its end `meal-ended { person, items, started }` reaches the eater
//! alone. Each act's effects stay at its instant. A world stopped mid-meal and resumed ends the
//! meal exactly as the uninterrupted world does.

#[path = "needs_world/mod.rs"]
mod needs_world;
mod support;

use std::collections::BTreeMap;

use mineworld_consumption::{Drink, Eat, MealEnded, MealProcess};
use mineworld_contracts::{
    Causation, EntityId, EntityType, Event, EventEnvelope, ItemId, PersonId, Visibility,
    WordingRef, WorldTime,
};
use mineworld_inventory::{ItemsConsumed, PortionUsed};
use mineworld_kernel::{ProcessKind, WorldRead};
use mineworld_persistence::{Creation, Durability, PersistentWorld, SqliteBackend};
use mineworld_presence::OwnState;
use support::{HOLDINGS, Meal, Town, t};

/// The meals running in `world`: (eater, started, expected end).
fn meals(world: &WorldRead<'_>) -> Vec<(EntityId, WorldTime, Option<WorldTime>)> {
    world
        .processes()
        .filter(|process| *process.process_type() == MealProcess::PROCESS_TYPE)
        .map(|process| {
            (
                process.participants()[0],
                process.started(),
                process.expected_end(),
            )
        })
        .collect()
}

fn ended(facts: &[EventEnvelope]) -> Vec<(&EventEnvelope, MealEnded)> {
    facts
        .iter()
        .filter(|fact| *fact.event_type() == MealEnded::EVENT_TYPE)
        .map(|fact| {
            let payload = fact.payload().payload_for::<MealEnded>().expect("its type");
            (fact, serde_json::from_slice(payload).expect("decodes"))
        })
        .collect()
}

#[test]
fn a_meal_starts_at_the_first_act_is_extended_by_the_next_and_ends_with_meal_ended() {
    let mut town = Town::begun(true, &HOLDINGS);
    let alice = town.id("alice");
    let drunk = town
        .meal("alice", Meal::Drink, "coffee", None, 1)
        .expect("answers");
    assert_eq!(
        drunk.events().len(),
        1,
        "the act states only its effect now"
    );
    assert_eq!(
        meals(&town.world.read()),
        vec![(alice, t(1), Some(t(601)))],
        "a drink alone keeps a meal going for 10 min"
    );
    let eaten = town
        .meal("alice", Meal::Eat, "croissant", None, 300)
        .expect("answers");
    assert_eq!(
        *eaten.events()[0].event_type(),
        ItemsConsumed::EVENT_TYPE,
        "the effect is at the act's own instant"
    );
    assert_eq!(eaten.events()[0].at(), t(300));
    assert_eq!(
        meals(&town.world.read()),
        vec![(alice, t(1), Some(t(1_500)))],
        "one meal, extended to the bite + 20 min; no second Process"
    );

    let before = town.world.advance_to(t(1_499)).expect("advances");
    assert!(
        ended(before.events()).is_empty(),
        "the old 601 s end is ignored"
    );
    let at_end = town.world.advance_to(t(1_500)).expect("advances");
    let facts = ended(at_end.events());
    assert_eq!(facts.len(), 1, "one meal-ended");
    let (fact, meal) = &facts[0];
    assert_eq!(fact.at(), t(1_500));
    assert!(matches!(fact.caused_by(), Causation::Process(_)));
    assert_eq!(*fact.visibility(), Visibility::Participants);
    assert_eq!(
        fact.participants(),
        &[alice],
        "to the eater alone (ARC-173)"
    );
    assert_eq!(meal.person().entity_id(), alice);
    assert_eq!(meal.started(), t(1));
    assert_eq!(
        meal.items(),
        &[town.item("coffee"), town.item("croissant")],
        "every act, in order"
    );
    assert!(meals(&town.world.read()).is_empty(), "the Process ended");
}

#[test]
fn a_later_shorter_act_never_pulls_the_end_in_and_each_eater_has_their_own_meal() {
    let mut town = Town::begun(
        true,
        &[
            ("alice", "{ croissant: 1, coffee: 1 }"),
            ("bob", "{ tea: 1 }"),
        ],
    );
    let (alice, bob) = (town.id("alice"), town.id("bob"));
    let _accepted = town
        .meal("alice", Meal::Eat, "croissant", None, 1)
        .expect("answers")
        .result()
        .clone();
    let _accepted = town
        .meal("alice", Meal::Drink, "coffee", None, 60)
        .expect("answers")
        .result()
        .clone();
    let _accepted = town
        .meal("bob", Meal::Drink, "tea", None, 61)
        .expect("answers")
        .result()
        .clone();
    assert_eq!(
        meals(&town.world.read()),
        vec![(alice, t(1), Some(t(1_201))), (bob, t(61), Some(t(661)))],
        "alice's coffee at 60 s + 10 min ends before her croissant's 20 min"
    );
    let advanced = town.world.advance_to(t(2_000)).expect("advances");
    let got: Vec<_> = ended(advanced.events())
        .into_iter()
        .map(|(fact, meal)| (fact.at(), meal.person().entity_id(), meal.items().len()))
        .collect();
    assert_eq!(got, vec![(t(661), bob, 1), (t(1_201), alice, 2)]);
}

// ---- restart mid-meal ----------------------------------------------------------------------------

const INSTANCE: u128 = 0x5eed_0000_0000_0000_0000_0000_00ad_000b;
const FIVE: i64 = 5 * needs_world::HOUR;

fn at(minutes: i64) -> WorldTime {
    WorldTime::from_seconds(FIVE + minutes * 60)
}

fn create(
    scratch: &mineworld_test_support::Scratch,
) -> (PersistentWorld, BTreeMap<String, EntityId>) {
    let needs_world::Assembled {
        world, keys, facts, ..
    } = needs_world::assemble(needs_world::Kind::Portions, true);
    let backend = SqliteBackend::create(scratch, Durability::ProcessCrash).expect("creates");
    let (persisted, _) = PersistentWorld::create(
        Box::new(backend),
        world,
        Creation {
            instance: INSTANCE,
            pack: "meal-test".to_owned(),
            at: needs_world::GENESIS,
            facts,
        },
    )
    .expect("a save is created");
    (persisted, keys)
}

/// `who` takes `action` now, which must be accepted; the facts it stated.
fn act<A: mineworld_contracts::Action + serde::Serialize>(
    persisted: &mut PersistentWorld,
    who: EntityId,
    action: &A,
    id: u64,
) -> Vec<EventEnvelope> {
    let now = persisted.world().read().at();
    let intent = mineworld_contracts::ActionIntent::new(
        mineworld_contracts::ActionId::from_raw(id),
        who,
        needs_world::record(action),
        now,
    );
    let done = persisted.dispatch(&intent, now).expect("dispatches");
    assert!(needs_world::accepted(done.result()), "{:?}", done.result());
    done.events().to_vec()
}

fn loaf(keys: &needs_world::Keys) -> Eat {
    Eat::new(ItemId::new(keys["loaf"], EntityType::Item).expect("an item"))
}

/// Until 05:10: hal eats one portion of a loaf at 05:00 (`portion-used`).
fn before_the_stop(
    persisted: &mut PersistentWorld,
    keys: &needs_world::Keys,
) -> Vec<EventEnvelope> {
    let mut facts = persisted
        .advance_to(at(0))
        .expect("advances")
        .events()
        .to_vec();
    facts.extend(act(persisted, keys["hal"], &loaf(keys), 1));
    facts.extend(
        persisted
            .advance_to(at(10))
            .expect("advances")
            .events()
            .to_vec(),
    );
    facts
}

/// After 05:10: another portion at 05:15 (to 05:35), water at 05:30 (to 05:40), then on to 06:00.
fn after_the_stop(persisted: &mut PersistentWorld, keys: &needs_world::Keys) -> Vec<EventEnvelope> {
    let mut facts = persisted
        .advance_to(at(15))
        .expect("advances")
        .events()
        .to_vec();
    facts.extend(act(persisted, keys["hal"], &loaf(keys), 2));
    facts.extend(
        persisted
            .advance_to(at(30))
            .expect("advances")
            .events()
            .to_vec(),
    );
    let water = ItemId::new(keys["water"], EntityType::Item).expect("an item");
    facts.extend(act(persisted, keys["hal"], &Drink::new(water), 3));
    facts.extend(
        persisted
            .advance_to(at(60))
            .expect("advances")
            .events()
            .to_vec(),
    );
    facts
}

#[test]
fn a_world_stopped_mid_meal_and_resumed_ends_the_meal_with_its_whole_extent() {
    let straight = mineworld_test_support::scratch!(empty "meal-straight");
    let (mut uninterrupted, keys) = create(&straight);
    let early = before_the_stop(&mut uninterrupted, &keys);
    assert!(ended(&early).is_empty(), "nothing ends before 05:20");
    let expected = after_the_stop(&mut uninterrupted, &keys);

    let stopped = mineworld_test_support::scratch!(empty "meal-stopped");
    let (mut first, keys) = create(&stopped);
    let early = before_the_stop(&mut first, &keys);
    assert!(
        early
            .iter()
            .any(|fact| *fact.event_type() == PortionUsed::EVENT_TYPE),
        "the first bite is a portion (FE-d): the meal starts on it"
    );
    let hal = keys["hal"];
    assert_eq!(
        meals(&first.world().read()),
        vec![(hal, at(0), Some(at(20)))],
        "mid-meal at the stop"
    );
    drop(first);

    let backend = SqliteBackend::open(&stopped, Durability::ProcessCrash).expect("opens");
    let (mut resumed, _) =
        PersistentWorld::resume(Box::new(backend), needs_world::compose(true).0).expect("resumes");
    assert_eq!(
        meals(&resumed.world().read()),
        vec![(hal, at(0), Some(at(20)))],
        "the meal survived the restart"
    );
    let got = after_the_stop(&mut resumed, &keys);

    let portions = got
        .iter()
        .filter(|fact| *fact.event_type() == PortionUsed::EVENT_TYPE)
        .count();
    assert_eq!(portions, 1, "the second bite is a portion");
    let facts = ended(&got);
    assert_eq!(facts.len(), 1, "exactly one meal-ended");
    let (fact, meal) = &facts[0];
    let loaf = ItemId::new(keys["loaf"], EntityType::Item).expect("an item");
    let water = ItemId::new(keys["water"], EntityType::Item).expect("an item");
    assert_eq!(fact.at(), at(40), "the water at 05:30 + 10 min");
    assert_eq!(
        meal.person(),
        PersonId::new(hal, EntityType::Person).expect("a person")
    );
    assert_eq!(meal.started(), at(0), "started before the restart");
    assert_eq!(
        meal.items(),
        &[loaf, loaf, water],
        "a portion contributes its unit's kind once per bite"
    );
    assert!(meals(&resumed.world().read()).is_empty());
    assert_eq!(
        serde_json::to_vec(&got).expect("encodes"),
        serde_json::to_vec(&expected).expect("encodes"),
        "the resumed world's facts are the uninterrupted world's, byte for byte"
    );
}

/// What `who` is told about themself, with the last thing in it by its key.
fn told(town: &Town, who: &str, at: i64) -> Vec<String> {
    let seen = town.observation(who, t(at));
    let mut texts = Vec::new();
    for entity in seen.entities() {
        for record in entity.components() {
            let Ok(payload) = record.payload_for::<OwnState>() else {
                continue;
            };
            assert_eq!(entity.id(), town.id(who), "told of oneself alone");
            let state: OwnState = serde_json::from_value(payload.clone()).expect("decodes");
            for line in state.0 {
                if let [WordingRef::Kind(kind)] = line.words.refs() {
                    let (key, _) = town
                        .keys
                        .iter()
                        .find(|(_, id)| id.raw().to_string() == *kind)
                        .expect("a kind of this town");
                    texts.push(line.words.text().replace("{0}", key.as_str()));
                }
            }
        }
    }
    texts.retain(|text| !text.starts_with("With me"));
    texts
}

/// While the meal lasts the eater is told what they are eating or drinking: the last thing they took, by its own
/// verb, and nothing once the meal is over. Whoever sits beside them is told nothing of it (`ARC-173`).
#[test]
fn what_i_am_eating_or_drinking_is_told_to_me_while_it_lasts() {
    let mut town = Town::begun(true, &HOLDINGS);
    assert!(told(&town, "alice", 0).is_empty());
    let _eaten = town
        .meal("alice", Meal::Eat, "croissant", None, 1)
        .expect("answers");
    assert_eq!(told(&town, "alice", 1), ["I am eating croissant."]);
    let _drunk = town
        .meal("alice", Meal::Drink, "coffee", None, 300)
        .expect("answers");
    assert_eq!(told(&town, "alice", 300), ["I am drinking coffee."]);
    assert!(told(&town, "bob", 300).is_empty());

    let _still = town.world.advance_to(t(1_200)).expect("advances");
    assert_eq!(told(&town, "alice", 1_200), ["I am drinking coffee."]);
    let _over = town.world.advance_to(t(1_201)).expect("advances");
    assert!(told(&town, "alice", 1_201).is_empty(), "the meal is over");
}
