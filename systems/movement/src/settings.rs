//! What a world may state about walking: `configure/movement.yaml` (`ARC-61`), one genesis fact, and the
//! settings Process that keeps the values the world began with.
//!
//! ```text
//! walking_speed_mm_s   how fast a person without a `gait:` walks (`gait.rs`, `ARC-391`)
//! waits_max            how many strides in a row a walk may wait (`walk.rs`, `ARC-333` R2)
//! fastest_to_walking_permille, reach_seconds   how fast a person's own steps may carry them (`reach.rs`, `ARC-431`)
//! barred               what a walker keeps of what they came up against (`barred.rs`, `ARC-432`)
//! ```

use mineworld_authoring::{ConfigurationContext, PackConfiguration, Seeding};
use mineworld_contracts::{
    Event, EventSchemaVersion, EventTypeId, Millimetres, ProcessTypeId, Rejection, SystemId,
    Visibility,
};
use mineworld_kernel::{Emission, Process, ProcessKind, SystemIdentity, WorldRead};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::gait::{WALKING_SPEED, WalkingSpeed};
use crate::system::MovementSystem;

/// A whole number a world may state, between bounds: deserializing is validating, and a value out of bounds is refused,
/// naming them.
macro_rules! bounded {
    ($(#[$about:meta])* $name:ident, $least:literal ..= $most:literal, default $default:literal, $what:literal, $unit:literal) => {
        $(#[$about])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(try_from = "u32", into = "u32")]
        pub struct $name(u32);

        impl $name {
            /// The least a world may state.
            pub const LEAST: u32 = $least;
            /// The most.
            pub const MOST: u32 = $most;
            /// What a world that states nothing has.
            pub const DEFAULT: Self = Self($default);

            /// The value, if it lies within the bounds.
            pub const fn new(value: u32) -> Option<Self> {
                if value >= Self::LEAST && value <= Self::MOST {
                    Some(Self(value))
                } else {
                    None
                }
            }

            /// The number.
            pub const fn value(self) -> u32 {
                self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::DEFAULT
            }
        }

        impl TryFrom<u32> for $name {
            type Error = String;

            fn try_from(value: u32) -> Result<Self, Self::Error> {
                Self::new(value).ok_or_else(|| {
                    format!(concat!($what, " {} … {} ", $unit, ", not {}"), Self::LEAST, Self::MOST, value)
                })
            }
        }

        impl From<$name> for u32 {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl schemars::JsonSchema for $name {
            fn schema_name() -> std::borrow::Cow<'static, str> {
                stringify!($name).into()
            }

            fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
                schemars::json_schema!({
                    "type": "integer",
                    "minimum": Self::LEAST,
                    "maximum": Self::MOST,
                    "description": concat!("In ", $unit, ".")
                })
            }
        }
    };
}

bounded! {
    /// How many strides in a row a walk may spend **waiting** before it ends `stalled` (`DECISIONS.md` `ARC-333`
    /// R2): strides stopped by a walker whose walk ranks higher, and strides held while somebody makes room.
    /// Such a stride is neither a stall nor a re-plan. A stride is one world second (`ARC-391`), so this
    /// is also seconds. At least 10, more than any one wait for room can last, so that no such wait ends a walk
    /// by itself; at most 600, ten minutes. Without a value 20: long enough for a queue of four or five people to
    /// clear a single-file door (a doorway passage takes one to two strides a person), short enough that a true
    /// deadlock still ends the walk.
    WaitsMax, 10 ..= 600, default 20, "a walk may wait", "strides in a row"
}

bounded! {
    /// The fastest pace a person's own steps may keep, in thousandths of their walking speed (`ARC-431`). At least
    /// 1 000: below it `walk-to` would be faster than what `move` allows. At most 10 000, which is 13.4 m a second at the
    /// default speed, more than the fastest sprinters reach (about 12.4 m a second). Without a value 2 250: just above the jog
    /// of the 3D client, 2 138; it says nothing about how fast people can run.
    FastestToWalking, 1_000 ..= 10_000, default 2_250, "the fastest pace is", "thousandths of the walking speed"
}

impl FastestToWalking {
    /// The pace for somebody who walks at `speed`, in millimetres a world second.
    pub(crate) const fn of(self, speed: WalkingSpeed) -> u32 {
        // At most 10 000 × 2 000.
        self.0 * speed.mm_per_second() / 1_000
    }
}

bounded! {
    /// For how many world seconds at the fastest pace a person's steps may arrive at once, beyond one step
    /// (`ARC-431`): what reports held up on a slow line need. At least 1, since a walk strides once a second; at most 60,
    /// since more than a minute is no limit. Without a value 4: at x12 a hold-up of half a second is not refused.
    ReachSeconds, 1 ..= 60, default 4, "a reach lasts", "world seconds"
}

bounded! {
    /// How many ways are kept as barred for one person (`ARC-432`), the oldest going first. Without a value 32, as many as
    /// `ways` lists.
    BarredEntries, 1 ..= 128, default 32, "barred ways are kept for", "destinations"
}

bounded! {
    /// How many people and things are kept for one barred way. Without a value 8 (authored): about as many people as fit round
    /// one person.
    BarredCauses, 1 ..= 32, default 8, "a barred way names", "people and things"
}

bounded! {
    /// How many places a sentence about barred ways names before it counts the rest. Without a value 3 (authored): a sentence one
    /// can read.
    NamedPlaces, 1 ..= 16, default 3, "a sentence names", "places"
}

bounded! {
    /// How far somebody's own acts bring them before they have moved from where they stood in the way. Without a value 50, the
    /// same as `STALL_PROGRESS`: a stride of less is one that got nowhere.
    ShiftMm, 1 ..= 2_000, default 50, "a shift is", "millimetres"
}

impl BarredEntries {
    pub(crate) const fn count(self) -> usize {
        self.0 as usize
    }
}

impl BarredCauses {
    pub(crate) const fn count(self) -> usize {
        self.0 as usize
    }
}

impl ShiftMm {
    pub(crate) const fn length(self) -> Millimetres {
        // At most 2 000.
        Millimetres::new(self.0 as i32)
    }
}

/// What a walker keeps of what they came up against: the part `barred` of `configure/movement.yaml`. Every key is optional.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub(crate) struct BarredSettings {
    /// How many ways are kept for one person, 1 … 128.
    pub(crate) entries: BarredEntries,
    /// How many people and things are kept for one way, 1 … 32.
    pub(crate) causes: BarredCauses,
    /// How many places a sentence about them names before it counts the rest, 1 … 16.
    pub(crate) named_places: NamedPlaces,
    /// How far somebody's own acts bring them before they have moved, in millimetres, 1 … 2000.
    pub(crate) shift_mm: ShiftMm,
}

