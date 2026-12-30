//! The facts this pack records.
//!
//! Three of them. Two because two different things happen when somebody speaks: an exchange, which
//! happens every time, and the beginning of a conversation, which does not. The third is the end of a
//! conversation, stated with how it ended ([`Closing`]; the rules are `closing.rs`). A single fact carrying a
//! `started: bool` would make every reader re-derive the distinction, and a client that wanted to show
//! "Alice has started talking to you" would have to know the rule.

use mineworld_contracts::{
    Event, EventId, EventSchemaVersion, EventTypeId, PersonId, SystemId, WorldTime,
};
use mineworld_kernel::SystemIdentity;
use serde::{Deserialize, Serialize};

use crate::process::ConversationState;
use crate::system::ConversationSystem;
use crate::utterance::Utterance;

/// Two people have begun talking.
///
/// Emitted when an exchange follows a silence between these two longer than
/// [`CONVERSATION_GAP`](crate::CONVERSATION_GAP) — not on every `talk`. It carries no utterance: what
/// was said is the [`Spoke`] fact that accompanies this one, and duplicating it here would put the same
/// words in the log twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationStarted {
    speaker: PersonId,
    listener: PersonId,
}

impl Event for ConversationStarted {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("conversation-started");
    const OWNER: SystemId = ConversationSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl ConversationStarted {
    /// States that `speaker` has begun talking to `listener`.
    pub const fn new(speaker: PersonId, listener: PersonId) -> Self {
        Self { speaker, listener }
    }

    /// Who spoke first.
    pub const fn speaker(&self) -> PersonId {
        self.speaker
    }

    /// Who was spoken to.
    pub const fn listener(&self) -> PersonId {
        self.listener
    }
}

/// How a conversation ended (`pr-conversation-closings.md` D-CC-3).
///
/// ```text
/// silence     the pair fell silent for longer than the gap                caused by the Process
/// farewell    one of them took leave, `end-conversation`                   caused by the action
/// length      it ran the `longest_minutes` a world allows, a backstop      caused by the Process
/// departed    one of them went to another place (MC-1)                      caused by the arrival
/// begun-anew  a line the start rule begins anew (`remember: off`)          caused by the action
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Closing {
    /// The silence passed the gap. The only end a schema-1 fact could state, so it is what one
    /// without `how` decodes as.
    #[default]
    Silence,
    /// `by` took leave of the other: the terminal exchange (Schegloff & Sacks 1973).
    Farewell {
        /// Who took leave.
        by: PersonId,
    },
    /// The world closed it at its `longest_minutes`: an anti-degeneracy backstop, not a model of how
    /// long people talk.
    Length,
    /// `by` left the place while the two were talking (`pr-mc1-conversation-world.md` D-MC1-2).
    Departed {
        /// Who left.
        by: PersonId,
        /// Whether they left while the other was speaking to them, or without having said one word to
        /// somebody who had spoken to them, awake both times. Leaving once both have spoken and nobody is
        /// speaking is how many conversations end, and is not a walk-out.
        walked_out: bool,
    },
    /// A line the start rule began anew while it ran.
    BegunAnew,
}

/// Somebody was spoken to and never said a word: the conversation fell silent, and its last line's
/// addressee, awake when it was said and when the silence closed it, had said nothing in all of it
/// (D-MC1-1). It says what happened, not why: nobody chose anything here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unanswered {
    /// Who spoke.
    pub speaker: PersonId,
    /// Who did not answer.
    pub addressee: PersonId,
    /// The last line, a `spoke`.
    pub line: EventId,
}

/// A conversation is over, and how it ended.
///
/// Recorded at the instant the world decided it was over — the silence passing the gap, a farewell,
/// the length a world allows, or a line begun anew — and stated for the same audience as
/// [`ConversationStarted`]. The conversation's extent in world time is `first_line_at …
/// last_line_at`; the instant of this fact is when the world decided it was over, not when it was.
/// `speaker` and `listener` are the ones its [`ConversationStarted`] named: who spoke first, and to
/// whom.
///
/// Schema 2 added `how`: a schema-1 payload has none and decodes as [`Closing::Silence`]. Schema 3 added
/// `unanswered` and [`Closing::Departed`]: an older payload has no `unanswered`, and neither has a
/// conversation in which nobody was left without an answer. So a reader of an old journal never fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationEnded {
    speaker: PersonId,
    listener: PersonId,
    first_line_at: WorldTime,
    last_line_at: WorldTime,
    lines: u32,
    #[serde(default)]
    how: Closing,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unanswered: Option<Unanswered>,
}

impl Event for ConversationEnded {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("conversation-ended");
    const OWNER: SystemId = ConversationSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(3);
}

impl ConversationEnded {
    /// States that the conversation `state` describes is over, `how`, and who was left `unanswered`.
    pub const fn of(
        state: &ConversationState,
        how: Closing,
        unanswered: Option<Unanswered>,
    ) -> Self {
        Self {
            speaker: state.speaker(),
            listener: state.listener(),
            first_line_at: state.first_line_at(),
            last_line_at: state.last_line_at(),
            lines: state.lines(),
            how,
            unanswered,
        }
    }

    /// Who spoke and was never answered, if the silence that ended it left somebody so.
    pub const fn unanswered(&self) -> Option<Unanswered> {
        self.unanswered
    }

    /// How it ended.
    pub const fn how(&self) -> Closing {
        self.how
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

    /// When its last line was said.
    pub const fn last_line_at(&self) -> WorldTime {
        self.last_line_at
    }

    /// How many lines were said in it, both directions together.
    pub const fn lines(&self) -> u32 {
        self.lines
    }
}

/// One person said something to another.
///
/// The fact the whole pack turns on: it is what a client renders, what a controller reads, and what
/// this pack itself reduces into a [`ConversationHistory`](crate::ConversationHistory). Because the
/// history is written from this fact and from nothing else, a world replayed from its log remembers
/// exactly what the original run remembered.
///
/// Speaker and listener are named in the payload as well as in the envelope's subjects and
/// participants. Deliberately: a reducer that recovered them from a position in a participant list
/// would be reading a convention, and the first system to state that list differently would break it
/// silently. The typed payload cannot be misread that way, and
/// [`PersonId`] carries the entity type through serialization, so a place cannot be read back as a
/// speaker.
///
/// Schema 2 (CC-d, `ARC-393`) added `until`: a line takes speaking time. The fact is stated at the
/// instant the line begins, and is heard then, whole (Q-CCd-1); `until` is when it ends, which is
/// where silence is measured from and when the speaker's floor clears.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spoke {
    speaker: PersonId,
    listener: PersonId,
    utterance: Utterance,
    until: WorldTime,
}

impl Event for Spoke {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("spoke");
    const OWNER: SystemId = ConversationSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(2);
}

impl Spoke {
    /// States that `speaker` said `utterance` to `listener`, the line ending at `until`.
    pub const fn new(
        speaker: PersonId,
        listener: PersonId,
        utterance: Utterance,
        until: WorldTime,
    ) -> Self {
        Self {
            speaker,
            listener,
            utterance,
            until,
        }
    }

    /// When the line ends: its start plus its speaking time.
    pub const fn until(&self) -> WorldTime {
        self.until
    }

    /// Who spoke.
    pub const fn speaker(&self) -> PersonId {
        self.speaker
    }

    /// Who was spoken to.
    pub const fn listener(&self) -> PersonId {
        self.listener
    }

    /// What was said.
    pub const fn utterance(&self) -> &Utterance {
        &self.utterance
    }

    /// What was said, taken out of the fact.
    pub fn into_utterance(self) -> Utterance {
        self.utterance
    }
}
