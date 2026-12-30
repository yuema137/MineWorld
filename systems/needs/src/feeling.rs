//! What a world may choose about how needs feel, apart from how they move (`ARC-401`;
//! `pr-fn-felt-needs.md` D-FN-1 to D-FN-3): the two switches of `configure/needs.yaml` and the ebb's limit. The
//! feeling itself is computed in `src/felt_hunger.rs`.

use mineworld_authoring::ConfigurationRefusal;
use mineworld_contracts::RejectionCode;
use mineworld_sdk::interactions::{ParameterBound, Section};
use serde::{Deserialize, Serialize};

use crate::interactions::NeedsParameters;
use crate::level::MAX;
use crate::system::NeedsSystem;

/// A `hunger_ebb_permille` that would leave a starving person feeling less than `hungry` between their usual
/// meal times (`ARC-401`).
pub const HUNGER_EBB_TOO_LARGE: RejectionCode = RejectionCode::from_static("hunger-ebb-too-large");

/// What a person feels of their hunger level (`ARC-401`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum HungerFeeling {
    /// The level itself, at every second: today's behaviour.
    Level,
    /// The level, eased between the times of day the person usually eats, which they learn from their own
    /// meals (`src/felt_hunger.rs`).
    MealSwells,
}

impl core::fmt::Display for HungerFeeling {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Level => "level",
            Self::MealSwells => "meal-swells",
        })
    }
}

/// The bound of [`HungerFeeling`]: either.
pub struct EitherHungerFeeling;

impl ParameterBound<HungerFeeling> for EitherHungerFeeling {
    fn admits(&self, _: &HungerFeeling) -> bool {
        true
    }

    fn describe(&self) -> String {
        "level or meal-swells".to_owned()
    }
}

/// Whether a person feels low on energy after missed meals (`pr-fn-felt-needs.md` D-FN-3). Declared with
/// `ARC-401` so that the section changes encoding once; nothing reads it until the energy word is built.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum EnergyFeeling {
    /// No such feeling: today's behaviour.
    Off,
    /// Felt from `energy_low_from`.
    On,
}

impl core::fmt::Display for EnergyFeeling {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Off => "off",
            Self::On => "on",
        })
    }
}

/// The bound of [`EnergyFeeling`]: either.
pub struct EitherEnergyFeeling;

impl ParameterBound<EnergyFeeling> for EitherEnergyFeeling {
    fn admits(&self, _: &EnergyFeeling) -> bool {
        true
    }

    fn describe(&self) -> String {
        "off or on".to_owned()
    }
}

/// With an empty reserve and a full habit, what is felt between swells is 1 000 − ebb: refused below the
/// `hungry` threshold, where a starving person would feel nothing worth eating for. An ebb nobody wrote is
/// checked only where it is felt, so other thresholds in a `level` world stay legal.
pub(crate) fn ebb_limit(
    section: &Section<NeedsSystem>,
    base: &NeedsParameters,
) -> Result<(), ConfigurationRefusal> {
    let [_, hungry, _] = base.thresholds.0;
    let limit = MAX.saturating_sub(hungry);
    let entry = section
        .entries_setting("hunger_ebb_permille")
        .into_iter()
        .next_back();
    let felt = base.hunger_feeling == HungerFeeling::MealSwells;
    if base.hunger_ebb_permille <= limit || (entry.is_none() && !felt) {
        return Ok(());
    }
    Err(ConfigurationRefusal::Owner {
        entry,
        code: HUNGER_EBB_TOO_LARGE,
        detail: format!(
            "'hunger_ebb_permille' is at most {limit} where 'hungry' begins at {hungry}, not {}: a starving \
             person would feel less than hungry between their usual meal times",
            base.hunger_ebb_permille
        ),
    })
}
