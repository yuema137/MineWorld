//! Scheduled acts in decision lists (`docs/MODULE_SPEC.md` §4.1; `pr-scheduled-acts.md`).
//!
//! A seat's decision list may carry acts that seat performs at set world instants — the station clerk
//! who posts the morning's service notice at 07:30 — through the world's own offers and judgement, on top
//! of whatever model decides the rest of its day. Nothing is placed in anyone's persona: the world
//! records the act, and it reaches others the way the act's System Pack delivers it.
//!
//! ```text
//! publish_notice.rs   the publish-notice act adapter: its fields and bounds, its request, its offer,
//!                     how "done" reads from the seat's own notice-board, how a dispatched request is it
//! band.rs             Scheduled: the band a host runs before a seat's model at a lattice consult, and
//!                     Submitted, the acts already submitted that a host rebuilds from the journal
//! ```
//!
//! The adapters build requests from their packs' published types, as `price-reporter` does; nothing is
//! decoded as free JSON. `mineworld-decision` reads the `scheduled:` section generically and hands each
//! act's fields to the build's catalog, which `cognition/installed` writes with one line per act.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![deny(clippy::float_arithmetic)]

mod band;
mod publish_notice;

pub use band::{Scheduled, Submitted};
pub use publish_notice::{PublishNoticeAct, ScheduledNotice, VALID_FOR_MAX};

/// This crate's package identity, from its `Cargo.toml` (`docs/DECISIONS.md` `ARC-53`).
pub const PACKAGE: mineworld_packages::Package = mineworld_packages::package!();
