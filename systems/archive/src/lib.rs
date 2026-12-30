//! Records kept at Places, that anybody there can look up.
//!
//! A **System Pack** (`docs/DECISIONS.md` `ARC-410`, `ARC-411`).
//!
//! ```text
//! owns        archive, archive-page   what is on record, under the headings the world configured
//! hears       what packs file         every kind of fact a registered Filer reads (ARC-62)
//!             person-entered-place, fell-asleep      they end a look-up
//!             looking-up              who is looking something up, and what is in their hands
//! provides    look-up                 read what stands under one heading, where it is kept; takes time
//! emits       entry-filed             something was put on record or taken off; SystemInternal
//!             look-up-began, looked-up, entry-read, look-up-ended      to the reader alone
//! discloses   collections-here        on a Place, to whoever is there: collections and headings
//! depends on  presence                who is where
//! section     configure/archive.yaml  which collections there are, where, and what they list
//! ```
//!
//! # An entry is no fact about the world
//!
//! It says what was filed and when. Whoever reads it learns that, and nothing overrides what they saw
//! themselves. No other System reads an entry.
//!
//! # The pack knows no meaning
//!
//! What a fact leaves in the records is said by the pack that owns the fact
//! ([`Filer`](mineworld_archive_filing::Filer)). Only facts for everybody, or stated for the record, are
//! ever shown to a filer. No person is ever named.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod codec;
mod configuration;
mod disclosure;
mod event;
mod hearing;
mod ids;
pub mod lesson;
mod lookup;
mod shelf;
mod system;
mod title;
mod wording;

pub use configuration::ArchiveConfiguration;
pub use disclosure::{CollectionHere, CollectionsHere, HeadingHere};
pub use event::{
    ArchiveConfigured, EntryFiled, EntryRead, LookUpBegan, LookUpEnded, LookedUp, WhyEnded,
};
pub use hearing::FILING_REFUSED;
pub use ids::{CollectionId, HeadingId};
/// The catalog of what other packs file, for the crate that lists the packs of a build.
pub use mineworld_archive_filing::{Filer, register_filers, registered_filers};

pub use lookup::{LookUp, LookingUp, UNKNOWN_COLLECTION, UNKNOWN_HEADING};
pub use shelf::{ArchiveProcess, Collection, Entry, Heading, PageProcess, Version, on_record};
pub use system::{ARCHIVE_UNCONFIGURED, ArchiveSystem};
