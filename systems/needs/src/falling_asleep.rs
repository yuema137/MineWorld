//! When a rested person cannot fall asleep (`ARC-428`; `pr-rested-sleep.md` §5.2), in a world that states `rested`.
//!
//! ```text
//! level                             S + C + U: sleep inertia is left out, so somebody just woken is not thought tired
//! wakes_from_milli or more          the level at which a sleep ends by itself: not sleepy enough
//! just_woken_below_milli or more    not sleepy enough either, during just_woken_minutes after waking
//! anything else, or no `rested`     falls asleep
//! ```
//!
//! It keeps no state and ends with time alone. It can begin with time alone too: by day the level still rises.
//!
//! Nothing in a running world asks yet: the refusal goes through the kernel's `Restrains`, which is not built.

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_kernel::WorldRead;

use crate::component::Needs;
use crate::interactions::{NeedsParameters, parameters};
use crate::waking::awake_since;
use crate::watch::waking_rested;

/// Seconds in a minute.
const MINUTE: i64 = 60;

/// Whether `person` is awake and not sleepy enough to fall asleep now. `false` for somebody without needs.
pub fn not_sleepy_enough(read: &WorldRead<'_>, person: EntityId) -> bool {
    let Some(needs) = read.component::<Needs>(person) else {
        return false;
    };
    awake_since(read, person, needs)
        .is_some_and(|since| kept_awake(needs, read.at(), since, &parameters(read, person)))
}

/// The rule itself, for a person with `needs` who has been awake since `awake_since`.
fn kept_awake(
    needs: &Needs,
    now: WorldTime,
    awake_since: WorldTime,
    parameters: &NeedsParameters,
) -> bool {
    let Some(rested) = waking_rested(parameters) else {
        return false;
    };
    let awake_for = now.seconds() - awake_since.seconds();
    let limit = if awake_for < i64::from(rested.just_woken_minutes) * MINUTE {
        rested.just_woken_below_milli
    } else {
        rested.wakes_from_milli
    };
    needs
        .alertness_without_inertia_micro(now, parameters)
        .is_some_and(|level| level >= i128::from(limit) * 1_000)
}
