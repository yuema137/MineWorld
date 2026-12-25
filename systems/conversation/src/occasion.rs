//! When what a Person sees and is offered about talking next changes with time alone: `conversation`'s
//! answer on the host-only scheduling channel (`DECISIONS.md` `ARC-398`). Never disclosed.
//!
//! ```text
//! a line's end      the speaker's `speaking` record goes and `talk` by and to them is no longer `Busy`,
//!                   for everybody in the place: an onlooker sees it too, so whose conversation it is
//!                   does not matter
//! a parting lifts   the pair's `talk` is no longer refused `conversation-closed`; the Process ends and
//!                   states nothing
//! a line forgotten  it leaves the listener's own history, where the world sets `forget_after_days`
//! ```
//!
//! Every other change is a fact: a line (`spoke`), and a conversation ending by silence, farewell — pending
//! ones included — or length (`conversation-ended`).

use mineworld_contracts::{EntityId, PlaceId, WorldTime};
use mineworld_kernel::WorldRead;
use mineworld_presence::Presence;

use crate::closing::parting_lifts_at;
use crate::component::{ConversationHistory, Heard, Speaking};
use crate::interactions::kept_for;
use crate::process::state_of;
use crate::system::{ConversationSystem, forgotten_at};

/// The first instant strictly after `after` at which a line being said where `person` is ends, or `person`
/// and somebody there they are parted from may talk again. `None` for a Person who is nowhere. Exact unless
/// the world's list refuses the pair's `talk` for another reason. Host-only.
///
/// Only people in the same place: nobody else is in the Person's Observation, and somebody arriving is a
/// fact, after which the host asks again.
pub fn next_floor_change(
    read: &WorldRead<'_>,
    person: EntityId,
    after: WorldTime,
) -> Option<WorldTime> {
    let here = place_of(read, person)?;
    let lines = read
        .components::<Speaking>()
        .filter(|(speaker, _)| place_of(read, *speaker) == Some(here))
        .map(|(_, line)| line.until());
    let partings = read.processes().filter_map(|process| {
        let state = state_of(process)?;
        let (one, other) = (state.speaker().entity_id(), state.listener().entity_id());
        let partner = if person == one {
            other
        } else if person == other {
            one
        } else {
            return None;
        };
        (place_of(read, partner) == Some(here))
            .then(|| parting_lifts_at(&state))
            .flatten()
    });
    lines.chain(partings).filter(|at| *at > after).min()
}

/// The first instant strictly after `after` at which a line `person` heard leaves their history; `None`
/// where the world keeps lines for ever (the default). Exact.
fn next_forgetting(read: &WorldRead<'_>, person: EntityId, after: WorldTime) -> Option<WorldTime> {
    // An unreadable in-force record keeps every line in view, as `discloses` reads it.
    let kept = kept_for(read, person).ok().flatten()?;
    read.component::<ConversationHistory>(person)?
        .heard()
        .iter()
        .map(Heard::at)
        .map(|heard| forgotten_at(heard, kept))
        .filter(|at| *at > after)
        .min()
}

/// Where `person` is, as perception reads it: the place whose people they perceive.
fn place_of(read: &WorldRead<'_>, person: EntityId) -> Option<PlaceId> {
    read.component::<Presence>(person)
        .map(|presence| presence.location().place())
}

impl mineworld_presence::OccasionProvider for ConversationSystem {
    /// The earlier of [`next_floor_change`] and the next line `person` forgets.
    fn next_occasion(
        &self,
        world: &WorldRead<'_>,
        person: EntityId,
        after: WorldTime,
    ) -> Option<WorldTime> {
        [
            next_floor_change(world, person, after),
            next_forgetting(world, person, after),
        ]
        .into_iter()
        .flatten()
        .min()
    }
}
