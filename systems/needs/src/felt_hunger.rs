//! Hunger as it is felt, and when that next changes (`ARC-401`; `pr-fn-felt-needs.md` D-FN-1).
//!
//! ```text
//! level          how empty the person is, 0 … 1 000: `Needs::hunger_level`, unchanged by this module
//! level          (the default feeling) felt = level, at every second: what every build before did
//! meal-swells    felt = level × (1 000 − relief) ÷ 1 000, both read at the grid instant
//!                e + ⌊(now − e) ÷ 900 s⌋ × 900 s, e = the person's last eating act, or their arrival
//! ```
//!
//! Relief is [`UsualMeals::relief`](crate::usual_meals::UsualMeals::relief): none at the person's strongest usual meal
//! time, at most the world's ebb far from them all. So nobody ever feels hungrier than they are, the feeling
//! comes back at the person's own meal times while they go without, and it changes only at a grid instant or
//! when they eat. That is what lets [`next_change`] name the instant exactly, though the feeling both
//! rises and falls. The grid counts from the person's own last bite, so people do not change in step.
//!
//! The body reads the level, never the felt level.

use mineworld_contracts::WorldTime;

use crate::component::{Hunger, Needs};
use crate::feeling::HungerFeeling;
use crate::food_energy::Reserve;
use crate::interactions::{NeedsParameters, rates};

/// The seconds between two readings of the feeling: 15 minutes. On a 60 s grid the rising level and a
/// falling swell can carry a word over its threshold and back within a minute.
pub const GRID_SECONDS: i64 = 900;

/// The reserve whose feeling swells: none under `hunger_feeling: level`, nor in the unitless model, where
/// the section refuses swells.
fn swelling(needs: &Needs, parameters: &NeedsParameters) -> Option<Reserve> {
    match (parameters.hunger_feeling, needs.hunger()) {
        (HungerFeeling::MealSwells, Hunger::FoodEnergy(reserve)) => Some(reserve),
        _ => None,
    }
}

/// The grid instant in force at `now`, counted from the reserve's own instant: the person's last eating act
/// of any size, or their arrival (nothing else stores a reserve). `None` before it.
fn grid_instant(reserve: &Reserve, now: WorldTime) -> Option<WorldTime> {
    let from = reserve.at().seconds();
    let elapsed = now.seconds() - from;
    (elapsed >= 0).then(|| WorldTime::from_seconds(from + elapsed / GRID_SECONDS * GRID_SECONDS))
}

/// How hungry the person feels at `now`, 0 … 1 000, under `parameters` (theirs). `None` only when `now` is
/// before a stored reserve.
pub fn felt_hunger(needs: &Needs, now: WorldTime, parameters: &NeedsParameters) -> Option<u16> {
    let daily = parameters.energy_kcal_per_day;
    let Some(reserve) = swelling(needs, parameters) else {
        return needs.hunger_level(now, &rates(parameters), daily);
    };
    let at = grid_instant(&reserve, now)?;
    let level = reserve.reading(at, daily)?.hunger;
    let relief = needs
        .usual_meals()
        .map_or(0, |usual| usual.relief(at, parameters));
    let felt = u32::from(level) * (1_000 - u32::from(relief).min(1_000)) / 1_000;
    u16::try_from(felt).ok()
}

/// The first instant in `(after, after + horizon_seconds]` at which `band` of the felt hunger differs from
/// its value at `after`, absent new facts; `None` when there is none. Exact to the world second in both
/// feelings. For hosts and other packs' own change functions only: never disclosed (E-9).
///
/// Under `level` hunger only rises between facts, so one bisection finds it. Swells also fall: every grid
/// instant is read in turn, and between two of them nothing can change.
pub fn next_change<B: PartialEq>(
    needs: &Needs,
    after: WorldTime,
    parameters: &NeedsParameters,
    horizon_seconds: i64,
    band: impl Fn(u16) -> B,
) -> Option<WorldTime> {
    let read = |now: WorldTime| felt_hunger(needs, now, parameters).map(&band);
    let Some(reserve) = swelling(needs, parameters) else {
        return bisect(after, horizon_seconds, read);
    };
    let first = read(after);
    let end = after.seconds() + horizon_seconds;
    let mut instant = grid_instant(&reserve, after)?.seconds() + GRID_SECONDS;
    while instant <= end {
        let now = WorldTime::from_seconds(instant);
        if read(now) != first {
            return Some(now);
        }
        instant += GRID_SECONDS;
    }
    None
}

/// The first instant in `(after, after + horizon_seconds]` at which `band` differs from its value at
/// `after`, for a `band` that never returns to an earlier value (a monotone input).
fn bisect<B: PartialEq>(
    after: WorldTime,
    horizon_seconds: i64,
    band: impl Fn(WorldTime) -> B,
) -> Option<WorldTime> {
    let first = band(after);
    let mut low = after.seconds();
    let mut high = low + horizon_seconds;
    if band(WorldTime::from_seconds(high)) == first {
        return None;
    }
    while high - low > 1 {
        let middle = low + (high - low) / 2;
        if band(WorldTime::from_seconds(middle)) == first {
            low = middle;
        } else {
            high = middle;
        }
    }
    Some(WorldTime::from_seconds(high))
}

#[cfg(test)]
#[path = "felt_hunger_tests.rs"]
mod tests;
