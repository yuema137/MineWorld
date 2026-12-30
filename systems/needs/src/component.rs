//! The state this pack owns (schema 2, `ARC-370`).

use mineworld_contracts::WorldTime;
use mineworld_kernel::owned_component;
use serde::{Deserialize, Serialize};

use crate::feeling::HungerFeeling;
use crate::food_energy::{Reserve, Serving, motivation};
use crate::interactions::{NeedsParameters, TirednessModel, rates};
use crate::level::{Level, Mode, Need, Rates, current, fold};
use crate::system::NeedsSystem;
use crate::three_process;
use crate::usual_meals::UsualMeals;

/// A person's hunger, in the model their world chose: a unitless deficit (`ARC-284`) or a kcal reserve
/// (`ARC-370`). One state per person; never both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Hunger {
    /// A deficit 0 … 1 000 rising at the world's rates.
    Unitless(Level),
    /// A kcal reserve draining at the person's daily use.
    FoodEnergy(Reserve),
}

/// How hungry and how tired a person is, each stored with the instant it was true — read at world
/// time, never ticked (`ARC-284`, `ARC-86`). Tiredness alone carries whether the person sleeps.
///
/// Inserted from the person's `needs-assigned` at genesis; rewritten only when another pack's fact
/// changes a need (a meal, falling asleep, waking), and then only the needs that fact changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Needs {
    hunger: Hunger,
    tiredness: Level,
    /// The genesis instant while the genesis tiredness is in force, in a `three-process` world only
    /// (so a `linear` person's stored bytes are unchanged): it tells the routine-derived waking
    /// instant apart from a real waking (operator ruling on F-PS1-4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    genesis: Option<WorldTime>,
    /// When the person usually eats, from their first eating act on, in a `meal-swells` world only (so
    /// every other person's stored bytes are unchanged; `ARC-401`). Never disclosed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    usual_meals: Option<UsualMeals>,
}

// 3 with the `needs` record's schema 3 (`ARC-375`): a disclosed record is labelled with its component's
// schema (`ComponentRecord::new`), so the stored shape, unchanged since 2, moves with the record. Still 3
// with `usual_meals` and the record's `felt_hunger` (`ARC-401`): both are additive and absent by default, and
// readers refuse a schema they do not know. `NeedsSystem::VERSION` is what refuses an older save.
owned_component! {
    component = Needs,
    owner = NeedsSystem,
    component_type = "needs",
    schema_version = 3,
}

impl Needs {
    /// Both needs at `at`, awake: a person at genesis. `three_process` marks the genesis tiredness so its
    /// waking instant is read from the person's routine.
    pub(crate) const fn assigned(
        hunger: Hunger,
        tiredness: u16,
        at: WorldTime,
        three_process: bool,
    ) -> Self {
        Self {
            hunger,
            tiredness: Level::new(tiredness, at, Mode::Awake),
            genesis: if three_process { Some(at) } else { None },
            usual_meals: None,
        }
    }

    /// Hunger as stored.
    pub const fn hunger(&self) -> Hunger {
        self.hunger
    }

    /// Tiredness as stored.
    pub const fn tiredness(&self) -> Level {
        self.tiredness
    }

    /// The mode the needs move in: whether the person was asleep at the last of sleep's facts.
    pub const fn mode(&self) -> Mode {
        self.tiredness.mode()
    }

    /// `(hunger, tiredness)` at `now` under `rates`, hunger normalized 0 … 1 000 in either model;
    /// `daily` is the person's food-energy use. `None` only when `now` is before a stored reserve.
    pub fn current(&self, now: WorldTime, rates: &Rates, daily: u32) -> Option<(u16, u16)> {
        Some((
            self.hunger_level(now, rates, daily)?,
            current(&self.tiredness, Need::Tiredness, now, rates),
        ))
    }

    /// The hunger half of [`current`](Self::current): how empty the person is, which the body reads. What
    /// they feel of it is [`felt_hunger`](crate::felt_hunger::felt_hunger).
    pub fn hunger_level(&self, now: WorldTime, rates: &Rates, daily: u32) -> Option<u16> {
        match &self.hunger {
            Hunger::Unitless(level) => Some(current(level, Need::Hunger, now, rates)),
            Hunger::FoodEnergy(reserve) => Some(reserve.reading(now, daily)?.hunger),
        }
    }

