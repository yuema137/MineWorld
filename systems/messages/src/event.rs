//! The facts this pack records (`pr-messages-pack.md` §4). Only this pack states them; `economy`
//! answers `postage-requested` with its own `postage-paid` / `postage-refused`.
//!
//! ```text
//! messages-configured     genesis: the world's letter rules        SystemInternal, about nobody
//! postage-requested       dispatch, postage > 0 only               Entities{payer, payee}
//!                         (published in mineworld-messages-postage)
//! message-sent            dispatch (postage 0) or on postage-paid  the sender only
//! message-not-sent        on postage-refused                       the sender only
//! letter-delivered        at deliver_at, per recipient home        SystemInternal
//! message-undeliverable   at deliver_at, per recipient who cannot  the sender only
//! message-read            the reader reads it at home              the reader only
//! ```

use std::collections::BTreeSet;

use mineworld_contracts::{
    EntityId, Event, EventSchemaVersion, EventTypeId, PersonId, PlaceId, SystemId, Visibility,
    WorldTime,
};
use mineworld_kernel::{Emission, SystemIdentity};
use serde::{Deserialize, Serialize};

use crate::MessageId;
use crate::body::LetterBody;
use crate::codec;
use crate::configuration::Rules;
use crate::system::MessagesSystem;

/// The channel a message travels by. r1 has letters only (ruling Q3); text and calls arrive later as
/// further variants, without changing the act's wire shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    /// A letter, delivered to the recipient's home mailbox and read there.
    Letter,
}

/// The world's letter rules, as configured.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessagesConfigured {
    rules: Rules,
}

impl Event for MessagesConfigured {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("messages-configured");
    const OWNER: SystemId = MessagesSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl MessagesConfigured {
    pub(crate) const fn new(rules: Rules) -> Self {
        Self { rules }
    }

    /// The rules.
    pub const fn rules(&self) -> &Rules {
        &self.rules
    }

    /// SystemInternal, about nobody (`ARC-61` item 8).
    pub(crate) fn emission(&self) -> Emission {
        Emission::new::<Self>(codec::encode(self), Visibility::SystemInternal)
    }
}

/// A letter as posted: everything `message-sent` records, and the state of its `delivery` Process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Letter {
    /// Its id.
    pub id: MessageId,
    /// Its channel: `letter`.
    pub channel: Channel,
    /// Who sent it.
    pub from: PersonId,
    /// Who it is addressed to, as written; every recipient sees the whole list.
    pub to: Vec<PersonId>,
    /// What it says, NFC-normalized.
    pub body: LetterBody,
    /// The letter it answers, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<MessageId>,
    /// When it was posted.
    pub sent_at: WorldTime,
    /// When it is put in the mailboxes, inside post hours; recorded so a replay never draws again.
    pub deliver_at: WorldTime,
    /// The postage paid, in minor units; 0 when the world charges none.
    pub postage: u64,
}

/// A letter was posted: to the sender only (the outbox).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MessageSent(Letter);

impl Event for MessageSent {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("message-sent");
    const OWNER: SystemId = MessagesSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl MessageSent {
    pub(crate) const fn new(letter: Letter) -> Self {
        Self(letter)
    }

    /// The letter.
    pub const fn letter(&self) -> &Letter {
        &self.0
    }

    pub(crate) fn emission(&self) -> Emission {
        private::<Self>(codec::encode(self), self.0.from.entity_id())
    }
}

/// Why a letter was not sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NotSent {
    /// Economy refused the postage.
    CannotPay,
}

/// A letter whose postage economy refused was not sent: to the sender only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageNotSent {
    id: MessageId,
    reason: NotSent,
}

impl Event for MessageNotSent {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("message-not-sent");
    const OWNER: SystemId = MessagesSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl MessageNotSent {
    pub(crate) const fn new(id: MessageId, reason: NotSent) -> Self {
        Self { id, reason }
    }

    /// The letter.
    pub const fn id(&self) -> MessageId {
        self.id
    }

    /// Why.
    pub const fn reason(&self) -> NotSent {
        self.reason
    }

    pub(crate) fn emission(&self) -> Emission {
        private::<Self>(codec::encode(self), self.id.sender().entity_id())
    }
}

/// A letter was put in one home's mailbox, for that home's recipients: SystemInternal, so nobody learns
/// of an arrival while away (ruling Q4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LetterDelivered {
    id: MessageId,
    home: PlaceId,
    to: Vec<PersonId>,
}

impl Event for LetterDelivered {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("letter-delivered");
    const OWNER: SystemId = MessagesSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl LetterDelivered {
    pub(crate) const fn new(id: MessageId, home: PlaceId, to: Vec<PersonId>) -> Self {
        Self { id, home, to }
    }

    /// The letter.
    pub const fn id(&self) -> MessageId {
        self.id
    }

    /// The home.
    pub const fn home(&self) -> PlaceId {
        self.home
    }

    /// The recipients who live there.
    pub fn to(&self) -> &[PersonId] {
        &self.to
    }

    pub(crate) fn emission(&self) -> Emission {
        Emission::new::<Self>(codec::encode(self), Visibility::SystemInternal)
            .about(vec![self.home.entity_id()])
    }
}

/// Why a letter could not be put in a recipient's mailbox (§4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Undeliverable {
    /// The recipient died while it was in transit.
    Died,
    /// The recipient has no home.
    NoHome,
    /// The recipient's home mailbox was full.
    MailboxFull,
    /// Reserved (N6): the recipient left the world. Nothing states it until people can leave mid-run.
    Left,
}

/// A letter came back for one recipient: to the sender only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageUndeliverable {
    id: MessageId,
    recipient: PersonId,
    reason: Undeliverable,
}

impl Event for MessageUndeliverable {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("message-undeliverable");
    const OWNER: SystemId = MessagesSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl MessageUndeliverable {
    pub(crate) const fn new(id: MessageId, recipient: PersonId, reason: Undeliverable) -> Self {
        Self {
            id,
            recipient,
            reason,
        }
    }

    /// The letter.
    pub const fn id(&self) -> MessageId {
        self.id
    }

    /// Who could not receive it.
    pub const fn recipient(&self) -> PersonId {
        self.recipient
    }

    /// Why.
    pub const fn reason(&self) -> Undeliverable {
        self.reason
    }

    pub(crate) fn emission(&self) -> Emission {
        private::<Self>(codec::encode(self), self.id.sender().entity_id())
    }
}

/// A recipient read a letter at home: to the reader only. This is the inbox (§4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageRead {
    /// The letter.
    pub id: MessageId,
    /// Who read it.
    pub reader: PersonId,
    /// Who sent it.
    pub from: PersonId,
    /// Who it was addressed to.
    pub to: Vec<PersonId>,
    /// What it says.
    pub body: LetterBody,
    /// The letter it answers, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<MessageId>,
    /// When it was posted.
    pub sent_at: WorldTime,
    /// When it was read.
    pub read_at: WorldTime,
}

impl Event for MessageRead {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("message-read");
    const OWNER: SystemId = MessagesSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl MessageRead {
    pub(crate) fn emission(&self) -> Emission {
        private::<Self>(codec::encode(self), self.reader.entity_id())
    }
}

/// A fact visible to `person` alone, about them.
fn private<E: Event>(payload: Vec<u8>, person: EntityId) -> Emission {
    Emission::new::<E>(payload, Visibility::Entities(BTreeSet::from([person])))
        .about(vec![person])
        .with_participants(vec![person])
}
