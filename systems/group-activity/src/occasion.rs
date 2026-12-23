//! When an invitation a Person holds stops being answerable: `group-activity`'s answer on the host-only
//! scheduling channel (`DECISIONS.md` `ARC-398`). Never disclosed.
//!
//! An invitation is open until its `until` inclusive ([`Invitation::is_open_at`](crate::Invitation::is_open_at)),
//! and perception reads the instant: one second later, accept and decline are no longer offered, though no
//! fact says so. That instant is the only change this pack's offers and disclosures make with time alone —
//! an activity's end and every membership change are facts.

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_kernel::WorldRead;

use crate::component::Invitations;
use crate::system::GroupActivitySystem;

/// The first instant strictly after `after` at which an invitation `person` holds lapses (its `until`
/// plus one second); `None` when they hold none still open. Exact. Host-only.
pub fn next_offer_change(
    read: &WorldRead<'_>,
    person: EntityId,
    after: WorldTime,
) -> Option<WorldTime> {
    read.component::<Invitations>(person)?
        .pending()
        .iter()
        .map(|invitation| WorldTime::from_seconds(invitation.until().seconds() + 1))
        .filter(|lapse| *lapse > after)
        .min()
}

impl mineworld_presence::OccasionProvider for GroupActivitySystem {
    /// [`next_offer_change`]: when accept and decline are next withdrawn for a lapsed invitation.
    fn next_occasion(
        &self,
        world: &WorldRead<'_>,
        person: EntityId,
        after: WorldTime,
    ) -> Option<WorldTime> {
        next_offer_change(world, person, after)
    }
}
