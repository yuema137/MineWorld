//! The overcome watch (`pr-ps1-sleep-pressure.md` D-PS1-4; `ARC-284` amended): one Process per person
//! with needs, only where the world sets `overcome_from_kss_tenths` or `rested`. Awake, it is expected to end at
//! the instant the person's sleepiness is predicted to reach the limit; asleep, at the instant they are
//! predicted to have slept enough (`ARC-428`).
//!
//! ```text
//! started      needs-assigned                  expected end = predict(now)
//! asleep       fell-asleep                     slept_enough_at with `rested`, else parked: no expected end
//! resumed      woke                            predict(now + refractory) if the sleep was overcome and
//!                                              ended before its alarm and before they had slept enough,
//!                                              else predict(now); parked without an overcome limit
//! consulted    at its expected end              living, awake and raw KSS ≥ limit → overcome-by-sleep;
//!                                              then re-armed at now + refractory as a fallback, until
//!                                              the fell-asleep that follows; otherwise predict(now).
//!                                              Asleep and slept enough → slept-enough, then parked until
//!                                              the woke that follows
//! ```
//!
//! A reschedule writes no fact (I-PS1-6). Prediction is pure and integer (I-PS1-2): from `from`, step 5
//! minutes up to a 72-hour horizon until the raw KSS reaches the limit, then minute by minute inside the
//! step; with no crossing, the horizon itself, where the watch predicts again.

#![deny(clippy::float_arithmetic)]

use mineworld_contracts::{PersonId, ProcessId, ProcessTypeId, WorldTime};
use mineworld_kernel::{ProcessKind, owned_component};
use serde::{Deserialize, Serialize};

use crate::component::Needs;
use crate::interactions::{NeedsParameters, TirednessModel, rates};
use crate::level::{Mode, Need, current};
use crate::rested::Rested;
use crate::system::NeedsSystem;

/// Seconds in a minute.
const MINUTE: i64 = 60;

/// The coarse step of a prediction.
const STEP: i64 = 5 * MINUTE;

/// How far a prediction looks: 72 hours.
const HORIZON: i64 = 72 * 3_600;

/// The kind of process an overcome watch is, owned by [`NeedsSystem`] (`INV-7`).
pub struct OvercomeWatch;

impl ProcessKind for OvercomeWatch {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("overcome-watch");
    type Owner = NeedsSystem;
}

/// The watch's own state: whose, and whether it has stated `overcome-by-sleep` since the person last
/// woke (so a `woke` before the alarm starts the refractory).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchState {
    person: PersonId,
    overcome: bool,
}

impl WatchState {
    pub(crate) const fn new(person: PersonId, overcome: bool) -> Self {
        Self { person, overcome }
    }

    /// Whose watch.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// Whether the person was overcome since they last woke.
    pub const fn overcome(&self) -> bool {
        self.overcome
    }
}

/// Which process watches a person: written only by this pack, beside [`Needs`], only in a world that
/// sets `overcome_from_kss_tenths` or `rested`, so no other world's state changes (I-PS1-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watched {
    process: ProcessId,
}

owned_component! {
    component = Watched,
    owner = NeedsSystem,
    component_type = "overcome-watched",
    schema_version = 1,
}

impl Watched {
    pub(crate) const fn new(process: ProcessId) -> Self {
        Self { process }
    }

    /// The watch.
    pub const fn process(&self) -> ProcessId {
        self.process
    }
}

/// The KSS the overcome limit reads — `S + C + U`, no inertia — of an awake person with `needs` at
/// `at` (`at` not before the stored levels).
fn raw_at(needs: &Needs, at: WorldTime, parameters: &NeedsParameters) -> Option<i32> {
    needs.overcome_kss_tenths(at, parameters)
}

/// The first instant at or after `from` (and after `now`) at which an awake person with `needs` reaches
/// `limit`, if within the horizon; otherwise the horizon. Always strictly after `now`.
pub fn predict(
    needs: &Needs,
    now: WorldTime,
    from: WorldTime,
    limit: i32,
    parameters: &NeedsParameters,
) -> WorldTime {
    let start = from.seconds().max(now.seconds() + MINUTE);
    let reaches = |t: i64| {
        raw_at(needs, WorldTime::from_seconds(t), parameters).is_some_and(|kss| kss >= limit)
    };
    if reaches(start) {
        return WorldTime::from_seconds(start);
    }
    let mut before = start;
    let mut t = start + STEP;
    while t <= start + HORIZON {
        if reaches(t) {
            let mut minute = before + MINUTE;
            while minute < t && !reaches(minute) {
                minute += MINUTE;
            }
            return WorldTime::from_seconds(minute);
        }
        before = t;
        t += STEP;
    }
    WorldTime::from_seconds(start + HORIZON)
}

