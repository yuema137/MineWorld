//! The times of day a person usually eats, learned from their own meals (`ARC-401`;
//! `pr-fn-felt-needs.md` D-FN-2). Learned and read only in `hunger_feeling: meal-swells`; nobody starts with one unless
//! the run gives it.
//!
//! ```text
//! usual time     (second of the day, strength 0 … 1 000); at most 8 a person
//! a meal         every eating act within 60 min of its first act; it happened at that first act, and it
//!                counts once its acts add up to `meal_counts_from_kcal`
//! near           at most `meal_match_minutes` apart on the 24 h circle
//! a meal near    the nearest usual time moves toward it by `meal_learning_permille` of the difference,
//!                and its strength by the same share of the way to 1 000
//! near none      a new usual time at that instant, strength `meal_learning_permille`; the weakest of 8
//!                gives way to it
//! missed         a usual time whose window passed without a meal: its strength falls by
//!                `meal_learning_permille` of itself; below 50 it is gone
//! habit          the greatest strength in force
//! swell          the greatest strength × closeness, closeness falling from 1 to 0 over `swell_minutes`
//! relief         `hunger_ebb_permille` × (habit − swell): how much of the level is not felt
//! ```
//!
//! Integers only, per mille, each product floored. **Fading needs no fact and no timer:** what is stored is
//! true at `settled`, the last meal that counted, and the misses since then are counted when the times are
//! read ([`standing`](UsualMeals::standing)) and written at the next meal. So a world that was stopped and
//! resumed reads the same times as one that never stopped. Told to nobody, not even the person.
//!
//! A run may begin with people who have some already ([`crate::given_meals`]); from then on they are learned
//! from the person's own meals like any others.

use mineworld_contracts::WorldTime;
use serde::{Deserialize, Serialize};

use crate::food_energy::DAY_SECONDS;
use crate::interactions::NeedsParameters;

/// The most usual times one person has.
pub const MOST_TIMES: usize = 8;

/// The strength below which a usual time is gone.
pub const FADED_BELOW: u16 = 50;

/// The greatest strength a usual time has.
pub const FULL_STRENGTH: u16 = 1_000;

/// How long after a meal's first act another act still belongs to it.
pub const ONE_MEAL_SECONDS: i64 = 3_600;

/// Full strength, and one whole in every per-mille share here.
const WHOLE: i64 = FULL_STRENGTH as i64;

const DAY: i64 = DAY_SECONDS as i64;

/// One time of day a person usually eats at, and how strong the habit is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsualTime {
    second_of_day: u32,
    strength: u16,
}

/// The meal a person last began: its first act and what its acts add up to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct OpenMeal {
    start: WorldTime,
    kcal: u32,
}

/// A person's usual meal times as stored: true at `settled`, the start of the last meal that counted.
///
/// Eight slots rather than a list, so that [`Needs`](crate::Needs) stays `Copy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsualMeals {
    times: [Option<UsualTime>; MOST_TIMES],
    settled: WorldTime,
    open: Option<OpenMeal>,
}

/// Signed seconds from `b` to `a` on the 24 h circle, −12 h ≤ gap < 12 h.
const fn gap(a: i64, b: i64) -> i64 {
    (a - b + DAY / 2).rem_euclid(DAY) - DAY / 2
}

/// `value`, an amount known to be 0 … 1 000, as stored.
fn strength(value: i64) -> u16 {
    u16::try_from(value.clamp(0, WHOLE)).unwrap_or(0)
}

/// Seconds in the world's `meal_match_minutes`.
fn match_seconds(parameters: &NeedsParameters) -> i64 {
    i64::from(parameters.meal_match_minutes) * 60
}

impl UsualTime {
    /// The time `second_of_day` with `strength`, or `None` when no habit is like that: a second outside the day,
    /// or a strength that is gone or above full.
    pub fn new(second_of_day: u32, strength: u16) -> Option<Self> {
        let in_day = i64::from(second_of_day) < DAY;
        (in_day && (FADED_BELOW..=FULL_STRENGTH).contains(&strength)).then_some(Self {
            second_of_day,
            strength,
        })
    }

    /// The time of day, in seconds after midnight.
    pub const fn second_of_day(&self) -> u32 {
        self.second_of_day
    }

    /// How strong the habit is, 0 … 1 000.
    pub const fn strength(&self) -> u16 {
        self.strength
    }

    /// Seconds from this time of day to `at`, on the circle.
    fn offset_to(&self, at: WorldTime) -> i64 {
        gap(at.seconds(), i64::from(self.second_of_day))
    }

    /// How often this time came round after `settled` and its window closed before `at`: each a miss,
    /// since no meal counted in between. A window still open at `at` is not one.
    fn missed(&self, settled: WorldTime, at: WorldTime, near: i64) -> i64 {
        let clock = i64::from(self.second_of_day);
        // Passages strictly inside (settled + near, at − near).
        let after = settled.seconds() + near;
        let before = at.seconds() - near;
        ((before - 1 - clock).div_euclid(DAY) - (after - clock).div_euclid(DAY)).max(0)
    }

