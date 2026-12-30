//! Letters between people, delivered to a home mailbox and read there.
//!
//! A **System Pack** (`docs/DECISIONS.md` `ARC-389`; design
//! `.structured-coding/plans/research-use/pr-messages-pack.md`, frozen r5 with the operator's r6
//! amendments). It answers the operator's "everyone should have an inbox … like an agent does" and "make
//! it as realistic as we can": a letter is posted, paid for, carried for days, put in the recipient's
//! mailbox at home, and read there. The inbox is the reader's own `message-read` facts.
//!
//! ```text
//! configures  configure/messages.yaml   letter { local, far, post_hours, postage, per_day },
//!                                       max_recipients, max_body_bytes, mailbox_max, postal_areas,
//!                                       seed, postage_payee
//! provides    send-message              { channel: letter, to, body: { text }, reply_to? }: no spatial
//!                                       requirement; offered incomplete
//!             read-message              { id }: Specific(<the reader's home>); offered complete, one
//!                                       per envelope addressed to the reader, only at home
//! emits       messages-configured       genesis; SystemInternal
//!             postage-requested         postage > 0 only; Entities{payer, payee} (economy answers)
//!             message-sent              the sender only (the outbox)
//!             message-not-sent          the sender only, on economy's postage-refused
//!             letter-delivered          SystemInternal: nobody learns of an arrival while away
//!             message-undeliverable     the sender only: died, no-home, mailbox-full (left reserved)
//!             message-read              the reader only (the inbox)
//! owns        Mailbox                   on a home Place; never disclosed raw (F1)
//!             Correspondence            on a Person: ids issued, unanswered letters, recent sends
//!             messages-post Process     the rules, never woken
//!             delivery Process          one per letter in transit; woken at deliver_at (R1)
//! discloses   correspondence            to the person only
//!             letters-waiting           to the person only, only at home: own envelopes, never a body
//!             postal-addresses          to the person only: per known person, has-postal-address (Q9)
//! hears       postage-paid, postage-refused, currency-declared   economy's, through its types
//! reads       home_of (home), the wallet (economy, postage > 0), relationships' `knows` edges
//! depends on  presence
//! ```
//!
//! **Integers only.** Times are world seconds, postage minor units; the far delay is a pure SplitMix64
//! draw keyed by the letter's id and recorded in `message-sent`, so a replay never draws again.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod codec;
mod delivery;
mod judge;
mod reduce;
mod wording;

pub mod action;
pub mod body;
pub mod component;
pub mod configuration;
pub mod event;
pub mod post;
pub mod system;
pub mod timing;

pub use action::{ChannelName, ReadMessage, SEND_REQUIREMENT, SendMessage};
pub use body::{LetterBody, judge_body};
pub use component::{
    Correspondence, Envelope, LettersWaiting, Mailbox, MailboxLetter, PostalAddress,
    PostalAddresses, UNANSWERED_MAX,
};
pub use configuration::{Amount, MessagesConfiguration, Postage, Rules};
pub use event::{
    Channel, Letter, LetterDelivered, MessageNotSent, MessageRead, MessageSent,
    MessageUndeliverable, MessagesConfigured, NotSent, Undeliverable,
};
pub use mineworld_messages_postage::{MessageId, PostageRequested};
pub use post::{DeliveryProcess, PostProcess};
pub use system::{BIOGRAPHICAL, KNOWS_RELATION, MessagesSystem};
pub use timing::{Delay, PostHours};
