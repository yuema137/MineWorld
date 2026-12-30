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
use crate::sleepiness::Sleepiness;
use crate::three_process::kss_tenths_per_hour_bound;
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

/// The first second after `at` at which the sleepiness word differs, or the instant the budget ran out at (a lower
/// bound), or `None` within the horizon.
fn sleepiness_scan(
    read: &WorldRead<'_>,
    person: EntityId,
    needs: &Needs,
    at: WorldTime,
    found: &NeedsParameters,
) -> Option<WorldTime> {
    // Asleep, `None`: nobody rates their sleepiness.
    let felt = |now: WorldTime| {
        awake_since(read, person, needs).and_then(|since| Sleepiness::of(needs, now, found, since))
    };
    let first = felt(at)?.word();
    let bound = kss_tenths_per_hour_bound(&found.three_process).max(1);
    let end = at.seconds() + HORIZON_SECONDS;
    let mut instant = at.seconds() + 1;
    let mut spent = 0;
    while instant <= end {
        let now = WorldTime::from_seconds(instant);
        if spent == SCAN_BUDGET {
            return Some(now);
        }
        spent += 1;
        let Some(here) = felt(now).filter(|here| here.word() == first) else {
            return Some(now);
        };
        let distance = i64::from(here.tenths_to_another_word());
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
