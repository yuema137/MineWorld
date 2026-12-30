//! `drive`: a no-LLM decision model that compares its Person's needs and does the first thing the world
//! offers for the strongest one (`docs/MODULE_SPEC.md` §5.1; `docs/decisions/ARC-398.md`;
//! `pr-mt2-drive-occasions.md` D-MT2-8, D-MT2-10).
//!
//! It is a decision list over motive **bands**: no rate, no draw, no clock and no continuous quantity. When
//! it is consulted on the instants at which what its Person perceives changes, consulting it at any other
//! instant returns what the last consult returned, so how often a host asks cannot change what happens.
//!
//! ```text
//! motive      the four motives, and how many bands each has
//! serves      what each motive's list may hold: an act, `buy`, `invite`, `walk-to` with its filters
//! parameters  the `choice` and `consult` blocks, checked where the decision list wrote them
//! view        `V`: the part of an Observation the choice reads, with no instant in it
//! door        which places a `walk-to` entry matches
//! choice      `V` → one act, or nothing
//! model       the trait: view, choice, request
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![deny(clippy::float_arithmetic)]

mod choice;
mod door;
mod model;
mod motive;
mod parameters;
mod serves;
mod shelf;
mod view;

/// This Controller Pack's package identity, from its `Cargo.toml` (`docs/DECISIONS.md` `ARC-53`).
pub const PACKAGE: mineworld_packages::Package = mineworld_packages::package!();

pub use choice::{Act, choose, outlook};
pub use model::{Drive, decide};
pub use motive::{Motive, PerMotive};
pub use parameters::{Cadence, Choice, DriveParameters, TakesCompany, Unwanted};
pub use serves::{EFFECTS, Entry, WalkTo};
pub use view::{Offered, View};
