//! What a Person perceived, and when: one small long-term memory each, whoever controls them.
//!
//! A **System Pack** (`docs/DECISIONS.md` `ARC-405`; design
//! `.structured-coding/plans/research-use/person-memory.md`). A model, a rule, an outside agent and a
//! human who takes over the same Person all find the same rows, because the rows belong to the Person
//! and not to whoever decides for them.
//!
//! ```text
//! owns        recollection          per Person: at most 128 rows (subject, slot, key) = value, with
//!                                   when it was perceived, on how many days, and the facts it stands on
//! hears       what owners teach     every kind of fact a registered LessonProvider names (ARC-62)
//! emits       recollection-dropped  a row went for lack of room; SystemInternal, for tools
//! discloses   recollection          to the holder only, each row in its owner's words (ARC-396)
//! provides    nothing
//! depends on  presence              the one rule for who perceived a fact (ARC-43)
//! section     configure/recollection.yaml   how long and how much (ARC-63)
//! ```
//!
//! # It records perception, never truth
//!
//! "On day 1 the bread at the mart cost 2.67" stays true after the price has changed, so no row can be
//! false and nothing here is a belief (`docs/CORE_CONCEPTS.md` §4.6 rule 2). What somebody *said* is
//! never a row. No other System reads these rows; a Controller reads its own Person's, disclosed.
//!
//! # The pack knows no meaning
//!
//! Which facts teach what is said by the pack that owns the fact
//! ([`LessonProvider`](mineworld_presence::lesson::LessonProvider)), and so is the sentence a row reads
//! as. Adding a kind of knowledge edits its owner and never this crate.
//!
//! # Forgetting
//!
//! A row is held for a number of world days after it was last perceived, longer when that was on several
//! days, and longer when its owner calls it lasting. Rows leave while a fact is being reduced: at the
//! first taught fact a person perceives on a new world day. Between two facts nothing changes, so
//! forgetting wakes nobody and is replayed with the world.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod codec;
mod component;

pub mod event;
pub mod interactions;
pub mod system;

pub use component::{Before, Row};
pub use event::RecollectionDropped;
pub use interactions::{RecollectionParameters, SlotDays, SlotsOff, parameters};
pub use system::{
    LESSON_UNBOUNDED, LESSONS_MAX, LESSONS_REFUSED, NAMED_MAX_BYTES, RecollectionSystem,
    SLOT_UNDECLARED, VALUE_MAX_BYTES, rows_of, worded,
};
