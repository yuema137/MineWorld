//! `With me: …` (`DECISIONS.md` `ARC-421`): what a person is told of what they carry, in worlds of the test's own.

mod support;

use std::collections::BTreeMap;

use mineworld_authoring::{AuthoredSection, Seeding};
use mineworld_contracts::{
    EntityId, EntityKey, EntityType, Location, MAX_WORDING_BYTES, PersonId, PlaceId, WordingRef,
};
use mineworld_inventory::{AuthoredHoldings, InventorySystem};
use mineworld_item::{AuthoredItem, ItemSystem};
use mineworld_kernel::World;
use mineworld_presence::{OwnState, PerceptionProvider, PresenceSystem, arrival, observe};
use support::{Bite, GENESIS, Workshop, bite, compose_with_workshop, key};

/// A lighthouse with Ingrid and Olav, the kinds given as (key, name, category), and what each holds.
struct Lighthouse {
    world: World,
    keys: BTreeMap<EntityKey, EntityId>,
    names: BTreeMap<String, String>,
}

impl Lighthouse {
    fn new(kinds: &[(&str, &str, &str)], held: &[(&str, &str)]) -> Self {
        let mut world = compose_with_workshop();
        let mut keys = BTreeMap::new();
        let entities = [
            ("lamp-room", EntityType::Place),
            ("ingrid", EntityType::Person),
            ("olav", EntityType::Person),
            ("keepers", EntityType::Organization),
        ];
        let items = kinds.iter().map(|(item, ..)| (*item, EntityType::Item));
        for (name, entity_type) in entities.into_iter().chain(items) {
            let id = world.create_entity(key(name), entity_type).expect("made");
            keys.insert(key(name), id);
        }
        let mut names = BTreeMap::new();
        let place = PlaceId::new(keys[&key("lamp-room")], EntityType::Place).expect("a place");
        let mut facts = Vec::new();
        {
            let read = world.read();
            for person in ["ingrid", "olav"] {
                let person =
                    PersonId::new(keys[&key(person)], EntityType::Person).expect("a person");
                facts.push(arrival(&read, person, Location::in_place(place)).expect("admitted"));
            }
            let seeding = Seeding::new(&read, &keys);
            for (item, name, category) in kinds {
                let section = format!("{{ category: {category}, name: \"{name}\" }}");
                let authored: AuthoredItem = serde_saphyr::from_str(&section).expect("a section");
                let id = keys[&key(item)];
                facts.extend(ItemSystem::seed(&seeding, id, &authored).expect("seeded"));
                names.insert(id.raw().to_string(), (*name).to_owned());
            }
            for (holder, yaml) in held {
                let authored: AuthoredHoldings = serde_saphyr::from_str(yaml).expect("a section");
                let id = keys[&key(holder)];
                facts.extend(InventorySystem::seed(&seeding, id, &authored).expect("seeded"));
            }
        }
        let _facts = world.genesis(GENESIS, facts).expect("begins");
        Self { world, keys, names }
    }

    /// What `who` is told, with the names filled in as a reader does.
    fn told(&self, who: &str) -> Vec<String> {
        let me = self.keys[&key(who)];
        let providers: [&dyn PerceptionProvider; 3] =
            [&PresenceSystem, &InventorySystem, &Workshop];
        let seen = observe(&self.world, me, GENESIS, &providers);
        seen.entities()
            .iter()
            .flat_map(|entity| {
                entity
                    .components()
                    .iter()
                    .filter_map(|record| record.payload_for::<OwnState>().ok())
                    .inspect(|_| assert_eq!(entity.id(), me, "told of oneself alone"))
            })
            .flat_map(|payload| {
                let state: OwnState = serde_json::from_value(payload.clone()).expect("decodes");
                state.0
            })
            .map(|line| {
                let mut text = line.words.text().to_owned();
                for (n, kind) in line.words.refs().iter().enumerate() {
                    let WordingRef::Kind(id) = kind else {
                        panic!("a kind, not {kind:?}")
                    };
                    text = text.replace(&format!("{{{n}}}"), &self.names[id]);
                }
                text
            })
            .collect()
    }

