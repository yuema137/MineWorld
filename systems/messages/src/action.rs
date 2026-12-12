//! The two acts this pack provides (`pr-messages-pack.md` §3, §4).
//!
//! ```text
//! send-message { channel: letter, to: [PersonId, …], body: { text }, reply_to: MessageId? }
//!     no spatial requirement (CORE_CONCEPTS §584); offered incomplete
//! read-message { id }
//!     Specific(<the reader's home Place>); offered complete, one per envelope, only at home
//! ```

use mineworld_contracts::{Action, ActionTypeId, PersonId, SpatialRequirement, SystemId};
use mineworld_kernel::SystemIdentity;
use serde::{Deserialize, Serialize};

use crate::MessageId;
use crate::body::LetterBody;
use crate::system::MessagesSystem;

/// What `send-message` requires of space: nothing. Posting is not tied to a post box in r1.
pub const SEND_REQUIREMENT: SpatialRequirement = SpatialRequirement::NONE;

/// The channel as a request names it: any text, so that a channel r1 does not have is refused
/// `unknown-channel` by name rather than as an undecodable payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChannelName(String);

impl ChannelName {
    /// A channel name as written.
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    /// The name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Send a message: in r1, post a letter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SendMessage {
    channel: ChannelName,
    to: Vec<PersonId>,
    body: LetterBody,
    #[serde(default)]
    reply_to: Option<MessageId>,
}

impl Action for SendMessage {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("send-message");
    const OWNER: SystemId = MessagesSystem::ID;
}

impl SendMessage {
    /// A letter to `to`, saying `body`.
    pub fn letter(to: Vec<PersonId>, body: LetterBody) -> Self {
        Self {
            channel: ChannelName::new("letter"),
            to,
            body,
            reply_to: None,
        }
    }

    /// The same request on another channel.
    #[must_use]
    pub fn on(mut self, channel: ChannelName) -> Self {
        self.channel = channel;
        self
    }

    /// The same request, answering `letter`.
    #[must_use]
    pub const fn replying_to(mut self, letter: MessageId) -> Self {
        self.reply_to = Some(letter);
        self
    }

    /// The channel named.
    pub const fn channel(&self) -> &ChannelName {
        &self.channel
    }

    /// The recipients, as written.
    pub fn to(&self) -> &[PersonId] {
        &self.to
    }

    /// The body, as written.
    pub const fn body(&self) -> &LetterBody {
        &self.body
    }

    /// The letter answered, if any.
    pub const fn reply_to(&self) -> Option<MessageId> {
        self.reply_to
    }
}

/// Read a letter waiting in one's home mailbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadMessage {
    id: MessageId,
}

impl Action for ReadMessage {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("read-message");
    const OWNER: SystemId = MessagesSystem::ID;
}

impl ReadMessage {
    /// Read `id`.
    pub const fn new(id: MessageId) -> Self {
        Self { id }
    }

    /// The letter.
    pub const fn id(&self) -> MessageId {
        self.id
    }
}
