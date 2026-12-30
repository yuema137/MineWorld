//! `place-uses` (`DECISIONS.md` `ARC-417`): what a person can do at the places that are their own, joined
//! from two packs that do not know each other, and told to that person alone.
//!
//! ```text
//! Deeds      owns `deeds`: which places are a person's own              own_places
//! Cobbler    provides `mend-shoes`, an action no crate here has heard   uses, by the act
//! Guild      owns `membership`; belonging somewhere is no act           uses, by the state
//! ```
//!
//! None of the three is a real pack: that they work with no edit in presence is the claim.

use mineworld_contracts::{
    Action, ActionTypeId, Component, EntityId, EntityKey, EntityType, Location, PersonId, PlaceId,
    SystemId, WorldTime,
};
use mineworld_kernel::{
    Declarations, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, World,
    WorldRead, owned_component,
};
use mineworld_presence::{
    DISCLOSED_PLACES, DISCLOSED_USES, OwnPlace, PerceptionProvider, PlaceUses, PresenceSystem,
    USE_WORDS_BYTES, Use, arrival, observe,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

const NOW: WorldTime = WorldTime::from_seconds(3_600);

/// How many places the world has: more than are ever told.
const PLACES: usize = DISCLOSED_PLACES + 3;

struct Deeds {
    /// Whose places they are, and which.
    owner: EntityId,
    places: Vec<PlaceId>,
}

impl SystemIdentity for Deeds {
    const ID: SystemId = SystemId::from_static("deeds");
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Deed;

owned_component! {
    component = Deed,
    owner = Deeds,
    component_type = "deed",
    schema_version = 1,
}

impl System for Deeds {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>().owning::<Deed>()
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        tables.component::<Deed>()
    }
}

impl PerceptionProvider for Deeds {
    fn own_places(&self, _world: &WorldRead<'_>, person: EntityId) -> Vec<OwnPlace> {
        if person != self.owner {
            return Vec::new();
        }
        self.places
            .iter()
            .map(|place| OwnPlace::by::<Deed>(*place))
            .collect()
    }
}

/// Says each of its sentences of every place it is asked about.
struct Cobbler(Vec<String>);

impl SystemIdentity for Cobbler {
    const ID: SystemId = SystemId::from_static("cobbler");
}

#[derive(Debug, Serialize, Deserialize)]
struct MendShoes;

impl Action for MendShoes {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("mend-shoes");
    const OWNER: SystemId = Cobbler::ID;
}

impl System for Cobbler {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>().providing::<MendShoes>()
    }
}

impl PerceptionProvider for Cobbler {
    fn uses(&self, _world: &WorldRead<'_>, _person: EntityId, _place: PlaceId) -> Vec<Use> {
        self.0
            .iter()
            .map(|words| Use::act::<MendShoes>(words.clone()))
            .collect()
    }
}

struct Guild;

impl SystemIdentity for Guild {
    const ID: SystemId = SystemId::from_static("guild");
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Membership;

owned_component! {
    component = Membership,
    owner = Guild,
    component_type = "membership",
    schema_version = 1,
}

impl System for Guild {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>().owning::<Membership>()
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        tables.component::<Membership>()
    }
}

impl PerceptionProvider for Guild {
    fn uses(&self, _world: &WorldRead<'_>, _person: EntityId, _place: PlaceId) -> Vec<Use> {
        vec![Use::state::<Membership>("I belong there")]
    }
}

/// Alice and Bob, both in the first place; Alice owns `own` of the places, by index.
struct Fixture {
    world: World,
    alice: EntityId,
    bob: EntityId,
    places: Vec<PlaceId>,
    deeds: Deeds,
    cobbler: Cobbler,
}

impl Fixture {
    fn new(own: &[usize], says: &[&str]) -> Self {
        let mut world = World::new();
        world.install(PresenceSystem).expect("presence installs");
        let mut create = |key: &str, entity_type| {
            world
                .create_entity(EntityKey::new(key).expect("a key"), entity_type)
                .expect("created")
        };
        let alice = create("alice", EntityType::Person);
        let bob = create("bob", EntityType::Person);
        let places: Vec<PlaceId> = (0..PLACES)
            .map(|index| {
                PlaceId::new(
                    create(&format!("place-{index}"), EntityType::Place),
                    EntityType::Place,
                )
                .expect("a place")
            })
            .collect();
        let deeds = || Deeds {
            owner: alice,
            places: own.iter().map(|index| places[*index]).collect(),
        };
        let cobbler = || Cobbler(says.iter().map(|words| (*words).to_owned()).collect());
        world.install(deeds()).expect("deeds installs");
        world.install(cobbler()).expect("the cobbler installs");
        world.install(Guild).expect("the guild installs");
        let facts = [alice, bob]
            .map(|person| {
                let person = PersonId::new(person, EntityType::Person).expect("a person");
                arrival(&world.read(), person, Location::in_place(places[0])).expect("admitted")
            })
            .to_vec();
        world.genesis(NOW, facts).expect("begins");
        Self {
            deeds: deeds(),
            cobbler: cobbler(),
            world,
            alice,
            bob,
            places,
        }
    }

