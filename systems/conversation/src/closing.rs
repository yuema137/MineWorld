//! How a conversation closes, and when a parted pair may talk again (`pr-conversation-closings.md`
//! D-CC-2, D-CC-3, D-CC-4, D-CC-6; `docs/decisions/ARC-384.md`).
//!
//! ```text
//! silence    the pair is silent for longer than the gap            the Process ends
//! farewell   one of them takes leave, end-conversation              the pair is parted
//! length     the conversation reaches closes_at (a world's          the pair is parted where the world
//!            longest_minutes; none by default)                      sets part_after_length, else ends
//! parted     a talk between the two is refused conversation-closed  until the gap has passed; then the
//!                                                                   Process ends with no fact
//! ```
//!
//! Real conversations end through a closing section, not by simply stopping (Schegloff & Sacks
//! 1973): the farewell is that terminal exchange, and silence stays a valid end because most real
//! conversations end without a "bye" (Whittaker et al. 1994). The length closing is an
//! anti-degeneracy backstop, never a model of how long people talk.
//!
//! The parted check is [`parted`], and it is asked from `talk_terms`, the one function `validate` and
//! `offers` share, so a dispatch and an affordance cannot disagree about it.

use mineworld_contracts::{
    Action, EntityId, Event, PersonId, PlaceId, ProcessId, Rejection, RejectionCode, SimDuration,
    WorldTime,
};
use mineworld_kernel::{
    Emission, KernelError, Process, ProcessStart, SystemIdentity, WorldRead, WorldView,
};
use mineworld_sdk::interactions;

use crate::action::EndConversation;
use crate::codec;
use crate::component::ConversationHistory;
use crate::event::{Closing, ConversationEnded};
use crate::interactions::{ConversationParameters, owner_default};
use crate::process::{self, Conversation, ConversationState, Phase, ends_after};
use crate::system::{ConversationSystem, Exchange, pair};

/// This pack's reason for refusing a line between a parted pair (D-CC-6). A `System` code, so no
/// contract changes; a client that does not recognize it shows its readable form, "conversation
/// closed".
pub(crate) const CONVERSATION_CLOSED: RejectionCode =
    RejectionCode::from_static("conversation-closed");

/// The next instant the Process must be woken: while talking, the earlier of the silence passing the
/// gap and `closes_at`; while parted, the gap passing since the closing.
pub(crate) fn wake_at(state: &ConversationState) -> WorldTime {
    match state.phase() {
        Phase::Talking => {
            let silent = ends_after(state.last_line_at(), state.gap());
            state
                .closes_at()
                .map_or(silent, |closes| silent.min(closes))
        }
        Phase::Parted { since, .. } => ends_after(since, state.gap()),
    }
}

/// Whether `a` and `b` may speak now as far as parting is concerned: refused `conversation-closed`
/// while their conversation is parted, naming when a new one may begin.
pub(crate) fn parted(world: &WorldRead<'_>, a: EntityId, b: EntityId) -> Result<(), Rejection> {
    let Some((_, state)) = process::between(world, a, b) else {
        return Ok(());
    };
    let Phase::Parted { since, .. } = state.phase() else {
        return Ok(());
    };
    let until = WorldTime::from_seconds(since.seconds() + state.gap().seconds());
    Err(Rejection::System {
        code: CONVERSATION_CLOSED,
        detail: Some(format!(
            "{a} and {b} parted at {since}; a new conversation may begin after {until}"
        )),
    })
}

/// The conversation `a` and `b` are talking in now, if any: running, and not parted. What a farewell
/// needs, and what it is offered against.
pub(crate) fn talking(
    world: &WorldRead<'_>,
    a: EntityId,
    b: EntityId,
) -> Option<(ProcessId, ConversationState)> {
    process::between(world, a, b).filter(|(_, state)| state.phase() == Phase::Talking)
}

