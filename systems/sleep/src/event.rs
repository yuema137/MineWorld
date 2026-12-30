//! The facts this pack records.
//!
//! All are this pack's own state changes, reduced by it alone: `alarm-set` writes [`Asleep`], `woke`
//! removes it, `invited-to-stay` writes the guest's [`StayInvitations`]. `fell-asleep` writes nothing; it is what the room perceives, and it carries no
//! alarm (step-35 §4.1). None has a public constructor: only this pack states them.
//!
//! [`Asleep`]: crate::Asleep
//! [`StayInvitations`]: crate::StayInvitations

use mineworld_contracts::{
    Event, EventSchemaVersion, EventTypeId, PersonId, PlaceId, SystemId, WorldTime,
};
use mineworld_kernel::SystemIdentity;
use serde::{Deserialize, Serialize};

use crate::system::SleepSystem;

/// How a sleep began (PS-1 D-PS1-5): asked for, or overcome by sleep where one was.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum How {
    /// The sleeper asked: `sleep` or `sleep-until`.
    #[default]
    Chosen,
    /// needs' `overcome-by-sleep`: the person could not keep awake.
    Overcome,
}

impl How {
    /// Whether the sleep was asked for: the form written as no field at all, so a chosen sleep's facts
    /// and state are the bytes they were before PS-1 (I-PS1-1).
    pub const fn is_chosen(&self) -> bool {
        matches!(self, Self::Chosen)
    }
}

/// `person` fell asleep at `place`, `how`. Perceived by the place unless the world's list narrows it to
/// the participants (`how` too: one can see somebody collapse onto a bench). Not biographical unless
/// the list says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FellAsleep {
    person: PersonId,
    place: PlaceId,
    #[serde(default, skip_serializing_if = "How::is_chosen")]
    how: How,
}

impl Event for FellAsleep {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("fell-asleep");
    const OWNER: SystemId = SleepSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl FellAsleep {
    pub(crate) const fn new(person: PersonId, place: PlaceId, how: How) -> Self {
        Self { person, place, how }
    }

    /// How the sleep began.
    pub const fn how(&self) -> How {
        self.how
    }

    /// Who.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// Where.
    pub const fn place(&self) -> PlaceId {
        self.place
    }
}

/// `person`'s alarm is set for `alarm`. Stated with `fell-asleep`, to the sleeper alone, so that the
/// alarm never reaches the room and replay still rebuilds [`Asleep`](crate::Asleep). Never
/// biographical; its audience is not a world's choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlarmSet {
    person: PersonId,
    alarm: WorldTime,
    /// How the sleep began, so that replay rebuilds it into [`Asleep`](crate::Asleep) (PS-1).
    #[serde(default, skip_serializing_if = "How::is_chosen")]
    how: How,
    /// Whether the sleeper's senses are closed for this sleep (`ARC-408`): decided when they fell asleep, and written
    /// only when true, so a fact from before the rule reads as "perceives as before".
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    senses_closed: bool,
}

impl Event for AlarmSet {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("alarm-set");
    const OWNER: SystemId = SleepSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl AlarmSet {
    pub(crate) const fn new(
        person: PersonId,
        alarm: WorldTime,
        how: How,
        senses_closed: bool,
    ) -> Self {
        Self {
            person,
            alarm,
            how,
            senses_closed,
        }
    }

    /// Whether the sleeper's senses are closed for this sleep.
    pub const fn senses_closed(&self) -> bool {
        self.senses_closed
    }

    /// How the sleep began.
    pub const fn how(&self) -> How {
        self.how
    }

    /// Whose.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// When it rings.
    pub const fn alarm(&self) -> WorldTime {
        self.alarm
    }
}

/// Why a sleep ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WokeReason {
    /// The alarm rang.
    Alarm,
    /// The sleeper asked to get up (`wake`).
    Asked,
    /// Somebody spoke to the sleeper, and the world's `woken_by_talk` held.
    Addressed,
    /// The sleeper acted: walked (presence's `arrived`) or spoke (conversation's `spoke`).
    Acted,
}

/// `person` woke after `slept` seconds asleep, for `reason`. Perceived by the place the sleeper is in
/// at that instant unless the world's list narrows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Woke {
    person: PersonId,
    slept: u64,
    reason: WokeReason,
}

impl Event for Woke {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("woke");
    const OWNER: SystemId = SleepSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl Woke {
    pub(crate) const fn new(person: PersonId, slept: u64, reason: WokeReason) -> Self {
        Self {
            person,
            slept,
            reason,
        }
    }

    /// Who.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// Whole seconds asleep: the instant of this fact less the instant the sleep began.
    pub const fn slept(&self) -> u64 {
        self.slept
    }

    /// Why.
    pub const fn reason(&self) -> WokeReason {
        self.reason
    }
}

/// `host` asked `guest` to stay the night at `place`, the host's home, until `until`. To the two of them
/// alone. Not biographical unless the world's list says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvitedToStay {
    host: PersonId,
    guest: PersonId,
    place: PlaceId,
    until: WorldTime,
}

impl Event for InvitedToStay {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("invited-to-stay");
    const OWNER: SystemId = SleepSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl InvitedToStay {
    pub(crate) const fn new(
        host: PersonId,
        guest: PersonId,
        place: PlaceId,
        until: WorldTime,
    ) -> Self {
        Self {
            host,
            guest,
            place,
            until,
        }
    }

    /// Who asked: somebody who lives at [`place`](Self::place).
    pub const fn host(&self) -> PersonId {
        self.host
    }

    /// Who may stay.
    pub const fn guest(&self) -> PersonId {
        self.guest
    }

    /// Where.
    pub const fn place(&self) -> PlaceId {
        self.place
    }

    /// The first instant at which the guest may no longer go to bed there.
    pub const fn until(&self) -> WorldTime {
        self.until
    }
}
