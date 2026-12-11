//! `home` over a hand-built world with the real presence pack: homes seeded through the section
//! contract exactly as the World Pack loader seeds them, reduced by their owner, read through the
//! published API, disclosed to their own person and to nobody else; and every `housed` that would
//! change a home after genesis refused by name, with nothing recorded.

use std::collections::BTreeMap;

use mineworld_authoring::{AuthoredSection, Seeding};
use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionTypeId, Causation, Component, EntityId,
    EntityKey, EntityType, EventEnvelope, LocalPosition, Location, Millimetres, Observation,
    PersonId, PlaceId, Rejection, RejectionCode, SystemId, WorldTime,
};
use mineworld_home::{Home, HomeSystem, Housed, code, home_of, residents_of};
use mineworld_kernel::{
    Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, World,
    WorldView,
};
use mineworld_presence::{PerceptionProvider, PresenceSystem, arrival};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const GENESIS: WorldTime = WorldTime::from_seconds(0);
const LATER: WorldTime = WorldTime::from_seconds(60);

type Authored = <HomeSystem as AuthoredSection>::Authored;

/// A test-only dependent pack that states `housed` from an action (`ARC-26`): the only way a running
/// world could try to change a home in r1.
#[derive(Default)]
struct Rehouser;

impl SystemIdentity for Rehouser {
    const ID: SystemId = SystemId::from_static("rehouser");
}

#[derive(Debug, Serialize, Deserialize)]
struct Rehouse {
    person: PersonId,
    place: PlaceId,
}

impl Action for Rehouse {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("rehouse");
    const OWNER: SystemId = Rehouser::ID;
}

impl System for Rehouser {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([HomeSystem::ID])
            .providing::<Rehouse>()
            .emitting::<Housed>()
    }

    fn resolve(
        &self,
        _world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let rehouse: Rehouse =
            serde_json::from_slice(intent.payload().payload()).expect("a rehouse");
        Ok(vec![Housed::new(rehouse.person, rehouse.place).emission()])
    }
}

/// A café, a street and The Flats; Alice and Bob in the café, Carol and Dev on the street. Homes as
/// `homes` authors them (person key, section YAML), seeded through the section contract, plus
/// whatever `extra` genesis facts a test adds.
struct Town {
    world: World,
    keys: BTreeMap<EntityKey, EntityId>,
    log: Vec<EventEnvelope>,
}

fn key(name: &str) -> EntityKey {
    EntityKey::new(name).expect("a key")
}

fn build(
    homes: &[(&str, &str)],
    extra: impl Fn(&BTreeMap<EntityKey, EntityId>) -> Vec<Emission>,
) -> (
    World,
    BTreeMap<EntityKey, EntityId>,
    Result<Vec<EventEnvelope>, KernelError>,
) {
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence");
    world
        .install(HomeSystem)
        .expect("home installs with no dependency");
    world.install(Rehouser).expect("after home");
    let mut keys = BTreeMap::new();
    for place in ["cafe", "street", "apartments"] {
        let id = world
            .create_entity(key(place), EntityType::Place)
            .expect("a place");
        keys.insert(key(place), id);
    }
    for person in ["alice", "bob", "carol", "dev"] {
        let id = world
            .create_entity(key(person), EntityType::Person)
            .expect("a person");
        keys.insert(key(person), id);
    }
    let mut facts = Vec::new();
    for (person, place, x) in [
        ("alice", "cafe", 1_000),
        ("bob", "cafe", 2_000),
        ("carol", "street", 1_000),
        ("dev", "street", 2_000),
    ] {
        let person = PersonId::new(keys[&key(person)], EntityType::Person).expect("a person");
        let place = PlaceId::new(keys[&key(place)], EntityType::Place).expect("a place");
        let at = Location::in_place(place).with_local(LocalPosition::on_ground(
            Millimetres::new(x),
            Millimetres::new(1_000),
        ));
        facts.push(arrival(&world.read(), person, at).expect("admitted"));
    }
    for (person, section) in homes {
        let authored: Authored = serde_saphyr::from_str(section).expect("a valid section decodes");
        let read = world.read();
        let seeding = Seeding::new(&read, &keys);
        facts.extend(HomeSystem::seed(&seeding, keys[&key(person)], &authored).expect("seeded"));
    }
    facts.extend(extra(&keys));
    let genesis = world.genesis(GENESIS, facts);
    (world, keys, genesis)
}

/// Alice and Bob live at The Flats, Carol on the street (a home need not be `residential`), Dev
/// nowhere.
fn town() -> Town {
    let (world, keys, genesis) = build(
        &[
            ("alice", "place: apartments"),
            ("bob", "place: apartments"),
            ("carol", "place: street"),
        ],
        |_| Vec::new(),
    );
    Town {
        world,
        keys,
        log: genesis.expect("begins"),
    }
}

impl Town {
    fn id(&self, name: &str) -> EntityId {
        self.keys[&key(name)]
    }

