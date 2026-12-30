//! What a world may state about walking: `configure/movement.yaml` (`ARC-61`), one genesis fact, and the
//! settings Process that keeps the values the world began with.
//!
//! ```text
//! walking_speed_mm_s   how fast a person without a `gait:` walks (`gait.rs`, `ARC-391`)
//! waits_max            how many strides in a row a walk may wait (`walk.rs`, `ARC-333` R2)
//! ```

use mineworld_authoring::{ConfigurationContext, PackConfiguration, Seeding};
use mineworld_contracts::{
    Event, EventSchemaVersion, EventTypeId, ProcessTypeId, Rejection, SystemId, Visibility,
};
use mineworld_kernel::{Emission, Process, ProcessKind, SystemIdentity, WorldRead};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::gait::{WALKING_SPEED, WalkingSpeed};
use crate::system::MovementSystem;

/// How many strides in a row a walk may spend **waiting** before it ends `stalled` (`DECISIONS.md` `ARC-333`
/// R2): strides stopped by a walker whose walk ranks higher, and strides held while somebody makes room.
/// Such a stride is neither a stall nor a re-plan. A stride is one world second (`ARC-391`), so this
/// is also seconds. Deserializing is validating: a value outside [`WaitsMax::FEWEST`] … [`WaitsMax::MOST`]
/// is refused, naming the bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct WaitsMax(u32);

impl WaitsMax {
    /// The fewest a world may state: 10, more than any one wait for room can last, so that no such wait
    /// ends a walk by itself.
    pub const FEWEST: u32 = 10;

    /// The most: 600, ten minutes.
    pub const MOST: u32 = 600;

    /// What a world that states nothing has: 20, long enough for a queue of four or five people to clear a
    /// single-file door (a doorway passage takes one to two strides a person), short enough that a true
    /// deadlock still ends the walk (`ARC-333` R2).
    pub const DEFAULT: Self = Self(20);

    /// A limit, if it lies in [`Self::FEWEST`] … [`Self::MOST`].
    pub const fn new(strides: u32) -> Option<Self> {
        if strides >= Self::FEWEST && strides <= Self::MOST {
            Some(Self(strides))
        } else {
            None
        }
    }

    /// The number of strides.
    pub const fn strides(self) -> u32 {
        self.0
    }
}

impl TryFrom<u32> for WaitsMax {
    type Error = String;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Self::new(value).ok_or_else(|| {
            format!(
                "a walk may wait {} … {} strides in a row, not {value}",
                Self::FEWEST,
                Self::MOST
            )
        })
    }
}

impl From<WaitsMax> for u32 {
    fn from(waits: WaitsMax) -> Self {
        waits.0
    }
}

impl schemars::JsonSchema for WaitsMax {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "WaitsMax".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "integer",
            "minimum": Self::FEWEST,
            "maximum": Self::MOST,
            "description": "Strides in a row; a stride is one world second."
        })
    }
}

/// `configure/movement.yaml` (`ARC-61`): how a world walks. Every key is optional.
///
/// ```yaml
/// walking_speed_mm_s: 1340   # 300 … 2000
/// waits_max: 20              # 10 … 600
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(example = serde_json::json!({ "walking_speed_mm_s": 1340, "waits_max": 20 }))]
pub struct MovementConfiguration {
    /// How fast a person without a `gait:` walks, in millimetres per world second, 300 … 2000.
    #[serde(default = "default_walking_speed")]
    walking_speed_mm_s: WalkingSpeed,
    /// How many strides in a row a walk may wait for others before it ends `stalled`, 10 … 600.
    #[serde(default = "default_waits_max")]
    waits_max: WaitsMax,
}

fn default_walking_speed() -> WalkingSpeed {
    WALKING_SPEED
}

fn default_waits_max() -> WaitsMax {
    WaitsMax::DEFAULT
}

/// How the world walks, from its configuration (genesis; SystemInternal, about nobody — `ARC-61` item 8):
/// every value, stated or default. Reduced into the settings Process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovementConfigured {
    walking_speed_mm_s: WalkingSpeed,
    waits_max: WaitsMax,
}

impl Event for MovementConfigured {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("movement-configured");
    const OWNER: SystemId = MovementSystem::ID;
    // 2: `waits_max` (item 55).
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(2);
}

impl MovementConfigured {
    /// The world walks at `walking_speed`, and a walk waits `waits_max` strides in a row at most.
    pub const fn new(walking_speed: WalkingSpeed, waits_max: WaitsMax) -> Self {
        Self {
            walking_speed_mm_s: walking_speed,
            waits_max,
        }
    }

    /// As a fact ready to record: SystemInternal, about nobody (`ARC-61` item 8).
    pub fn emission(&self) -> Emission {
        Emission::new::<Self>(codec::encode(self), Visibility::SystemInternal)
    }

    /// What the settings Process holds for it.
    pub(crate) const fn settings(&self) -> Settings {
        Settings {
            walking_speed_mm_s: self.walking_speed_mm_s,
            waits_max: self.waits_max,
        }
    }
}

/// The kind of the Process that holds the configured values: started by `movement-configured`,
/// uninterruptible, never woken.
pub struct SettingsProcess;

impl ProcessKind for SettingsProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("movement-settings");
    type Owner = MovementSystem;
}

/// What the settings Process holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Settings {
    pub(crate) walking_speed_mm_s: WalkingSpeed,
    pub(crate) waits_max: WaitsMax,
}

/// What a world that configures nothing has.
const DEFAULTS: Settings = Settings {
    walking_speed_mm_s: WALKING_SPEED,
    waits_max: WaitsMax::DEFAULT,
};

/// The world's settings Process, if its configuration started one.
pub(crate) fn process<'a>(world: &WorldRead<'a>) -> Option<&'a Process> {
    world.processes().find(|process| {
        *process.owner() == MovementSystem::ID
            && *process.process_type() == SettingsProcess::PROCESS_TYPE
    })
}

/// The world's settings: what it configured, or the defaults.
pub(crate) fn settings(world: &WorldRead<'_>) -> Settings {
    process(world)
        .and_then(|process| process.state_for::<SettingsProcess>().ok())
        .and_then(|bytes| serde_json::from_slice(bytes).ok())
        .unwrap_or(DEFAULTS)
}

impl PackConfiguration for MovementSystem {
    type Configuration = MovementConfiguration;
    const FACTS: &'static [EventTypeId] = &[MovementConfigured::EVENT_TYPE];

    /// One `movement-configured`, SystemInternal, about nobody (`ARC-61` item 8).
    fn seed(
        _: &Seeding<'_, '_>,
        configuration: &MovementConfiguration,
        _: &ConfigurationContext<'_>,
    ) -> Result<Vec<Emission>, Rejection> {
        Ok(vec![
            MovementConfigured::new(configuration.walking_speed_mm_s, configuration.waits_max)
                .emission(),
        ])
    }
}
