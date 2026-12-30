//! `own-state` (`DECISIONS.md` `ARC-419`): what a person is told about their own state, from packs that perception
//! has never heard of, and told to that person alone.
//!
//! ```text
//! Tides      owns `berth`: says "My boat lies at {0}." and is no act      by the state
//! Nets       provides `mend-net`: says what it is given                    by the act
//! ```
//!
//! Neither is a real pack: that they work with no edit in presence is the claim.

use mineworld_contracts::{
    Action, ActionTypeId, Component, EntityId, EntityKey, EntityRole, EntityType, Location,
    PersonId, PlaceId, SystemId, Wording, WordingRef, WorldTime,
};
use mineworld_kernel::{
    Declarations, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, World,
    WorldRead, owned_component,
};
use mineworld_presence::{
    OWN_LINES, OwnLine, OwnState, PerceptionProvider, PresenceSystem, arrival, observe,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

const NOW: WorldTime = WorldTime::from_seconds(3_600);

struct Tides(EntityId);

impl SystemIdentity for Tides {
    const ID: SystemId = SystemId::from_static("tides");
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Berth;

owned_component! {
    component = Berth,
    owner = Tides,
    component_type = "berth",
    schema_version = 1,
}

impl System for Tides {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>().owning::<Berth>()
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        tables.component::<Berth>()
    }
}

impl PerceptionProvider for Tides {
    fn own_state(&self, _world: &WorldRead<'_>, _person: EntityId) -> Vec<OwnLine> {
        let jetty = WordingRef::Entity {
            id: self.0,
            role: EntityRole::Place,
        };
        let words = Wording::new("My boat lies at {0}.", vec![jetty]).expect("a sentence");
        vec![OwnLine::state::<Berth>(words)]
    }
}

/// Says each sentence it is given; one with people is about them.
struct Nets(Vec<(String, Option<Vec<EntityId>>)>);

impl SystemIdentity for Nets {
    const ID: SystemId = SystemId::from_static("nets");
}

#[derive(Debug, Serialize, Deserialize)]
struct MendNet;

impl Action for MendNet {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("mend-net");
    const OWNER: SystemId = Nets::ID;
}

impl System for Nets {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>().providing::<MendNet>()
    }
}

impl PerceptionProvider for Nets {
    fn own_state(&self, _world: &WorldRead<'_>, _person: EntityId) -> Vec<OwnLine> {
        self.0
            .iter()
            .map(|(words, about)| {
                let words = Wording::new(words.clone(), Vec::new()).expect("a sentence");
                let line = OwnLine::act::<MendNet>(words);
                match about {
                    None => line,
                    Some(people) => line.about(people.iter().copied()),
                }
            })
            .collect()
    }
}

/// Ingrid and Olav on the jetty, Tor out at the skerry.
struct Harbour {
    world: World,
    ingrid: EntityId,
    olav: EntityId,
    tor: EntityId,
    jetty: EntityId,
}

impl Harbour {
    fn new() -> Self {
        let mut world = World::new();
        world.install(PresenceSystem).expect("presence installs");
        let mut create = |key: &str, entity_type| {
            world
                .create_entity(EntityKey::new(key).expect("a key"), entity_type)
                .expect("created")
        };
        let ingrid = create("ingrid", EntityType::Person);
        let olav = create("olav", EntityType::Person);
        let tor = create("tor", EntityType::Person);
        let jetty = create("jetty", EntityType::Place);
        let skerry = create("skerry", EntityType::Place);
        world.install(Tides(jetty)).expect("tides installs");
        world.install(Nets(Vec::new())).expect("nets installs");
        let facts = [(ingrid, jetty), (olav, jetty), (tor, skerry)]
            .map(|(person, place)| {
                let person = PersonId::new(person, EntityType::Person).expect("a person");
                let place = PlaceId::new(place, EntityType::Place).expect("a place");
                arrival(&world.read(), person, Location::in_place(place)).expect("admitted")
            })
            .to_vec();
        world.genesis(NOW, facts).expect("begins");
        Self {
            world,
            ingrid,
            olav,
            tor,
            jetty,
        }
    }

