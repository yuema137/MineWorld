//! The floor: while a line is being said, its speaker holds the floor (`pr-cc-d-speaking-time.md`
//! §4.3, D-CCd-3; `ARC-393`).
//!
//! ```text
//! talk by A                              A is speaking     Busy
//! talk to A, by anyone                   A is speaking     Busy
//! talk by C to B, B listening to A       B not speaking    accepted: listening holds no floor
//! end-conversation with words, by A      A is speaking     Busy, as for talk
//! end-conversation with words, to A      A is speaking     Busy
//! end-conversation without words, by A   any               accepted, never refused; it takes effect
//!                                                          at max(now, A's own line's end)
//! sleep, sleep-until by A                A is speaking     Busy (sleep's own validate, `is_speaking`)
//! walk-to, move, everything else         any               unchanged: people talk while walking
//! ```
//!
//! "Speaking" is the presence of the speaker's [`Speaking`] component, which the pair's conversation
//! Process removes at the line's end. No rule here compares a time with a clock.

use mineworld_contracts::{EntityId, Rejection, WorldTime};
use mineworld_kernel::WorldRead;

use crate::component::Speaking;

/// Whether `person` is saying a line now: their [`Speaking`] is present.
///
/// In a world without `conversation` the component's table is never declared and this answers
/// `false`, so a pack that reads it through this function (sleep, `ARC-28`) needs no system dependency
/// on this one.
pub fn is_speaking(world: &WorldRead<'_>, person: EntityId) -> bool {
    world.has_component::<Speaking>(person)
}

/// What `person` is saying now, if anything.
pub fn speaking(world: &WorldRead<'_>, person: EntityId) -> Option<Speaking> {
    world.component::<Speaking>(person).copied()
}

/// Whether `speaker` may begin a line to `listener` now: `Busy` while either of them is speaking.
pub(crate) fn may_say(
    world: &WorldRead<'_>,
    speaker: EntityId,
    listener: EntityId,
) -> Result<(), Rejection> {
    if is_speaking(world, speaker) || is_speaking(world, listener) {
        return Err(Rejection::Busy);
    }
    Ok(())
}

/// When a wordless farewell by `leaver`, asked at `now`, takes effect: at the end of the leaver's own
/// line if one is being said, otherwise now. You finish your sentence, then leave (R6).
pub(crate) fn leaves_at(world: &WorldRead<'_>, leaver: EntityId, now: WorldTime) -> WorldTime {
    speaking(world, leaver).map_or(now, |line| line.until().max(now))
}
