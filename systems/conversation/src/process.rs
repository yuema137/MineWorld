//! A conversation as a whole: a Process this pack starts with a pair's first line, keeps alive with
//! every later line, and ends when the pair has been silent for longer than the gap, when one of them
//! takes leave, or when it has run the length a world allows
//! (`.structured-coding/plans/action-duration/overall.md` D-AD-1; `pr-conversation-closings.md`).
//!
//! ```text
//! first line after a silence   start     conversation-started, wake at the earlier of line + gap + 1 s
//!                                        and closes_at (a world's longest_minutes; none by default)
//! every later line             keep      lines + 1, last line = now, wake moved likewise
//! wake, silence passed         end       conversation-ended { how: silence }
//! wake at closes_at            end       conversation-ended { how: length }, and the pair is parted
//!                              or part   if the world sets part_after_length
//! end-conversation             part      spoke (if words), conversation-ended { how: farewell { by } }
//! wake while parted            end       no fact: the end was already stated
//! a line the start rule says   end, then conversation-ended { how: begun-anew } at that line, then
//!   begins anew                start     conversation-started (a listener who keeps nothing)
//! ```
//!
//! Whether a line begins or continues a conversation is still decided by the rule this pack has
//! stated since PR 05a (`continues_a_conversation` in `closing.rs`); the Process only records the
//! extent of what that rule calls one conversation. The closing rules are in [`crate::closing`].
//!
//! The silence wake is the first instant at which the silence is *longer* than the gap, so a line said
//! exactly `gap` seconds after the last one still continues the conversation — the rule this pack has
//! stated since PR 05a. The kernel refuses a request at or after an instant at which a wake is still
//! due, so a line at that first longer-than-the-gap instant always comes after the wake has ended the
//! old conversation, and starts a new one; and a line at `closes_at` always comes after the length
//! closing.
//!
//! Individual lines stay instants (`ARC-67` item 2): the Process records the extent of the
//! conversation, from its first line to its last, and nothing about how long any line took to say.

use mineworld_contracts::{EntityId, PersonId, ProcessTypeId, SimDuration, WorldTime};
use mineworld_kernel::{Process, ProcessKind, WorldRead};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::event::Closing;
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

/// This pack's state for one running conversation: who began it, the lines said in it so far, and
/// what its closing was fixed at when it began.
///
/// `closes_at`, `parts_after_length` and the gap are stored, never recomputed from configuration, so a
/// restart and a configuration read agree and a later line elsewhere does not move them (D-CC-4).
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
}

impl ConversationState {
    /// A conversation `speaker` began with one line to `listener` at `at`, where the gap is `gap_s`
    /// seconds, the world closes it at `closes_at` if at all, and a length closing parts the pair if
    /// `parts_after_length`.
    pub const fn begun(
        speaker: PersonId,
        listener: PersonId,
        at: WorldTime,
        gap_s: u32,
        closes_at: Option<WorldTime>,
        parts_after_length: bool,
    ) -> Self {
        Self {
            speaker,
            listener,
            first_line_at: at,
            last_line_at: at,
            lines: 1,
            gap_s,
            closes_at,
            parts_after_length,
            phase: Phase::Talking,
        }
    }

    /// The same conversation with one more line, said at `at` by either of the two, where the gap is
    /// `gap_s` seconds.
    #[must_use]
    pub const fn with_line_at(self, at: WorldTime, gap_s: u32) -> Self {
        Self {
            last_line_at: at,
            lines: self.lines.saturating_add(1),
            gap_s,
            ..self
        }
    }

    /// The same conversation, closed `how` at `since` and the pair parted, for the gap `gap_s`.
    #[must_use]
    pub const fn parted(self, how: Closing, since: WorldTime, gap_s: u32) -> Self {
        Self {
            gap_s,
            phase: Phase::Parted { how, since },
            ..self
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

    /// When its first line was said.
    pub const fn first_line_at(&self) -> WorldTime {
        self.first_line_at
    }

    /// When its latest line was said.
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
