//! What a world may state about people in each other's way: `configure/bodies.yaml` (`ARC-61`), one genesis
//! fact, and the settings Process that keeps the value the world began with.
//!
//! ```text
//! make_room_wait_s   how long a walker stands while somebody makes room for them (`pace.rs`)
//! ```

use mineworld_authoring::{ConfigurationContext, PackConfiguration, Seeding};
use mineworld_contracts::{
    Event, EventSchemaVersion, EventTypeId, ProcessTypeId, Rejection, SystemId, Visibility,
};
use mineworld_kernel::{Emission, Process, ProcessKind, SystemIdentity, WorldRead};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::system::BodiesSystem;

/// How many world seconds a walker stands while somebody makes room for them. Deserializing is validating: a
/// value over [`MakeRoomWait::LONGEST`] is refused, naming the bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct MakeRoomWait(u32);

impl MakeRoomWait {
    /// The longest a world may state: 5 s, less than the fewest waits a walk may be allowed
    /// (`mineworld_movement::WaitsMax::FEWEST`), so that no such wait ends a walk by itself.
    pub const LONGEST: u32 = 5;

    /// What a world that states nothing has: one second. Somebody makes room by going at most
    /// [`GIVE_WAY_MAX`](crate::GIVE_WAY_MAX), 1 200 mm; at the default walking speed of 1 340 mm/s (Weidmann
    /// 1993, `ARC-391`) that takes 0.9 s, and strides are whole seconds.
    pub const DEFAULT: Self = Self(1);

    /// A wait, if it is at most [`Self::LONGEST`]. With 0 the walker goes in the same second.
    pub const fn new(seconds: u32) -> Option<Self> {
        if seconds <= Self::LONGEST {
            Some(Self(seconds))
        } else {
            None
        }
    }

    /// World seconds.
    pub const fn seconds(self) -> u32 {
        self.0
    }
}

const _: () = assert!(MakeRoomWait::LONGEST < mineworld_movement::WaitsMax::FEWEST);

impl TryFrom<u32> for MakeRoomWait {
    type Error = String;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Self::new(value).ok_or_else(|| {
            format!(
                "a walker waits 0 … {} seconds for room, not {value}",
                Self::LONGEST
            )
        })
    }
}

impl From<MakeRoomWait> for u32 {
    fn from(wait: MakeRoomWait) -> Self {
        wait.0
    }
}

impl schemars::JsonSchema for MakeRoomWait {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "MakeRoomWait".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "integer",
            "minimum": 0,
            "maximum": Self::LONGEST,
            "description": "World seconds."
        })
    }
}

/// `configure/bodies.yaml` (`ARC-61`): how people get out of each other's way. Every key is optional.
///
/// ```yaml
/// make_room_wait_s: 1   # 0 … 5
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(example = serde_json::json!({ "make_room_wait_s": 1 }))]
pub struct BodiesConfiguration {
    /// How long a walker stands while somebody makes room for them, in world seconds, 0 … 5. With 0 the
    /// walker goes in the same second. A world whose people walk slowly may state more.
    #[serde(default = "default_make_room_wait")]
    make_room_wait_s: MakeRoomWait,
}

fn default_make_room_wait() -> MakeRoomWait {
    MakeRoomWait::DEFAULT
}

/// How long the world's walkers wait for room, from its configuration (genesis; SystemInternal, about
/// nobody — `ARC-61` item 8). Reduced into the settings Process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BodiesConfigured {
    make_room_wait_s: MakeRoomWait,
}

impl Event for BodiesConfigured {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("bodies-configured");
    const OWNER: SystemId = BodiesSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl BodiesConfigured {
    /// Walkers stand for `wait` while somebody makes room.
    pub const fn new(wait: MakeRoomWait) -> Self {
        Self {
            make_room_wait_s: wait,
        }
    }

    /// As a fact ready to record: SystemInternal, about nobody (`ARC-61` item 8).
    pub fn emission(&self) -> Emission {
        Emission::new::<Self>(codec::encode(self), Visibility::SystemInternal)
    }

    /// What the settings Process holds for it.
    pub(crate) const fn settings(&self) -> Settings {
        Settings {
            make_room_wait_s: self.make_room_wait_s,
        }
    }
}

/// The kind of the Process that holds the configured value: started by `bodies-configured`,
/// uninterruptible, never woken.
pub struct SettingsProcess;

impl ProcessKind for SettingsProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("bodies-settings");
    type Owner = BodiesSystem;
}

/// What the settings Process holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Settings {
    make_room_wait_s: MakeRoomWait,
}

/// The world's settings Process, if its configuration started one.
pub(crate) fn process<'a>(world: &WorldRead<'a>) -> Option<&'a Process> {
    world.processes().find(|process| {
        *process.owner() == BodiesSystem::ID
            && *process.process_type() == SettingsProcess::PROCESS_TYPE
    })
}

/// How long a walker of this world waits for room.
pub(crate) fn make_room_wait(world: &WorldRead<'_>) -> MakeRoomWait {
    process(world)
        .and_then(|process| process.state_for::<SettingsProcess>().ok())
        .and_then(|bytes| serde_json::from_slice::<Settings>(bytes).ok())
        .map_or(MakeRoomWait::DEFAULT, |settings| settings.make_room_wait_s)
}

impl PackConfiguration for BodiesSystem {
    type Configuration = BodiesConfiguration;
    const FACTS: &'static [EventTypeId] = &[BodiesConfigured::EVENT_TYPE];

    /// One `bodies-configured`, SystemInternal, about nobody (`ARC-61` item 8).
    fn seed(
        _: &Seeding<'_, '_>,
        configuration: &BodiesConfiguration,
        _: &ConfigurationContext<'_>,
    ) -> Result<Vec<Emission>, Rejection> {
        Ok(vec![
            BodiesConfigured::new(configuration.make_room_wait_s).emission(),
        ])
    }
}
