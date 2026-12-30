//! How a conversation closes, and when a parted pair may talk again (`pr-conversation-closings.md`
//! D-CC-2, D-CC-3, D-CC-4, D-CC-6; `docs/decisions/ARC-390.md`).
//!
//! ```text
//! silence    the pair is silent for longer than the gap            the Process ends
//! farewell   one of them takes leave, end-conversation              the pair is parted
//! length     the conversation reaches closes_at (a world's          the pair is parted where the world
//!            longest_minutes; none by default)                      sets part_after_length, else ends
//! departed   one of them is in another place (MC-1)                the pair is parted
//! parted     a talk between the two is refused conversation-closed  until the gap has passed; then the
//!                                                                   Process ends with no fact
//! ```
//!
//! Since CC-d (`ARC-393`) every rule above is anchored on a line's *end*: silence is counted from it,
//! a farewell with words, or a wordless one taken mid-line, takes effect at the end of the leaver's
//! line, and the length closing waits for a line of this conversation still being said — once.
//!
//! Real conversations end through a closing section, not by simply stopping (Schegloff & Sacks
//! 1973): the farewell is that terminal exchange, and silence stays a valid end because most real
//! conversations end without a "bye" (Whittaker et al. 1994). The length closing is an
//! anti-degeneracy backstop, never a model of how long people talk.
//!
//! The parted check is [`parted`], and it is asked from `talk_terms`, the one function `validate` and
//! `offers` share, so a dispatch and an affordance cannot disagree about it.

use mineworld_contracts::{
    Action, EntityId, Event, EventId, PersonId, PlaceId, ProcessId, Rejection, RejectionCode,
    SimDuration, WorldTime,
};
use mineworld_kernel::{
    Emission, KernelError, Process, ProcessStart, SystemIdentity, WorldRead, WorldView,
};
use mineworld_sdk::interactions;
use mineworld_sleep_facts::Asleep;

use crate::action::EndConversation;
use crate::codec;
use crate::component::{ConversationHistory, Speaking};
use crate::event::{Closing, ConversationEnded, Unanswered};
use crate::floor;
use crate::interactions::{ConversationParameters, owner_default};
use crate::process::{self, Conversation, ConversationState, Phase, ends_after};
use crate::system::{ConversationSystem, Exchange, pair};

/// This pack's reason for refusing a line between a parted pair (D-CC-6). A `System` code, so no
/// contract changes; a client that does not recognize it shows its readable form, "conversation
/// closed".
pub(crate) const CONVERSATION_CLOSED: RejectionCode =
    RejectionCode::from_static("conversation-closed");

/// The next instant the Process must be woken.
///
/// ```text
/// talking   the earliest of: the floor clearing at the latest line's end; a pending farewell;
///           the silence passing the gap after that end; closes_at — deferred to the line's end
///           while a line of this conversation is still being said (once: the floor then clears)
/// parted    the floor clearing, if a line is still being said; otherwise the gap passing since
///           the closing
/// ```
pub(crate) fn wake_at(state: &ConversationState) -> WorldTime {
    let line_end = state.floor().map(|_| state.last_line_at());
    match state.phase() {
        Phase::Talking => {
            let silent = ends_after(state.last_line_at(), state.gap());
            let closes = state
                .closes_at()
                .map(|closes| line_end.map_or(closes, |end| closes.max(end)));
            [
                line_end,
                state.pending_leave().map(|leave| leave.at),
                closes,
            ]
            .into_iter()
            .flatten()
            .fold(silent, WorldTime::min)
        }
        Phase::Parted { since, .. } => line_end.unwrap_or_else(|| ends_after(since, state.gap())),
    }
}

