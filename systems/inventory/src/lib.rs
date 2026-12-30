//! What people and organizations hold.
//!
//! A **System Pack** (`docs/DECISIONS.md` `ARC-37`). An authored Item is a kind (`ARC-36`), so what
//! anybody holds is a count of each kind. This pack owns those counts, and it is the **only** writer
//! of them: a pack that decides a give, a purchase, a shift's production or a meal states this pack's
//! fact through its checked constructor, and this pack still decides (`ARC-26`, `ARC-38`):
//!
//! ```text
//! section     holdings             a person's or organization's `holdings: { coffee: 2 }`
//! emits       stocked              at genesis, from the section; visible to the holder
//!             items-transferred    stated by a deciding pack through [`transfer`]; visible to both
//!             items-produced       stated by a producing pack through [`produce`]; to the holder
//!             items-consumed       stated by a consuming pack through [`consume`]; to the holder
//!             portion-used         stated by a consuming pack through [`use_portion`]; to the holder
//! owns        Holdings             `holdings`, reduced from these five facts by this pack alone
//!             OpenedUnits          `opened-units`: a person's partly used units, from `portion-used`
//! discloses   Holdings             to the holder only (INV-13); a Place's to whoever perceives it
//!             OpenedUnits          to the holder only
//! depends on  item                 a kind must be declared before anybody holds it
//! ```
//!
//! [`admit_transfer`] is the whole of what holdings refuse about a transfer, asked by a deciding pack's
//! `validate`, by [`transfer`], and again at reduction — one function, so the three cannot disagree. A
//! person carries at most [`PERSON_CAPACITY`] items, all kinds together; an organization is not
//! bounded ([`can_take`]). A unit may be used by the portion (`ARC-375`, `src/opened.rs`): an opened
//! unit is still one unit held, and only [`intact`] units move or are used whole.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod codec;
mod section;
mod with_me;
mod wording;

pub mod admit;
pub mod component;
pub mod event;
pub mod opened;
pub mod system;

pub use admit::{
    PERSON_CAPACITY, admit_consumption, admit_production, admit_transfer, can_take, capacity,
    consume, produce, transfer, transfer_in_place,
};
pub use component::{Held, Holdings};
pub use event::{ItemsConsumed, ItemsProduced, ItemsTransferred, PortionUsed, Stocked};
pub use opened::{
    MAX_PORTIONS, Opened, OpenedUnits, Portions, UNIT_OPENED, admit_portion, intact, use_portion,
};
pub use section::AuthoredHoldings;
pub use system::InventorySystem;
