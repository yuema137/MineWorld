//! Where each Person lives.
//!
//! A **System Pack** (`docs/DECISIONS.md` `ARC-31`; design `pr-home-pack.md`, research-use). A
//! Person's home is one Place, their usual residence; the people who name the same Place are
//! housemates, derived and never stored. A Person without a home is a legitimate state (a visitor, a
//! passer-by, a newcomer), not an error.
//!
//! ```text
//! section     home        a person's `home: { place: apartments }`, a map with one required
//!                         place key, decoded by [`AuthoredHome`]
//! emits       housed      at genesis, from the section; system-internal, about the person
//! owns        Home        `home`, payload { "place": <PlaceId> }, reduced from `housed` by this
//!                         pack alone, once per person, only at genesis
//! discloses   Home        to that person and nobody else
//! own places  the home    (`ARC-417`)
//! reads       nothing     no declared system dependency
//! ```
//!
//! Other packs read a home through [`home_of`] and [`residents_of`], never by decoding `housed` with a
//! copy of its shape (`ARC-28`). Neither makes a liveness claim.
//!
//! Not in r1, each a later design of its own: moving house, households and tenure, housing units
//! inside a building, secondary residences, newcomers housed at admission, retirement. The System
//! Pack `home` is unrelated to cognition's "memory home", which is always written in full.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod codec;
mod section;

pub mod component;
pub mod event;
pub mod system;

pub use component::Home;
pub use event::Housed;
pub use section::AuthoredHome;
pub use system::{BIOGRAPHICAL, HomeSystem, code, home_of, residents_of};
