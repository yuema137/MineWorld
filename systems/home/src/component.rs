//! The state this pack owns: where a person lives.

use mineworld_contracts::PlaceId;
use mineworld_kernel::owned_component;
use serde::{Deserialize, Serialize};

use crate::system::HomeSystem;

/// A Person's home: their usual residence, one Place.
///
/// Serialized as `{ "place": <PlaceId> }`, an object, which is what an observation reader takes a
/// component payload to be. One per Person in r1; any number of Persons may name the same Place, and
/// those Persons are housemates ([`residents_of`](crate::residents_of)). Written once, at genesis, by
/// reducing [`Housed`](crate::Housed), and never removed in r1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Home {
    place: PlaceId,
}

impl Home {
    /// A home at `place`.
    pub const fn new(place: PlaceId) -> Self {
        Self { place }
    }

    /// The Place this person lives in.
    pub const fn place(&self) -> PlaceId {
        self.place
    }
}

owned_component! {
    component = Home,
    owner = HomeSystem,
    component_type = "home",
    schema_version = 1,
}
