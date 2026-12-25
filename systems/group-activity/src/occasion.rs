//! When an invitation a Person holds or made stops being answerable: `group-activity`'s answer on the host-only
//! scheduling channel (`DECISIONS.md` `ARC-398`). Never disclosed.
//!
//! An invitation is open until its `until` inclusive ([`Invitation::is_open_at`](crate::Invitation::is_open_at)),
//! and perception reads the instant: one second later, accept and decline are no longer offered, though no
//! fact says so, and the inviter is no longer shown that they asked. That instant is the only change this pack's offers and disclosures make with time alone —
//! an activity's end and every membership change are facts.

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_kernel::WorldRead;

use crate::component::{Invitation, Invitations, SentInvitation, SentInvitations};
use crate::system::GroupActivitySystem;

/// The first instant strictly after `after` at which an invitation `person` holds or made lapses
/// (its `until` plus one second); `None` when there is none still open. Exact. Host-only.
pub fn next_offer_change(
    read: &WorldRead<'_>,
    person: EntityId,
    after: WorldTime,
) -> Option<WorldTime> {
    let held = read.component::<Invitations>(person);
    let held = held.into_iter().flat_map(Invitations::pending);
    let sent = read.component::<SentInvitations>(person);
    let sent = sent.into_iter().flat_map(SentInvitations::sent);
    held.map(Invitation::until)
        .chain(sent.map(SentInvitation::until))
        .map(|until| WorldTime::from_seconds(until.seconds() + 1))
        .filter(|lapse| *lapse > after)
        .min()
}

impl mineworld_presence::OccasionProvider for GroupActivitySystem {
    /// [`next_offer_change`]: when an invitation next lapses.
    fn next_occasion(
        &self,
        world: &WorldRead<'_>,
        person: EntityId,
        after: WorldTime,
    ) -> Option<WorldTime> {
        next_offer_change(world, person, after)
    }
}
