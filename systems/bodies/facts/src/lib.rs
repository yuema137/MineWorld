//! The `bodies` System Pack's `person-shoved`, published on its own.
//!
//! `sleep` reacts to it, and `ARC-28` item 3 has it decode through the owner's published type, never a local
//! copy. `mineworld-bodies` depends on `mineworld-item`, a market pack, and the rule controller links
//! `mineworld-sleep`, so `sleep` may not link it (`ARC-35` check 2). The one type `sleep` needs therefore
//! lives here, still owned by `bodies` (the `mineworld-needs-facts` precedent; #957). Nothing else belongs in
//! this crate.
//!
//! ```text
//! person-shoved { by, person }   bodies → sleep; the place
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use mineworld_contracts::{Event, EventSchemaVersion, EventTypeId, PersonId, SystemId};
use serde::{Deserialize, Serialize};

/// The system that owns this vocabulary: `bodies`. Stated here, not read off its type, because the pack's
/// crate depends on this one.
pub const BODIES: SystemId = SystemId::from_static("bodies");

/// `by` shoved `person` (step-11 SD-O6). Reduced by `bodies` into nothing: where the shoved person ended is
/// presence's `arrived`, and where they were asked to go is `stopped-short`'s `wanted`. It exists for
/// biographies, controllers and clients, as `stopped-short` does, and `sleep` wakes the person shoved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonShoved {
    by: PersonId,
    person: PersonId,
}

impl Event for PersonShoved {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("person-shoved");
    const OWNER: SystemId = BODIES;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl PersonShoved {
    /// `by` shoved `person`. Only `bodies` states it, by its `shove`.
    pub const fn new(by: PersonId, person: PersonId) -> Self {
        Self { by, person }
    }

    /// Who shoved.
    pub const fn by(&self) -> PersonId {
        self.by
    }

    /// Who was shoved.
    pub const fn person(&self) -> PersonId {
        self.person
    }
}
