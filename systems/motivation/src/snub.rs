//! Who was ignored or left behind when a conversation ended, and how much more they want company for it
//! (`pr-mc1-conversation-world.md` D-MC1-4; `ARC-390`).
//!
//! ```text
//! conversation-ended   unanswered                      the speaker      + unanswered_balance
//!                      departed { walked_out: true }   the one left     + departed_balance
//! ```
//!
//! Added after the contact has closed, so the balance is first folded under the situation it was in. It is
//! told in no fact: the holder feels it in `motives`. The one who did not answer or who left feels nothing new.

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_conversation::{Closing, ConversationEnded};
use mineworld_kernel::{KernelError, WorldView};

use crate::component::Motivation;
use crate::interactions::{MotivationParameters, parameters};
use crate::system::MotivationSystem;

/// The step a parameter set gives to somebody.
type Step = fn(&MotivationParameters) -> u16;

/// Whom `ended` leaves wanting company, and which parameter says how much.
fn snubbed(ended: &ConversationEnded) -> Vec<(EntityId, Step)> {
    let ignored = ended.unanswered().map(|line| {
        let step: Step = |found| found.unanswered_balance;
        (line.speaker.entity_id(), step)
    });
    let left = match ended.how() {
        Closing::Departed {
            by,
            walked_out: true,
        } => {
            let step: Step = |found| found.departed_balance;
            let one_left = if by == ended.speaker() {
                ended.listener()
            } else {
                ended.speaker()
            };
            Some((one_left.entity_id(), step))
        }
        Closing::Departed { .. }
        | Closing::Silence
        | Closing::Farewell { .. }
        | Closing::Length
        | Closing::BegunAnew => None,
    };
    ignored.into_iter().chain(left).collect()
}

/// Moves the balances `ended` moves, at `at`. A step of 0 writes nothing.
pub(crate) fn reduce(
    world: &mut WorldView<'_, MotivationSystem>,
    ended: &ConversationEnded,
    at: WorldTime,
) -> Result<(), KernelError> {
    for (person, step) in snubbed(ended) {
        let read = world.read();
        let step = step(&parameters(&read, person)?);
        let Some(motivation) = read.component::<Motivation>(person).filter(|_| step > 0) else {
            continue;
        };
        let moved = motivation.folded(at, motivation.rates()).stepped(step);
        world.insert(person, moved)?;
    }
    Ok(())
}
