//! When a person last woke, for sleep inertia (operator ruling on F-PS1-4, 2026-12-13): the instant of
//! their last `woke`, or — while the tiredness authored at genesis is still in force — the last time
//! their routine had them leave home at or before genesis, so a world that begins at noon does not
//! begin with everybody just out of bed.
//!
//! ```text
//! awake_since   asleep                      none
//!               slept or woke since genesis the stored tiredness instant (the waking)
//!               genesis tiredness           the latest routine waking ≤ genesis, else genesis
//! routine waking  each part of schedule's routine at the person's home (home's `home_of`) that the
//!                 next part leaves: that next part's start, the time of day the day begins
//! ```
//!
//! Read through the owners' published types (`ARC-28`): schedule's [`Routine`], home's [`home_of`]. A
//! world without either pack, or a person without a routine or a home, falls back to genesis.

use mineworld_contracts::{EntityId, EntityType, PersonId, WorldTime};
use mineworld_home::home_of;
use mineworld_kernel::WorldRead;
use mineworld_schedule::Routine;

use crate::component::Needs;

/// Seconds in a day: the hour of day is the instant modulo a day (the calendar's convention).
const DAY: i64 = 86_400;

/// When `person`, whose needs are `needs`, last woke; `None` asleep.
pub fn awake_since(read: &WorldRead<'_>, person: EntityId, needs: &Needs) -> Option<WorldTime> {
    let stored = needs.awake_since()?;
    let Some(genesis) = needs.genesis() else {
        return Some(stored);
    };
    Some(routine_waking(read, person, genesis).unwrap_or(genesis))
}

/// The latest instant at or before `at` at which `person`'s routine leaves their home.
fn routine_waking(read: &WorldRead<'_>, person: EntityId, at: WorldTime) -> Option<WorldTime> {
    let routine = read.component::<Routine>(person)?;
    let home = home_of(read, PersonId::new(person, EntityType::Person).ok()?)?;
    let parts = routine.segments().segments();
    let day_start = at.seconds().div_euclid(DAY) * DAY;
    parts
        .iter()
        .enumerate()
        .filter_map(|(index, part)| {
            let next = &parts[(index + 1) % parts.len()];
            (*part.place() == home && *next.place() != home).then(|| next.from().seconds())
        })
        .map(|time_of_day| {
            let today = day_start + time_of_day;
            if today > at.seconds() {
                today - DAY
            } else {
                today
            }
        })
        .max()
        .map(WorldTime::from_seconds)
}
