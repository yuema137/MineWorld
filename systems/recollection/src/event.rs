//! The one fact this pack states while running.

use mineworld_contracts::{Event, EventId, EventSchemaVersion, EventTypeId, PersonId, SystemId};
use mineworld_kernel::SystemIdentity;
use mineworld_presence::lesson::{Referent, SlotId};
use serde::{Deserialize, Serialize};

use crate::component::Row;
use crate::system::RecollectionSystem;

/// `recollection-dropped`: `person` held more than their most, so this row went before its time.
///
/// `SystemInternal`: nobody perceives what they have just forgotten. It is there for tools. A row whose
/// time is over states nothing, since the log and the rule give it back at any time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecollectionDropped {
    person: PersonId,
    subject: Referent,
    slot: SlotId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    key: Option<Referent>,
    cites: [EventId; 2],
}

impl Event for RecollectionDropped {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("recollection-dropped");
    const OWNER: SystemId = RecollectionSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl RecollectionDropped {
    pub(crate) fn new(person: PersonId, row: &Row) -> Self {
        Self {
            person,
            subject: row.subject().clone(),
            slot: row.slot().clone(),
            key: row.key().cloned(),
            cites: row.cites(),
        }
    }

    /// Whose row it was.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// What it was about.
    pub const fn subject(&self) -> &Referent {
        &self.subject
    }

    /// Its slot.
    pub const fn slot(&self) -> &SlotId {
        &self.slot
    }

    /// Its key, when the slot has one.
    pub const fn key(&self) -> Option<&Referent> {
        self.key.as_ref()
    }

    /// The first and the newest fact it stood on.
    pub const fn cites(&self) -> [EventId; 2] {
        self.cites
    }
}
