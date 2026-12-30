//! Sleeping, and getting up.
//!
//! A **System Pack** (`docs/DECISIONS.md` `ARC-38`, `ARC-283`). A person asks to sleep for a number of
//! minutes where they are; the world's Interaction List decides where that is allowed, and when it says
//! nothing, a place tagged `residential` is — or, in a world that sets `own_home_only`, only the
//! sleeper's own home (`mineworld_home::home_of`, read and never written) or one they are asked to stay
//! the night at. While a person sleeps the pack holds [`Asleep`] and one
//! `sleep` Process that ends at the alarm.
//!
//! ```text
//! provides    sleep { for }      minutes, within the bounds in force (15 … 840 by default)
//!             sleep-until { at } until an instant within the same bounds; offered complete, `at` the
//!                                next `morning_minute` (07:00 by default), so no client computes it
//!             wake  { }          get up
//!             invite-to-stay { } the target may stay the night here: at one's own home, face to face,
//!                                where `own_home_only` holds (src/stay.rs)
//! emits       fell-asleep        { person, place, how? }: to the place; it carries no alarm; `how:
//!                                overcome` when sleep took the person where they were (PS-1)
//!             alarm-set          { person, alarm, how?, senses_closed? }: to the sleeper alone
//!             woke               { person, slept, reason }: to the place the sleeper is in
//!             invited-to-stay    { host, guest, place, until }: to the two of them alone
//! owns        Asleep             { since, alarm, process, how?, senses_closed? } on a sleeping person
//!             SleepTerms         declared, never stored: the `sleep-terms` record, computed
//!             StayInvitations    on a guest: where they may stay the night, and until when
//! process     sleep              one per sleeper, ending at the alarm
//! hears       arrived            presence's: a sleeper who walks wakes (`acted`)
//!             spoke              conversation's: the listener wakes (`addressed`), the speaker too
//!                                (`acted`) — decoded through its published type, no dependency
//!             overcome-by-sleep  needs': the person falls asleep where they are, whatever the place
//!                                rules, until the time their tiredness recovers (`mineworld-needs-facts`)
//!             walk-started       movement's: a sleeper who sets out wakes (`acted`)
//! restrains   the sleeper's acts, of every pack (src/restraint.rs, ARC-414): `overcome-by-sleep` for each of somebody
//!             overcome by sleep; `asleep` for each of a sleeper by choice but `wake` and those of `gets_up_by`
//! advance     AdvanceStop "sleep": a host's single-player night stops when this sleep ends (ARC-374)
//! uses        `I can sleep there`, told of one's own places elsewhere where the rule above allows it (`ARC-417`)
//! closes      the sleeper's senses, from `alarm-set` to `woke` (src/closes.rs, ARC-408): they learn only what happens to
//!             them or is addressed to them, unless `perceives_while_asleep` held when they fell asleep
//! section     configure/sleep.yaml (ARC-63)
//! depends on  presence
//! ```
//!
//! A sleep ends in exactly four ways, each this pack's own reaction: the alarm, `wake`, being spoken
//! to, and acting (walking or speaking). `movement` and `conversation` never learn that sleep exists.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod advance;
mod closes;
mod codec;
mod gets_up_by;
mod offer;
mod place;
mod restraint;
mod stay;
mod wording;

pub mod action;
pub mod component;
pub mod event;
pub mod interactions;
pub mod occasion;
pub mod process;
pub mod recovery;
pub mod system;

pub use action::{InviteToStay, Sleep, SleepUntil, Wake};
pub use closes::ASLEEP;
pub use component::{Asleep, SleepTerms, StayInvitation, StayInvitations};
pub use event::{AlarmSet, FellAsleep, How, InvitedToStay, Woke, WokeReason};
pub use gets_up_by::GetsUpBy;
pub use interactions::{SleepParameters, SleepPartial};
pub use place::SLEEPING_TAG;
pub use process::{SleepProcess, SleepState};
pub use restraint::OVERCOME;
pub use system::{OUT_OF_BOUND, SleepSystem};