impl BarredSettings {
    const DEFAULT: Self = Self {
        entries: BarredEntries::DEFAULT,
        causes: BarredCauses::DEFAULT,
        named_places: NamedPlaces::DEFAULT,
        shift_mm: ShiftMm::DEFAULT,
    };
}

impl Default for BarredSettings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// `configure/movement.yaml` (`ARC-61`): how a world walks. Every key is optional.
///
/// ```yaml
/// walking_speed_mm_s: 1340   # 300 … 2000
/// waits_max: 20              # 10 … 600
/// fastest_to_walking_permille: 2250   # 1000 … 10000
/// reach_seconds: 4           # 1 … 60
/// barred: { entries: 32, causes: 8, named_places: 3, shift_mm: 50 }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(example = serde_json::json!({ "walking_speed_mm_s": 1340, "waits_max": 20,
    "fastest_to_walking_permille": 2250, "reach_seconds": 4,
    "barred": { "entries": 32, "causes": 8, "named_places": 3, "shift_mm": 50 } }))]
pub struct MovementConfiguration {
    /// How fast a person without a `gait:` walks, in millimetres per world second, 300 … 2000.
    #[serde(default = "default_walking_speed")]
    walking_speed_mm_s: WalkingSpeed,
    /// How many strides in a row a walk may wait for others before it ends `stalled`, 10 … 600.
    #[serde(default)]
    waits_max: WaitsMax,
    /// The fastest pace a person's own steps (`move`) may keep, in thousandths of their walking speed, 1000 … 10000.
    #[serde(default)]
    fastest_to_walking_permille: FastestToWalking,
    /// For how many world seconds at that pace steps may arrive at once, beyond one step, 1 … 60.
    #[serde(default)]
    reach_seconds: ReachSeconds,
    /// What a walker keeps of what they came up against.
    #[serde(default)]
    barred: BarredSettings,
}

fn default_walking_speed() -> WalkingSpeed {
    WALKING_SPEED
}

/// How the world walks, from its configuration (genesis; SystemInternal, about nobody — `ARC-61` item 8):
/// every value, stated or default. Reduced into the settings Process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovementConfigured(Settings);

impl Event for MovementConfigured {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("movement-configured");
    const OWNER: SystemId = MovementSystem::ID;
    // 2: `waits_max` (`ARC-427`), `fastest_to_walking_permille` and `reach_seconds` (`ARC-431`), `barred`
    // (`ARC-432`).
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(2);
}

impl MovementConfigured {
    /// The world walks as `configuration` says.
    pub const fn new(configuration: MovementConfiguration) -> Self {
        Self(Settings {
            walking_speed_mm_s: configuration.walking_speed_mm_s,
            waits_max: configuration.waits_max,
            fastest_to_walking_permille: configuration.fastest_to_walking_permille,
            reach_seconds: configuration.reach_seconds,
            barred: configuration.barred,
        })
    }

    /// As a fact ready to record: SystemInternal, about nobody (`ARC-61` item 8).
    pub fn emission(&self) -> Emission {
        Emission::new::<Self>(codec::encode(self), Visibility::SystemInternal)
    }

    /// What the settings Process holds for it.
    pub(crate) const fn settings(&self) -> Settings {
        self.0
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
    pub(crate) fastest_to_walking_permille: FastestToWalking,
    pub(crate) reach_seconds: ReachSeconds,
    pub(crate) barred: BarredSettings,
}

/// What a world that configures nothing has.
const DEFAULTS: Settings = Settings {
    walking_speed_mm_s: WALKING_SPEED,
    waits_max: WaitsMax::DEFAULT,
    fastest_to_walking_permille: FastestToWalking::DEFAULT,
    reach_seconds: ReachSeconds::DEFAULT,
    barred: BarredSettings::DEFAULT,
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
        Ok(vec![MovementConfigured::new(*configuration).emission()])
    }
}