    /// Every `own-state` record `observer` is given, with the entity it stands at.
    fn told(&self, observer: EntityId, nets: Nets) -> Vec<(EntityId, OwnState)> {
        let tides = Tides(self.jetty);
        let providers: [&dyn PerceptionProvider; 3] = [&PresenceSystem, &tides, &nets];
        observe(&self.world, observer, NOW, &providers)
            .entities()
            .iter()
            .flat_map(|entity| {
                entity
                    .components()
                    .iter()
                    .filter_map(|record| record.payload_for::<OwnState>().ok())
                    .map(|payload| {
                        let lines = serde_json::from_value(payload.clone()).expect("decodes");
                        (entity.id(), lines)
                    })
            })
            .collect()
    }

    fn texts(&self, observer: EntityId, nets: Nets) -> Vec<String> {
        self.told(observer, nets)
            .into_iter()
            .flat_map(|(_, lines)| lines.0)
            .map(|line| line.words.text().to_owned())
            .collect()
    }
}

fn says(words: &str) -> (String, Option<Vec<EntityId>>) {
    (words.to_owned(), None)
}

const BOAT: &str = "My boat lies at {0}.";

/// The sentences of two packs nobody here has heard of, in the order of composition, at the person they are
/// about, and the form a reader gets.
#[test]
fn a_person_is_told_of_their_own_state_in_the_packs_words() {
    let harbour = Harbour::new();
    let told = harbour.told(harbour.ingrid, Nets(vec![says("I am mending a net.")]));
    assert_eq!(told.len(), 1, "one record, at herself alone: {told:?}");
    assert_eq!(told[0].0, harbour.ingrid);
    assert_eq!(
        serde_json::to_value(&told[0].1).expect("encodes"),
        json!([
            { "words": { "text": BOAT, "refs": [
                { "entity": { "id": harbour.jetty, "as": "place" } }
            ] } },
            { "words": { "text": "I am mending a net.", "refs": [] } },
        ])
    );
}

/// The packs are asked about the observer only, and whom the observer stands beside gets no such record there.
#[test]
fn nobody_reads_it_of_somebody_else() {
    let harbour = Harbour::new();
    for observer in [harbour.ingrid, harbour.olav, harbour.tor] {
        let told = harbour.told(observer, Nets(Vec::new()));
        let at: Vec<EntityId> = told.iter().map(|each| each.0).collect();
        assert_eq!(at, [observer]);
    }
}

/// A disabled pack's sentence goes and the other's stays; with neither there is no record, not an empty one.
#[test]
fn a_disabled_pack_takes_its_sentence_with_it() {
    let net = || Nets(vec![says("I am mending a net.")]);
    let mut harbour = Harbour::new();
    harbour.world.disable(&Tides::ID).expect("nobody needs it");
    assert_eq!(
        harbour.texts(harbour.ingrid, net()),
        ["I am mending a net."]
    );
    harbour.world.disable(&Nets::ID).expect("nobody needs it");
    assert_eq!(harbour.told(harbour.ingrid, net()), []);

    let mut harbour = Harbour::new();
    harbour.world.disable(&Nets::ID).expect("nobody needs it");
    assert_eq!(harbour.texts(harbour.ingrid, net()), [BOAT]);
}

/// A sentence about people names those the observer perceives, and is not told when none of them is here, nor when
/// it names nobody at all.
#[test]
fn a_sentence_about_others_is_told_only_of_those_who_are_here() {
    let harbour = Harbour::new();
    let about = |people: Vec<EntityId>| {
        let nets = Nets(vec![("Calling wakes them.".to_owned(), Some(people))]);
        let told = harbour.told(harbour.ingrid, nets);
        told[0].1.0[1..]
            .iter()
            .map(|line| line.about.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(about(vec![harbour.tor, harbour.olav]), [vec![harbour.olav]]);
    assert!(about(vec![harbour.tor]).is_empty());
    assert!(about(Vec::new()).is_empty());
}

#[test]
fn a_pack_that_never_stops_is_cut_off() {
    let harbour = Harbour::new();
    let many = Nets((0..OWN_LINES * 2).map(|n| says(&n.to_string())).collect());
    let texts = harbour.texts(harbour.ingrid, many);
    assert_eq!(texts.len(), OWN_LINES);
    assert_eq!(texts[..2], [BOAT, "0"]);
}

/// Declared, it would refuse every save made before it (`ARC-417`, the correction).
#[test]
fn no_system_declares_the_record() {
    let harbour = Harbour::new();
    assert!(
        harbour
            .world
            .components()
            .declarations()
            .all(|declared| *declared.component_type() != OwnState::COMPONENT_TYPE)
    );
}
