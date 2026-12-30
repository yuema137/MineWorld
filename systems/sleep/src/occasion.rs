//! When what a Person is offered or shown about sleep next changes with time alone: `sleep`'s answer on the
//! host-only scheduling channel (`DECISIONS.md` `ARC-398`). Never disclosed.
//!
//! Awake, `sleep-until` is offered for one morning `at` ([`morning_after`](crate::offer)), refused while
//! that morning is more than `longest_minutes` ahead. Three instants change what is offered with no fact:
//!
//! ```text
//! at − longest     the refusal lifts: the offer becomes complete
//! at − shortest    the morning is no longer strictly more than the shortest sleep ahead: the offer moves
//!                  to the next day's morning (and is refused again unless that is within the longest)
//! ```
//!
//! Awake or asleep, and wherever they are, an invitation to stay that a Person holds leaves their
//! `stay-invitations` at its `until`; where it was their bed, both offers are refused from then on. One that they made
//! leaves their `sent-stays` in the same way.
//!
//! Asleep, `sleep` and `sleep-until` are refused `Busy` and `wake` depends on how the sleep began: every
//! change of an offer is a fact (`woke`). The refusal's detail text names the instant it was asked at; it is wording for
//! a reader, not a change of the offer.

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_kernel::WorldRead;

use crate::component::{Asleep, SentStay, SentStays, StayInvitation, StayInvitations};
use crate::interactions::terms;
use crate::offer::morning_after;
use crate::system::{SleepSystem, living_person, located};

/// The first instant strictly after `after` at which an invitation `person` holds or has made ends, or at which their
/// `sleep-until` offer changes: it becomes available, or its morning moves to the next day. The offer's
/// instants are asked only of a living, located Person who is awake. Exact. Host-only.
pub fn next_offer_change(
    read: &WorldRead<'_>,
    person: EntityId,
    after: WorldTime,
) -> Option<WorldTime> {
    let invited = read
        .component::<StayInvitations>(person)
        .and_then(|held| held.in_force(after).map(StayInvitation::until).min());
    let asked = read
        .component::<SentStays>(person)
        .and_then(|sent| sent.in_force(after).map(SentStay::until).min());
    invited
        .into_iter()
        .chain(asked)
        .chain(next_morning_change(read, person, after))
        .min()
}

/// The first instant strictly after `after` at which `person`'s `sleep-until` offer changes.
fn next_morning_change(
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
    [bounds.longest_minutes, bounds.shortest_minutes]
        .into_iter()
        .map(|minutes| WorldTime::from_seconds(morning - i64::from(minutes) * 60))
        .filter(|instant| *instant > after)
        .min()
}

impl mineworld_presence::OccasionProvider for SleepSystem {
    /// [`next_offer_change`]: when an invitation held next ends, or `sleep-until` becomes available or moves
    /// to another morning.
    fn next_occasion(
        &self,
        world: &WorldRead<'_>,
        person: EntityId,
        after: WorldTime,
    ) -> Option<WorldTime> {
        next_offer_change(world, person, after)
    }
}