/// Keeps the pair's running conversation going with this line, or begins one. Returns the end of an
/// earlier conversation this line closes, if any, and whether a conversation begins.
///
/// Whether the two are still talking is decided as it has been since PR 05a, by
/// [`continues_a_conversation`] (red-team B1 of #669: one start rule); the Process records the extent
/// of what that rule calls a conversation (D-AD-1). The two agree in every world that leaves the
/// section's `remember` and `gap` alone: the Process ends at the first instant the silence is longer
/// than the gap, which is when the rule stops continuing it. Where they part, the rule decides and the
/// Process follows it:
///
/// ```text
/// rule continues, Process running    the line keeps it: one more line, its end moved
/// rule begins, Process running       the earlier conversation ends at this line, before the new one
///                                    begins (a listener who keeps nothing, `remember: off`)
/// rule continues, no Process         a conversation begins (a longer gap here than where the last
///                                    line was said, or a length closing that did not part the pair)
/// rule begins, no Process            a conversation begins
/// ```
///
/// A parted pair never reaches here: `talk_terms` refuses the line first. A conversation that begins
/// fixes its `closes_at` and `part_after_length` from `parameters`, looked up with the starter as
/// actor, the listener as target, and the place (D-CC-4).
pub(crate) fn keep_or_begin(
    world: &mut WorldView<'_, ConversationSystem>,
    exchange: &Exchange,
    parameters: &ConversationParameters,
) -> Result<(Option<Emission>, bool), KernelError> {
    let now = world.at();
    let gap = SimDuration::from_seconds(i64::from(parameters.gap));
    let (speaker, listener) = (exchange.speaker.entity_id(), exchange.listener.entity_id());
    let continues =
        continues_a_conversation(&world.read(), exchange.speaker, exchange.listener, now, gap);
    let mut closed = None;
    if let Some((id, state)) = process::between(&world.read(), speaker, listener) {
        if continues {
            let kept = state.with_line_at(now, parameters.gap);
            world.set_process_state::<Conversation>(id, codec::encode(&kept))?;
            world.reschedule_process::<Conversation>(id, Some(wake_at(&kept)))?;
            return Ok((None, false));
        }
        let place = world.read().process(id).and_then(Process::place);
        closed = Some(ended(
            &world.read(),
            &state,
            place.unwrap_or(exchange.place),
            Closing::BegunAnew,
        ));
        world.end_process::<Conversation>(id)?;
    }
    let closes_at = (parameters.longest_minutes > 0).then(|| {
        WorldTime::from_seconds(now.seconds() + 60 * i64::from(parameters.longest_minutes))
    });
    let state = ConversationState::begun(
        exchange.speaker,
        exchange.listener,
        now,
        parameters.gap,
        closes_at,
        parameters.part_after_length,
    );
    world.start_process(
        ProcessStart::<Conversation>::new(codec::encode(&state))
            .with_participants(exchange.both())
            .at_place(exchange.place)
            .ending_at(wake_at(&state)),
    )?;
    Ok((closed, true))
}

/// `exchange.speaker` takes leave of `exchange.listener`, with a last line if `said`: the
/// conversation ends `farewell { by }` now, and the pair is parted for `gap_s`, the gap the list
/// gives them where the farewell is taken. Returns the end fact; the line's own `spoke`, if any, is
/// the caller's, stated before it.
pub(crate) fn take_leave(
    world: &mut WorldView<'_, ConversationSystem>,
    exchange: &Exchange,
    gap_s: u32,
    said: bool,
) -> Result<Emission, KernelError> {
    let now = world.at();
    let (speaker, listener) = (exchange.speaker.entity_id(), exchange.listener.entity_id());
    // `validate` refused a farewell with no running, unparted conversation; dispatch validates first.
    let (id, state) = talking(&world.read(), speaker, listener).ok_or(
        KernelError::ActionNotResolvedBySystem {
            system: ConversationSystem::ID,
            action_type: EndConversation::ACTION_TYPE,
        },
    )?;
    let state = if said {
        state.with_line_at(now, gap_s)
    } else {
        state
    };
    let how = Closing::Farewell {
        by: exchange.speaker,
    };
    let place = world
        .read()
        .process(id)
        .and_then(Process::place)
        .unwrap_or(exchange.place);
    let ending = ended(&world.read(), &state, place, how);
    let parted = state.parted(how, now, gap_s);
    world.set_process_state::<Conversation>(id, codec::encode(&parted))?;
    world.reschedule_process::<Conversation>(id, Some(wake_at(&parted)))?;
    Ok(ending)
}

