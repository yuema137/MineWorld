//! A conversation as a whole: a Process this pack starts with a pair's first line, keeps alive with
//! every later line, and ends when the pair has been silent for longer than the gap
//! (`.structured-coding/plans/action-duration/overall.md` D-AD-1).
//!
//! ```text
//! first line after a silence   start     conversation-started, wake at line + gap + 1 s
//! every later line             keep      lines + 1, last line = now, wake moved to line + gap + 1 s
//! wake with no newer line      end       conversation-ended { first_line_at, last_line_at, lines }
//! a line the start rule says   end, then conversation-ended at that line, then conversation-started
//!   begins anew                start     (a listener who keeps nothing: `remember: off`)
//! ```
//!
//! Whether a line begins or continues a conversation is still decided by the rule this pack has
//! stated since PR 05a (`continues_a_conversation` in `system.rs`); the Process only records the
//! extent of what that rule calls one conversation.
//!
//! The wake is the first instant at which the silence is *longer* than the gap, so a line said exactly
//! `gap` seconds after the last one still continues the conversation — the rule this pack has stated
//! since PR 05a. The kernel refuses a request at or after an instant at which a wake is still due, so
//! a line at that first longer-than-the-gap instant always comes after the wake has ended the old
//! conversation, and starts a new one.
//!
//! Individual lines stay instants (`ARC-67` item 2): the Process records the extent of the
//! conversation, from its first line to its last, and nothing about how long any line took to say.

use mineworld_contracts::{EntityId, PersonId, ProcessTypeId, SimDuration, WorldTime};
use mineworld_kernel::{Process, ProcessKind, WorldRead};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::system::ConversationSystem;

/// The kind of process a conversation is, owned — as a type — by [`ConversationSystem`], so no other
/// system can start, keep or end one (`INV-7`).
pub struct Conversation;

impl ProcessKind for Conversation {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("conversation");
    type Owner = ConversationSystem;
}

/// This pack's state for one running conversation: who began it, and the lines said in it so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationState {
    speaker: PersonId,
    listener: PersonId,
    first_line_at: WorldTime,
    last_line_at: WorldTime,
    lines: u32,
}

impl ConversationState {
    /// A conversation `speaker` began with one line to `listener` at `at`.
    pub const fn begun(speaker: PersonId, listener: PersonId, at: WorldTime) -> Self {
        Self {
            speaker,
            listener,
            first_line_at: at,
            last_line_at: at,
            lines: 1,
        }
    }

    /// The same conversation with one more line, said at `at`, by either of the two.
    #[must_use]
    pub const fn with_line_at(self, at: WorldTime) -> Self {
        Self {
            last_line_at: at,
            lines: self.lines.saturating_add(1),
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
