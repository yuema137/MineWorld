//! When a body has slept enough, as a world states it (`ARC-428`; `pr-rested-sleep.md` §5.4).
//!
//! ```yaml
//! # configure/needs.yaml, three-process only; without the block nothing changes
//! parameters:
//!   - { tiredness_model: three-process, rested: {} }
//! ```
//!
//! ```text
//! wakes_from_milli         from 5 000, 11 380       S + C + U at which a sleep ends by itself: Ingre et al. 2014,
//!                                                   PLOS ONE 9:e108679, the wake-up level of the three-process
//!                                                   model's sleep generator
//!                                                   and at most high_asymptote_milli of this world's
//!                                                   three_process (14 300 by default)
//! just_woken_below_milli   0 … wakes_from, 10 000   below it, somebody who has just woken can fall asleep again.
//!                                                   Ours: with it the laboratory's long nights come out
//!                                                   (Klerman et al. 2021, 8.6 h a day)
//! just_woken_minutes       0 … 1 440, 120           how long "just woken" lasts; 0 is off. Ingre et al. 2014
//! first_sleep_minutes      0 … 1 440, 60            the body wakes nobody in the first minutes of a sleep; 0 is
//!                                                   off. Ingre et al. 2014
//! ```
//!
//! `just_woken_below_milli` and `just_woken_minutes` say when a rested person cannot fall asleep
//! ([`crate::falling_asleep`]). No act is refused for it yet: that goes through the kernel's `Restrains`, which is not
//! built (RS-2 of the design).

use core::fmt;

use mineworld_authoring::ConfigurationRefusal;
use mineworld_contracts::RejectionCode;
use mineworld_sdk::interactions::{ParameterBound, Section};
use serde::{Deserialize, Serialize};

use crate::interactions::NeedsParameters;
use crate::system::NeedsSystem;
use crate::three_process::LEVEL_MOST;

/// `rested.wakes_from_milli` above the level this world's bodies recover towards.
pub const RESTED_OUT_OF_REACH: RejectionCode =
    RejectionCode::from_static("needs-rested-out-of-reach");

/// The lowest `wakes_from_milli`: under it a body would hardly sleep at all.
const WAKES_FROM_LEAST: u32 = 5_000;

/// Minutes in a day: the longest either wait may be.
const DAY_MINUTES: u16 = 1_440;

/// The levels and waits of a body that ends its own sleep. Levels are thousandths of the model's `S + C + U`
/// (alertness without sleep inertia).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct Rested {
    /// The level at which a sleep ends by itself, in thousandths of `S + C + U`: 11 380 (Ingre et al. 2014).
    pub wakes_from_milli: u32,
    /// The level from which somebody who has just woken cannot fall asleep again, in thousandths of `S + C + U`:
    /// 10 000 (ours; the laboratory's long nights come out with it). No act is refused for it yet.
    pub just_woken_below_milli: u32,
    /// How long after waking somebody has just woken, in minutes: 120 (Ingre et al. 2014). No act is
    /// refused for it yet.
    pub just_woken_minutes: u16,
    /// How long the body lets every sleep last at least, in minutes: 60 (Ingre et al. 2014).
    pub first_sleep_minutes: u16,
}

impl Rested {
    /// The published levels, and `just_woken_below_milli`, which is ours.
    pub const DEFAULT: Self = Self {
        wakes_from_milli: 11_380,
        just_woken_below_milli: 10_000,
        just_woken_minutes: 120,
        first_sleep_minutes: 60,
    };
}

impl Default for Rested {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// [`Rested`], or none: whether this world's bodies end their own sleep.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(transparent)]
pub struct RestedRule(pub Option<Rested>);

impl fmt::Display for RestedRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(rested) = self.0 else {
            return f.write_str("none");
        };
        write!(
            f,
            "{{ wakes_from_milli: {}, just_woken_below_milli: {}, just_woken_minutes: {}, first_sleep_minutes: {} }}",
            rested.wakes_from_milli,
            rested.just_woken_below_milli,
            rested.just_woken_minutes,
            rested.first_sleep_minutes
        )
    }
}

/// The bound of [`RestedRule`]: none, or every key in its range and `just_woken_below_milli` at most
/// `wakes_from_milli`.
pub struct RestedBound;

impl ParameterBound<RestedRule> for RestedBound {
    fn admits(&self, value: &RestedRule) -> bool {
        value.0.is_none_or(|rested| {
            (WAKES_FROM_LEAST..=LEVEL_MOST).contains(&rested.wakes_from_milli)
                && rested.just_woken_below_milli <= rested.wakes_from_milli
                && rested.just_woken_minutes <= DAY_MINUTES
                && rested.first_sleep_minutes <= DAY_MINUTES
        })
    }

    fn describe(&self) -> String {
        format!(
            "none, or a block with wakes_from_milli in {WAKES_FROM_LEAST} … {}, just_woken_below_milli in 0 … \
             wakes_from_milli, just_woken_minutes and first_sleep_minutes in 0 … {DAY_MINUTES}",
            LEVEL_MOST
        )
    }
}

/// A body asleep recovers towards `high_asymptote_milli` of this world's own `three_process`. A waking level above it
/// would be reached late or never, and the block would do nothing without saying so.
pub(crate) fn reachable(
    section: &Section<NeedsSystem>,
    base: &NeedsParameters,
) -> Result<(), ConfigurationRefusal> {
    let most = base.three_process.high_asymptote_milli;
    match base.rested.0 {
        Some(rested) if rested.wakes_from_milli > most => Err(ConfigurationRefusal::Owner {
            entry: section.entries_setting("rested").into_iter().next_back(),
            code: RESTED_OUT_OF_REACH,
            detail: format!(
                "'wakes_from_milli' is at most {most}, the 'high_asymptote_milli' of this world's 'three_process', \
                 not {}: a sleeper would not get there",
                rested.wakes_from_milli
            ),
        }),
        _ => Ok(()),
    }
}
