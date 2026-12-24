//! The first instant one of a Person's bands changes, absent new facts (`pr-mt1-traits-social.md`
//! D-MT1-6, I-MT1-6): a published pure function for hosts, **never disclosed** (C1, E-9).
//!
//! ```text
//! owned (social)   the balance is monotone between facts: integer bisection on the band pair, exact to
//!                  the world second over the 48 h horizon (≤ 18 evaluations)
//! food             needs' own answer for its felt hunger (`felt_hunger::next_change`, ARC-401), which may
//!                  rise and fall between facts: exact to the world second
//! sleep, linear    tiredness is monotone between facts: bisection
//! sleep, 3-process KSS is not monotone; the urge is defined on the grid from the epoch, so the scan
//!                  visits every grid instant after `at` (exact on the grid)
//! result           the minimum over motives; None beyond the horizon
//! ```
//!
//! MT-2's host-only scheduling channel calls it; nothing in MT-1 does but its tests. The skip-ahead of
//! D-MT1-6 for the sleep scan is not implemented (a bounded deviation recorded in the design: it only
//! saves evaluations, it changes no result).

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_kernel::WorldRead;
use mineworld_needs::interactions::parameters as needs_parameters;
use mineworld_needs::{Needs, felt_hunger};

use crate::component::Motivation;
use crate::derived::{food_urge, grid_floor, on_grid, sleep, social};
use crate::interactions::{MotivationParameters, Motive, parameters};

/// How far ahead the function looks: 48 world hours.
pub const HORIZON_SECONDS: i64 = 48 * 3_600;

/// The first instant in `(at, at + horizon]` where `band` differs from `band(at)`, for a `band` that,
/// once changed, stays changed (a monotone input).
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

/// The first grid instant after `at` where `band` differs from `band(at)`.
fn scan<B: PartialEq>(
    at: WorldTime,
    grid_seconds: u16,
    band: impl Fn(WorldTime) -> B,
) -> Option<WorldTime> {
    let first = band(at);
    let grid = i64::from(grid_seconds.max(1));
    let end = at.seconds() + HORIZON_SECONDS;
    let mut instant = grid_floor(at, grid_seconds).seconds() + grid;
    while instant <= end {
        let now = WorldTime::from_seconds(instant);
        if band(now) != first {
            return Some(now);
        }
        instant += grid;
    }
    None
}

fn social_change(
    motivation: &Motivation,
    at: WorldTime,
    found: &MotivationParameters,
) -> Option<WorldTime> {
    bisect(at, |now| {
        let [company, solitude] = social(motivation, now, found);
        (company.band, solitude.band)
    })
}

fn food_change(
    read: &WorldRead<'_>,
    person: EntityId,
    at: WorldTime,
    found: &MotivationParameters,
) -> Option<WorldTime> {
    let needs = read.component::<Needs>(person)?;
    let body = needs_parameters(read, person);
    felt_hunger::next_change(needs, at, &body, HORIZON_SECONDS, |hunger| {
        food_urge(hunger, found).band
    })
}

/// The first instant after `at` at which one of `person`'s bands changes absent new facts, or `None`
/// within the 48 h horizon (or for a Person without a balance). Host-only: never put into a record, an
/// Observation, a render or a label.
pub fn next_band_change(
    read: &WorldRead<'_>,
    person: EntityId,
    at: WorldTime,
) -> Option<WorldTime> {
    let motivation = read.component::<Motivation>(person)?;
    let found = parameters(read, person).ok()?;
    let mut candidates = Vec::new();
    if found.motives.has(Motive::Social) {
        candidates.push(social_change(motivation, at, &found));
    }
    if found.motives.has(Motive::Food) {
        candidates.push(food_change(read, person, at, &found));
    }
    if found.motives.has(Motive::Sleep) {
        let band = |now| sleep(read, person, now, &found).map(|urge| urge.band);
        candidates.push(if on_grid(read, person) {
            scan(at, found.sleep_grid_seconds, band)
        } else {
            bisect(at, band)
        });
    }
    candidates.into_iter().flatten().min()
}
