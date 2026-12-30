//! This pack's section of the World's Interaction List (`docs/DECISIONS.md` `ARC-63`;
//! `configure/needs.yaml`; `pr-s35-nb-needs.md` SD-Nb-4).
//!
//! ```yaml
//! parameters:
//!   - { thresholds: [300, 500, 800], restore: { tiredness: [] } }
//!   - { actor: night, hunger_per_hour: 90, rest_per_hour: 200 }
//! ```
//!
//! ```text
//! actions      none: a need is a condition, not an action; a `rules:` entry is refused as undeclared
//! parameters   hunger_model             unitless | food-energy, unitless; base only (ARC-370)
//!              energy_kcal_per_day      1 … 100 000, 2 000   food-energy use per world day and capacity;
//!                                       only in food-energy, where a base entry must set it
//!              meal_kcal                1 … 100 000, 600     the most one eat takes; a bigger kind is
//!                                       eaten by the portion (ARC-375); base only, food-energy only
//!              hunger_per_hour          10 … 500,   120   rise awake (unitless only)
//!              hunger_asleep_per_hour    0 … 500,    30   rise asleep
//!              tiredness_per_hour       10 … 500,    60   rise awake (and asleep without `sleeping`)
//!              rest_per_hour            10 … 1 000, 125   fall asleep at level 300; in proportion to the level (Q-Nc3-5)
//!              hunger_feeling           level | meal-swells, level   what is felt of the level (ARC-401);
//!                                       base only, like the seven below; food-energy only
//!              hunger_ebb_permille      0 … 1 000 less the `hungry` threshold (400 by default), 300
//!              swell_minutes            10 … 360,   120      a swell's rise and its fall, each
//!              meal_learning_permille   0 … 1 000,  140      how far one meal moves a habit
//!              meal_match_minutes       15 … 360,    90      how near a meal is to a usual time
//!              meal_counts_from_kcal    1 … 100 000, 200     a smaller meal makes no habit
//!              energy_feeling           off | on, off        declared, read by nothing yet (FN-3)
//!              energy_low_from          1 … 1 000,  600      declared, read by nothing yet (FN-3)
//!              thresholds   three integers in 1 … 1 000, strictly increasing; [400, 600, 900]
//!              restore      { hunger: [eating], tiredness: [sleeping] }, each restorer at most once
//!              The rates may be scoped by actor (the person); thresholds and restore are base only.
//!              Looked up with no place: a person's needs move wherever they are.
//! facts        needs-assigned   participants; not biographical, not configurable
//! requires     eating in the base restore → consumption; sleeping → sleep — checked for a written
//!              file and, with nothing written, for the defaults (SD-Nb-5)
//! ```

use mineworld_authoring::ConfigurationRefusal;
use mineworld_contracts::{
    ComponentSchemaVersion, ComponentTypeId, EntityId, Event, EventSchemaVersion, EventTypeId,
    RejectionCode, SystemId,
};
use mineworld_kernel::WorldRead;
use mineworld_sdk::interactions::{
    self, Audience, FactDecl, InteractionSection, ParameterBound, Position, Resolved, Role, Roles,
    Section,
};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::event::NeedsAssigned;
use crate::feeling::{
    EitherEnergyFeeling, EitherHungerFeeling, EnergyFeeling, HungerFeeling, ebb_limit,
};
use crate::level::{Curve, MAX, Rates};
use crate::rested::{RestedBound, RestedRule, reachable};
use crate::section::EATING;
use crate::system::NeedsSystem;
use crate::three_process::ThreeProcess;

/// The system `sleeping` requires.
pub const SLEEPING: SystemId = SystemId::from_static("sleep");

/// A parameter written beside the hunger model it does not belong to (`ARC-370`).
pub const MODEL_PARAMETER_CONFLICT: RejectionCode =
    RejectionCode::from_static("needs-model-parameter-conflict");

/// The food-energy model without a base `energy_kcal_per_day` (`ARC-370`).
pub const DAILY_USE_REQUIRED: RejectionCode =
    RejectionCode::from_static("needs-energy-daily-use-required");

/// The three thresholds between a need's four words: `ok` below the first, then `peckish` / `sleepy`,
/// `hungry` / `tired`, and `famished` / `exhausted` from the third.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(transparent)]
pub struct Thresholds(pub [u16; 3]);

