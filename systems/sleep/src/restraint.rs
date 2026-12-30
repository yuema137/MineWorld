//! What a sleeper may do (`DECISIONS.md` `ARC-414`): this pack alone holds the table, for the acts of every pack.
//!
//! ```text
//!                                      asleep by choice                     overcome by sleep
//! wake                                 allowed                              refused, overcome-by-sleep
//! an act of `gets_up_by`               allowed: getting up and doing it     refused, overcome-by-sleep
//! every other act, known here or not   refused, asleep: wake first          refused, overcome-by-sleep
//! ```
//!
//! Whoever is refused everything still wakes: every sleep has its alarm, and somebody else may wake them.

use mineworld_contracts::{Action, ActionTypeId, EntityId, Rejection, RejectionCode};
use mineworld_kernel::{Restrains, WorldRead};

use crate::action::Wake;
use crate::closes::ASLEEP;
use crate::component::Asleep;
use crate::event::How;
use crate::interactions::terms;
use crate::system::{SleepSystem, located};

/// Why somebody overcome by sleep may do nothing until they wake.
pub const OVERCOME: RejectionCode = RejectionCode::from_static("overcome-by-sleep");

impl Restrains for SleepSystem {
    fn restrains(
        &self,
        world: &WorldRead<'_>,
        actor: EntityId,
        action: &ActionTypeId,
    ) -> Result<(), Rejection> {
        let Some(asleep) = world.component::<Asleep>(actor) else {
            return Ok(());
        };
        let refused = |code| Err(Rejection::System { code, detail: None });
        if asleep.how() == How::Overcome {
            return refused(OVERCOME);
        }
        let gets_up = || {
            located(world, actor)
                .map(|here| terms(world, actor, here).gets_up_by)
                .unwrap_or_default()
                .contains(action)
        };
        if *action == Wake::ACTION_TYPE || gets_up() {
            Ok(())
        } else {
            refused(ASLEEP)
        }
    }
}
