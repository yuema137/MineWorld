//! The facts this pack records — only what a biography or a client can name (`step-09-social.md` Q5).

use mineworld_contracts::{Event, EventSchemaVersion, EventTypeId, PersonId, SystemId, Visibility};
use mineworld_kernel::{Emission, SystemIdentity};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::level::Level;
use crate::system::RelationshipsSystem;

/// `person` now knows `counterpart`: the `knows` edge was formed. Once per formation: a counterpart
/// the acquaintance cap evicted ([`AcquaintanceForgotten`]) and met again is stated again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BecameAcquainted {
    person: PersonId,
    counterpart: PersonId,
}

impl Event for BecameAcquainted {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("became-acquainted");
    const OWNER: SystemId = RelationshipsSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl BecameAcquainted {
    /// States it.
    pub const fn new(person: PersonId, counterpart: PersonId) -> Self {
        Self {
            person,
            counterpart,
        }
    }

    /// Who now knows somebody.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// Whom.
    pub const fn counterpart(&self) -> PersonId {
        self.counterpart
    }
}

/// `person` already knew `counterpart` when the world began, at these values (`ARC-400`).
///
/// Stated at genesis, from `person`'s authored `knows:` section, and reduced by this pack alone; with any
/// other causation it is refused. Prior history, not a meeting: neither a `became-acquainted` nor a
/// `relationship-changed` goes with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcquaintanceAuthored {
    person: PersonId,
    counterpart: PersonId,
    familiarity: i32,
    regard: i32,
}

impl Event for AcquaintanceAuthored {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("acquaintance-authored");
    const OWNER: SystemId = RelationshipsSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl AcquaintanceAuthored {
    /// States it.
    pub const fn new(
        person: PersonId,
        counterpart: PersonId,
        familiarity: i32,
        regard: i32,
    ) -> Self {
        Self {
            person,
            counterpart,
            familiarity,
            regard,
        }
    }

    /// Who knew somebody.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// Whom.
    pub const fn counterpart(&self) -> PersonId {
        self.counterpart
    }

    /// How well, `0..=1000`.
    pub const fn familiarity(&self) -> i32 {
        self.familiarity
    }

    /// What `person` thought of them, `-1000..=1000`.
    pub const fn regard(&self) -> i32 {
        self.regard
    }

    /// As a fact ready to record: about `person`, perceived by `person` and nobody else. The counterpart is
    /// neither a subject nor a participant, because how one person regards another is theirs to know
    /// (`INV-13`).
    pub fn emission(&self) -> Emission {
        Emission::new::<Self>(codec::encode(self), Visibility::Participants)
            .about(vec![self.person.entity_id()])
            .with_participants(vec![self.person.entity_id()])
    }
}

/// `person` no longer knows `counterpart`: a new acquaintance took them past the number of people they
/// keep (`known_at_most`), and `counterpart` was the weakest tie — their entry and `knows` edge are
/// gone (`ARC-86`, §5.5). Caused by the fact that formed the new acquaintance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcquaintanceForgotten {
    person: PersonId,
    counterpart: PersonId,
}

impl Event for AcquaintanceForgotten {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("acquaintance-forgotten");
    const OWNER: SystemId = RelationshipsSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl AcquaintanceForgotten {
    /// States it.
    pub const fn new(person: PersonId, counterpart: PersonId) -> Self {
        Self {
            person,
            counterpart,
        }
    }

    /// Who forgot somebody.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// Whom.
    pub const fn counterpart(&self) -> PersonId {
        self.counterpart
    }
}

/// How `person` stands with `counterpart` crossed a level boundary, up or down.
///
/// Not stated for a change of value that stays within a level: those are reductions of logged facts,
/// derivable from the log, and a fact per change would double a run's history to say nothing a reader
/// can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelationshipChanged {
    person: PersonId,
    counterpart: PersonId,
    from: Level,
    to: Level,
}

impl Event for RelationshipChanged {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("relationship-changed");
    const OWNER: SystemId = RelationshipsSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl RelationshipChanged {
    /// States it.
    pub const fn new(person: PersonId, counterpart: PersonId, from: Level, to: Level) -> Self {
        Self {
            person,
            counterpart,
            from,
            to,
        }
    }

    /// Whose regard changed.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// For whom.
    pub const fn counterpart(&self) -> PersonId {
        self.counterpart
    }

    /// The level before.
    pub const fn from(&self) -> Level {
        self.from
    }

    /// The level after.
    pub const fn to(&self) -> Level {
        self.to
    }
}