/// The Process has reached its expected end: the silence passed the gap, the conversation reached
/// `closes_at`, or a parted pair's gap has passed.
///
/// The kernel wakes a process only at its current expected end, and every line moves that end
/// (`reschedule_process`), so a wake that arrives is a wake with no newer line.
pub(crate) fn wake(
    world: &mut WorldView<'_, ConversationSystem>,
    process: &Process,
) -> Result<Vec<Emission>, KernelError> {
    let missing = || KernelError::ProcessNotRunning {
        process: process.id(),
    };
    let state = process::state_of(process).ok_or_else(missing)?;
    let place = process.place().ok_or_else(missing)?;
    let now = world.at();
    match state.phase() {
        // The end was stated when they parted; by now neither history holds a line from the other
        // within the gap, so the next line begins a new conversation under the one start rule.
        Phase::Parted { .. } => {
            world.end_process::<Conversation>(process.id())?;
            Ok(Vec::new())
        }
        Phase::Talking if state.closes_at().is_some_and(|closes| now >= closes) => {
            let ending = ended(&world.read(), &state, place, Closing::Length);
            if state.parts_after_length() {
                let parted = state.parted(Closing::Length, now, state.gap_s());
                world.set_process_state::<Conversation>(process.id(), codec::encode(&parted))?;
                world.reschedule_process::<Conversation>(process.id(), Some(wake_at(&parted)))?;
            } else {
                world.end_process::<Conversation>(process.id())?;
            }
            Ok(vec![ending])
        }
        Phase::Talking => {
            let ending = ended(&world.read(), &state, place, Closing::Silence);
            world.end_process::<Conversation>(process.id())?;
            Ok(vec![ending])
        }
    }
}

/// `conversation-ended` for the conversation `state` describes, ended `how`, stated where it began,
/// for the audience the world's list gives the pair there (participants unless it says otherwise).
fn ended(
    world: &WorldRead<'_>,
    state: &ConversationState,
    place: PlaceId,
    how: Closing,
) -> Emission {
    let (speaker, listener) = (state.speaker().entity_id(), state.listener().entity_id());
    let audience = interactions::consequence::<ConversationSystem>(
        world,
        Some(place),
        &ConversationEnded::EVENT_TYPE,
        &pair(speaker, listener),
        owner_default(&ConversationEnded::EVENT_TYPE, place),
    )
    .visibility;
    Emission::new::<ConversationEnded>(codec::encode(&ConversationEnded::of(state, how)), audience)
        .about(vec![speaker, listener])
        .with_participants(vec![speaker, listener])
        .at_place(place)
}

/// Whether these two are already in a conversation, from what either of them remembers hearing.
///
/// Both directions, because a reply is part of the same conversation: Alice's history records what Bob
/// said to her and Bob's records what she said to him, so asking only one would make every reply start a
/// second conversation. Checked against the world's clock and the gap this world's section gives the
/// pair here ([`CONVERSATION_GAP`](crate::CONVERSATION_GAP) when it configures none).
fn continues_a_conversation(
    world: &WorldRead<'_>,
    speaker: PersonId,
    listener: PersonId,
    now: WorldTime,
    gap: SimDuration,
) -> bool {
    [(listener, speaker), (speaker, listener)]
        .into_iter()
        .any(|(holder, other)| {
            world
                .component::<ConversationHistory>(holder.entity_id())
                .and_then(|history| history.last_heard_from(other))
                .is_some_and(|heard| {
                    now.duration_since(heard.at())
                        .is_some_and(|elapsed| elapsed <= gap)
                })
        })
}