    /// `who` uses one of the three portions a unit of `item` has.
    fn uses_a_portion(&mut self, who: &str, item: &str, id: u64) {
        let holder = self.keys[&key(who)];
        let item = mineworld_contracts::ItemId::new(self.keys[&key(item)], EntityType::Item);
        let portion = Bite {
            holder,
            item: item.expect("an item"),
            of: 3,
            forged_left: None,
        };
        let done = bite(&mut self.world, holder, &portion, id).expect("answers");
        assert!(!done.events().is_empty(), "{:?}", done.result());
    }
}

const KINDS: [(&str, &str, &str); 4] = [
    ("biscuit", "Ship's Biscuit", "food"),
    ("chart", "Chart", "goods"),
    ("oil", "Lamp Oil", "goods"),
    ("stew", "Fish Stew", "food"),
];

/// By name, and food is not first; the two carry different things, and each reads their own.
#[test]
fn what_i_carry_is_one_line_in_the_order_of_names() {
    let house = Lighthouse::new(
        &KINDS,
        &[
            ("ingrid", "{ stew: 1, oil: 2, chart: 1, biscuit: 2 }"),
            ("keepers", "{ oil: 90 }"),
        ],
    );
    assert_eq!(
        house.told("ingrid"),
        ["With me: Chart, Fish Stew, 2 × Lamp Oil, 2 × Ship's Biscuit."]
    );
    assert_eq!(house.told("olav"), ["With me: nothing."]);
    assert_eq!(house.told("keepers"), Vec::<String>::new());
}

/// A started unit alone and beside whole ones, the last portion, and then nothing.
#[test]
fn a_started_unit_says_how_much_is_left_and_of_how_many() {
    let mut house = Lighthouse::new(
        &KINDS,
        &[("ingrid", "{ biscuit: 3 }"), ("olav", "{ stew: 1 }")],
    );
    house.uses_a_portion("ingrid", "biscuit", 1);
    assert_eq!(
        house.told("ingrid"),
        ["With me: 3 × Ship's Biscuit (one of them with 2 of 3 portions left)."]
    );
    house.uses_a_portion("olav", "stew", 2);
    house.uses_a_portion("olav", "stew", 3);
    assert_eq!(
        house.told("olav"),
        ["With me: Fish Stew (1 of 3 portions left)."]
    );
    house.uses_a_portion("olav", "stew", 4);
    assert_eq!(house.told("olav"), ["With me: nothing."]);
}

/// More than one sentence holds: whole entries, the rest counted, and the sentence as it is read keeps the limit.
/// Six things are all a person can carry, so only long names come to this.
#[test]
fn what_does_not_fit_is_counted_and_never_cut() {
    for (bytes, count, shown) in [(48, 5, 5), (48, 6, 5), (64, 4, 4), (64, 5, 3), (64, 6, 3)] {
        let names: Vec<String> = (0..count)
            .map(|n| format!("Rope {n} {}", "x".repeat(bytes - 7)))
            .collect();
        let items: Vec<String> = (0..count).map(|n| format!("rope-{n}")).collect();
        let kinds: Vec<(&str, &str, &str)> = items
            .iter()
            .zip(&names)
            .map(|(item, name)| (item.as_str(), name.as_str(), "goods"))
            .collect();
        let held: Vec<String> = items.iter().map(|item| format!("{item}: 1")).collect();
        let held = format!("{{ {} }}", held.join(", "));
        let told = Lighthouse::new(&kinds, &[("ingrid", &held)]).told("ingrid");
        let ending = match count - shown {
            0 => ".".to_owned(),
            1 => " and 1 other kind.".to_owned(),
            more => format!(" and {more} other kinds."),
        };
        let expected = format!("With me: {}{ending}", names[..shown].join(", "));
        assert!(
            expected.len() <= MAX_WORDING_BYTES,
            "{} bytes",
            expected.len()
        );
        assert_eq!(told, [expected], "{count} names of {bytes} bytes");
    }
}