/// The first whole minute after `now` at which a person whose tiredness is `needs`' at `now` would,
/// asleep from `now`, have recovered to `target`. Within 72 hours; that bound otherwise.
pub fn rested_at(
    needs: &Needs,
    now: WorldTime,
    target: u16,
    parameters: &NeedsParameters,
) -> WorldTime {
    let rates = rates(parameters);
    let level = current(&needs.tiredness(), Need::Tiredness, now, &rates);
    let asleep = crate::level::Level::new(level, now, Mode::Asleep);
    let recovered = |minutes: i64| {
        let at = WorldTime::from_seconds(now.seconds() + minutes * MINUTE);
        current(&asleep, Need::Tiredness, at, &rates) <= target
    };
    // Recovery never rises, so the first minute is found by bisection over 0 … 72 h.
    let (mut low, mut high) = (0_i64, HORIZON / MINUTE);
    if !recovered(high) {
        return WorldTime::from_seconds(now.seconds() + HORIZON);
    }
    while low < high {
        let middle = low + (high - low) / 2;
        if recovered(middle) {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    WorldTime::from_seconds(now.seconds() + low.max(1) * MINUTE)
}

/// The overcome limit in force for `parameters`: a three-process world that sets one.
pub fn watching(parameters: &NeedsParameters) -> Option<i32> {
    let limit = parameters.overcome_from_kss_tenths.0?;
    (parameters.tiredness_model == TirednessModel::ThreeProcess).then_some(i32::from(limit))
}

/// The levels at which a body ends its own sleep, for `parameters`: a three-process world that states them.
pub fn waking_rested(parameters: &NeedsParameters) -> Option<Rested> {
    (parameters.tiredness_model == TirednessModel::ThreeProcess)
        .then_some(parameters.rested.0)
        .flatten()
}

/// Whether anybody is watched under `parameters`.
pub fn has_watch(parameters: &NeedsParameters) -> bool {
    watching(parameters).is_some() || waking_rested(parameters).is_some()
}

/// Whether a sleeper with `needs` has slept enough at `now`: `rested.first_sleep_minutes` have passed since they
/// fell asleep, and `S + C + U` has reached `rested.wakes_from_milli`. `false` awake.
pub fn slept_enough(
    needs: &Needs,
    now: WorldTime,
    rested: &Rested,
    parameters: &NeedsParameters,
) -> bool {
    let tiredness = needs.tiredness();
    let first_sleep = i64::from(rested.first_sleep_minutes) * MINUTE;
    tiredness.mode() == Mode::Asleep
        && now.seconds() - tiredness.at().seconds() >= first_sleep
        && needs
            .alertness_without_inertia_micro(now, parameters)
            .is_some_and(|level| level >= i128::from(rested.wakes_from_milli) * 1_000)
}

/// The first whole minute of a sleep, after `now`, at which its sleeper has slept enough; without one within 72
/// hours, that bound, where the watch looks again. Minute by minute: the level is not monotone, because the time of
/// day is in it.
pub fn slept_enough_at(
    needs: &Needs,
    now: WorldTime,
    rested: &Rested,
    parameters: &NeedsParameters,
) -> WorldTime {
    let fell = needs.tiredness().at().seconds();
    let next = (now.seconds() - fell).max(0) / MINUTE + 1;
    let first = next.max(i64::from(rested.first_sleep_minutes));
    (first..=first + HORIZON / MINUTE)
        .map(|minute| WorldTime::from_seconds(fell + minute * MINUTE))
        .find(|at| slept_enough(needs, *at, rested, parameters))
        .unwrap_or_else(|| WorldTime::from_seconds(now.seconds() + HORIZON))
}

/// When `needs`' watch next has something to say, looked at from `now` (awake, not before `from`): `None` parks it.
pub fn next_due(
    needs: &Needs,
    now: WorldTime,
    from: WorldTime,
    parameters: &NeedsParameters,
) -> Option<WorldTime> {
    match needs.mode() {
        Mode::Awake => {
            watching(parameters).map(|limit| predict(needs, now, from, limit, parameters))
        }
        Mode::Asleep => {
            waking_rested(parameters).map(|rested| slept_enough_at(needs, now, &rested, parameters))
        }
    }
}