    /// This time with `misses` taken off its strength, or `None` once it is gone.
    fn faded(mut self, misses: i64, learning: i64) -> Option<Self> {
        for _ in 0..misses {
            let lost = i64::from(self.strength) * learning / WHOLE;
            if lost == 0 {
                break;
            }
            self.strength = strength(i64::from(self.strength) - lost);
            if self.strength < FADED_BELOW {
                return None;
            }
        }
        Some(self)
    }

    /// This time after a meal at `start`, near it.
    fn drawn_to(self, start: WorldTime, learning: i64) -> Self {
        let clock = i64::from(self.second_of_day);
        let moved = (self.offset_to(start) * learning).div_euclid(WHOLE);
        let held = i64::from(self.strength);
        Self {
            second_of_day: second_of_day(clock + moved),
            strength: strength(held + (WHOLE - held) * learning / WHOLE),
        }
    }

    /// This time's part in the swell at `at`: its strength, less with the distance, none from `side` on.
    fn swell(&self, at: WorldTime, side: i64) -> i64 {
        let near = (WHOLE - WHOLE * self.offset_to(at).abs() / side).max(0);
        i64::from(self.strength) * near / WHOLE
    }
}

/// `seconds` as a second of the day.
fn second_of_day(seconds: i64) -> u32 {
    u32::try_from(seconds.rem_euclid(DAY)).unwrap_or(0)
}

impl UsualMeals {
    /// `given` at `at`, as if the last meal had just counted: nothing was missed before. `None` for more than
    /// [`MOST_TIMES`].
    pub fn given(given: &[UsualTime], at: WorldTime) -> Option<Self> {
        let mut times = [None; MOST_TIMES];
        if given.len() > MOST_TIMES {
            return None;
        }
        for (slot, time) in times.iter_mut().zip(given) {
            *slot = Some(*time);
        }
        Some(Self {
            times,
            settled: at,
            open: None,
        })
    }

    /// Nobody's habits: how every person begins.
    pub const NONE: Self = Self {
        times: [None; MOST_TIMES],
        settled: WorldTime::EPOCH,
        open: None,
    };

    /// The usual times in force at `at`, the misses since the last meal taken off.
    pub fn standing(
        &self,
        at: WorldTime,
        parameters: &NeedsParameters,
    ) -> [Option<UsualTime>; MOST_TIMES] {
        let near = match_seconds(parameters);
        let learning = i64::from(parameters.meal_learning_permille);
        self.times.map(|time| {
            let time = time?;
            time.faded(time.missed(self.settled, at, near), learning)
        })
    }

    /// The usual times after eating `kcal` at `at`. The act joins the meal begun within the last
    /// [`ONE_MEAL_SECONDS`] or begins one; the times are learned from a meal once, at the act that brings it
    /// to `meal_counts_from_kcal`, as having happened at its first act.
    #[must_use]
    pub fn eaten(self, kcal: u32, at: WorldTime, parameters: &NeedsParameters) -> Self {
        let meal = self
            .open
            .filter(|meal| at.seconds() - meal.start.seconds() <= ONE_MEAL_SECONDS)
            .unwrap_or(OpenMeal { start: at, kcal: 0 });
        let total = meal.kcal.saturating_add(kcal);
        let counts_from = parameters.meal_counts_from_kcal;
        let mut next = self;
        next.open = Some(OpenMeal {
            kcal: total,
            ..meal
        });
        if meal.kcal < counts_from && total >= counts_from {
            next.learn(meal.start, parameters);
        }
        next
    }

    /// Settles the misses up to a meal at `start`, then learns from it.
    fn learn(&mut self, start: WorldTime, parameters: &NeedsParameters) {
        let near = match_seconds(parameters);
        let learning = i64::from(parameters.meal_learning_permille);
        self.times = self.standing(start, parameters);
        self.settled = start;
        let nearest = self
            .times
            .iter_mut()
            .flatten()
            .min_by_key(|time| time.offset_to(start).abs())
            .filter(|time| time.offset_to(start).abs() <= near);
        if let Some(time) = nearest {
            *time = time.drawn_to(start, learning);
        } else if learning >= i64::from(FADED_BELOW) {
            let made = UsualTime {
                second_of_day: second_of_day(start.seconds()),
                strength: strength(learning),
            };
            // An empty slot orders before every habit, so it is taken first; else the weakest gives way.
            if let Some(slot) = self
                .times
                .iter_mut()
                .min_by_key(|slot| slot.map(|time| time.strength))
            {
                *slot = Some(made);
            }
        }
    }

    /// How much of the hunger level is not felt at `at`, per mille of it: nothing for somebody without
    /// usual times and at the top of the strongest one, `hunger_ebb_permille` × habit far from them all.
    pub fn relief(&self, at: WorldTime, parameters: &NeedsParameters) -> u16 {
        let side = i64::from(parameters.swell_minutes).max(1) * 60;
        let (mut habit, mut swell) = (0, 0);
        for time in self.standing(at, parameters).iter().flatten() {
            habit = habit.max(i64::from(time.strength));
            swell = swell.max(time.swell(at, side));
        }
        strength(i64::from(parameters.hunger_ebb_permille) * (habit - swell) / WHOLE)
    }
}

#[cfg(test)]
#[path = "usual_meals_tests.rs"]
mod tests;
