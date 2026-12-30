//! The state this pack owns, and the record it discloses without storing.

use mineworld_contracts::{PersonId, PlaceId, ProcessId, WorldTime};
use mineworld_kernel::owned_component;
use serde::{Deserialize, Serialize};

use crate::event::How;
use crate::system::SleepSystem;

/// A person is asleep: since when, until which alarm, and the `sleep` Process that ends at it.
///
/// Written only while reducing this pack's own `alarm-set` (inserted) and `woke` (removed), so it is a
/// projection of the pack's log and replay rebuilds it. Present exactly between a `fell-asleep` and
/// the `woke` that follows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asleep {
    since: WorldTime,
    alarm: WorldTime,
    process: ProcessId,
    /// Absent for a chosen sleep, so its stored bytes are unchanged (PS-1, I-PS1-1).
    #[serde(default, skip_serializing_if = "How::is_chosen")]
    how: How,
    /// Whether the sleeper's senses are closed for this sleep (`ARC-408`): decided when they fell asleep, and written
    /// only when true, so a fact from before the rule reads as "perceives as before".
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    senses_closed: bool,
}

owned_component! {
    component = Asleep,
    owner = SleepSystem,
    component_type = "asleep",
    schema_version = 1,
}

impl Asleep {
    pub(crate) const fn new(
        since: WorldTime,
        alarm: WorldTime,
        process: ProcessId,
        how: How,
        senses_closed: bool,
    ) -> Self {
        Self {
            since,
            alarm,
            process,
            how,
            senses_closed,
        }
    }

    /// Whether the sleeper's senses are closed for this sleep. Never disclosed, not even to the sleeper.
    pub const fn senses_closed(&self) -> bool {
        self.senses_closed
    }

    /// How the sleep began: an overcome sleeper cannot ask to get up before the alarm.
    pub const fn how(&self) -> How {
        self.how
    }

    /// When the sleep began.
    pub const fn since(&self) -> WorldTime {
        self.since
    }

    /// When the alarm rings.
    pub const fn alarm(&self) -> WorldTime {
        self.alarm
    }

    /// The `sleep` Process that ends at the alarm.
    pub const fn process(&self) -> ProcessId {
        self.process
    }
}

/// The bounds of `sleep`'s `for` in force for a person where they are: what a controller, an agent or
/// a client reads instead of hard-coding them. Declared so perception keeps the record, never stored
/// on any entity: computed at disclosure from the world's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SleepTerms {
    /// The fewest minutes one may ask to sleep.
    pub shortest_minutes: u16,
    /// The most minutes one may ask to sleep.
    pub longest_minutes: u16,
}

owned_component! {
    component = SleepTerms,
    owner = SleepSystem,
    component_type = "sleep-terms",
    schema_version = 1,
}

/// One invitation to stay the night, as the guest holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StayInvitation {
    place: PlaceId,
    host: PersonId,
    until: WorldTime,
}

impl StayInvitation {
    pub(crate) const fn new(place: PlaceId, host: PersonId, until: WorldTime) -> Self {
        Self { place, host, until }
    }

    /// Where.
    pub const fn place(&self) -> PlaceId {
        self.place
    }

    /// Who asked last.
    pub const fn host(&self) -> PersonId {
        self.host
    }

    /// The first instant at which it no longer holds.
    pub const fn until(&self) -> WorldTime {
        self.until
    }
}

/// The homes a person is asked to stay the night at: at most one invitation for each place.
///
/// Written only while reducing this pack's own `invited-to-stay`, which also drops every invitation that
/// has ended, so it never holds more than one night's. One that has ended may stay here until the next
/// arrives; whoever reads it asks [`in_force`](Self::in_force).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StayInvitations {
    stays: Vec<StayInvitation>,
}

owned_component! {
    component = StayInvitations,
    owner = SleepSystem,
    component_type = "stay-invitations",
    schema_version = 1,
}

impl StayInvitations {
    pub(crate) const fn new(stays: Vec<StayInvitation>) -> Self {
        Self { stays }
    }

    /// Every invitation held, ended ones included.
    pub fn held(&self) -> &[StayInvitation] {
        &self.stays
    }

    /// Those that still hold at `now`: `now` is before their `until`.
    pub fn in_force(&self, now: WorldTime) -> impl Iterator<Item = &StayInvitation> {
        self.stays.iter().filter(move |stay| now < stay.until)
    }
}
