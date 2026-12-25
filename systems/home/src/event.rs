//! The fact this pack records: a person lives somewhere.

use mineworld_contracts::{
    Event, EventSchemaVersion, EventTypeId, PersonId, PlaceId, SystemId, Visibility,
};
use mineworld_kernel::{Emission, SystemIdentity};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::system::HomeSystem;

/// `person` lives at `place`.
///
/// Stated at genesis, from the person's authored `home:` section, and reduced by this pack alone into
/// [`Home`](crate::Home). Only a genesis `housed` is reduced: nothing changes a home at runtime in r1,
/// so a `housed` with any other causation is refused, as is a second one for the same person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Housed {
    person: PersonId,
    place: PlaceId,
}

impl Event for Housed {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("housed");
    const OWNER: SystemId = HomeSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl Housed {
    /// States it.
    pub const fn new(person: PersonId, place: PlaceId) -> Self {
        Self { person, place }
    }

    /// Who lives there.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// Where they live.
    pub const fn place(&self) -> PlaceId {
        self.place
    }

    /// As a fact ready to record: system-internal, about the person. Where one lives is state one
    /// already knows, not news; the person learns it from their own observation's `home` record, so
    /// every perceived stream stays as it was (`pr-home-pack.md` §5, Q3). The place is not a
    /// participant: it is not an actor in the fact.
    pub fn emission(&self) -> Emission {
        Emission::new::<Self>(codec::encode(self), Visibility::SystemInternal)
            .about(vec![self.person.entity_id()])
    }
}
