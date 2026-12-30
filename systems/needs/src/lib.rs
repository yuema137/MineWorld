//! Hunger and tiredness.
//!
//! A **System Pack** (`docs/DECISIONS.md` `ARC-38`, `ARC-284`, `ARC-285`, `ARC-370`). A person whose file
//! carries a `needs:` section has hunger and tiredness. Tiredness is an integer deficit from 0 (rested)
//! to 1 000 (exhausted). Hunger is, in the model the world chooses, the same kind of deficit
//! (`unitless`, the default) or a kcal reserve full at the person's daily use (`food-energy`). Both move
//! with world time and change when the person eats (inventory's `items-consumed`) or sleeps (sleep's
//! `fell-asleep` … `woke`). Nothing is written while they move: the pack stores a value and the instant
//! it was true, and computes the current value wherever it is read (`ARC-86`).
//!
//! Tiredness moves in the model the world chooses (`tiredness_model`, PS-1): `linear` (the default,
//! the rates below) or `three-process`, the Three-Process Model of Alertness (`src/three_process.rs`),
//! where the person feels sleepiness on the Karolinska Sleepiness Scale instead of a tiredness word and,
//! with `overcome_from_kss_tenths` set, falls asleep where they stand at that limit (`src/watch.rs`).
//!
//! What a person feels of their hunger is the level itself (`hunger_feeling: level`, the default) or, with
//! `meal-swells` (`ARC-401`, food-energy only), the level eased between the times of day they usually eat,
//! which they learn from their own meals (`src/usual_meals.rs`, `src/felt_hunger.rs`) or have from the
//! beginning, if the run gives them (`src/given_meals.rs`). The words follow the feeling; the body follows the level.
//!
//! ```text
//! section     needs:        a person form and an item form, each unitless or food-energy
//! configure   configure/needs.yaml (ARC-63): hunger and tiredness models, hunger's feeling, daily use, rates,
//!             thresholds, restore, the three-process constants, sleepiness thresholds, overcome limit,
//!             `rested`: whether a body that has slept enough wakes by itself (`src/rested.rs`)
//! emits       needs-assigned        genesis, from a person's form; to the person
//!             nourishment-assigned  genesis, from an item's form; SystemInternal
//!             usual-meals-given     genesis, only where a run gives them (ARC-401); SystemInternal
//!             overcome-by-sleep     at the overcome limit, to the person (`mineworld-needs-facts`)
//!             slept-enough          with `rested`, when a sleeper has slept enough; SystemInternal (the same crate)
//! owns        Needs                 on a person
//!             Nourishment           on an item kind
//!             Watched               which overcome watch is a person's; only with the limit or `rested` set
//! process     overcome-watch        one per person, only with the limit or `rested` set (ARC-284 amended, ARC-428)
//! depends on  nothing (registry)
//! hears       items-consumed, portion-used (inventory), fell-asleep, woke (sleep), through their
//!             owners' types
//! publishes   portions(world, item)  how many portions a unit of a kind is eaten in (ARC-375): read
//!                                    by consumption to decide a bite
//!             felt_hunger, felt_hunger::next_change   the feeling, and when its band next changes: read by
//!                                    motivation for the food urge; the second is never disclosed
//! discloses   needs                 to its holder only: levels, words, mode, rates, restore, the
//!                                   nourishment of each kind they carry and, for a reserve, its kcal;
//!                                   under three-process, sleepiness { kss_tenths, word } while awake;
//!                                   under meal-swells, felt_hunger
//! refuses     a form of the other model, a reserve above daily use, or usual meal times for somebody
//!             without a reserve, when genesis is reduced
//!             (InvalidGenesisContent)
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod codec;
mod disclose;

pub mod component;
pub mod event;
pub mod falling_asleep;
pub mod feeling;
pub mod felt;
pub mod felt_hunger;
pub mod food_energy;
pub mod given_meals;
pub mod interactions;
pub mod level;
pub mod occasion;
pub mod portion;
pub mod rested;
pub mod section;
pub mod sleepiness;
pub mod system;
pub mod three_process;
pub mod usual_meals;
pub mod waking;
pub mod watch;

pub use component::{Hunger, Needs, Nourishment};
pub use event::{NeedsAssigned, NourishmentAssigned, StartingHunger, UsualMealsGiven};
pub use felt_hunger::felt_hunger;
pub use food_energy::{Quantity, QuantityUnit, Reserve, Serving};
pub use given_meals::{GivenMeals, GivenRefused};
pub use level::{Curve, HungerWord, Level, Mode, Need, Rates, TirednessWord};
pub use portion::portions;
pub use section::{AuthoredNeeds, SECTION_KIND};
pub use system::{
    INITIAL_ENERGY_OUT_OF_RANGE, MODEL_MISMATCH, NO_RESERVE, NeedsSystem, PORTION_COUNT_DIFFERS,
};
pub use three_process::{SleepinessWord, ThreeProcess};