    fn person(&self, name: &str) -> PersonId {
        PersonId::new(self.id(name), EntityType::Person).expect("a person")
    }

    fn place(&self, name: &str) -> PlaceId {
        PlaceId::new(self.id(name), EntityType::Place).expect("a place")
    }

    fn observation(&self, observer: &str) -> Observation<Value> {
        let providers: [&dyn PerceptionProvider; 2] = [&PresenceSystem, &HomeSystem];
        mineworld_presence::observe(&self.world, self.id(observer), LATER, &providers)
    }

    /// Dispatches `alice`'s request that `person` be housed at `place`, appending what it recorded to
    /// the log only if the world accepted it: exactly what a host does.
    fn rehouse(&mut self, person: &str, place: &str) -> Result<(), KernelError> {
        let payload = serde_json::to_vec(&Rehouse {
            person: self.person(person),
            place: self.place(place),
        })
        .expect("encodes");
        let intent = ActionIntent::new(
            ActionId::from_raw(1),
            self.id("alice"),
            ActionRecord::new::<Rehouse>(payload),
            LATER,
        );
        let dispatched = self.world.dispatch(&intent, LATER)?;
        self.log.extend(dispatched.events().iter().cloned());
        Ok(())
    }
}

/// The place of the `home` record `observation` discloses about `subject`, decoded with this pack's
/// type; `None` when there is none.
fn disclosed_home(observation: &Observation<Value>, subject: EntityId) -> Option<PlaceId> {
    let record = observation
        .entity(subject)?
        .components()
        .iter()
        .find(|record| *record.component_type() == Home::COMPONENT_TYPE)?;
    let payload = record.payload_for::<Home>().expect("labelled as a home");
    assert!(payload.is_object(), "a JSON object: {payload}");
    let home: Home = serde_json::from_value(payload.clone()).expect("decodes");
    Some(home.place())
}

fn refusal_code(error: &KernelError) -> Option<&RejectionCode> {
    match error {
        KernelError::FactRefusedByOwner {
            system,
            reason: Rejection::System { code, .. },
            ..
        } if *system == HomeSystem::ID => Some(code),
        _ => None,
    }
}

fn housed_in(log: &[EventEnvelope]) -> usize {
    log.iter()
        .filter(|fact| fact.event_type().as_str() == "housed")
        .count()
}

#[test]
fn seeded_homes_are_reduced_by_their_owner_and_read_through_the_api() {
    let town = town();
    let housed: Vec<&EventEnvelope> = town
        .log
        .iter()
        .filter(|fact| fact.event_type().as_str() == "housed")
        .collect();
    assert_eq!(housed.len(), 3, "one `housed` per seeded section");
    assert!(
        housed
            .iter()
            .all(|fact| *fact.caused_by() == Causation::WorldGenesis),
        "a seeded home is a genesis fact"
    );
    let read = town.world.read();
    let (flats, street, cafe) = (
        town.place("apartments"),
        town.place("street"),
        town.place("cafe"),
    );
    assert_eq!(home_of(&read, town.person("alice")), Some(flats));
    assert_eq!(home_of(&read, town.person("bob")), Some(flats));
    assert_eq!(home_of(&read, town.person("carol")), Some(street));
    assert_eq!(
        home_of(&read, town.person("dev")),
        None,
        "no section, no home — not an invented one"
    );
    let mut housemates = vec![town.person("alice"), town.person("bob")];
    housemates.sort_unstable();
    assert_eq!(
        residents_of(&read, flats),
        housemates,
        "the two housemates, ascending, and nobody from another home"
    );
    assert_eq!(residents_of(&read, street), vec![town.person("carol")]);
    assert!(
        residents_of(&read, cafe).is_empty(),
        "nobody lives at the café"
    );
}

#[test]
fn residents_are_listed_in_ascending_order_whatever_order_they_were_housed_in() {
    // Bob is housed first: a list in housing order would put him before Alice.
    let (world, keys, genesis) = build(
        &[
            ("dev", "place: apartments"),
            ("bob", "place: apartments"),
            ("alice", "place: apartments"),
        ],
        |_| Vec::new(),
    );
    genesis.expect("begins");
    let flats = PlaceId::new(keys[&key("apartments")], EntityType::Place).expect("a place");
    let mut expected: Vec<PersonId> = ["alice", "bob", "dev"]
        .iter()
        .map(|name| PersonId::new(keys[&key(name)], EntityType::Person).expect("a person"))
        .collect();
    expected.sort_unstable();
    assert_eq!(residents_of(&world.read(), flats), expected);
}