    /// The person's usual meal times as stored; `None` before their first eating act and outside
    /// `meal-swells`. Never disclosed.
    pub const fn usual_meals(&self) -> Option<&UsualMeals> {
        self.usual_meals.as_ref()
    }

    /// When the person last woke, as this record alone can say: the instant an awake tiredness was
    /// stored at. Tiredness is folded only at genesis, `fell-asleep` and `woke` (a meal folds hunger
    /// alone), so it is the waking instant; at genesis it is the genesis instant, which
    /// [`crate::waking::awake_since`] replaces with the person's routine waking (operator ruling on
    /// F-PS1-4). `None` asleep.
    pub const fn awake_since(&self) -> Option<WorldTime> {
        match self.tiredness.mode() {
            Mode::Awake => Some(self.tiredness.at()),
            Mode::Asleep => None,
        }
    }

    /// The genesis instant, while the tiredness stored then is still the one in force, in a
    /// `three-process` world; `None` once the person has slept or woken, and in a `linear` world.
    pub const fn genesis(&self) -> Option<WorldTime> {
        self.genesis
    }

    /// The pressure in force at `now` and the moment the model reads, for an awake person in a
    /// `three-process` world.
    fn moment(
        &self,
        now: WorldTime,
        parameters: &NeedsParameters,
        awake_since: WorldTime,
    ) -> Option<three_process::Moment> {
        if self.tiredness.mode() != Mode::Awake {
            return None;
        }
        self.moment_in_either_mode(now, parameters, awake_since)
    }

    /// [`moment`](Self::moment) awake or asleep. Asleep, only what leaves sleep inertia out may read it.
    fn moment_in_either_mode(
        &self,
        now: WorldTime,
        parameters: &NeedsParameters,
        awake_since: WorldTime,
    ) -> Option<three_process::Moment> {
        if parameters.tiredness_model != TirednessModel::ThreeProcess {
            return None;
        }
        let rates = rates(parameters);
        let pressure =
            three_process::pressure_of(current(&self.tiredness, Need::Tiredness, now, &rates));
        Some(three_process::Moment {
            pressure,
            instant: now.seconds(),
            awake_seconds: (now.seconds() - awake_since.seconds()).max(0),
            peak_minute: parameters.circadian_peak_minute,
        })
    }

    /// The felt KSS in tenths at `now` (unclamped), sleep inertia since `awake_since` included, when the
    /// world's tiredness is `three-process` and the person is awake; `None` otherwise (KSS rates waking
    /// states).
    pub fn raw_kss_tenths(
        &self,
        now: WorldTime,
        parameters: &NeedsParameters,
        awake_since: WorldTime,
    ) -> Option<i32> {
        let moment = self.moment(now, parameters, awake_since)?;
        Some(three_process::kss_tenths(
            &parameters.three_process,
            &moment,
        ))
    }

    /// The KSS in tenths at `now` from `S + C + U`, inertia left out: what the overcome limit reads
    /// (operator ruling on F-PS1-4). `None` as [`raw_kss_tenths`](Self::raw_kss_tenths).
    pub fn overcome_kss_tenths(&self, now: WorldTime, parameters: &NeedsParameters) -> Option<i32> {
        let moment = self.moment(now, parameters, now)?;
        Some(three_process::overcome_kss_tenths(
            &parameters.three_process,
            &moment,
        ))
    }

    /// The body's own level at `now`, awake or asleep: `S + C + U` in millionths of a unit, sleep inertia left
    /// out. `None` in a `linear` world.
    pub fn alertness_without_inertia_micro(
        &self,
        now: WorldTime,
        parameters: &NeedsParameters,
    ) -> Option<i128> {
        let moment = self.moment_in_either_mode(now, parameters, now)?;
        Some(three_process::homeostatic_and_circadian_micro(
            &parameters.three_process,
            &moment,
        ))
    }

