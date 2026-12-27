//! When a Person's day next moves on: `schedule`'s answer on the host-only scheduling channel (`ARC-398`).
//!
//! A part's start is also a fact, `agenda-changed`, recorded at that very instant, so a seat consulted on what
//! its Person perceives needs no answer from here. A seat hosted by another process does: it is shown its
//! Person at its host's steps, and this is what has the host show it the new part when the part begins rather
//! than at the next step (`pr-mt2-drive-occasions.md` D-MT2-7).

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_kernel::WorldRead;

use crate::component::Agenda;
use crate::system::ScheduleSystem;

/// The first instant after `after` at which the next part of `person`'s day begins. Exact: the Agenda in force
/// ends then. The instant itself, never a lead time.
pub fn next_part_start(
    read: &WorldRead<'_>,
    person: EntityId,
    after: WorldTime,
) -> Option<WorldTime> {
    let until = read.component::<Agenda>(person)?.until();
    (until > after).then_some(until)
}

impl mineworld_presence::OccasionProvider for ScheduleSystem {
    /// [`next_part_start`].
    fn next_occasion(
        &self,
        world: &WorldRead<'_>,
        person: EntityId,
        after: WorldTime,
    ) -> Option<WorldTime> {
        next_part_start(world, person, after)
    }
}