impl core::fmt::Display for Thresholds {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let [a, b, c] = self.0;
        write!(f, "[{a}, {b}, {c}]")
    }
}

/// The bound of [`Thresholds`]: each in `1 ..= 1 000`, strictly increasing.
pub struct StrictlyIncreasing;

impl ParameterBound<Thresholds> for StrictlyIncreasing {
    fn admits(&self, value: &Thresholds) -> bool {
        let [a, b, c] = value.0;
        a >= 1 && a < b && b < c && c <= MAX
    }

    fn describe(&self) -> String {
        "three integers in 1 … 1 000, strictly increasing".to_owned()
    }
}

/// What restores a need: a closed set (step-35 Q-S35-4).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Restorer {
    /// Eating or drinking (consumption's `eat` / `drink`, as inventory's `items-consumed`): restores
    /// hunger.
    Eating,
    /// Sleeping (sleep's `fell-asleep` … `woke`): restores tiredness.
    Sleeping,
}

impl core::fmt::Display for Restorer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Eating => "eating",
            Self::Sleeping => "sleeping",
        })
    }
}

/// Which restorers a world uses for each need. A need left out keeps its default; an empty list says
/// that need is never restored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Restore {
    /// What lowers hunger: `[eating]` or `[]`.
    #[serde(default = "eating")]
    pub hunger: Vec<Restorer>,
    /// What lowers tiredness: `[sleeping]` or `[]`.
    #[serde(default = "sleeping")]
    pub tiredness: Vec<Restorer>,
}

fn eating() -> Vec<Restorer> {
    vec![Restorer::Eating]
}

fn sleeping() -> Vec<Restorer> {
    vec![Restorer::Sleeping]
}

impl Default for Restore {
    fn default() -> Self {
        Self {
            hunger: eating(),
            tiredness: sleeping(),
        }
    }
}

impl Restore {
    /// Whether eating lowers hunger.
    pub fn eating(&self) -> bool {
        self.hunger.contains(&Restorer::Eating)
    }

    /// Whether sleeping lowers tiredness.
    pub fn sleeping(&self) -> bool {
        self.tiredness.contains(&Restorer::Sleeping)
    }
}

impl core::fmt::Display for Restore {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let list = |restorers: &[Restorer]| {
            restorers
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        };
        write!(
            f,
            "{{ hunger: [{}], tiredness: [{}] }}",
            list(&self.hunger),
            list(&self.tiredness)
        )
    }
}

/// The bound of [`Restore`]: hunger from `[eating]`, tiredness from `[sleeping]`, each at most once.
pub struct ClosedRestorers;

impl ParameterBound<Restore> for ClosedRestorers {
    fn admits(&self, value: &Restore) -> bool {
        let only = |restorers: &[Restorer], allowed: Restorer| {
            restorers.len() <= 1 && restorers.iter().all(|restorer| *restorer == allowed)
        };
        only(&value.hunger, Restorer::Eating) && only(&value.tiredness, Restorer::Sleeping)
    }

    fn describe(&self) -> String {
        "a list from [eating] for hunger and from [sleeping] for tiredness, each at most once"
            .to_owned()
    }
}

/// Which model hunger is in (`ARC-370`): a unitless deficit, or a kcal reserve.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum HungerModel {
    /// A deficit 0 … 1 000 rising at `hunger_per_hour` (`ARC-284`): today's behaviour.
    Unitless,
    /// A kcal reserve, full at `energy_kcal_per_day`, draining at that rate asleep and awake.
    FoodEnergy,
}

impl core::fmt::Display for HungerModel {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Unitless => "unitless",
            Self::FoodEnergy => "food-energy",
        })
    }
}

/// The bound of [`HungerModel`]: either; the type already says so.
pub struct EitherModel;

impl ParameterBound<HungerModel> for EitherModel {
    fn admits(&self, _: &HungerModel) -> bool {
        true
    }

    fn describe(&self) -> String {
        "unitless or food-energy".to_owned()
    }
}

/// How tiredness moves (`pr-ps1-sleep-pressure.md` D-PS1-1; the `hunger_model` precedent, `ARC-370`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum TirednessModel {
    /// A linear rise awake and a proportional fall asleep (`ARC-284`, Q-Nc3-5): today's behaviour.
    Linear,
    /// The Three-Process Model of Alertness: S, C, U and W, with felt sleepiness on the KSS.
    ThreeProcess,
}

