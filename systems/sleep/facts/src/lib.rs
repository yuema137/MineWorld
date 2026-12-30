//! The `sleep` System Pack's `asleep` component, published on its own.
//!
//! `sleep` hears `conversation`'s `spoke`, so `mineworld-sleep` depends on `mineworld-conversation`.
//! `conversation` must know whether somebody it is about to call silent was asleep, and reads that from the
//! owner's published type, never a local copy (`ARC-28` item 3). Both at once would be a Cargo cycle, so the
//! type lives here, still owned and written by `sleep` alone (`pr-mc1-conversation-world.md` D-MC1-1; the
//! `mineworld-needs-facts` precedent). Nothing else belongs in this crate.
//!
//! ```text
//! asleep { since, alarm, process, how }   on a person, from `fell-asleep` to the `woke` after it
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use mineworld_contracts::{
    Component, ComponentSchemaVersion, ComponentTypeId, ProcessId, SystemId, WorldTime,
};
use serde::{Deserialize, Serialize};

/// The system that owns this vocabulary: `sleep`. Stated here, not read off its type, because the pack's
/// crate depends on this one.
pub const SLEEP: SystemId = SystemId::from_static("sleep");

/// How a sleep began (PS-1 D-PS1-5): asked for, or overcome by sleep where one was.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum How {
    /// The sleeper asked: `sleep` or `sleep-until`.
    #[default]
    Chosen,
    /// needs' `overcome-by-sleep`: the person could not keep awake.
    Overcome,
}

impl How {
    /// Whether the sleep was asked for: the form written as no field at all, so a chosen sleep's facts
    /// and state are the bytes they were before PS-1 (I-PS1-1).
    pub const fn is_chosen(&self) -> bool {
        matches!(self, Self::Chosen)
    }
}

/// A person is asleep: since when, until which alarm, and the `sleep` Process that ends at it.
///
/// Written only by `sleep`, while reducing its own `alarm-set` (inserted) and `woke` (removed), so it is a
/// projection of the pack's log and replay rebuilds it. Present exactly between a `fell-asleep` and
/// the `woke` that follows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asleep {
    since: WorldTime,
    alarm: WorldTime,
    process: ProcessId,
    /// Absent for a chosen sleep, so its stored bytes are unchanged (PS-1, I-PS1-1).
    #[serde(default, skip_serializing_if = "How::is_chosen")]
    how: How,
}

impl Component for Asleep {
    const COMPONENT_TYPE: ComponentTypeId = ComponentTypeId::from_static("asleep");
    const OWNER: SystemId = SLEEP;
    const SCHEMA_VERSION: ComponentSchemaVersion = ComponentSchemaVersion::new(1);
}

impl Asleep {
    /// Asleep since `since` until `alarm`, which ends `process`. Only `sleep` can put it on somebody.
    pub const fn new(since: WorldTime, alarm: WorldTime, process: ProcessId, how: How) -> Self {
        Self {
            since,
            alarm,
            process,
            how,
        }
    }

    /// How the sleep began: an overcome sleeper cannot ask to get up before the alarm.
    pub const fn how(&self) -> How {
        self.how
    }

    /// When the sleep began.
    pub const fn since(&self) -> WorldTime {
        self.since
    }

    /// When the alarm rings.
    pub const fn alarm(&self) -> WorldTime {
        self.alarm
    }

    /// The `sleep` Process that ends at the alarm.
    pub const fn process(&self) -> ProcessId {
        self.process
    }
}
