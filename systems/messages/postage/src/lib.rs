//! The `messages` System Pack's postage request, published on its own.
//!
//! `messages` reads `economy`'s wallet and hears its `postage-paid` / `postage-refused`, so
//! `mineworld-messages` depends on `mineworld-economy`. `economy` hears `postage-requested`, and
//! `ARC-28` item 3 has it decode through the owner's published type, never a local copy. Both at once
//! would be a Cargo cycle, so the one type `economy` needs lives here, still owned by `messages`
//! (`pr-messages-pack.md` r6, operator ruling S2(a)). Nothing else belongs in this crate.
//!
//! ```text
//! postage-requested { letter, payer, payee, amount }   messages → economy; Entities{payer, payee}
//! MessageId (sender, n)                                 a letter's id: the sender, and their n-th id
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use mineworld_contracts::{
    Event, EventSchemaVersion, EventTypeId, OrganizationId, PersonId, SystemId,
};
use serde::{Deserialize, Serialize};

/// The system that owns this vocabulary: `messages`. Stated here, not read off its type, because the
/// pack's crate depends on this one.
pub const MESSAGES: SystemId = SystemId::from_static("messages");

/// A letter's id: its sender and `n`, the sender's count of ids issued when this one was (from 1).
///
/// Known at dispatch, before any fact exists, because the far-delivery draw needs it; never reused,
/// because `n` advances at the first fact that names it (`pr-messages-pack.md` §4, N4, F2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct MessageId {
    sender: PersonId,
    n: u64,
}

impl MessageId {
    /// The `n`-th id of `sender`.
    pub const fn new(sender: PersonId, n: u64) -> Self {
        Self { sender, n }
    }

    /// Who sent it.
    pub const fn sender(self) -> PersonId {
        self.sender
    }

    /// Its number among the sender's ids, from 1.
    pub const fn n(self) -> u64 {
        self.n
    }
}

/// `messages` asks `economy` to move `amount` minor units of postage from `payer` to `payee` for
/// `letter`, before the letter is sent (ruling Q7). `economy` answers in the same cascade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostageRequested {
    letter: MessageId,
    payer: PersonId,
    payee: OrganizationId,
    amount: u64,
}

impl Event for PostageRequested {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("postage-requested");
    const OWNER: SystemId = MESSAGES;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl PostageRequested {
    /// The request for `letter`, paid by its sender.
    pub const fn new(letter: MessageId, payee: OrganizationId, amount: u64) -> Self {
        Self {
            letter,
            payer: letter.sender(),
            payee,
            amount,
        }
    }

    /// The letter it pays for.
    pub const fn letter(&self) -> MessageId {
        self.letter
    }

    /// Who pays: the sender.
    pub const fn payer(&self) -> PersonId {
        self.payer
    }

    /// Who is paid: the world's declared postal Organization.
    pub const fn payee(&self) -> OrganizationId {
        self.payee
    }

    /// How much, in minor units; never zero (a postage of 0 asks nothing).
    pub const fn amount(&self) -> u64 {
        self.amount
    }
}