impl core::fmt::Display for TirednessModel {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Linear => "linear",
            Self::ThreeProcess => "three-process",
        })
    }
}

/// The bound of [`TirednessModel`]: either.
pub struct EitherTirednessModel;

impl ParameterBound<TirednessModel> for EitherTirednessModel {
    fn admits(&self, _: &TirednessModel) -> bool {
        true
    }

    fn describe(&self) -> String {
        "linear or three-process".to_owned()
    }
}

/// The bound of [`ThreeProcess`]: a model whose asymptotes, break level and rates make sense.
pub struct ValidModel;

impl ParameterBound<ThreeProcess> for ValidModel {
    fn admits(&self, value: &ThreeProcess) -> bool {
        value.is_valid()
    }

    fn describe(&self) -> String {
        "constants with 0 < la < bl < ha ≤ 100 000, positive rates and a negative KSS slope"
            .to_owned()
    }
}

/// The four KSS thresholds, in tenths, between the five sleepiness words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(transparent)]
pub struct SleepinessThresholds(pub [u16; 4]);

impl core::fmt::Display for SleepinessThresholds {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let [a, b, c, d] = self.0;
        write!(f, "[{a}, {b}, {c}, {d}]")
    }
}

/// The bound of [`SleepinessThresholds`]: four tenths in 11 … 90, strictly increasing.
pub struct AscendingKss;

impl ParameterBound<SleepinessThresholds> for AscendingKss {
    fn admits(&self, value: &SleepinessThresholds) -> bool {
        let [a, b, c, d] = value.0;
        a > 10 && a < b && b < c && c < d && d <= 90
    }

    fn describe(&self) -> String {
        "four KSS tenths in 11 … 90, strictly increasing".to_owned()
    }
}

/// The raw KSS, in tenths, at which a person falls asleep where they are; none by default.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(transparent)]
pub struct OvercomeLimit(pub Option<u16>);

impl core::fmt::Display for OvercomeLimit {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.0 {
            Some(tenths) => write!(f, "{tenths}"),
            None => f.write_str("none"),
        }
    }
}

/// The bound of [`OvercomeLimit`]: none, or 50 … 150 tenths.
pub struct OvercomeBound;

impl ParameterBound<OvercomeLimit> for OvercomeBound {
    fn admits(&self, value: &OvercomeLimit) -> bool {
        value.0.is_none_or(|tenths| (50..=150).contains(&tenths))
    }

    fn describe(&self) -> String {
        "none, or KSS tenths in 50 … 150".to_owned()
    }
}

/// A three-process parameter written in a `linear` world (D-PS1-1; `ARC-370`'s rule).
pub const TIREDNESS_PARAMETER_CONFLICT: RejectionCode =
    RejectionCode::from_static("needs-tiredness-parameter-conflict");

/// `overcome_from_kss_tenths` set where tiredness is not `three-process` (Q-PS-9).
pub const OVERCOME_NEEDS_THREE_PROCESS: RejectionCode =
    RejectionCode::from_static("needs-overcome-needs-three-process");

