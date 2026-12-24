//! `Teller`: a provider that teaches whatever a test says, and may break every rule.
//!
//! It states a `told` fact whose payload says what it teaches, to whoever the test says. It is a test process's
//! whole catalog of lessons, so the files that use it do not use the real owners' (`ARC-62`: one build, one
//! catalog).

#![allow(dead_code)]

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionTypeId, EntityId, EntityKey, EntityType,
    Event, EventEnvelope, EventSchemaVersion, EventTypeId, Location, PersonId, PlaceId, Rejection,
    RejectionCode, SystemId, Visibility, Wording, WorldTime,
};
use mineworld_kernel::{
    Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, World,
    WorldRead, WorldView,
};
use mineworld_presence::lesson::{
    Lesson, LessonProvider, LessonSource, LessonValue, Referent, SlotDeclaration, SlotId,
    register_lessons,
};
use mineworld_presence::{PerceptionProvider, PresenceSystem, arrival};
use mineworld_recollection::{
    LESSON_UNBOUNDED, LESSONS_REFUSED, RecollectionDropped, RecollectionSystem, Row,
    SLOT_UNDECLARED, rows_of,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const DAY: i64 = 86_400;
pub const SEEN: SlotId = SlotId::from_static("teller.seen");
pub const KEPT: SlotId = SlotId::from_static("teller.kept");
pub const DECREED: SlotId = SlotId::from_static("teller.decreed");
pub const UNDECLARED: SlotId = SlotId::from_static("teller.undeclared");

pub struct Teller;

impl SystemIdentity for Teller {
    const ID: SystemId = SystemId::from_static("teller");
}

/// What a `told` fact teaches everybody it reaches.
#[derive(Clone, Serialize, Deserialize)]
pub struct Told {
    pub slot: SlotId,
    /// One lesson each, about a thing of this name.
    pub about: Vec<String>,
    pub value: Value,
    pub audience: Audience,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum Audience {
    Room,
    Everybody,
    Nobody,
}

impl Event for Told {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("told");
    const OWNER: SystemId = Teller::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

#[derive(Clone, Serialize, Deserialize)]
struct Tell(Told);

impl Action for Tell {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("tell");
    const OWNER: SystemId = Teller::ID;
}

impl System for Teller {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .providing::<Tell>()
            .emitting::<Told>()
    }

    fn validate(&self, _: &WorldRead<'_>, _: &ActionIntent) -> Result<(), Rejection> {
        Ok(())
    }

    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let bytes = intent.payload().payload_for::<Tell>().expect("a tell");
        let Tell(told) = serde_json::from_slice(bytes).expect("decodes");
        let read = world.read();
        let room = mineworld_presence::audience::Whereabouts::from_world(&read)
            .place_of(intent.actor())
            .expect("the teller is somewhere");
        let visibility = match told.audience {
            Audience::Room => Visibility::Place(room),
            Audience::Everybody => Visibility::Public,
            Audience::Nobody => Visibility::SystemInternal,
        };
        Ok(vec![Emission::new::<Told>(
            serde_json::to_vec(&told).expect("encodes"),
            visibility,
        )])
    }
}

impl LessonProvider for Teller {
    fn lessons_of(&self) -> SystemId {
        Self::ID
    }

    fn slots(&self) -> Vec<SlotDeclaration> {
        vec![
            SlotDeclaration::ordinary(SEEN),
            SlotDeclaration::ordinary(KEPT).lasting(),
            SlotDeclaration::ordinary(DECREED).from_public_facts(),
        ]
    }

    fn taught_by(&self) -> Vec<EventTypeId> {
        vec![Told::EVENT_TYPE]
    }

    fn teaches(&self, _: &WorldRead<'_>, fact: &EventEnvelope, _: EntityId) -> Vec<Lesson> {
        let bytes = fact.payload().payload_for::<Told>().expect("a told");
        let told: Told = serde_json::from_slice(bytes).expect("decodes");
        told.about
            .iter()
            .map(|id| Lesson {
                subject: Referent::named("thing", id),
                slot: told.slot.clone(),
                key: None,
                value: LessonValue::of(&told.value),
                source: LessonSource::Witnessed,
            })
            .collect()
    }

    fn words_lesson(&self, _: &WorldRead<'_>, _: EntityId, _: &Lesson) -> Option<Wording> {
        None
    }
}

/// Ann (who tells) and Ben in the hall, Carl in the yard.
pub struct Hall {
    pub world: World,
    pub ann: EntityId,
    pub ben: EntityId,
    pub carl: EntityId,
    next: u64,
}

pub fn hall() -> Hall {
    register_lessons(vec![Box::new(Teller)]);
    let mut world = World::new();
    world.install(PresenceSystem).expect("installs");
    world.install(Teller).expect("installs");
    world.install(RecollectionSystem).expect("installs");
    let mut create = |name: &str, kind: EntityType| {
        world
            .create_entity(EntityKey::new(name).expect("a key"), kind)
            .expect("created")
    };
    let (hall, yard) = (
        create("hall", EntityType::Place),
        create("yard", EntityType::Place),
    );
    let people = ["ann", "ben", "carl"].map(|name| create(name, EntityType::Person));
    let arrivals = people
        .iter()
        .zip([hall, hall, yard])
        .map(|(person, place)| {
            arrival(
                &world.read(),
                PersonId::new(*person, EntityType::Person).expect("a person"),
                Location::in_place(PlaceId::new(place, EntityType::Place).expect("a place")),
            )
            .expect("admitted")
        })
        .collect();
    world.genesis(WorldTime::EPOCH, arrivals).expect("begins");
    let [ann, ben, carl] = people;
    Hall {
        world,
        ann,
        ben,
        carl,
        next: 1,
    }
}

impl Hall {
    pub fn tells(&mut self, told: Told, at: i64) -> Result<Vec<EventEnvelope>, KernelError> {
        let at = WorldTime::from_seconds(at);
        let _ = self.world.advance_to(at)?;
        let intent = ActionIntent::new(
            ActionId::from_raw(self.next),
            self.ann,
            ActionRecord::new::<Tell>(serde_json::to_vec(&Tell(told)).expect("encodes")),
            at,
        );
        self.next += 1;
        Ok(self.world.dispatch(&intent, at)?.events().to_vec())
    }

    pub fn rows(&self, person: EntityId) -> Vec<Row> {
        rows_of(&self.world.read(), person).to_vec()
    }
}

pub fn told(slot: &SlotId, about: &[&str], value: Value, audience: Audience) -> Told {
    Told {
        slot: slot.clone(),
        about: about.iter().map(|id| (*id).to_owned()).collect(),
        value,
        audience,
    }
}
