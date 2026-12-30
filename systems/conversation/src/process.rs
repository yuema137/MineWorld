//! A conversation as a whole: a Process this pack starts with a pair's first line, keeps alive with
//! every later line, and ends when the pair has been silent for longer than the gap, when one of them
//! takes leave, or when it has run the length a world allows
//! (`.structured-coding/plans/action-duration/overall.md` D-AD-1; `pr-conversation-closings.md`;
//! `pr-cc-d-speaking-time.md`).
//!
//! ```text
//! first line after a silence   start     conversation-started, the speaker holds the floor until the
//!                                        line's end; wake at the earliest of that end, end + gap + 1 s
//!                                        and closes_at (a world's longest_minutes; none by default)
//! every later line             keep      lines + 1, last line = its end, the floor, the wake moved
//! wake at a line's end         clear     the speaker's `Speaking` is removed: the floor is free
//! wake, silence passed         end       conversation-ended { how: silence }, with `unanswered` if the
//!                                        one spoken to, awake, never said a word (MC-1)
//! wake at closes_at            end       conversation-ended { how: length }, and the pair is parted
//!                              or part   if the world sets part_after_length. A line of this
//!                                        conversation still being said defers it, once, to its end
//! end-conversation             part      spoke (if words), then conversation-ended { farewell { by } }
//!                              or leave  at the end of the leaver's own line: `leaving` is pending
//! wake at a pending leave      part      conversation-ended { farewell { by } }
//! wake while parted            end       no fact: the end was already stated
//! one of them in another place part      conversation-ended { departed { by, walked_out } }, or the
//!                                        farewell that was pending (MC-1)
//! a line the start rule says   end, then conversation-ended { how: begun-anew } at that line, then
//!   begins anew                start     conversation-started (a listener who keeps nothing)
//! ```
//!
//! Whether a line begins or continues a conversation is still decided by the rule this pack has
//! stated since PR 05a (`continues_a_conversation` in `closing.rs`); the Process only records the
//! extent of what that rule calls one conversation. The closing rules are in `closing.rs`.
//!
//! The silence wake is the first instant at which the silence is *longer* than the gap, so a line said
//! exactly `gap` seconds after the last one ended still continues the conversation. The kernel refuses
//! a request at or after an instant at which a wake is still due, so a line at that first
//! longer-than-the-gap instant always comes after the wake has ended the old conversation, and starts
//! a new one; a line at `closes_at` always comes after the length closing; and a line at exactly a
//! line's end comes after the floor has cleared.
//!
//! A line takes speaking time (`ARC-393`, reversing `ARC-67` item 2's "lines stay instants"): the
//! Process records the extent of the conversation from its first line's start to its last line's end.

use mineworld_contracts::{EntityId, EventId, PersonId, ProcessTypeId, SimDuration, WorldTime};
use mineworld_kernel::{Process, ProcessKind, WorldRead};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::event::{Closing, Unanswered};
use crate::system::ConversationSystem;

/// The kind of process a conversation is, owned — as a type — by [`ConversationSystem`], so no other
/// system can start, keep or end one (`INV-7`).
pub struct Conversation;

impl ProcessKind for Conversation {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("conversation");
    type Owner = ConversationSystem;
}

/// Where a conversation is: still talking, or closed and the pair parted until the gap has passed
/// (D-CC-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    /// Lines keep it going.
    Talking,
    /// Closed `how` at `since`; a line between the two is refused `conversation-closed` until the
    /// gap has passed.
    Parted {
        /// How it closed: a farewell, or a length closing where the world parts the pair.
        how: Closing,
        /// When.
        since: WorldTime,
    },
}
/// A farewell taken while the leaver's own line is still being said: it takes effect at that line's
/// end (`pr-cc-d-speaking-time.md` §4.3, R6). Process state, never a deferred fact, so a conversation
/// that has already ended — or parted — by then makes it a no-op (N-r2-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Leaving {
    /// Who takes leave.
    pub by: PersonId,
    /// When it takes effect.
    pub at: WorldTime,
}