mineworld_sdk::parameters! {
    /// What a world may choose about hunger and tiredness.
    pub struct NeedsParameters, partial NeedsPartial {
        /// Which model hunger is in: `unitless` (a deficit, the rates below) or `food-energy` (a kcal
        /// reserve, `energy_kcal_per_day`).
        hunger_model: HungerModel = HungerModel::Unitless, EitherModel;
        /// Food energy used per world day (86 400 world seconds), kcal, and the reserve's capacity: 2 000
        /// by default, the FDA Daily Value reference intake on US Nutrition Facts labels (21 CFR
        /// 101.9(c)(9)). Only in `food-energy`, where a base entry must set it.
        energy_kcal_per_day: u32 = 2_000, 1 ..= 100_000;
        /// The most food energy one eat takes, kcal: a kind bigger than this is eaten in the fewest
        /// equal portions that each fit one meal (`ARC-375`). 600 by default, the main-meal figure of
        /// Public Health England's "400-600-600" guidance (gov.uk, 6 March 2018) inside the 2 000 kcal
        /// reference day. Base only, since a kind's portions are the same for every eater; only in
        /// `food-energy`.
        meal_kcal: u32 = 600, 1 ..= 100_000;
        /// How much hunger rises per hour awake: from sated to hungry (600) in 5 hours by default,
        /// the spacing of the American Time Use Survey's meal peaks.
        hunger_per_hour: u16 = 120, 10 ..= 500;
        /// How much hunger rises per hour asleep: suppressed in sleep, so breakfast follows a night
        /// rather than a famine (authored).
        hunger_asleep_per_hour: u16 = 30, 0 ..= 500;
        /// How much tiredness rises per hour awake: 1 000 over the ~16.7 waking hours of a day with an
        /// 8-hour night.
        tiredness_per_hour: u16 = 60, 10 ..= 500;
        /// How much tiredness falls per hour asleep at level 300: the fall is in proportion to the level
        /// (the two-process model's recovery, Q-Nc3-5; `mineworld_sleep::recovery`), so an 8-hour night
        /// from 1 000 ends near 35, about 121 per hour on average.
        rest_per_hour: u16 = 125, 10 ..= 1_000;
        /// The thresholds between a need's words: three integers in 1 … 1 000, strictly increasing.
        thresholds: Thresholds = Thresholds([400, 600, 900]), StrictlyIncreasing;
        /// What restores each need: hunger from [eating], tiredness from [sleeping].
        restore: Restore = Restore::default(), ClosedRestorers;
        /// How tiredness moves: `linear` (the rates above, today's behaviour) or `three-process` (the
        /// Three-Process Model of Alertness, Åkerstedt & Folkard 1995/1997, with felt sleepiness on the
        /// Karolinska Sleepiness Scale). Base only.
        tiredness_model: TirednessModel = TirednessModel::Linear, EitherTirednessModel;
        /// The three-process model's constants, in integers: defaults from Åkerstedt, Folkard & Portin
        /// (2004). Base only; only in `three-process`.
        three_process: ThreeProcess = ThreeProcess::DEFAULT, ValidModel;
        /// The hour of a person's circadian peak `p`, in minutes after midnight: 1 008 (16:48) by default
        /// (Åkerstedt, Folkard & Portin 2004). May be scoped by actor (chronotype); only in `three-process`.
        circadian_peak_minute: u16 = 1_008, 0 ..= 1_439;
        /// The KSS tenths between the sleepiness words `alert`, `drowsy`, `sleepy`,
        /// `struggling-to-stay-awake` and `fighting-sleep`: the scale's own .5 rounding, [55, 65, 75, 85].
        /// Base only; only in `three-process`.
        sleepiness_thresholds: SleepinessThresholds = SleepinessThresholds([55, 65, 75, 85]), AscendingKss;
        /// The raw KSS, in tenths, at which a person falls asleep where they are, or none: 95 is the
        /// extended KSS's level 10, "cannot keep awake", under the same .5 rounding (D-PS1-4). None by
        /// default. Base only; requires `three-process`.
        overcome_from_kss_tenths: OvercomeLimit = OvercomeLimit(None), OvercomeBound;
        /// The tiredness an overcome sleep recovers to, which sets its alarm: 150. Base only.
        overcome_wake_tiredness: u16 = 150, 0 ..= 1_000;
        /// Minutes after an overcome sleep ended early before the person can be overcome again: 15.
        /// Base only.
        overcome_refractory_minutes: u16 = 15, 1 ..= 1_440;
        /// What a person feels of their hunger: `level` (the level itself, today's behaviour) or
        /// `meal-swells` (the level, eased between the times of day they usually eat, which they learn from
        /// their own meals). Base only; only in `food-energy`.
        hunger_feeling: HungerFeeling = HungerFeeling::Level, EitherHungerFeeling;
        /// How much of the level is not felt far from every usual meal time, per mille at a full habit: 300
        /// (authored; no source gives the size). At most 1 000 less the `hungry` threshold, 400 by default,
        /// so that a starving person always feels at least `hungry`. Base only; only in `food-energy`.
        hunger_ebb_permille: u16 = 300, 0 ..= 1_000;
        /// How long hunger takes to swell toward a usual meal time, and as long again to ease after it, in
        /// minutes: 120 (authored). Base only; only in `food-energy`.
        swell_minutes: u16 = 120, 10 ..= 360;
        /// How far one meal moves a usual time and its strength, and how much of its strength one missed
        /// meal takes, per mille: 140, about two weeks to a strong habit (authored). Below 50 no habit
        /// forms. Base only; only in `food-energy`.
        meal_learning_permille: u16 = 140, 0 ..= 1_000;
        /// How near a meal must be to a usual time to count for it, in minutes: 90 (authored). Base only;
        /// only in `food-energy`.
        meal_match_minutes: u16 = 90, 15 ..= 360;
        /// The food energy from which a meal makes a habit, kcal: 200, so a snack does not (authored). Base
        /// only; only in `food-energy`.
        meal_counts_from_kcal: u32 = 200, 1 ..= 100_000;
        /// Whether a person feels low on energy after missed meals. Not read yet: `on` changes nothing until
        /// the energy word is built. Base only; only in `food-energy`.
        energy_feeling: EnergyFeeling = EnergyFeeling::Off, EitherEnergyFeeling;
        /// The hunger level from which energy is felt as low: 600, about 14.4 h after a full reserve
        /// (authored). Not read yet. Base only; only in `food-energy`.
        energy_low_from: u16 = 600, 1 ..= 1_000;
        @omitted at default {
            /// Whether a body that has slept enough wakes by itself, and at which levels: none (the default: only
            /// an alarm, a voice or one's own act ends a sleep) or a block of which every key has a default, so
            /// `{}` switches it on (`ARC-428`). Base only; requires `three-process`.
            rested: RestedRule = RestedRule(None), RestedBound;
        }
    }
}

