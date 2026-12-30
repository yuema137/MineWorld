//! `--usual-meals FILE`: people begin with usual meal times (`ARC-401`). The file's form and its facts are
//! needs' own ([`GivenMeals`]); this host only reads the file and states the facts with the rest of genesis.

use std::path::Path;

use mineworld_contracts::{EntityKey, Event, EventEnvelope};
use mineworld_kernel::{Emission, World};
use mineworld_needs::{GivenMeals, UsualMealsGiven};

/// The file at `path`, which must say something about every seat's Person: a person left out by a mistake
/// would live by another rule than the others.
pub(super) fn read(path: &Path, seats: &[EntityKey]) -> Result<GivenMeals, String> {
    let refused = |why: String| format!("[mineworld] --usual-meals {}: {why}", path.display());
    let text = std::fs::read_to_string(path).map_err(|error| refused(error.to_string()))?;
    let given: GivenMeals =
        serde_json::from_str(&text).map_err(|error| refused(error.to_string()))?;
    match seats.iter().find(|seat| !given.names(seat)) {
        Some(seat) => Err(refused(format!(
            "{seat} has a seat and is not in the file; an empty list says that somebody has no habit"
        ))),
        None => Ok(given),
    }
}

/// `given` as facts of `world`.
pub(super) fn facts(given: &GivenMeals, world: &World) -> Result<Vec<Emission>, String> {
    given
        .facts(&world.read())
        .map_err(|refused| format!("[mineworld] --usual-meals: {refused}"))
}

/// That a resumed world was begun with exactly `given`, so that the command of a stopped run goes on with it and
/// no other file is quietly ignored. A resume without the option needs no such check: the save holds the times.
pub(super) fn same_as_begun(
    given: &GivenMeals,
    world: &World,
    genesis: &[EventEnvelope],
) -> Result<(), String> {
    let begun = genesis
        .iter()
        .filter(|fact| *fact.event_type() == UsualMealsGiven::EVENT_TYPE)
        .map(EventEnvelope::payload);
    let stated = facts(given, world)?;
    if stated.iter().map(Emission::record).eq(begun.clone()) {
        return Ok(());
    }
    let how = if begun.count() == 0 {
        "without any"
    } else {
        "with other"
    };
    Err(format!(
        "[mineworld] --usual-meals: the save was begun {how} usual meal times; they are given once, \
         when a world begins"
    ))
}
