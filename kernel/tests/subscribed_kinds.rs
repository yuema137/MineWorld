//! Hearing kinds of fact that only other packs can name (`SystemDeclaration::subscribing_to_kinds`),
//! from outside the kernel.
//!
//! ```text
//! a system hears exactly the kinds it was handed, once each, beside those it names by type
//! it needs no dependency on their owners, and a kind nobody states is harmless
//! the order of the list is no part of the declaration: a save resumes under another order
//! another set of kinds is another declaration: the save is refused by name, and nothing changes
//! ```
//!
//! `Bakery` and `Weather` state facts. `Diary` keeps count of what it hears and learns the kinds from
//! a list, as a pack with an extension catalog does. The names are arbitrary (`INV-12`).

use mineworld_contracts::{
    EntityId, EntityKey, EntityType, Event, EventEnvelope, EventSchemaVersion, EventTypeId,
    SystemId, Visibility, WorldTime,
};
use mineworld_kernel::{
    Declarations, Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion,
    World, WorldView, owned_component,
};
use serde::{Deserialize, Serialize};

struct Bakery;

impl SystemIdentity for Bakery {
    const ID: SystemId = SystemId::from_static("bakery");
}

#[derive(Serialize, Deserialize)]
struct Baked;

impl Event for Baked {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("baked");
    const OWNER: SystemId = Bakery::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

/// The bakery's other fact, which no diary in this file is told to listen for unless a test says so.
#[derive(Serialize, Deserialize)]
struct Sold;

impl Event for Sold {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("sold");
    const OWNER: SystemId = Bakery::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl System for Bakery {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .emitting::<Baked>()
            .emitting::<Sold>()
    }
}

struct Weather;

impl SystemIdentity for Weather {
    const ID: SystemId = SystemId::from_static("weather");
}

#[derive(Serialize, Deserialize)]
struct Rained;

impl Event for Rained {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("rained");
    const OWNER: SystemId = Weather::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl System for Weather {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>().emitting::<Rained>()
    }
}

/// Counts what it hears, on the fact's subject. It names no other pack's type.
struct Diary {
    kinds: Vec<EventTypeId>,
}

impl SystemIdentity for Diary {
    const ID: SystemId = SystemId::from_static("diary");
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Pages {
    heard: Vec<EventTypeId>,
}

owned_component! {
    component = Pages,
    owner = Diary,
    component_type = "pages",
    schema_version = 1,
}

impl System for Diary {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .owning::<Pages>()
            .subscribing_to_kinds(self.kinds.iter().cloned())
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        tables.component::<Pages>()
    }

    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        let person = event.subjects()[0];
        let mut pages = world
            .read()
            .component::<Pages>(person)
            .cloned()
            .unwrap_or_default();
        pages.heard.push(event.event_type().clone());
        world.insert(person, pages)?;
        Ok(Vec::new())
    }
}

/// A kind no installed system states.
const UNHEARD_OF: EventTypeId = EventTypeId::from_static("never-stated");

fn composed(kinds: impl IntoIterator<Item = EventTypeId>) -> World {
    let mut world = World::new();
    world.install(Bakery).expect("installs");
    world.install(Weather).expect("installs");
    world
        .install(Diary {
            kinds: kinds.into_iter().collect(),
        })
        .expect("installs without a dependency on the owners");
    world
}

fn stated<E: Event>(about: EntityId) -> Emission {
    Emission::new::<E>(Vec::new(), Visibility::Public).about(vec![about])
}

/// Ann's day: bread is baked, bread is sold, it rains.
fn lived(world: &mut World) -> EntityId {
    let ann = world
        .create_entity(EntityKey::new("ann").expect("legal"), EntityType::Person)
        .expect("created");
    world
        .genesis(
            WorldTime::EPOCH,
            vec![
                stated::<Baked>(ann),
                stated::<Sold>(ann),
                stated::<Rained>(ann),
            ],
        )
        .expect("recorded");
    ann
}

#[test]
fn a_system_hears_exactly_the_kinds_it_was_handed_once_each() {
    let mut world = composed([
        Rained::EVENT_TYPE,
        Baked::EVENT_TYPE,
        UNHEARD_OF,
        Rained::EVENT_TYPE,
    ]);
    let ann = lived(&mut world);

    let pages = world
        .components()
        .get::<Pages>(ann)
        .expect("the diary wrote");
    assert_eq!(pages.heard, [Baked::EVENT_TYPE, Rained::EVENT_TYPE]);
}

#[test]
fn a_save_resumes_under_another_order_of_the_same_kinds_and_not_under_another_set() {
    let mut original = composed([Baked::EVENT_TYPE, Rained::EVENT_TYPE]);
    lived(&mut original);
    let saved = original.snapshot().expect("snapshots");

    let mut reordered = composed([Rained::EVENT_TYPE, Baked::EVENT_TYPE, Rained::EVENT_TYPE]);
    reordered.restore(saved.clone()).expect("restores");
    assert_eq!(reordered.snapshot().expect("snapshots"), saved);

    let mut wider = composed([Baked::EVENT_TYPE, Rained::EVENT_TYPE, Sold::EVENT_TYPE]);
    let before = wider.snapshot().expect("snapshots");
    assert_eq!(
        wider.restore(saved),
        Err(KernelError::RestoredCompositionDiffers {
            position: 2,
            saved: Some(Diary::ID),
            installed: Some(Diary::ID),
        })
    );
    assert_eq!(wider.snapshot().expect("snapshots"), before);
}

#[test]
fn a_kind_named_by_type_and_listed_again_is_declared_once() {
    let declaration = SystemDeclaration::of::<Diary>()
        .subscribing_to::<Rained>()
        .subscribing_to_kinds([Rained::EVENT_TYPE, Baked::EVENT_TYPE]);

    assert_eq!(
        declaration.subscribes(),
        [Rained::EVENT_TYPE, Baked::EVENT_TYPE]
    );
}