    /// Every `place-uses` record in what `observer` is told, with the entity it is told about.
    fn told(&self, observer: EntityId) -> Vec<(EntityId, PlaceUses)> {
        let providers: [&dyn PerceptionProvider; 4] =
            [&PresenceSystem, &self.deeds, &self.cobbler, &Guild];
        observe(&self.world, observer, NOW, &providers)
            .entities()
            .iter()
            .flat_map(|entity| {
                entity
                    .components()
                    .iter()
                    .filter(|record| *record.component_type() == PlaceUses::COMPONENT_TYPE)
                    .map(|record| {
                        let payload = record.payload_for::<PlaceUses>().expect("labelled");
                        let uses = serde_json::from_value(payload.clone()).expect("decodes");
                        (entity.id(), uses)
                    })
            })
            .collect()
    }

    /// Alice's own record as (index of the place, its sentences).
    fn alices(&self) -> Vec<(usize, Vec<String>)> {
        let told = self.told(self.alice);
        assert!(told.len() <= 1, "one record at most: {told:?}");
        told.into_iter()
            .flat_map(|(about, uses)| {
                assert_eq!(about, self.alice, "told about herself");
                uses.0
            })
            .map(|each| {
                let index = self.places.iter().position(|place| *place == each.place);
                let words = each.uses.into_iter().map(|each| each.words).collect();
                (index.expect("a place of this world"), words)
            })
            .collect()
    }
}

const MEND: &str = "I can mend shoes there";

/// AC-4 and the wire form: an action nobody here has heard of is told of the owner's places, in the
/// pack's own words, with what is no act beside it; the place she stands in is left out.
#[test]
fn a_use_no_crate_has_heard_of_is_told_of_ones_own_places_elsewhere() {
    let fixture = Fixture::new(&[2, 0, 1, 2], &[MEND]);
    let both = vec![MEND.to_owned(), "I belong there".to_owned()];
    assert_eq!(fixture.alices(), [(1, both.clone()), (2, both)]);

    let (_, record) = fixture.told(fixture.alice).remove(0);
    let one = |index: usize| {
        json!({
            "place": fixture.places[index],
            "uses": [
                { "action": "mend-shoes", "words": MEND },
                { "action": null, "words": "I belong there" },
            ],
        })
    };
    assert_eq!(
        serde_json::to_value(&record).expect("encodes"),
        json!([one(1), one(2)])
    );
}

/// Somebody in the same room is told nothing of it, and somebody without a place of their own is told
/// nothing about anybody's.
#[test]
fn nobody_else_is_told() {
    let fixture = Fixture::new(&[1], &[MEND]);
    assert_eq!(fixture.alices().len(), 1);
    assert_eq!(fixture.told(fixture.bob), []);
}

/// Only at home, or with nowhere of one's own: no record, not an empty one.
#[test]
fn nothing_to_tell_is_no_record() {
    assert_eq!(Fixture::new(&[0], &[MEND]).told_to_alice(), 0);
    assert_eq!(Fixture::new(&[], &[MEND]).told_to_alice(), 0);
}

impl Fixture {
    fn told_to_alice(&self) -> usize {
        self.told(self.alice).len()
    }
}

/// Each pack disabled in a running world takes away what it stood for, and nothing else.
#[test]
fn a_disabled_pack_takes_its_part_with_it() {
    let words = |fixture: &Fixture| fixture.alices().into_iter().map(|each| each.1).collect();
    for (disabled, left) in [
        (Cobbler::ID, vec![vec!["I belong there".to_owned()]]),
        (Guild::ID, vec![vec![MEND.to_owned()]]),
        (Deeds::ID, vec![]),
    ] {
        let mut fixture = Fixture::new(&[1], &[MEND]);
        fixture.world.disable(&disabled).expect("nobody needs it");
        let told: Vec<Vec<String>> = words(&fixture);
        assert_eq!(told, left, "with {disabled} disabled");
    }
}

/// The bounds: the lowest places, the first uses; a sentence that does not fit is left out, not cut, and
/// takes no other's room.
#[test]
fn the_record_is_bounded() {
    let everywhere: Vec<usize> = (0..PLACES).rev().collect();
    let fits = "a".repeat(USE_WORDS_BYTES);
    let long = "a".repeat(USE_WORDS_BYTES + 1);
    let says = [&long, "", " ", "two\nlines", &fits, "b", "c", "d", "e"];
    let fixture = Fixture::new(&everywhere, &says);
    let told = fixture.alices();
    let places: Vec<usize> = told.iter().map(|each| each.0).collect();
    assert_eq!(places, (1..=DISCLOSED_PLACES).collect::<Vec<_>>());
    for (_, words) in told {
        assert_eq!(words, [&fits, "b", "c", "d"]);
        assert_eq!(words.len(), DISCLOSED_USES);
    }
}