    /// Unitless hunger brought to `at` and lowered by `by`, never below zero; tiredness untouched.
    /// `None` for a food-energy person.
    #[must_use]
    pub fn fed(self, by: u32, at: WorldTime, rates: &Rates) -> Option<Self> {
        let Hunger::Unitless(level) = self.hunger else {
            return None;
        };
        let folded = fold(&level, Need::Hunger, at, rates);
        let left = u32::from(folded.stored()).saturating_sub(by);
        let left = u16::try_from(left).unwrap_or(0);
        Some(Self {
            hunger: Hunger::Unitless(Level::new(left, at, folded.mode())),
            ..self
        })
    }

    /// The reserve after `count` servings of `kcal` at `at`, capped at the daily use in `parameters` (the
    /// person's), and under `meal-swells` their usual meal times after the same act: what was eaten counts
    /// there in full, whatever the cap discards. `None` for a unitless person, or when `at` is before the
    /// stored reserve.
    #[must_use]
    pub fn energized(
        self,
        kcal: u32,
        count: u32,
        at: WorldTime,
        parameters: &NeedsParameters,
    ) -> Option<Self> {
        let Hunger::FoodEnergy(reserve) = self.hunger else {
            return None;
        };
        let daily = parameters.energy_kcal_per_day;
        let usual_meals = match parameters.hunger_feeling {
            HungerFeeling::Level => self.usual_meals,
            HungerFeeling::MealSwells => {
                let before = self.usual_meals.unwrap_or(UsualMeals::NONE);
                Some(before.eaten(kcal.saturating_mul(count), at, parameters))
            }
        };
        Some(Self {
            hunger: Hunger::FoodEnergy(reserve.fed(at, daily, kcal, count)?),
            usual_meals,
            ..self
        })
    }

    /// The same needs with `usual` as the person's usual meal times. `None` for a unitless person, whose hunger
    /// has no reserve and never swells.
    #[must_use]
    pub fn with_usual_meals(self, usual: UsualMeals) -> Option<Self> {
        matches!(self.hunger, Hunger::FoodEnergy(_)).then_some(Self {
            usual_meals: Some(usual),
            ..self
        })
    }

    /// Both needs brought to `at`, moving in `mode` from then on. A reserve drains at one rate asleep
    /// and awake, so it is left as stored.
    #[must_use]
    pub fn turned(self, mode: Mode, at: WorldTime, rates: &Rates) -> Self {
        let hunger = match self.hunger {
            Hunger::Unitless(level) => {
                Hunger::Unitless(fold(&level, Need::Hunger, at, rates).in_mode(mode))
            }
            reserve @ Hunger::FoodEnergy(_) => reserve,
        };
        Self {
            hunger,
            tiredness: fold(&self.tiredness, Need::Tiredness, at, rates).in_mode(mode),
            genesis: None,
            usual_meals: self.usual_meals,
        }
    }
}

/// What one of an item kind does to hunger when eaten or drunk: the item form of the `needs:` section
/// (`ARC-285`, `ARC-370`). On the item kind; disclosed only inside its holder's own `needs` record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Nourishment {
    /// Lowers a unitless hunger by `hunger`.
    Unitless {
        /// Hunger one lowers by, 0 … 1 000.
        hunger: u16,
    },
    /// Adds `energy_kcal` to a reserve: one whole serving.
    FoodEnergy {
        /// kcal per serving, 0 … 100 000.
        energy_kcal: u32,
        /// What a serving is.
        serving: Serving,
    },
}

owned_component! {
    component = Nourishment,
    owner = NeedsSystem,
    component_type = "nourishment",
    schema_version = 2,
}

impl Nourishment {
    /// How strongly one motivates a person whose capacity is `capacity` (their daily use), on the
    /// unitless 0 … 1 000 scale controllers rank food by: the hunger it lowers, or `⌈1 000·min(K, C)/C⌉`.
    pub fn motivation(&self, capacity: u32) -> u16 {
        match self {
            Self::Unitless { hunger } => *hunger,
            Self::FoodEnergy { energy_kcal, .. } => motivation(*energy_kcal, capacity),
        }
    }
}
