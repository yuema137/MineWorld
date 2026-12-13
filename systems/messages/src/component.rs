//! The state this pack keeps, and the records it discloses (`pr-messages-pack.md` §4, r6 Q9).
//!
//! `mailbox` lives on a home Place and is **never disclosed raw** (F1): an observer is shown
//! `letters-waiting`, a projection computed for them alone. `correspondence` lives on a Person and is
//! disclosed to that Person only. `postal-addresses` is a declared record type no entity carries.

use mineworld_contracts::{PersonId, WorldTime};
use mineworld_kernel::owned_component;
use serde::{Deserialize, Serialize};

use crate::MessageId;
use crate::body::LetterBody;
use crate::system::MessagesSystem;

/// The most letters `Correspondence::unanswered` lists; the oldest leaves the list, never the log.
pub const UNANSWERED_MAX: usize = 32;

/// One letter in a home mailbox, waiting for the home's recipients who have not read it yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailboxLetter {
    /// The letter.
    pub id: MessageId,
    /// Who sent it.
    pub from: PersonId,
    /// Everyone it is addressed to.
    pub to: Vec<PersonId>,
    /// When it was posted.
    pub sent_at: WorldTime,
    /// What it says.
    pub body: LetterBody,
    /// The letter it answers, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<MessageId>,
    /// The recipients living here who have not read it yet, in id order; it leaves the mailbox when the
    /// last of them reads it.
    pub unread_by: Vec<PersonId>,
}

/// `mailbox`, on a home Place: the letters delivered there and not yet read by all their recipients
/// there, in delivery order, at most `mailbox_max`. Housemates share one; each reads only letters
/// addressed to them (ruling Q4).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mailbox {
    /// The letters.
    pub letters: Vec<MailboxLetter>,
}

owned_component! {
    component = Mailbox,
    owner = MessagesSystem,
    component_type = "mailbox",
    schema_version = 1,
}

/// `correspondence`, on a Person: the ids issued, the letters read and not yet answered, and the
/// send times the rolling limit counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Correspondence {
    /// How many ids this person has issued: the next letter is `(person, issued + 1)` (N4, F2).
    pub issued: u64,
    /// Letters read and not yet answered by a letter whose `reply_to` names them, oldest first, at most
    /// [`UNANSWERED_MAX`].
    pub unanswered: Vec<MessageId>,
    /// When this person's letters of the last 24 hours were sent, oldest first: what `per_day` counts.
    pub recent: Vec<WorldTime>,
}

owned_component! {
    component = Correspondence,
    owner = MessagesSystem,
    component_type = "correspondence",
    schema_version = 1,
}

/// An envelope as its recipient sees it at home: who sent it and when, never the body (F1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope {
    /// The letter.
    pub id: MessageId,
    /// Who sent it.
    pub from: PersonId,
    /// When it was posted.
    pub sent_at: WorldTime,
}

/// `letters-waiting`, about the observer, only while they are at their home: the envelopes in its
/// mailbox addressed to them and unread by them, in delivery order. Absent when there are none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LettersWaiting {
    /// The envelopes.
    pub envelopes: Vec<Envelope>,
}

owned_component! {
    component = LettersWaiting,
    owner = MessagesSystem,
    component_type = "letters-waiting",
    schema_version = 1,
}

/// Whether one person the observer knows can be written to (r6 Q9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostalAddress {
    /// The person.
    pub person: PersonId,
    /// Whether they have a home a letter can be addressed to. It promises an address, not delivery: a
    /// full mailbox or a death is still a `message-undeliverable` return.
    #[serde(rename = "has-postal-address")]
    pub has_postal_address: bool,
}

/// `postal-addresses`, about the observer: for each person they know (relationships' `knows`), whether
/// that person has a postal address. Never which home, never housemates (r6 Q9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostalAddresses {
    /// One line per known person, in id order.
    pub known: Vec<PostalAddress>,
}

owned_component! {
    component = PostalAddresses,
    owner = MessagesSystem,
    component_type = "postal-addresses",
    schema_version = 1,
}