/// When a parted pair may talk again: the instant the Process ends, which states no fact. The gap passing
/// since the closing, or the end of a line still being said then, if that is later ([`wake`] clears the
/// floor before it ends the Process). [`None`] while they are talking: that closing is a fact.
pub(crate) fn parting_lifts_at(state: &ConversationState) -> Option<WorldTime> {
    let Phase::Parted { since, .. } = state.phase() else {
        return None;
    };
    let gap_passed = ends_after(since, state.gap());
    Some(
        state
            .floor()
            .map_or(gap_passed, |_| gap_passed.max(state.last_line_at())),
    )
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
///
/// The line ends at `until` (`ARC-393`): it is the conversation's `last_line_at`, the speaker holds
/// the floor until then, and the silence is measured from it.
pub(crate) fn keep_or_begin(
    world: &mut WorldView<'_, ConversationSystem>,
    exchange: &Exchange,
    parameters: &ConversationParameters,
    until: WorldTime,
) -> Result<(Option<Emission>, bool), KernelError> {
    let now = world.at();
    let gap = SimDuration::from_seconds(i64::from(parameters.gap));
    let (speaker, listener) = (exchange.speaker.entity_id(), exchange.listener.entity_id());
    let continues =
        continues_a_conversation(&world.read(), exchange.speaker, exchange.listener, now, gap);
    let addressee_asleep = asleep(&world.read(), exchange.listener);
    let mut closed = None;
    if let Some((id, state)) = process::between(&world.read(), speaker, listener) {
        if continues {
            let kept = state.with_line(exchange.speaker, until, parameters.gap, addressee_asleep);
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
            None,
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
        until,
        parameters.gap,
        closes_at,
        parameters.part_after_length,
        addressee_asleep,
    );
    world.start_process(
        ProcessStart::<Conversation>::new(codec::encode(&state))
            .with_participants(exchange.both())
            .at_place(exchange.place)
            .ending_at(wake_at(&state)),
    )?;
    Ok((closed, true))
}

/// `exchange.speaker` takes leave of `exchange.listener`, for `gap_s`, the gap the list gives them
/// where the farewell is taken. Returns the end fact when the farewell takes effect now; the line's
/// own `spoke`, if any, is the caller's, stated before it.
///
/// ```text
/// with a last line ending at `line_until`   the line is the conversation's latest; the farewell is
///                                           pending until it ends
/// without words, the leaver mid-line        pending until the leaver's own line ends (R6)
/// without words, otherwise                  conversation-ended { farewell { by } } now, and parted
/// ```
///
/// A pending farewell is Process state (`leaving`), never a deferred fact, so a conversation that has
/// already ended or parted by then states nothing at its instant (N-r2-6).
pub(crate) fn take_leave(
    world: &mut WorldView<'_, ConversationSystem>,
    exchange: &Exchange,
    gap_s: u32,
    line_until: Option<WorldTime>,
) -> Result<Option<Emission>, KernelError> {
    let now = world.at();
    let (speaker, listener) = (exchange.speaker.entity_id(), exchange.listener.entity_id());
    // `validate` refused a farewell with no running, unparted conversation; dispatch validates first.
    let (id, state) = talking(&world.read(), speaker, listener).ok_or(
        KernelError::ActionNotResolvedBySystem {
            system: ConversationSystem::ID,
            action_type: EndConversation::ACTION_TYPE,
        },
    )?;
    let (state, effective) = match line_until {
        Some(until) => {
            let addressee_asleep = asleep(&world.read(), exchange.listener);
            let said = state.with_line(exchange.speaker, until, gap_s, addressee_asleep);
            (said, until)
        }
        None => (state, floor::leaves_at(&world.read(), speaker, now)),
    };
    if effective > now {
        let pending = state.leaving(exchange.speaker, effective, gap_s);
        world.set_process_state::<Conversation>(id, codec::encode(&pending))?;
        world.reschedule_process::<Conversation>(id, Some(wake_at(&pending)))?;
        return Ok(None);
    }
    let place = world
        .read()
        .process(id)
        .and_then(Process::place)
        .unwrap_or(exchange.place);
    let how = Closing::Farewell {
        by: exchange.speaker,
    };
    let ending = ended(&world.read(), &state, place, how, None);
    let parted = state.parted(how, now, gap_s);
    world.set_process_state::<Conversation>(id, codec::encode(&parted))?;
    world.reschedule_process::<Conversation>(id, Some(wake_at(&parted)))?;
    Ok(Some(ending))
}

/// The Process has reached its expected end ([`wake_at`]): a line's end, a pending farewell, the
/// silence passing the gap, `closes_at`, or a parted pair's gap passing. Everything due at this
/// instant is handled in one wake, in this order:
///
/// ```text
/// 1  the latest line has ended          its speaker's Speaking is removed: the floor is free
/// 2  parted                             the Process ends with no fact once the gap has passed
/// 3  a farewell pending until now       conversation-ended { farewell { by } }, parted from now
/// 4  closes_at reached, floor free      conversation-ended { length }; parted or ended
/// 5  the silence passed the gap         conversation-ended { silence }, and who was left unanswered
/// otherwise                             the Process sleeps until its next instant
/// ```
///
/// The kernel wakes a process only at its current expected end, and every line moves that end
/// (`reschedule_process`), so a wake that arrives is a wake with no newer line. A wake left behind by
/// a Process that has ended is ignored by the kernel, which is why a pending farewell needs no guard.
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
    let state = floor_freed(world, state)?;
    let keep = |world: &mut WorldView<'_, ConversationSystem>, state: &ConversationState| {
        world.set_process_state::<Conversation>(process.id(), codec::encode(state))?;
        world.reschedule_process::<Conversation>(process.id(), Some(wake_at(state)))
    };
    match state.phase() {
        // The end was stated when they parted; by now neither history holds a line from the other
        // within the gap, so the next line begins a new conversation under the one start rule.
        Phase::Parted { since, .. } => {
            if state.floor().is_none() && now >= ends_after(since, state.gap()) {
                world.end_process::<Conversation>(process.id())?;
            } else {
                keep(world, &state)?;
            }
            Ok(Vec::new())
        }
        Phase::Talking => {
            if let Some(leave) = state.pending_leave().filter(|leave| now >= leave.at) {
                let how = Closing::Farewell { by: leave.by };
                let ending = ended(&world.read(), &state, place, how, None);
                keep(world, &state.parted(how, now, state.gap_s()))?;
                return Ok(vec![ending]);
            }
            let closes = state.closes_at().is_some_and(|closes| now >= closes);
            if closes && state.floor().is_none() {
                let ending = ended(&world.read(), &state, place, Closing::Length, None);
                if state.parts_after_length() {
                    keep(world, &state.parted(Closing::Length, now, state.gap_s()))?;
                } else {
                    world.end_process::<Conversation>(process.id())?;
                }
                return Ok(vec![ending]);
            }
            if now >= ends_after(state.last_line_at(), state.gap()) {
                let read = world.read();
                let unanswered = state.unanswered(|person| asleep(&read, person));
                let ending = ended(&read, &state, place, Closing::Silence, unanswered);
                world.end_process::<Conversation>(process.id())?;
                return Ok(vec![ending]);
            }
            keep(world, &state)?;
            Ok(Vec::new())
        }
    }
}

