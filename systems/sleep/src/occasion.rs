//! When what a Person is offered about sleep next changes with time alone: `sleep`'s answer on the
//! host-only scheduling channel (`DECISIONS.md` `ARC-398`). Never disclosed.
//!
//! Awake, `sleep-until` is offered for one morning `at` ([`morning_after`](crate::offer)), refused while
//! that morning is more than `longest_minutes` ahead. Three instants change what is offered with no fact:
//!
//! ```text
//! at − longest     the refusal lifts: the offer becomes complete
//! at − shortest    the morning is no longer strictly more than the shortest sleep ahead: the offer moves
//!                  to the next day's morning (and is refused again unless that is within the longest)
//! until            the invitation a guest sleeps here by ends: both offers are refused for the place
//! ```
//!
//! Asleep, `sleep` and `sleep-until` are refused `Busy` and `wake` depends on how the sleep began: every
//! change is a fact (`woke`). The refusal's detail text names the instant it was asked at; it is wording for
//! a reader, not a change of the offer.

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_kernel::WorldRead;

use crate::component::Asleep;
use crate::interactions::terms;
use crate::offer::morning_after;
use crate::place::{Grounds, grounds};
use crate::system::{SleepSystem, living_person, located};

/// The first instant strictly after `after` at which `person`'s `sleep-until` offer changes: it becomes
/// available, or its morning moves to the next day; or at which both sleeps are refused, because the
/// invitation `person` may sleep here by ends. `None` for anybody but a living, located Person who is
/// awake. Exact. Host-only.
pub fn next_offer_change(
    read: &WorldRead<'_>,
    person: EntityId,
    after: WorldTime,
) -> Option<WorldTime> {
    if !living_person(read, person) || read.has_component::<Asleep>(person) {
        return None;
    }
    let here = located(read, person)?;
    let bounds = terms(read, person, here);
    let morning = morning_after(after, &bounds).seconds();
    let invited = match grounds(read, person, here) {
        Some(Grounds::Invited(until)) => Some(until),
        Some(Grounds::Standing) | None => None,
    };
    [bounds.longest_minutes, bounds.shortest_minutes]
        .into_iter()
        .map(|minutes| WorldTime::from_seconds(morning - i64::from(minutes) * 60))
        .chain(invited)
        .filter(|instant| *instant > after)
        .min()
}

impl mineworld_presence::OccasionProvider for SleepSystem {
    /// [`next_offer_change`]: when `sleep-until` next becomes available or moves to another morning.
    fn next_occasion(
        &self,
        world: &WorldRead<'_>,
        person: EntityId,
        after: WorldTime,
    ) -> Option<WorldTime> {
        next_offer_change(world, person, after)
    }
}