/// The rates, scoped by the person alone.
const PERSON: &[Role] = &[Role::Actor];

/// Base only: never under a role, never in a region.
const BASE: &[Role] = &[];

/// Where a role is found in `needs-assigned`'s envelope: the person is its one participant.
const FACT_ROLES: &[(Role, Position)] = &[(Role::Actor, Position::Participant(0))];

impl InteractionSection for NeedsSystem {
    type Parameters = NeedsParameters;
    type Knobs = ();
    const CONFIGURED: EventTypeId = EventTypeId::from_static("needs-interactions-configured");
    const COMPONENT: ComponentTypeId = ComponentTypeId::from_static("needs-interactions");
    const FACTS: &'static [FactDecl] = &[FactDecl {
        fact: NeedsAssigned::EVENT_TYPE,
        roles: FACT_ROLES,
        default_audience: Audience::Participants,
        narrowest: Audience::Participants,
        biography_configurable: false,
    }];
    const PARAMETER_ROLES: &'static [Role] = PERSON;
    /// 3 since `meal_kcal` (`ARC-375`); 4 since `tiredness_model` and its parameters (PS-1); 5 since
    /// `hunger_feeling` and its parameters (`ARC-401`).
    const CONFIGURED_SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(5);
    const COMPONENT_SCHEMA_VERSION: ComponentSchemaVersion = ComponentSchemaVersion::new(5);
    const FIELD_ROLES: &'static [(&'static str, &'static [Role])] = &[
        ("hunger_model", BASE),
        ("energy_kcal_per_day", PERSON),
        ("meal_kcal", BASE),
        ("hunger_per_hour", PERSON),
        ("hunger_asleep_per_hour", PERSON),
        ("tiredness_per_hour", PERSON),
        ("rest_per_hour", PERSON),
        ("thresholds", BASE),
        ("restore", BASE),
        ("tiredness_model", BASE),
        ("three_process", BASE),
        ("circadian_peak_minute", PERSON),
        ("sleepiness_thresholds", BASE),
        ("overcome_from_kss_tenths", BASE),
        ("overcome_wake_tiredness", BASE),
        ("overcome_refractory_minutes", BASE),
        ("hunger_feeling", BASE),
        ("hunger_ebb_permille", BASE),
        ("swell_minutes", BASE),
        ("meal_learning_permille", BASE),
        ("meal_match_minutes", BASE),
        ("meal_counts_from_kcal", BASE),
        ("energy_feeling", BASE),
        ("energy_low_from", BASE),
        ("rested", BASE),
    ];

    /// `eating` in the base restore requires `consumption`; `sleeping`, `sleep`. With nothing written
    /// this is the defaults' answer: both. Being overcome by sleep needs `sleep` too, whatever restores, and so
    /// does waking rested.
    fn requires(section: &Section<Self>) -> Vec<SystemId> {
        let restore = base_restore(section);
        let overcome = section.entries.parameters.iter().any(|entry| {
            entry
                .fields
                .overcome_from_kss_tenths
                .is_some_and(|limit| limit.0.is_some())
        });
        let wakes_rested = section.entries.parameters.iter().any(|entry| {
            entry
                .fields
                .rested
                .as_ref()
                .is_some_and(|rule| rule.0.is_some())
        });
        let mut systems = Vec::new();
        if restore.eating() {
            systems.push(EATING);
        }
        if restore.sleeping() || overcome || wakes_rested {
            systems.push(SLEEPING);
        }
        systems
    }

    /// Each model's parameters are exclusive of the other's (`ARC-370`), for hunger and for tiredness
    /// alike, wherever written, even shadowed; see [`hunger_fields`] and [`tiredness_fields`]. Then the ebb's
    /// limit, which moves with the thresholds, and the waking level's, which moves with the model; see [`ebb_limit`] and
    /// [`reachable`].
    fn validate_authored(
        section: &Section<Self>,
        resolved: &Resolved<Self>,
    ) -> Result<(), ConfigurationRefusal> {
        hunger_fields(section, resolved.base.parameters.hunger_model)?;
        tiredness_fields(section, resolved.base.parameters.tiredness_model)?;
        ebb_limit(section, &resolved.base.parameters)?;
        reachable(section, &resolved.base.parameters)
    }

    fn encode(resolved: &Resolved<Self>) -> Vec<u8> {
        codec::encode(resolved)
    }

    fn decode(payload: &[u8]) -> Result<Resolved<Self>, String> {
        serde_json::from_slice(payload).map_err(|error| error.to_string())
    }
}