/// This pack's state for one running conversation: who began it, the lines said in it so far, and
/// what its closing was fixed at when it began.
///
/// `closes_at`, `parts_after_length` and the gap are stored, never recomputed from configuration, so a
/// restart and a configuration read agree and a later line elsewhere does not move them (D-CC-4).
///
/// Since CC-d a line has an end: `last_line_at` is the latest line's end, `floor` names whose line of
/// this conversation is still being said (its `Speaking` is cleared at `last_line_at`), and `leaving`
/// is a farewell pending until the leaver's own line ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationState {
    speaker: PersonId,
    listener: PersonId,
    first_line_at: WorldTime,
    last_line_at: WorldTime,
    lines: u32,
    /// The gap the list gave the pair where the latest line was said (or the farewell was taken).
    gap_s: u32,
    /// When the world closes it by length; [`None`] where the world sets no `longest_minutes`.
    closes_at: Option<WorldTime>,
    /// Whether a length closing parts the pair (`part_after_length`).
    parts_after_length: bool,
    phase: Phase,
    /// Who is saying the latest line of this conversation, until `last_line_at`.
    floor: Option<PersonId>,
    /// A farewell pending until the leaver's own line ends.
    leaving: Option<Leaving>,
    /// Who said the latest line.
    last_by: PersonId,
    /// The latest line's `spoke`; [`None`] only while the line that states it is being resolved.
    last_line: Option<EventId>,
    /// Whether the other was asleep when the latest line was said, before it woke them.
    addressee_asleep: bool,
    /// Whether each of the two has said a line in it.
    both_spoke: bool,
}

