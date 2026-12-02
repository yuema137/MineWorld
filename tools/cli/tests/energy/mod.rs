//! Hunger replayed from a run's facts, in either model a world configures (`ARC-370`): shared by
//! `needs_town.rs` (S35's rhythm acceptance) and `food_liquidity.rs` (FE-b's proof checks). Literal
//! arithmetic from the frozen designs (step-35 §5.5; FE-a §3.1), independent of the needs crate (rules §25).

#![allow(dead_code)]

pub const DAY: i64 = 86_400;
pub const HOUR: i64 = 3_600;
/// The step's unitless rates (step-35 §5.5), per hour.
pub const HUNGER_AWAKE: i64 = 120;
pub const HUNGER_ASLEEP: i64 = 30;
pub const FAMISHED: i64 = 900;
/// The rule controller's eat band line (`NeedsPolicy::eat_from`, SD-Nc-5), on the unitless scale.
pub const EAT_FROM: i64 = 600;

/// Hunger replayed from the facts in one of the two models a world configures (`ARC-370`):
///
/// ```text
/// unitless      level in 1/3 600 of a point, rising 120 an hour awake and 30 asleep, 0 … 1 000;
///               famished at ≥ 900; a meal lowers it by the kind's unitless amount
/// food-energy   the kcal deficit C·86 400 − N (FE-a §3.1: N in kcal × 86 400, C = D), rising D a
///               second awake or asleep, 0 … C·86 400; famished at hunger ≥ 900, i.e. 10·deficit ≥
///               9·C·86 400 (reserve ≤ C/10, 200 kcal at 2 000); a meal lowers it by kcal × 86 400
/// ```
///
/// Literal arithmetic from the frozen designs, independent of the needs crate (rules §25).
#[derive(Debug, Clone, Copy)]
pub enum Model {
    Unitless,
    FoodEnergy { daily_kcal: i64 },
}

impl Model {
    /// The deficit's unit per point (unitless) or per kcal (food-energy).
    fn scale(self) -> i64 {
        match self {
            Self::Unitless => HOUR,
            Self::FoodEnergy { .. } => DAY,
        }
    }

    fn rate(self, asleep: bool) -> i64 {
        match self {
            Self::Unitless if asleep => HUNGER_ASLEEP,
            Self::Unitless => HUNGER_AWAKE,
            Self::FoodEnergy { daily_kcal } => daily_kcal,
        }
    }

    fn most(self) -> i64 {
        match self {
            Self::Unitless => 1_000 * HOUR,
            Self::FoodEnergy { daily_kcal } => daily_kcal * DAY,
        }
    }

    /// The least deficit at the rule controller's eat line (hunger ≥ `eat_from` 600, SD-Nc-5): a reserve
    /// at or below 800 kcal at 2 000 a day. What makes an eat a hungry one (Q-FEd-8's report).
    fn eat_line(self) -> i64 {
        match self {
            Self::Unitless => EAT_FROM * HOUR,
            // ⌈6·most/10⌉: hunger = ⌊1000·deficit/most⌋ ≥ 600 ⇔ 10·deficit ≥ 6·most.
            Self::FoodEnergy { .. } => (6 * self.most() + 9) / 10,
        }
    }

    /// The least deficit that is famished (hunger ≥ 900).
    fn famished(self) -> i64 {
        match self {
            Self::Unitless => FAMISHED * HOUR,
            // ⌈9·most/10⌉: hunger = ⌊1000·deficit/most⌋ ≥ 900 ⇔ 10·deficit ≥ 9·most.
            Self::FoodEnergy { .. } => (9 * self.most() + 9) / 10,
        }
    }
}

pub struct Hunger {
    pub model: Model,
    /// The deficit, in the model's scaled unit.
    pub level: i64,
    pub at: i64,
    pub asleep: bool,
    pub famished_from: Option<i64>,
    pub longest: i64,
    /// The longest famished spell, `[from, to)`.
    pub worst: (i64, i64),
}

impl Hunger {
    /// `level` points (unitless) or a deficit of `level` kcal (food-energy), at `at`.
    pub fn new(model: Model, at: i64, level: i64) -> Self {
        let mut hunger = Self {
            model,
            level: level * model.scale(),
            at,
            asleep: false,
            famished_from: None,
            longest: 0,
            worst: (0, 0),
        };
        if hunger.level >= model.famished() {
            hunger.famished_from = Some(at);
        }
        hunger
    }

    /// The reserve in whole kcal (food-energy only): what the owner discloses as `available_kcal`.
    pub fn available_kcal(&self) -> i64 {
        (self.model.most() - self.level) / DAY
    }

    /// Rises to `to`, noting the instant it crosses into famished.
    pub fn advance(&mut self, to: i64) {
        let rate = self.model.rate(self.asleep);
        let threshold = self.model.famished();
        let next = (self.level + rate * (to - self.at)).min(self.model.most());
        if self.famished_from.is_none() && next >= threshold {
            let crossing = self.at + (threshold - self.level).max(0) / rate;
            self.famished_from = Some(crossing);
        }
        self.level = next;
        self.at = to;
    }

    pub fn turn(&mut self, at: i64, asleep: bool) {
        self.advance(at);
        self.asleep = asleep;
    }

    /// Whether the replayed hunger at `at` is at or above the eat band's line (Q-FEd-8's report).
    pub fn hungry(&mut self, at: i64) -> bool {
        self.advance(at);
        self.level >= self.model.eat_line()
    }

    pub fn eat(&mut self, at: i64, fed: i64) {
        self.advance(at);
        self.level = (self.level - fed * self.model.scale()).max(0);
        if self.level < self.model.famished() {
            self.close(at);
        }
    }

    pub fn close(&mut self, at: i64) {
        if let Some(from) = self.famished_from.take()
            && at - from > self.longest
        {
            self.longest = at - from;
            self.worst = (from, at);
        }
    }
}
