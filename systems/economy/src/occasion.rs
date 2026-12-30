//! When something `economy` owns next changes for a Person with time alone: its answer on the host-only
//! scheduling channel (`DECISIONS.md` `ARC-398`). Never disclosed.
//!
//! ```text
//! hours      a shop opens or closes: its `shop-stock` entry (the `open` sign and the kinds on sale, told
//!            to every living Person wherever they stand, ARC-364 N1-I6), `buy` and `propose-price` there.
//!            Exact; every shop concerns every Person
//! goods      the sign of a shop says that new goods arrive now, where shops have signs (`ARC-420`). Exact
//! proposal   a haggling proposal lapses at its `valid_until` with no fact (§5.10): its `proposals` line,
//!            the answers offered to it, and a `seller-full` refusal anybody may be shown. A lower bound:
//!            every live proposal is counted, whoever it is between
//! ```

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_kernel::WorldRead;

use crate::component::Shop;
use crate::offer::living_person;
use crate::proposal::Proposals;
use crate::system::EconomySystem;

/// The first instant strictly after `after` at which any shop of the world opens or closes; `None` when
/// no shop's hours ever change (no shop, or every shop always open or always closed) or `person` is not a
/// living Person. Exact. Host-only.
pub fn next_hours_change(
    read: &WorldRead<'_>,
    person: EntityId,
    after: WorldTime,
) -> Option<WorldTime> {
    if !living_person(read, person) {
        return None;
    }
    read.components::<Shop>()
        .filter_map(|(_, shop)| shop.hours().and_then(|hours| hours.next_change(after)))
        .min()
}

/// The first instant strictly after `after` at which some shop's sign says that new goods arrive; `None` where no sign says
/// so or `person` is not a living Person. Exact. Host-only.
pub fn next_goods(read: &WorldRead<'_>, person: EntityId, after: WorldTime) -> Option<WorldTime> {
    if !living_person(read, person) {
        return None;
    }
    read.components::<Shop>()
        .filter_map(|(_, shop)| shop.next_goods(after))
        .min()
}

/// The first instant strictly after `after` at which a proposal live at `after` lapses; `None` when none
/// is live or `person` is not a living Person. A lower bound: the proposal may be between two others, and
/// then nothing changes for `person`. Host-only.
pub fn next_proposal_lapse(
    read: &WorldRead<'_>,
    person: EntityId,
    after: WorldTime,
) -> Option<WorldTime> {
    if !living_person(read, person) {
        return None;
    }
    read.components::<Proposals>()
        .flat_map(|(_, held)| held.live(after))
        .map(|proposal| proposal.valid_until())
        .min()
}

impl mineworld_presence::OccasionProvider for EconomySystem {
    /// The earliest of [`next_hours_change`], [`next_goods`] and [`next_proposal_lapse`].
    fn next_occasion(
        &self,
        world: &WorldRead<'_>,
        person: EntityId,
        after: WorldTime,
    ) -> Option<WorldTime> {
        [
            next_hours_change(world, person, after),
            next_goods(world, person, after),
            next_proposal_lapse(world, person, after),
        ]
        .into_iter()
        .flatten()
        .min()
    }
}
