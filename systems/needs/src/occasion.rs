//! When a Person's felt needs next change with time alone: `needs`' answer on the host-only scheduling
//! channel (`DECISIONS.md` `ARC-398`; `ENGINEERING_RULES.md` §23 E-4 item 2). Never disclosed.
//!
//! ```text
//! hunger      as it is felt: `felt_hunger::next_change`, exact to the second. Under `level` it only rises
//!             between facts; under `meal-swells` it also falls, so no bisection could find it (`ARC-401`)
//! tiredness   linear model: monotone between facts (rises awake, falls asleep): bisection
//! sleepiness  three-process: KSS is not monotone; a scan of world seconds that skips ahead by
//!             `kss_tenths_per_hour_bound`, exact to the second, within an evaluation budget
//! result      the earliest; nothing within 48 h answers the horizon (a lower bound); a Person
//!             without needs, None
//! ```
//!
//! What changes is the `felt` list's words (the occasion a Person thinks on). The record's numbers —
//! the hunger level, KSS tenths — move almost every second; a Controller that decides on them is not
//! covered by the cadence claim, and `drive` reads the bands `motivation` derives from them instead.

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_kernel::WorldRead;

use crate::component::Needs;
use crate::felt_hunger;
use crate::interactions::{NeedsParameters, TirednessModel, parameters, rates};
use crate::level::band;
use crate::three_process::{SleepinessWord, disclosed_kss, kss_tenths_per_hour_bound};
use crate::waking::awake_since;

/// How far ahead the channel looks: 48 world hours.
pub const HORIZON_SECONDS: i64 = 48 * 3_600;

/// The most KSS evaluations one sleepiness scan makes; past it, the instant reached is returned as a
/// lower bound (the host asks again there).
const SCAN_BUDGET: u32 = 20_000;

/// The first instant in `(at, at + horizon]` where `band` differs from `band(at)`, for a monotone input.
fn bisect<B: PartialEq>(at: WorldTime, band: impl Fn(WorldTime) -> B) -> Option<WorldTime> {
    let first = band(at);
    let mut low = at.seconds();
    let mut high = at.seconds() + HORIZON_SECONDS;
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

/// The disclosed KSS at `now`, as the `felt` list reads it; `None` asleep.
fn kss(
    read: &WorldRead<'_>,
    person: EntityId,
    needs: &Needs,
    now: WorldTime,
    found: &NeedsParameters,
) -> Option<u16> {
    awake_since(read, person, needs)
        .and_then(|since| needs.raw_kss_tenths(now, found, since))
        .map(disclosed_kss)
}

/// The first second after `at` at which the sleepiness word's band differs, or the instant the budget ran
/// out at (a lower bound), or `None` within the horizon.
fn sleepiness_scan(
    read: &WorldRead<'_>,
    person: EntityId,
    needs: &Needs,
    at: WorldTime,
    found: &NeedsParameters,
) -> Option<WorldTime> {
    let thresholds = found.sleepiness_thresholds.0;
    let word = |k: u16| SleepinessWord::band(k, thresholds);
    let first_kss = kss(read, person, needs, at, found)?;
    let first = word(first_kss);
    let mut low = first_kss;
    while low > 10 && word(low - 1) == first {
        low -= 1;
    }
    let mut high = first_kss;
    while high < 90 && word(high + 1) == first {
        high += 1;
    }
    if low == 10 && high == 90 {
        return None;
    }
    let bound = kss_tenths_per_hour_bound(&found.three_process).max(1);
    let end = at.seconds() + HORIZON_SECONDS;
    let mut instant = at.seconds() + 1;
    let mut spent = 0;
    while instant <= end {
        if spent == SCAN_BUDGET {
            return Some(WorldTime::from_seconds(instant));
        }
        spent += 1;
        let now = WorldTime::from_seconds(instant);
        let Some(here) = kss(read, person, needs, now, found) else {
            return Some(now);
        };
        if word(here) != first {
            return Some(now);
        }
        let below = if low > 10 { here - low + 1 } else { u16::MAX };
        let above = if high < 90 { high - here + 1 } else { u16::MAX };
        let distance = i64::from(below.min(above));
        instant += ((distance - 1) * 3_600 / bound).max(1);
    }
    None
}

/// The next instant after `after` at which one of `person`'s felt words (hunger; tiredness or sleepiness)
/// could change with time alone: exact for hunger and tiredness, exact to the second for sleepiness
/// unless its scan's budget ran out (then a lower bound). Nothing within 48 h answers the horizon. `None`
/// for a Person without needs. Host-only.
pub fn next_felt_change(
    read: &WorldRead<'_>,
    person: EntityId,
    after: WorldTime,
) -> Option<WorldTime> {
    let needs = read.component::<Needs>(person)?;
    let found = parameters(read, person);
    let rates = rates(&found);
    let daily = found.energy_kcal_per_day;
    let thresholds = found.thresholds.0;
    let hunger = felt_hunger::next_change(needs, after, &found, HORIZON_SECONDS, |hunger| {
        band(hunger, thresholds)
    });
    let rest = if found.tiredness_model == TirednessModel::Linear {
        bisect(after, |now| {
            needs
                .current(now, &rates, daily)
                .map(|(_, tiredness)| band(tiredness, thresholds))
        })
    } else {
        sleepiness_scan(read, person, needs, after, &found)
    };
    Some(
        [hunger, rest]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or_else(|| WorldTime::from_seconds(after.seconds() + HORIZON_SECONDS)),
    )
}

impl mineworld_presence::OccasionProvider for crate::system::NeedsSystem {
    /// [`next_felt_change`]: when a felt word of hunger, tiredness or sleepiness could next change.
    fn next_occasion(
        &self,
        world: &WorldRead<'_>,
        person: EntityId,
        after: WorldTime,
    ) -> Option<WorldTime> {
        next_felt_change(world, person, after)
    }
}
