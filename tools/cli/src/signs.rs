//! Whether a shop's sign says what the shifts make true (`ARC-424`; `pr-drive-remembers-shops.md` §4.3).
//!
//! `economy` publishes the sign and `employment` makes the goods, and neither knows the other's part. In a world whose shops
//! have signs, `mineworld validate` refuses a shop whose sign announces goods when no shift ends, leaves out the end of a shift
//! that makes goods for its organization, or says nothing of goods although one does. A shop may be meant to have a wrong sign
//! and say so (`sign_may_be_wrong: true`). `mineworld run` judges nothing and prints every difference, meant or not.

use std::collections::BTreeSet;

use mineworld_contracts::EntityKey;
use mineworld_economy::Shop;
use mineworld_employment::Employment;
use mineworld_kernel::WorldRead;
use mineworld_schedule::TimeOfDay;

/// A shop whose sign and shifts differ.
#[derive(Debug)]
pub struct Untrue {
    shop: EntityKey,
    /// Every difference, worded.
    says: Vec<String>,
    /// Its author wants it so.
    meant: bool,
}

/// Every shop with a sign that differs from the shifts, by its place; none in a world without signs.
pub fn untrue(world: &WorldRead<'_>) -> Vec<Untrue> {
    let mut found: Vec<Untrue> = world
        .components::<Shop>()
        .filter_map(|(place, shop)| {
            let sign = shop.sign()?;
            let made: BTreeSet<TimeOfDay> = world
                .components::<Employment>()
                .map(|(_, employment)| employment.job())
                .filter(|job| job.employer() == shop.operator() && !job.produces().is_empty())
                .map(|job| job.until())
                .collect();
            let said: BTreeSet<TimeOfDay> = sign
                .goods_at()
                .map(|goods| goods.times().iter().copied().collect())
                .unwrap_or_default();
            let says: Vec<String> = said
                .difference(&made)
                .map(|time| {
                    format!("announces goods at {time}, when no shift that makes them ends")
                })
                .chain(
                    made.difference(&said)
                        .map(|time| format!("leaves out the goods a shift brings at {time}")),
                )
                .collect();
            (!says.is_empty()).then(|| Untrue {
                shop: world
                    .entity(place)
                    .expect("a shop stands in a place")
                    .key()
                    .clone(),
                says,
                meant: shop.sign_may_be_wrong(),
            })
        })
        .collect();
    found.sort_by(|a, b| a.shop.cmp(&b.shop));
    found
}

/// One line for each.
pub fn lines(untrue: &[Untrue]) -> Vec<String> {
    untrue
        .iter()
        .map(|each| {
            let meant = if each.meant { " (meant)" } else { "" };
            format!(
                "the sign of '{}' {}{meant}",
                each.shop,
                each.says.join("; ")
            )
        })
        .collect()
}

/// Refuses a world with a sign that differs from the shifts and is not meant to.
pub fn check(world: &WorldRead<'_>) -> Result<(), String> {
    let mut untrue = untrue(world);
    untrue.retain(|each| !each.meant);
    if untrue.is_empty() {
        return Ok(());
    }
    Err(format!(
        "[mineworld] {}; write `goods_at` as the shifts make it, or `sign_may_be_wrong: true` at the shop",
        lines(&untrue).join("; ")
    ))
}
