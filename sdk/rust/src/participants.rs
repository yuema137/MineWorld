//! Who took part in a fact.

use mineworld_contracts::{EntityId, EntityType};
use mineworld_kernel::WorldRead;

/// The people among `concerned`, in that order: what a pack gives an emission's `with_participants` when a fact concerns
/// entities that may not be people, such as the two ends of a payment.
///
/// A person's memory reads the participants as who was there. A shop, an employer or a place is nobody one meets: the
/// fact is about it, so it belongs among the subjects.
pub fn people(
    world: &WorldRead<'_>,
    concerned: impl IntoIterator<Item = EntityId>,
) -> Vec<EntityId> {
    concerned
        .into_iter()
        .filter(|id| {
            world
                .entity(*id)
                .is_some_and(|record| record.entity_type() == EntityType::Person)
        })
        .collect()
}
