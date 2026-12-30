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
    ) -> Self {
        Self {
            since,
            alarm,
            process,
            how,
        }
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

    /// Who asked.
    pub const fn host(&self) -> PersonId {
        self.host
    }

    /// The first instant at which it no longer holds.
    pub const fn until(&self) -> WorldTime {
        self.until
    }
}

/// The homes a person is asked to stay the night at: at most one invitation for each host and place.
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

/// One invitation to stay the night, as the host who made it holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SentStay {
    guest: PersonId,
    place: PlaceId,
    until: WorldTime,
}

impl SentStay {
    pub(crate) const fn new(guest: PersonId, place: PlaceId, until: WorldTime) -> Self {
        Self {
            guest,
            place,
            until,
        }
    }

    /// Who was asked.
    pub const fn guest(&self) -> PersonId {
        self.guest
    }

    /// Where.
    pub const fn place(&self) -> PlaceId {
        self.place
    }

    /// The first instant at which it no longer holds.
    pub const fn until(&self) -> WorldTime {
        self.until
    }
}

/// The invitations to stay that a person has made: at most one for each guest and place, sorted. The host's side of
/// [`StayInvitations`], written beside it while reducing `invited-to-stay`, and disclosed to the host alone (LT-s r4). It
/// does not say whether the guest came. One that has ended may stay here until the next is made.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentStays {
    sent: Vec<SentStay>,
}

owned_component! {
    component = SentStays,
    owner = SleepSystem,
    component_type = "sent-stays",
    schema_version = 1,
}

impl SentStays {
    pub(crate) fn new(mut sent: Vec<SentStay>) -> Self {
        sent.sort_unstable();
        Self { sent }
    }

    /// Every invitation held, ended ones included.
    pub fn held(&self) -> &[SentStay] {
        &self.sent
    }

    /// Those that still hold at `now`: `now` is before their `until`.
    pub fn in_force(&self, now: WorldTime) -> impl Iterator<Item = &SentStay> {
        self.sent.iter().filter(move |stay| now < stay.until)
    }
}
