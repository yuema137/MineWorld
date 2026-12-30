//! The first instant one of a Person's bands changes, absent new facts (`pr-mt1-traits-social.md`
//! D-MT1-6, I-MT1-6; `ARC-398`): a published pure function for hosts, **never disclosed** (C1, E-9).
//!
//! ```text
//! owned (social)   the balance is monotone between facts: integer bisection on the band pair, exact to
//!                  the world second over the 48 h horizon (≤ 18 evaluations); needs the `motives`
//!                  component (created at the Person's first `arrived`)
//! food             needs' own answer for its felt hunger (`felt_hunger::next_change`, ARC-401), which may
//!                  rise and fall between facts: exact to the world second
//! sleep, linear    tiredness is monotone between facts: bisection
//! sleep, 3-process KSS is not monotone; the urge is defined on the grid from the epoch, so the scan
//!                  visits grid instants after `at`, skipping ahead by needs' bound on how fast KSS can
//!                  move (D-MT1-6): exact on the grid
//! result           the minimum over motives; None beyond the horizon
//! ```
//!
//! The derived motives (`food`, `sleep`) need no `motives` component: they read `needs` alone (F-MT2-2).
//! [`MotivationSystem`](crate::MotivationSystem)'s `OccasionProvider` wraps it, answering the horizon as
//! an instant to ask again (F-MT2-3).

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_kernel::WorldRead;
use mineworld_needs::interactions::parameters as needs_parameters;
use mineworld_needs::three_process::kss_tenths_per_hour_bound;
use mineworld_needs::{Needs, felt_hunger};

use crate::component::Motivation;
use crate::derived::{food_urge, grid_floor, grid_kss, on_grid, sleep, social};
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

/// The disclosed KSS values (10 … 90 tenths) whose sleep band is `band`, as the inclusive range around
/// `kss`; `None` when every value has that band (the band can never change).
fn band_span(found: &MotivationParameters, kss: u16) -> Option<(u16, u16)> {
    let band = |k: u16| {
        found
            .sleep_thresholds
            .band(found.sleep_curve.at(i32::from(k)))
    };
    let here = band(kss);
    let mut low = kss;
    while low > 10 && band(low - 1) == here {
        low -= 1;
    }
    let mut high = kss;
    while high < 90 && band(high + 1) == here {
        high += 1;
    }
    (low > 10 || high < 90).then_some((low, high))
}

/// The first grid instant after `at` where the three-process sleep band differs from its band at `at`.
///
/// At each grid instant visited, the disclosed KSS is `d` tenths from the nearest value with another band;
/// KSS moves at most `s` tenths an hour (needs' bound), so no grid instant fewer than `d` tenths of travel
/// away can differ, and the scan jumps there (at least one step). Exact on the grid: it returns what a scan
/// of every grid instant returns.
fn sleep_scan(
    read: &WorldRead<'_>,
    person: EntityId,
    at: WorldTime,
    found: &MotivationParameters,
) -> Option<WorldTime> {
    let grid_seconds = found.sleep_grid_seconds;
    let grid = i64::from(grid_seconds.max(1));
    let first_kss = grid_kss(read, person, at, grid_seconds)?;
    let band = |kss: u16| {
        found
            .sleep_thresholds
            .band(found.sleep_curve.at(i32::from(kss)))
    };
    let first = band(first_kss);
    let (low, high) = band_span(found, first_kss)?;
    let bound = kss_tenths_per_hour_bound(&needs_parameters(read, person).three_process).max(1);
    let end = at.seconds() + HORIZON_SECONDS;
    let mut instant = grid_floor(at, grid_seconds).seconds() + grid;
    while instant <= end {
        let now = WorldTime::from_seconds(instant);
        let Some(here) = grid_kss(read, person, now, grid_seconds) else {
            return Some(now);
        };
        if band(here) != first {
            return Some(now);
        }
        // Tenths of travel to the nearest value with another band (u16::MAX: no such value that side).
        let below = if low > 10 { here - low + 1 } else { u16::MAX };
        let above = if high < 90 { high - here + 1 } else { u16::MAX };
        let distance = i64::from(below.min(above));
        let steps = ((distance - 1) * 3_600 / (bound * grid)).max(1);
        instant += steps * grid;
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
/// within the 48 h horizon. The owned balance is read only where the `motives` component exists; the
/// derived motives wherever `needs` holds their input. Host-only: never put into a record, an
/// Observation, a render or a label.
pub fn next_band_change(
    read: &WorldRead<'_>,
    person: EntityId,
    at: WorldTime,
) -> Option<WorldTime> {
    let found = parameters(read, person).ok()?;
    let mut candidates = Vec::new();
    if found.motives.has(Motive::Social)
        && let Some(motivation) = read.component::<Motivation>(person)
    {
        candidates.push(social_change(motivation, at, &found));
    }
    if found.motives.has(Motive::Food) {
        candidates.push(food_change(read, person, at, &found));
    }
    if found.motives.has(Motive::Sleep) {
        candidates.push(if on_grid(read, person) {
            sleep_scan(read, person, at, &found)
        } else {
            bisect(at, |now| {
                sleep(read, person, now, &found).map(|urge| urge.band)
            })
        });
    }
    candidates.into_iter().flatten().min()
}

impl mineworld_presence::OccasionProvider for crate::system::MotivationSystem {
    /// [`next_occasion`]: when one of the Person's bands could next change.
    fn next_occasion(
        &self,
        world: &WorldRead<'_>,
        person: EntityId,
        after: WorldTime,
    ) -> Option<WorldTime> {
        next_occasion(world, person, after)
    }
}

/// The occasion channel's answer (`ARC-398`): [`next_band_change`], with nothing inside the horizon
/// answered as the horizon itself — a lower bound to ask again, never "never" (F-MT2-3). `None` only for
/// a Person the pack holds nothing about: no balance and no needs.
pub fn next_occasion(
    read: &WorldRead<'_>,
    person: EntityId,
    after: WorldTime,
) -> Option<WorldTime> {
    if !read.has_component::<Motivation>(person) && !read.has_component::<Needs>(person) {
        return None;
    }
    Some(
        next_band_change(read, person, after)
            .unwrap_or_else(|| WorldTime::from_seconds(after.seconds() + HORIZON_SECONDS)),
    )
}
