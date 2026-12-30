//! The installable system: what it declares, the one fact it reduces, what it discloses, and the read
//! API other packs use.

use mineworld_contracts::{
    Causation, ComponentRecord, EntityId, EntityType, Event, EventEnvelope, EventTypeId, PersonId,
    PlaceId, Rejection, RejectionCode, SystemId,
};
use mineworld_kernel::{
    Declarations, Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion,
    WorldRead, WorldView,
};
use mineworld_presence::{OwnPlace, PerceptionProvider};
use mineworld_sdk::SystemPack;
use serde_json::Value;

use crate::codec;
use crate::component::Home;
use crate::event::Housed;

/// Which of this pack's facts belong in a person's objective biography (`ARC-29`): none. Being housed
/// at genesis is a starting condition, not an event in a life.
pub const BIOGRAPHICAL: &[EventTypeId] = &[];

/// The codes this pack refuses a `housed` with, each a `Rejection::System` inside
/// `KernelError::FactRefusedByOwner`.
pub mod code {
    use mineworld_contracts::RejectionCode;

    /// A `housed` not caused by genesis: nothing changes a home at runtime in r1.
    pub const HOUSED_AFTER_GENESIS: RejectionCode =
        RejectionCode::from_static("housed-after-genesis");
    /// The fact's person is not a Person of this world.
    pub const NOT_A_PERSON: RejectionCode = RejectionCode::from_static("not-a-person");
    /// The fact's place is not a Place of this world.
    pub const NOT_A_PLACE: RejectionCode = RejectionCode::from_static("not-a-place");
    /// The person already has a home: one per Person in r1, never overwritten.
    pub const ALREADY_HOUSED: RejectionCode = RejectionCode::from_static("already-housed");
}

/// Where people live.
#[derive(Default)]
pub struct HomeSystem;

impl SystemIdentity for HomeSystem {
    const ID: SystemId = SystemId::from_static("home");
}

/// What the build needs to know about this pack beyond [`System`] (`DECISIONS.md` `ARC-33`): its
/// biographical facts (none), and the `home:` section of a person's file, which its
/// `AuthoredSection` impl (`src/section.rs`) describes.
impl SystemPack for HomeSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    const BIOGRAPHICAL: &'static [EventTypeId] = BIOGRAPHICAL;
    mineworld_sdk::owns_section!();
}

impl System for HomeSystem {
    const VERSION: SystemVersion = SystemVersion::new(1);

    /// No dependency, no action, no process: a home is stated at genesis and reduced here.
    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .owning::<Home>()
            .emitting_internal::<Housed>()
            .subscribing_to::<Housed>()
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        tables.component::<Home>()
    }

    /// Reduces `housed` into the person's [`Home`], the only write this pack makes, after refusing by
    /// name a `housed` not caused by genesis, one whose person or place is not what it says, and a
    /// second one for a person who already has a home.
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        if *event.event_type() != Housed::EVENT_TYPE {
            return Ok(Vec::new());
        }
        let housed: Housed = codec::event_payload(event.payload())?;
        let person = housed.person().entity_id();
        if *event.caused_by() != Causation::WorldGenesis {
            return Err(refused(
                code::HOUSED_AFTER_GENESIS,
                format!(
                    "person #{} may be housed only at genesis; nothing changes a home at runtime",
                    person.raw()
                ),
            ));
        }
        let read = world.read();
        if !is_a(&read, person, EntityType::Person) {
            return Err(refused(
                code::NOT_A_PERSON,
                format!("entity #{} is not a person", person.raw()),
            ));
        }
        let place = housed.place().entity_id();
        if !is_a(&read, place, EntityType::Place) {
            return Err(refused(
                code::NOT_A_PLACE,
                format!("entity #{} is not a place", place.raw()),
            ));
        }
        if read.component::<Home>(person).is_some() {
            return Err(refused(
                code::ALREADY_HOUSED,
                format!("person #{} already has a home", person.raw()),
            ));
        }
        world.insert(person, Home::new(housed.place()))?;
        Ok(Vec::new())
    }
}

/// Whether `entity` exists and is of `entity_type`.
fn is_a(world: &WorldRead<'_>, entity: EntityId, entity_type: EntityType) -> bool {
    world
        .entity(entity)
        .is_some_and(|record| record.entity_type() == entity_type)
}

/// This pack's refusal of a `housed`, by its code (the employment precedent).
fn refused(code: RejectionCode, detail: String) -> KernelError {
    KernelError::FactRefusedByOwner {
        system: HomeSystem::ID,
        event_type: Housed::EVENT_TYPE,
        reason: Rejection::System {
            code,
            detail: Some(detail),
        },
    }
}

impl PerceptionProvider for HomeSystem {
    /// A person's [`Home`], **to that person and nobody else**: not to a housemate, not to someone
    /// standing in the home, not to anyone who perceives them. Where one lives is one's own to know
    /// (`pr-home-pack.md` §7, Q2). The payload is the component as stored.
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        if observer != subject {
            return Vec::new();
        }
        world
            .component::<Home>(subject)
            .map(|home| ComponentRecord::new::<Home>(subject, codec::to_value(home)))
            .into_iter()
            .collect()
    }

    /// The person's home.
    fn own_places(&self, world: &WorldRead<'_>, person: EntityId) -> Vec<OwnPlace> {
        world
            .component::<Home>(person)
            .map(|home| OwnPlace::by::<Home>(home.place()))
            .into_iter()
            .collect()
    }
}

/// The home of `person`, if the world records one.
///
/// `None` for a person without a home, and for everyone in a world that does not enable `home`. It
/// reports a recorded home and nothing more: not that the person is alive, present, awake or
/// reachable. A consumer that needs a living person asks that person's owner, never this pack.
pub fn home_of(world: &WorldRead<'_>, person: PersonId) -> Option<PlaceId> {
    world.component::<Home>(person.entity_id()).map(Home::place)
}

/// Every Person whose home is `place`, in ascending [`PersonId`] order; empty when nobody lives there,
/// and in a world that does not enable `home`.
///
/// A scan of every recorded home: O(people with a home). Like [`home_of`] it makes no liveness claim.
pub fn residents_of(world: &WorldRead<'_>, place: PlaceId) -> Vec<PersonId> {
    let mut residents: Vec<PersonId> = world
        .components::<Home>()
        .filter(|(_, home)| home.place() == place)
        .filter_map(|(person, _)| PersonId::new(person, EntityType::Person).ok())
        .collect();
    residents.sort_unstable();
    residents
}