impl ConversationState {
    /// A conversation `speaker` began with one line to `listener` from `at` until `until`, where the
    /// gap is `gap_s` seconds, the world closes it at `closes_at` if at all, and a length closing
    /// parts the pair if `parts_after_length`. The speaker holds the floor until `until`, and the listener
    /// is `addressee_asleep`.
    #[allow(
        clippy::too_many_arguments,
        reason = "what a conversation begins with, each once"
    )]
    pub const fn begun(
        speaker: PersonId,
        listener: PersonId,
        at: WorldTime,
        until: WorldTime,
        gap_s: u32,
        closes_at: Option<WorldTime>,
        parts_after_length: bool,
        addressee_asleep: bool,
    ) -> Self {
        Self {
            speaker,
            listener,
            first_line_at: at,
            last_line_at: until,
            lines: 1,
            gap_s,
            closes_at,
            parts_after_length,
            phase: Phase::Talking,
            floor: Some(speaker),
            leaving: None,
            last_by: speaker,
            last_line: None,
            addressee_asleep,
            both_spoke: false,
        }
    }

    /// The same conversation with one more line, said by `by` (either of the two) and ending at
    /// `until`, where the gap is `gap_s` seconds. `by` holds the floor until `until`, and the other is
    /// `addressee_asleep`.
    #[must_use]
    pub fn with_line(
        self,
        by: PersonId,
        until: WorldTime,
        gap_s: u32,
        addressee_asleep: bool,
    ) -> Self {
        Self {
            last_by: by,
            last_line: None,
            addressee_asleep,
            both_spoke: self.both_spoke || by != self.last_by,
            last_line_at: until,
            lines: self.lines.saturating_add(1),
            gap_s,
            floor: Some(by),
            ..self
        }
    }

    /// The same conversation, whose latest line is the fact `line`.
    #[must_use]
    pub(crate) const fn stated_as(self, line: EventId) -> Self {
        Self {
            last_line: Some(line),
            ..self
        }
    }

    /// Who was spoken to last and has said nothing in all of it: spoken to by the other, and awake then.
    fn silent(&self) -> Option<PersonId> {
        let addressee = self.other(self.last_by);
        (!self.both_spoke && !self.addressee_asleep).then_some(addressee)
    }

    /// Who is left without an answer if the silence ends it now, where `asleep` says who is asleep now.
    pub(crate) fn unanswered(&self, asleep: impl Fn(PersonId) -> bool) -> Option<Unanswered> {
        let addressee = self.silent().filter(|person| !asleep(*person))?;
        Some(Unanswered {
            speaker: self.last_by,
            addressee,
            line: self.last_line?,
        })
    }

    /// Whether `by`, who leaves at `now`, walks out on the other: during a line said to them, which they
    /// heard awake, or without having said a word to somebody who had spoken to them.
    pub(crate) fn walks_out(&self, by: PersonId, now: WorldTime) -> bool {
        let spoken_to = self.last_by != by && !self.addressee_asleep;
        spoken_to && (now < self.last_line_at || self.silent() == Some(by))
    }

    /// The same conversation, closed `how` at `since` and the pair parted, for the gap `gap_s`. A
    /// pending farewell is spent: the conversation has ended.
    #[must_use]
    pub const fn parted(self, how: Closing, since: WorldTime, gap_s: u32) -> Self {
        Self {
            gap_s,
            phase: Phase::Parted { how, since },
            leaving: None,
            ..self
        }
    }

    /// The same conversation with `by`'s farewell pending until `at`; of two, the earlier stands.
    #[must_use]
    pub fn leaving(self, by: PersonId, at: WorldTime, gap_s: u32) -> Self {
        let leaving = match self.leaving {
            Some(earlier) if earlier.at <= at => earlier,
            _ => Leaving { by, at },
        };
        Self {
            gap_s,
            leaving: Some(leaving),
            ..self
        }
    }

    /// The same conversation with the floor free: its latest line has been said.
    #[must_use]
    pub const fn floor_cleared(self) -> Self {
        Self {
            floor: None,
            ..self
        }
    }

    /// Who is still saying this conversation's latest line, until [`Self::last_line_at`].
    pub const fn floor(&self) -> Option<PersonId> {
        self.floor
    }

    /// A farewell pending until the leaver's own line ends.
    pub const fn pending_leave(&self) -> Option<Leaving> {
        self.leaving
    }

    /// The other party of the two, to `person`.
    pub(crate) fn other(&self, person: PersonId) -> PersonId {
        if person == self.speaker {
            self.listener
        } else {
            self.speaker
        }
    }

    /// Who spoke first.
    pub const fn speaker(&self) -> PersonId {
        self.speaker
    }

    /// Who was spoken to first.
    pub const fn listener(&self) -> PersonId {
        self.listener
    }

    /// When its first line began.
    pub const fn first_line_at(&self) -> WorldTime {
        self.first_line_at
    }

    /// When its latest line ended (CC-d: a line's start plus its speaking time).
    pub const fn last_line_at(&self) -> WorldTime {
        self.last_line_at
    }

    /// How many lines have been said in it, both directions together.
    pub const fn lines(&self) -> u32 {
        self.lines
    }

    /// The gap that governs its silence, or its parting.
    pub fn gap(&self) -> SimDuration {
        SimDuration::from_seconds(i64::from(self.gap_s))
    }

    /// The same gap, in the section's unit.
    pub(crate) const fn gap_s(&self) -> u32 {
        self.gap_s
    }

    /// When the world closes it by length, if it does.
    pub const fn closes_at(&self) -> Option<WorldTime> {
        self.closes_at
    }

    /// Whether a length closing parts the pair.
    pub const fn parts_after_length(&self) -> bool {
        self.parts_after_length
    }

    /// Still talking, or parted.
    pub const fn phase(&self) -> Phase {
        self.phase
    }
}

/// The instant a conversation whose latest line was at `last_line_at` ends if nobody speaks again:
/// the first instant at which the silence is longer than `gap`.
pub(crate) const fn ends_after(last_line_at: WorldTime, gap: SimDuration) -> WorldTime {
    WorldTime::from_seconds(last_line_at.seconds() + gap.seconds() + 1)
}

/// The conversation `a` and `b` are in now, whichever of them began it, with its state.
pub(crate) fn between(
    world: &WorldRead<'_>,
    a: EntityId,
    b: EntityId,
) -> Option<(mineworld_contracts::ProcessId, ConversationState)> {
    world.processes().find_map(|process| {
        let state = state_of(process)?;
        let pair = [state.speaker.entity_id(), state.listener.entity_id()];
        (pair == [a, b] || pair == [b, a]).then_some((process.id(), state))
    })
}

/// This pack's state for that process, if it is a conversation.
pub(crate) fn state_of(process: &Process) -> Option<ConversationState> {
    codec::state(process.state_for::<Conversation>().ok()?)
}