#[test]
fn a_home_is_disclosed_to_its_own_person_and_to_nobody_else() {
    let town = town();
    let (alice, bob, carol, dev) = (
        town.id("alice"),
        town.id("bob"),
        town.id("carol"),
        town.id("dev"),
    );
    assert_eq!(
        disclosed_home(&town.observation("alice"), alice),
        Some(town.place("apartments")),
        "Alice knows where she lives"
    );
    let bobs = town.observation("bob");
    assert!(
        bobs.entity(alice).is_some(),
        "Bob perceives Alice: they share the café"
    );
    assert_eq!(
        disclosed_home(&bobs, alice),
        None,
        "her housemate, standing beside her, is not told her home"
    );
    assert_eq!(disclosed_home(&bobs, bob), Some(town.place("apartments")));
    let devs = town.observation("dev");
    assert!(devs.entity(carol).is_some(), "Dev perceives Carol");
    assert_eq!(
        disclosed_home(&devs, carol),
        None,
        "standing in Carol's home does not tell Dev it is hers"
    );
    assert_eq!(
        disclosed_home(&devs, dev),
        None,
        "Dev has no home, so none is disclosed"
    );
}

#[test]
fn a_housed_stated_at_runtime_is_refused_and_records_nothing() {
    let mut town = town();
    let (before_len, before_last) = (town.log.len(), town.log.last().map(EventEnvelope::id));

    // Alice has a home: moving her at runtime is refused before `already-housed` is reached.
    let error = town
        .rehouse("alice", "cafe")
        .expect_err("a runtime housed is refused");
    assert_eq!(
        refusal_code(&error),
        Some(&code::HOUSED_AFTER_GENESIS),
        "{error}"
    );
    // Dev has none: housing him at runtime is refused just the same.
    let error = town
        .rehouse("dev", "cafe")
        .expect_err("a runtime housed is refused");
    assert_eq!(
        refusal_code(&error),
        Some(&code::HOUSED_AFTER_GENESIS),
        "{error}"
    );

    assert_eq!(town.log.len(), before_len, "no fact was recorded");
    assert_eq!(town.log.last().map(EventEnvelope::id), before_last);
    assert_eq!(housed_in(&town.log), 3, "no `housed` was added");
    let read = town.world.read();
    assert_eq!(
        home_of(&read, town.person("alice")),
        Some(town.place("apartments")),
        "Alice's home is unchanged"
    );
    assert_eq!(
        home_of(&read, town.person("dev")),
        None,
        "Dev is still without a home"
    );
}

#[test]
fn a_second_genesis_housed_for_one_person_is_refused_and_never_overwrites() {
    let (world, keys, genesis) = build(&[("alice", "place: apartments")], |keys| {
        let alice = PersonId::new(keys[&key("alice")], EntityType::Person).expect("a person");
        let cafe = PlaceId::new(keys[&key("cafe")], EntityType::Place).expect("a place");
        vec![Housed::new(alice, cafe).emission()]
    });
    let error = genesis.expect_err("a second housed is refused");
    assert_eq!(refusal_code(&error), Some(&code::ALREADY_HOUSED), "{error}");
    let alice = PersonId::new(keys[&key("alice")], EntityType::Person).expect("a person");
    let flats = PlaceId::new(keys[&key("apartments")], EntityType::Place).expect("a place");
    assert_eq!(
        home_of(&world.read(), alice),
        Some(flats),
        "the first home stands; the second never overwrote it"
    );
}

#[test]
fn a_housed_naming_what_is_not_a_person_or_not_a_place_is_refused() {
    // A typed id checks the type it is told, not the world: a buggy stating pack can call the café
    // a person, or Bob a place. The owner checks against the world.
    let (_, _, genesis) = build(&[], |keys| {
        let cafe = PersonId::new(keys[&key("cafe")], EntityType::Person).expect("typed as told");
        let street = PlaceId::new(keys[&key("street")], EntityType::Place).expect("a place");
        vec![Housed::new(cafe, street).emission()]
    });
    let error = genesis.expect_err("refused");
    assert_eq!(refusal_code(&error), Some(&code::NOT_A_PERSON), "{error}");

    let (_, _, genesis) = build(&[], |keys| {
        let alice = PersonId::new(keys[&key("alice")], EntityType::Person).expect("a person");
        let bob = PlaceId::new(keys[&key("bob")], EntityType::Place).expect("typed as told");
        vec![Housed::new(alice, bob).emission()]
    });
    let error = genesis.expect_err("refused");
    assert_eq!(refusal_code(&error), Some(&code::NOT_A_PLACE), "{error}");
}

#[test]
fn the_section_takes_only_the_map_form_with_its_one_field() {
    let refused = |text: &str| {
        serde_saphyr::from_str::<Authored>(text)
            .expect_err(text)
            .to_string()
    };
    let bare = refused("apartments");
    assert!(
        bare.contains("struct") || bare.contains("map"),
        "a bare key is not the map form: {bare}"
    );
    let missing = refused("{}");
    assert!(
        missing.contains("place"),
        "names the missing field: {missing}"
    );
    let unit = refused("place: apartments\nunit: 2B");
    assert!(
        unit.contains("unknown field") && unit.contains("unit"),
        "an unknown field is refused, not ignored: {unit}"
    );
    let decoded: Authored = serde_saphyr::from_str("place: apartments").expect("the map form");
    assert_eq!(decoded.place().as_str(), "apartments");
}