/// The first entry setting `field`, refused with `code` and `detail`.
fn written(
    section: &Section<NeedsSystem>,
    field: &str,
    code: RejectionCode,
    detail: impl FnOnce() -> String,
) -> Result<(), ConfigurationRefusal> {
    match section.entries_setting(field).into_iter().next() {
        Some(entry) => Err(ConfigurationRefusal::Owner {
            entry: Some(entry),
            code,
            detail: detail(),
        }),
        None => Ok(()),
    }
}

/// In `linear`, every three-process parameter is refused, `overcome_from_kss_tenths` with its own code
/// (Q-PS-9); in `three-process`, `tiredness_per_hour` and `rest_per_hour` are.
fn tiredness_fields(
    section: &Section<NeedsSystem>,
    model: TirednessModel,
) -> Result<(), ConfigurationRefusal> {
    let not_of =
        |field: &str| format!("'{field}' is not a parameter of the {model} tiredness model");
    match model {
        TirednessModel::Linear => {
            written(
                section,
                "overcome_from_kss_tenths",
                OVERCOME_NEEDS_THREE_PROCESS,
                || "'overcome_from_kss_tenths' needs 'tiredness_model: three-process'".to_owned(),
            )?;
            for field in [
                "three_process",
                "circadian_peak_minute",
                "sleepiness_thresholds",
                "overcome_wake_tiredness",
                "overcome_refractory_minutes",
                "rested",
            ] {
                written(section, field, TIREDNESS_PARAMETER_CONFLICT, || {
                    not_of(field)
                })?;
            }
            Ok(())
        }
        TirednessModel::ThreeProcess => {
            for field in ["tiredness_per_hour", "rest_per_hour"] {
                written(section, field, TIREDNESS_PARAMETER_CONFLICT, || {
                    not_of(field)
                })?;
            }
            Ok(())
        }
    }
}

/// The parameters only a food-energy world has (`ARC-370`, `ARC-375`, `ARC-401`).
const FOOD_ENERGY_ONLY: &[&str] = &[
    "energy_kcal_per_day",
    "meal_kcal",
    "hunger_feeling",
    "hunger_ebb_permille",
    "swell_minutes",
    "meal_learning_permille",
    "meal_match_minutes",
    "meal_counts_from_kcal",
    "energy_feeling",
    "energy_low_from",
];

