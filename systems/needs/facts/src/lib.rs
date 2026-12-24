//! The `needs` System Pack's `overcome-by-sleep`, published on its own.
//!
//! `needs` hears `sleep`'s `fell-asleep` and `woke`, so `mineworld-needs` depends on `mineworld-sleep`.
//! `sleep` reacts to `overcome-by-sleep`, and `ARC-28` item 3 has it decode through the owner's published
//! type, never a local copy. Both at once would be a Cargo cycle, so the one type `sleep` needs lives
//! here, still owned by `needs` (`pr-ps1-sleep-pressure.md` I-PS1-4; the `mineworld-messages-postage`
//! precedent). Nothing else belongs in this crate.
//!
//! ```text
//! overcome-by-sleep { person, kss_tenths, awake_since, rested_at }   needs → sleep; the person alone
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use mineworld_contracts::{Event, EventSchemaVersion, EventTypeId, PersonId, SystemId, WorldTime};
use serde::{Deserialize, Serialize};

/// The system that owns this vocabulary: `needs`. Stated here, not read off its type, because the pack's
/// crate depends on this one.
pub const NEEDS: SystemId = SystemId::from_static("needs");

/// `person`'s sleepiness reached the world's `overcome_from_kss_tenths`: they cannot keep awake. Stated
/// by `needs`' overcome watch to the person alone; `sleep`, the owner of being asleep, reacts by putting
/// them to sleep where they are (D-PS1-4, D-PS1-5). Never biographical.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OvercomeBySleep {
    person: PersonId,
    kss_tenths: i32,
    awake_since: WorldTime,
    rested_at: WorldTime,
}

impl Event for OvercomeBySleep {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("overcome-by-sleep");
    const OWNER: SystemId = NEEDS;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl OvercomeBySleep {
    /// `person`, at a raw KSS of `kss_tenths`, awake since `awake_since`; asleep, their tiredness would
    /// recover to the world's `overcome_wake_tiredness` at `rested_at`. Only `needs` states it, by its
    /// overcome watch.
    pub const fn new(
        person: PersonId,
        kss_tenths: i32,
        awake_since: WorldTime,
        rested_at: WorldTime,
    ) -> Self {
        Self {
            person,
            kss_tenths,
            awake_since,
            rested_at,
        }
    }

    /// Who.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// The raw KSS, in tenths, unclamped: at or above the world's limit.
    pub const fn kss_tenths(&self) -> i32 {
        self.kss_tenths
    }

    /// When the person last woke.
    pub const fn awake_since(&self) -> WorldTime {
        self.awake_since
    }

    /// When sleep, from now, would bring their tiredness down to the world's waking level.
    pub const fn rested_at(&self) -> WorldTime {
        self.rested_at
    }
}