/// The latest line of the pair's conversation is the fact `line`: what [`Unanswered`] names.
pub(crate) fn stated(
    world: &mut WorldView<'_, ConversationSystem>,
    speaker: EntityId,
    listener: EntityId,
    line: EventId,
) -> Result<(), KernelError> {
    let Some((id, state)) = process::between(&world.read(), speaker, listener) else {
        return Ok(());
    };
    world.set_process_state::<Conversation>(id, codec::encode(&state.stated_as(line)))
}

/// `person` is now in `place`: every conversation they were talking in elsewhere is over, and the pair
/// parted for its gap (D-MC1-2). A farewell still pending in it is what ends it: leave was taken. A
/// conversation already parted, or in the place they are in, is left alone, so talking to somebody else in
/// the same place ends nothing.
pub(crate) fn departed(
    world: &mut WorldView<'_, ConversationSystem>,
    person: PersonId,
    place: PlaceId,
) -> Result<Vec<Emission>, KernelError> {
    let now = world.at();
    let left: Vec<_> = world
        .read()
        .processes()
        .filter_map(|process| {
            let state = process::state_of(process)?;
            let theirs = [state.speaker(), state.listener()].contains(&person);
            let was_at = process.place().filter(|was_at| *was_at != place)?;
            (theirs && state.phase() == Phase::Talking).then_some((process.id(), was_at, state))
        })
        .collect();
    let mut endings = Vec::new();
    for (id, was_at, state) in left {
        // The walk may arrive in the second the latest line ends, before this Process's own wake.
        let state = floor_freed(world, state)?;
        let how = state.pending_leave().map_or_else(
            || Closing::Departed {
                by: person,
                walked_out: state.walks_out(person, now),
            },
            |leave| Closing::Farewell { by: leave.by },
        );
        endings.push(ended(&world.read(), &state, was_at, how, None));
        let parted = state.parted(how, now, state.gap_s());
        world.set_process_state::<Conversation>(id, codec::encode(&parted))?;
        world.reschedule_process::<Conversation>(id, Some(wake_at(&parted)))?;
    }
    Ok(endings)
}

/// Whether `person` is asleep now: `sleep`'s state, read and never written here. Nobody is in a world
/// without `sleep`.
fn asleep(world: &WorldRead<'_>, person: PersonId) -> bool {
    world.has_component::<Asleep>(person.entity_id())
}

/// `state` with the floor free if its latest line has ended by now: the speaker's [`Speaking`] goes too.
fn floor_freed(
    world: &mut WorldView<'_, ConversationSystem>,
    state: ConversationState,
) -> Result<ConversationState, KernelError> {
    match state.floor() {
        Some(by) if world.at() >= state.last_line_at() => {
            clear_floor(world, by, state.other(by))?;
            Ok(state.floor_cleared())
        }
        _ => Ok(state),
    }
}

/// Removes `by`'s [`Speaking`] for their line to `to`, whose end has come. A record for a line to
/// somebody else is another conversation's to clear, and is left alone.
fn clear_floor(
    world: &mut WorldView<'_, ConversationSystem>,
    by: PersonId,
    to: PersonId,
) -> Result<(), KernelError> {
    let now = world.at();
    let ours = floor::speaking(&world.read(), by.entity_id())
        .is_some_and(|line| line.listener() == to && line.until() <= now);
    if ours {
        world.remove::<Speaking>(by.entity_id())?;
    }
    Ok(())
}

/// `conversation-ended` for the conversation `state` describes, ended `how`, stated where it began,
/// for the audience the world's list gives the pair there (participants unless it says otherwise).
fn ended(
    world: &WorldRead<'_>,
    state: &ConversationState,
    place: PlaceId,
    how: Closing,
    unanswered: Option<Unanswered>,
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
    Emission::new::<ConversationEnded>(
        codec::encode(&ConversationEnded::of(state, how, unanswered)),
        audience,
    )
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
                // Silence is measured from the line's end, and is never negative (N2).
                .is_some_and(|heard| {
                    now.seconds().saturating_sub(heard.until().seconds()) <= gap.seconds()
                })
        })
}
