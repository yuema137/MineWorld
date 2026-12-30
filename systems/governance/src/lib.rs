//! Governance: the Provisions a world declares, and the ballots that put them in force or take them out
//! — scheduled by the author, or proposed by a Person — voted by an electorate and aggregated by a
//! quorum and a per-mille threshold. No language model and no random draw anywhere.
//!
//! A **System Pack** (`docs/DECISIONS.md` `ARC-380`; design
//! `.structured-coding/plans/research-use/pr-gov-a-provisions.md`). A Provision is a rule a world may
//! put in force (`docs/CORE_CONCEPTS.md`); this pack owns only whether each is in force and the ballots
//! that change that. **It never changes another System's state**: a pack whose behaviour a provision
//! changes hears `provision-enacted` and `provision-repealed` through this crate's published types and
//! answers in its own facts, with values its own section declared in advance (`while:`, `ARC-380`;
//! `employment`'s `provision-applied` is the first).
//!
//! ```text
//! depends on  nothing
//! configure   configure/governance.yaml   provisions and scheduled ballots (ARC-61)
//! provides    vote { ballot, choice }     complete, yes and no per open ballot, to an eligible voter
//!                                         who has not voted; target-less, requires nothing of space
//!             propose { provision, change } complete, per provision with no open ballot, to a proposer
//! emits       governance-configured       genesis, the resolved file; SystemInternal
//!             ballot-opened               { ballot, provision, change, closes_at, proposer? }; Public
//!             ballot-passed-over          a scheduled ballot that opened nothing, and why; Public
//!             voted                       { ballot, voter, choice }; the voter only (secret ballot)
//!             ballot-closed               { ballot, provision, change, yes, no, outcome }; Public
//!             provision-enacted           { provision, ballot }; Public; caused by ballot-closed
//!             provision-repealed          { provision, ballot }; Public; caused by ballot-closed
//! owns        one `provisions` Process    the configuration and what is in force, from facts
//!             one `ballot` Process        per open ballot: tallies and who voted; due at closes_at
//! discloses   provisions                  to every Person: each provision's id, title, in force
//!             ballots                     to an eligible Person: open ballots, closes_at, whether I voted;
//!                                         with `show_effects`, what each would change (ARC-412)
//! catalog     ProvisionEffects            the packs that word what a provision changes (ARC-62)
//! teaches     my-vote, ballot-result, provision-in-force   what a Person remembers of these facts (ARC-405)
//! ```
//!
//! **Aggregation** (Q-GA-6): abstentions do not count; fewer votes cast than `quorum` is `no-quorum`;
//! otherwise passed exactly when `yes × 1 000 ≥ pass_permille × (yes + no)`. **Votes are final**
//! (Q-GA-8). **Integers only**: `tests/no_float.rs` scans this crate's source for a floating-point type.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod action;
pub mod component;
pub mod configuration;
pub mod effects;
pub mod event;
pub mod filing;
pub mod ids;
pub mod lesson;
pub mod process;
mod rules;
pub mod system;
mod wording;

pub use action::{
    ALREADY_VOTED, BALLOT_OPEN, PROVISION_IN_FORCE, PROVISION_NOT_IN_FORCE, Propose, Vote,
};
pub use component::{Ballots, Provisions, ShownBallot, ShownProvision};
pub use configuration::{
    GovernanceConfiguration, Provision, Scheduled, ScheduledChange, Selection,
};
pub use effects::{Effects, ProvisionEffects, register_effects, registered_effects};
pub use event::{
    BallotClosed, BallotOpened, BallotPassedOver, By, GovernanceConfigured, NoChange, PassOver,
    ProvisionChanged, ProvisionEnacted, ProvisionRepealed, ScheduledChangePassedOver, Voted,
};
pub use ids::{BallotId, Change, Choice, Outcome, ProvisionId};
pub use process::{BallotProcess, BallotState, ProvisionsProcess, ProvisionsState};
pub use system::{BALLOT_NOT_AFTER_GENESIS, GovernanceSystem};
pub use wording::title;
