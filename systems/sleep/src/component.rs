//! The state this pack owns, and the record it discloses without storing.

use mineworld_contracts::{PersonId, PlaceId, WorldTime};
use mineworld_kernel::{OwnedBy, owned_component};
use serde::{Deserialize, Serialize};

use crate::system::SleepSystem;

/// A person is asleep. The type is published apart, so that a pack `sleep` depends on can read it.
pub use mineworld_sleep_facts::Asleep;

impl OwnedBy<SleepSystem> for Asleep {}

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