/// In `unitless`, [`FOOD_ENERGY_ONLY`] are refused wherever written; in
/// `food-energy`, `hunger_per_hour` and `hunger_asleep_per_hour` are, even shadowed, and a base entry must
/// set `energy_kcal_per_day`.
fn hunger_fields(
    section: &Section<NeedsSystem>,
    model: HungerModel,
) -> Result<(), ConfigurationRefusal> {
    {
        let conflict = |field: &str| {
            section
                .entries_setting(field)
                .into_iter()
                .next()
                .map(|entry| ConfigurationRefusal::Owner {
                    entry: Some(entry),
                    code: MODEL_PARAMETER_CONFLICT,
                    detail: format!("'{field}' is not a parameter of the {model} hunger model"),
                })
        };
        match model {
            HungerModel::Unitless => {
                for field in FOOD_ENERGY_ONLY {
                    if let Some(refusal) = conflict(field) {
                        return Err(refusal);
                    }
                }
                Ok(())
            }
            HungerModel::FoodEnergy => {
                for field in ["hunger_per_hour", "hunger_asleep_per_hour"] {
                    if let Some(refusal) = conflict(field) {
                        return Err(refusal);
                    }
                }
                let stated = section.entries.parameters.iter().any(|entry| {
                    entry.selectors.specificity() == 0 && entry.fields.energy_kcal_per_day.is_some()
                });
                if stated {
                    Ok(())
                } else {
                    Err(ConfigurationRefusal::Owner {
                        entry: None,
                        code: DAILY_USE_REQUIRED,
                        detail: "the food-energy hunger model needs a base entry setting \
                                 'energy_kcal_per_day'"
                            .to_owned(),
                    })
                }
            }
        }
    }
}

/// The restore the section's base says: the last base entry setting it, else the default.
fn base_restore(section: &Section<NeedsSystem>) -> Restore {
    section
        .entries
        .parameters
        .iter()
        .rev()
        .find_map(|entry| entry.fields.restore.clone())
        .unwrap_or_default()
}

/// The parameters in force for `person`: the world's, looked up with the person alone and no place.
pub fn parameters(read: &WorldRead<'_>, person: EntityId) -> NeedsParameters {
    let roles = Roles::new().with(Role::Actor, person);
    interactions::parameters_unplaced::<NeedsSystem>(read, &roles)
}

/// The parameters that apply to every person and item: the base, no role filled. What decides the
/// hunger model, which no role may scope.
pub fn base_parameters(read: &WorldRead<'_>) -> NeedsParameters {
    interactions::parameters_unplaced::<NeedsSystem>(read, &Roles::new())
}

/// The rates in `parameters`, ready for the level arithmetic.
pub fn rates(parameters: &NeedsParameters) -> Rates {
    Rates {
        hunger_per_hour: parameters.hunger_per_hour,
        hunger_asleep_per_hour: parameters.hunger_asleep_per_hour,
        tiredness_per_hour: parameters.tiredness_per_hour,
        rest_per_hour: parameters.rest_per_hour,
        sleep_rests: parameters.restore.sleeping(),
        tiredness: match parameters.tiredness_model {
            TirednessModel::Linear => Curve::Linear,
            TirednessModel::ThreeProcess => Curve::ThreeProcess(parameters.three_process),
        },
    }
}

#[cfg(test)]
mod tests {
    use mineworld_kernel::System;

    use super::*;

    /// The section's defaults are fixed before any run (`ARC-23`, I-Nb-8) and pinned to the version.
    #[test]
    fn the_default_section_is_pinned_to_the_version() {
        // 6 is the fact `usual-meals-given`, 7 is `rested`; neither moved a default.
        assert_eq!(NeedsSystem::VERSION.get(), 7);
        let defaults = NeedsParameters::default();
        assert_eq!(
            (
                defaults.hunger_model,
                defaults.energy_kcal_per_day,
                defaults.meal_kcal
            ),
            (HungerModel::Unitless, 2_000, 600)
        );
        assert_eq!(
            (
                defaults.hunger_per_hour,
                defaults.hunger_asleep_per_hour,
                defaults.tiredness_per_hour,
                defaults.rest_per_hour,
            ),
            (120, 30, 60, 125)
        );
        assert_eq!(defaults.thresholds, Thresholds([400, 600, 900]));
        assert!(defaults.restore.eating() && defaults.restore.sleeping());
        assert_eq!(
            defaults.rested,
            RestedRule(None),
            "off by default (`ARC-428`)"
        );
        // Off by default (`ARC-401`).
        assert_eq!(
            (defaults.hunger_feeling, defaults.energy_feeling),
            (HungerFeeling::Level, EnergyFeeling::Off)
        );
        assert_eq!(
            (
                defaults.hunger_ebb_permille,
                defaults.swell_minutes,
                defaults.meal_learning_permille,
                defaults.meal_match_minutes,
                defaults.meal_counts_from_kcal,
                defaults.energy_low_from,
            ),
            (300, 120, 140, 90, 200, 600)
        );
    }
}
