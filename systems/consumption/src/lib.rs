//! Eating and drinking what one carries.
//!
//! A **System Pack** (`docs/DECISIONS.md` `ARC-38`) that owns nothing. It decides whether a person may
//! eat or drink a held kind, and states the result in `inventory`'s vocabulary, through inventory's
//! checked constructor; inventory alone writes holdings, and still decides (`ARC-26`):
//!
//! ```text
//! provides    eat { item }       a held kind whose category is `food`
//!             drink { item }     a held kind whose category is `drink`
//! states      items-consumed     inventory's fact, through `mineworld_inventory::consume`, for a kind
//!                                eaten whole
//!             portion-used       through `mineworld_inventory::use_portion`, for a kind bigger than a
//!                                meal: one fact per eat, never both (ARC-375)
//! emits       meal-ended         { person, items, started }: to the eater alone, when the meal ends
//! offers      one complete eat or drink per edible or drinkable kind held, no target (ARC-34)
//! process     meal               one per eater: started by the first eat or drink, extended by each
//!                                later one to its instant + 20 min (food) or + 10 min (drink)
//! teaches     i-ate              what the eater had, from meal-ended (ARC-405)
//! owns        nothing            (no component; the meal Process's state is the pack's own)
//! depends on  inventory          (and reads item's ItemKind and needs' published `portions`, by crate
//!                                only: a world without needs eats whole units)
//! ```
//!
//! There is no spatial requirement: a person eats what they carry, wherever they are (step-10 QS-40).
//! Goods are never consumed. This is the interaction, not a need: nobody is hungry (step-10 QS-10).
//!
//! A meal occupies world time (`action-duration` D-AD-2): the effects of each act stay at its instant,
//! and the `meal` Process records how long the meal lasted. Nothing about it is disclosed to others
//! (`ARC-173`).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod codec;
mod offer;

pub mod action;
pub mod lesson;
pub mod meal;
pub mod system;

pub use action::{DRUNK, Drink, EATEN, Eat};
pub use meal::{DRINK_LENGTH, MEAL_LENGTH, MealEnded, MealProcess, MealState};
pub use system::ConsumptionSystem;
