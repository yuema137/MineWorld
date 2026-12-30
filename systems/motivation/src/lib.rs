//! Psychological needs and urges.
//!
//! A **System Pack** (`pr-mt1-traits-social.md`; `motivation.md` stage MT-1). A Person's **social
//! balance** (−1 000 had enough … +1 000 wanting company; Altman 1975, Hall 2018) relaxes in closed form
//! toward wanting company while they are alone and toward having had enough while they are in contact
//! (a conversation or a group activity, as their owners' facts say), at half-lives a declared trait
//! binding modulates. From it and from `needs`' published values the pack derives **urges** for
//! `company`, `solitude`, `food` and `sleep` on one 0 … 1 000 scale (Cabanac 1992), worded in bands. The
//! holder feels the owned ones in PS-1's generic `felt` list. Nothing is written while values move: the
//! pack stores a level, the instant it was true and the rates in force, and computes the rest wherever
//! it is read (`ARC-86`). No float anywhere (I-MT1-4).
//!
//! ```text
//! configure   configure/motivation.yaml (ARC-63): motives, start, targets, half-lives, contact facts
//!             and their person fields, band thresholds, curves, the sleep grid, the trait binding;
//!             `while: <provision>` entries (ARC-380)
//! emits       motivation-interactions-configured   genesis; nothing while running (I-MT1-2)
//! owns        Motivation (`motives`)                on a Person, from their first arrival
//! process     motivation-provisions                 only in a world with governance
//! depends on  nothing (registry)
//! hears       arrived (presence); traits-stated, trait-changed (attributes); the contact facts
//!             (conversation, group-activity) by declared paths; governance-configured,
//!             provision-enacted, provision-repealed (governance)
//! publishes   next_band_change(read, person, at)    the first band change absent new facts: for
//!                                                   hosts only, never disclosed (I-MT1-6)
//! discloses   motives                               to its holder only: urges with intensity, band
//!                                                   and word, in_contact, felt (company, solitude)
//! ```
//!
//! The pack names no trait (I-MT1-7): a world's binding maps any attribute to the half-lives.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![deny(clippy::float_arithmetic)]

mod codec;
mod disclose;

pub mod binding;
pub mod component;
pub mod contact;
pub mod derived;
pub mod felt;
pub mod half_life;
pub mod interactions;
pub mod next_change;
pub mod provisions;
mod snub;
pub mod system;

pub use component::{ContactSet, Motivation, Rates};
pub use derived::{Urge, UrgeId, urges};
pub use interactions::{MotivationParameters, UNKNOWN_FACT_PATH};
pub use next_change::{HORIZON_SECONDS, next_band_change};
pub use system::{MotivationSystem, rates};
