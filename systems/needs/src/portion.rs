//! Food is eaten by the portion (`docs/DECISIONS.md` `ARC-375`; `pr-fe-d-eat-by-portion.md` §§3.1, 3.3).
//!
//! ```text
//! M            the world's base `meal_kcal`, food-energy only (600 by default)
//! n(K)         max(1, ⌈K/M⌉) portions for a kind of K kcal per unit; 1 when unitless, without needs,
//!              or for a kind with no nourishment — a property of the kind, never of the eater
//! j            of − left: the portion a `portion-used` fact used, numbered in the order eaten
//! k_j          ⌊K·j/n⌋ − ⌊K·(j−1)/n⌋ kcal, in u64; the portions of one unit add up to exactly K
//! ```
//!
//! Consumption asks [`portions`] to decide a bite, and states inventory's `portion-used` for `n ≥ 2`;
//! this pack folds that fact with [`portion_fed`]. `M` and every `K` are genesis facts, so `n` never
//! changes for a save's life and an opened unit can always be eaten to the end.

use mineworld_contracts::ItemId;
use mineworld_inventory::{PortionUsed, Portions};
use mineworld_kernel::WorldRead;

use crate::component::Nourishment;
use crate::food_energy::{portion_kcal, portions_of};
use crate::interactions::{HungerModel, base_parameters};

/// How many portions a unit of `item` is eaten in: `n(K)` for a food-energy kind in a food-energy world,
/// and one — a whole unit, as before portions — when needs is not installed, the world is unitless, or
/// the kind has no nourishment (`ARC-375`).
pub fn portions(world: &WorldRead<'_>, item: ItemId) -> Portions {
    let base = base_parameters(world);
    if base.hunger_model != HungerModel::FoodEnergy {
        return Portions::ONE;
    }
    match world.component::<Nourishment>(item.entity_id()) {
        Some(Nourishment::FoodEnergy { energy_kcal, .. }) => {
            Portions::new(portions_of(*energy_kcal, base.meal_kcal))
                .expect("1 ≤ ⌈K/M⌉ ≤ 100 000 for K ≤ 100 000 and M ≥ 1")
        }
        _ => Portions::ONE,
    }
}

/// The kcal `used` gives its eater: portion `j = of − left` of the kind's `K`, or [`None`] when the
/// fact cannot be folded — its `of` is not what [`portions`] says for the kind (a stater's bug: `M` and
/// `K` are fixed at genesis), or `left` is not below `of`. A kind with no food-energy nourishment gives
/// `Some(0)`: nothing to fold.
pub(crate) fn portion_fed(world: &WorldRead<'_>, used: &PortionUsed) -> Option<u32> {
    if used.of() != portions(world, used.item()) {
        return None;
    }
    let of = used.of().get();
    let j = of.checked_sub(used.left())?;
    match world.component::<Nourishment>(used.item().entity_id()) {
        Some(Nourishment::FoodEnergy { energy_kcal, .. }) => portion_kcal(*energy_kcal, of, j),
        _ => Some(0),
    }
}
