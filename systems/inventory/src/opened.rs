//! Partly used units: one unit of a kind divided into equal portions, used one portion at a time
//! (`ARC-375`; `pr-fe-d-eat-by-portion.md` §§3.2–3.3).
//!
//! ```text
//! Portions       a count of portions, 1 … MAX_PORTIONS, checked when built and when decoded
//! OpenedUnits    on a holder: per kind at most one opened unit { item, left, of }, 1 ≤ left < of
//! portion-used   { holder, item, of, left }: one portion of a unit divided into `of` was used up and
//!                `left` remain (0: the unit is gone, with its last portion)
//! intact         count − 1 if a unit of the kind is opened: what may move or be used whole
//! ```
//!
//! The vocabulary is domain-neutral: a portion is "one of `of` equal shares of a unit". Inventory never
//! sees what a share is worth; the pack that states `portion-used` decides `of` (consumption, from
//! needs' published rule), and inventory still decides whether the portion may be used (`ARC-26`).
//! An opened unit is still one unit held: [`Holdings::count`] counts it, and it takes a hand.

use core::num::NonZeroU32;

use mineworld_contracts::{EntityId, EntityType, ItemId, Rejection, RejectionCode, Visibility};
use mineworld_kernel::{Emission, WorldRead, owned_component};
use serde::{Deserialize, Serialize};

use crate::admit::is_holder;
use crate::codec;
use crate::component::Holdings;
use crate::event::PortionUsed;
use crate::system::InventorySystem;

/// The most portions a unit may be divided into: the largest number a pack can ask for (needs' 100 000
/// kcal at a 1 kcal meal). A published constant.
pub const MAX_PORTIONS: u32 = 100_000;

/// A move or a whole use that would take a holder's opened unit: only intact units move or are used
/// whole, and the opened one stays with its holder until its last portion is used (Q-FEd-3).
pub const UNIT_OPENED: RejectionCode = RejectionCode::from_static("inventory-unit-opened");

/// A count of portions, `1 ..= MAX_PORTIONS`; refused, never clamped, outside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct Portions(NonZeroU32);

impl Portions {
    /// The single portion: a unit used whole.
    pub const ONE: Self = Self(NonZeroU32::MIN);

    /// `count` portions, or [`None`] outside `1 ..= MAX_PORTIONS`.
    pub const fn new(count: u32) -> Option<Self> {
        if count > MAX_PORTIONS {
            return None;
        }
        match NonZeroU32::new(count) {
            Some(count) => Some(Self(count)),
            None => None,
        }
    }

    /// How many.
    pub const fn get(self) -> u32 {
        self.0.get()
    }
}

impl TryFrom<u32> for Portions {
    type Error = String;

    fn try_from(count: u32) -> Result<Self, Self::Error> {
        Self::new(count).ok_or_else(|| format!("portions are 1 … {MAX_PORTIONS}, not {count}"))
    }
}

impl From<Portions> for u32 {
    fn from(portions: Portions) -> Self {
        portions.get()
    }
}

/// One opened unit of a kind: `left` of its `of` portions remain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawOpened")]
pub struct Opened {
    item: ItemId,
    left: Portions,
    of: Portions,
}

#[derive(Deserialize)]
struct RawOpened {
    item: ItemId,
    left: Portions,
    of: Portions,
}

impl TryFrom<RawOpened> for Opened {
    type Error = String;

    fn try_from(raw: RawOpened) -> Result<Self, Self::Error> {
        if raw.left >= raw.of {
            return Err(format!(
                "an opened unit has fewer portions left than it had, not {} of {}",
                raw.left.get(),
                raw.of.get()
            ));
        }
        Ok(Self {
            item: raw.item,
            left: raw.left,
            of: raw.of,
        })
    }
}

impl Opened {
    /// Which kind.
    pub const fn item(&self) -> ItemId {
        self.item
    }

    /// How many portions remain: at least one, fewer than [`of`](Self::of).
    pub const fn left(&self) -> Portions {
        self.left
    }

    /// How many portions the unit was divided into: at least two.
    pub const fn of(&self) -> Portions {
        self.of
    }
}

/// A holder's opened units, in item order, at most one per kind; absent when none is open.
///
/// Written only by this pack's reduction of `portion-used`; built only through
/// [`OpenedUnits::setting`] and [`OpenedUnits::closing`], which keep the order and the invariants.
///
/// Decoding (a snapshot, a save) checks the list as well as each entry: strictly in item order, so at most
/// one per kind. An unsorted or duplicated list — a corrupt or hand-edited save — is refused with a named
/// error rather than loaded, so a lookup by binary search can never silently miss.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawOpenedUnits")]
pub struct OpenedUnits {
    opened: Vec<Opened>,
}

#[derive(Deserialize)]
struct RawOpenedUnits {
    opened: Vec<Opened>,
}

impl TryFrom<RawOpenedUnits> for OpenedUnits {
    type Error = String;

    fn try_from(raw: RawOpenedUnits) -> Result<Self, Self::Error> {
        if let Some(pair) = raw
            .opened
            .windows(2)
            .find(|pair| pair[0].item >= pair[1].item)
        {
            return Err(format!(
                "opened-units must list each kind once, in item order: {} then {}",
                pair[0].item, pair[1].item
            ));
        }
        Ok(Self { opened: raw.opened })
    }
}

owned_component! {
    component = OpenedUnits,
    owner = InventorySystem,
    component_type = "opened-units",
    schema_version = 1,
}

impl OpenedUnits {
    /// Every opened unit, in item order.
    pub fn opened(&self) -> &[Opened] {
        &self.opened
    }

    /// The opened unit of `item`, if one is.
    pub fn of(&self, item: ItemId) -> Option<&Opened> {
        self.opened
            .binary_search_by_key(&item, |opened| opened.item)
            .ok()
            .map(|at| &self.opened[at])
    }

    /// Whether no unit is open.
    pub fn is_empty(&self) -> bool {
        self.opened.is_empty()
    }

    /// These units with `item`'s opened unit at `left` of `of`, opening it if none was.
    fn setting(&self, item: ItemId, left: Portions, of: Portions) -> Self {
        let mut next = self.clone();
        let opened = Opened { item, left, of };
        match next.opened.binary_search_by_key(&item, |o| o.item) {
            Ok(at) => next.opened[at] = opened,
            Err(at) => next.opened.insert(at, opened),
        }
        next
    }

    /// These units without `item`'s opened unit.
    fn closing(&self, item: ItemId) -> Self {
        let mut next = self.clone();
        next.opened.retain(|opened| opened.item != item);
        next
    }
}

/// The opened unit of `item` that `holder` holds, if any.
fn opened_of(world: &WorldRead<'_>, holder: EntityId, item: ItemId) -> Option<Opened> {
    world
        .component::<OpenedUnits>(holder)
        .and_then(|units| units.of(item).copied())
}

/// How many units of `item` `holder` holds intact: [`Holdings::count`] less the opened one, if any.
/// What may be moved or used whole.
pub fn intact(world: &WorldRead<'_>, holder: EntityId, item: ItemId) -> u32 {
    let count = world
        .component::<Holdings>(holder)
        .map_or(0, |held| held.count(item));
    count.saturating_sub(u32::from(opened_of(world, holder, item).is_some()))
}

/// Whether `holder` may give up `count` intact units of `item`: [`Rejection::PreconditionFailed`] when
/// fewer are held at all, [`UNIT_OPENED`] when the shortfall is only the opened unit.
pub(crate) fn admit_intact(
    world: &WorldRead<'_>,
    holder: EntityId,
    item: ItemId,
    count: u32,
) -> Result<(), Rejection> {
    let held = world
        .component::<Holdings>(holder)
        .map_or(0, |held| held.count(item));
    if held < count {
        return Err(Rejection::PreconditionFailed);
    }
    if intact(world, holder, item) < count {
        return Err(Rejection::System {
            code: UNIT_OPENED,
            detail: Some("an opened unit stays with its holder until it is used up".to_owned()),
        });
    }
    Ok(())
}

/// Whether one portion of `item`, a unit divided into `of`, may be used from `holder`'s holdings, and
/// how many portions of that unit would then be left: the whole of what this pack refuses about a
/// portion. Asked by a consuming pack's `validate`, by [`use_portion`], and again at reduction.
///
/// It uses the holder's opened unit of `item` when there is one, and otherwise opens an intact one.
///
/// # Errors
///
/// [`Rejection::PreconditionFailed`]: `holder` not a living Person; `item` not a declared kind; none of
/// `item` held; `of` below two; or an opened unit of `item` divided otherwise than into `of`.
pub fn admit_portion(
    world: &WorldRead<'_>,
    holder: EntityId,
    item: ItemId,
    of: Portions,
) -> Result<u32, Rejection> {
    let person = world
        .entity(holder)
        .is_some_and(|record| record.entity_type() == EntityType::Person);
    if !person
        || !is_holder(world, holder)
        || !mineworld_item::is_declared(world, item)
        || of.get() < 2
    {
        return Err(Rejection::PreconditionFailed);
    }
    let held = world
        .component::<Holdings>(holder)
        .map_or(0, |held| held.count(item));
    if held == 0 {
        return Err(Rejection::PreconditionFailed);
    }
    match opened_of(world, holder, item) {
        Some(opened) if opened.of != of => Err(Rejection::PreconditionFailed),
        Some(opened) => Ok(opened.left.get() - 1),
        None => Ok(of.get() - 1),
    }
}

/// The checked constructor: one portion of `item`, a unit divided into `of`, used from `holder`'s
/// holdings, as this pack's [`PortionUsed`], ready to record.
///
/// The only way another pack states the fact (`ARC-26`) — `consumption`, when somebody eats one meal
/// of a kind bigger than a meal. Asks [`admit_portion`] first, which also gives `left`. Visible to the
/// holder.
///
/// # Errors
///
/// What [`admit_portion`] refuses.
pub fn use_portion(
    world: &WorldRead<'_>,
    holder: EntityId,
    item: ItemId,
    of: Portions,
) -> Result<Emission, Rejection> {
    let left = admit_portion(world, holder, item, of)?;
    Ok(Emission::new::<PortionUsed>(
        codec::encode(&PortionUsed::new(holder, item, of, left)),
        Visibility::Participants,
    )
    .about(vec![holder])
    .with_participants(vec![holder]))
}

/// The holder's holdings and opened units after `used`, or why they may not change: the owner's
/// decision at reduction (`ARC-26`). Re-asks [`admit_portion`] and requires the fact's `left` to be
/// what it computes; with none left the opened entry and the unit leave together.
pub(crate) fn after_portion(
    world: &WorldRead<'_>,
    used: &PortionUsed,
) -> Result<(Holdings, OpenedUnits), Rejection> {
    let left = admit_portion(world, used.holder(), used.item(), used.of())?;
    if left != used.left() {
        return Err(Rejection::PreconditionFailed);
    }
    let holdings = world
        .component::<Holdings>(used.holder())
        .cloned()
        .unwrap_or_default();
    let opened = world
        .component::<OpenedUnits>(used.holder())
        .cloned()
        .unwrap_or_default();
    match Portions::new(left) {
        Some(left) => Ok((holdings, opened.setting(used.item(), left, used.of()))),
        None => {
            let holdings = holdings
                .removing(used.item(), 1)
                .ok_or(Rejection::PreconditionFailed)?;
            Ok((holdings, opened.closing(used.item())))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `Portions` holds 1 … 100 000 and refuses, never clamps, anything else — built or decoded; an
    /// opened unit has fewer left than it had.
    #[test]
    fn portions_and_opened_units_are_checked_when_built_and_decoded() {
        assert_eq!(Portions::new(0), None);
        assert_eq!(Portions::new(1), Some(Portions::ONE));
        assert_eq!(
            Portions::new(MAX_PORTIONS).map(Portions::get),
            Some(100_000)
        );
        assert_eq!(Portions::new(MAX_PORTIONS + 1), None);
        assert!(serde_json::from_str::<Portions>("100000").is_ok());
        assert!(serde_json::from_str::<Portions>("100001").is_err());
        assert!(serde_json::from_str::<Portions>("0").is_err());
        let item = ItemId::new(EntityId::from_raw(7), EntityType::Item).expect("an item");
        let opened = |left: u32, of: u32| {
            serde_json::from_value::<Opened>(
                serde_json::json!({ "item": item, "left": left, "of": of }),
            )
        };
        assert!(opened(2, 3).is_ok());
        assert!(opened(3, 3).is_err(), "left below of");
        assert!(opened(0, 3).is_err(), "at least one left");
    }

    /// A saved `opened-units` list is refused unless it is strictly in item order — unsorted or with a kind
    /// twice — with an error naming the rule, so a corrupt save never loads into a list whose binary
    /// search would silently miss; a sorted list loads, and an empty one is an empty value.
    #[test]
    fn a_saved_list_out_of_order_or_with_a_kind_twice_is_refused_by_name() {
        let item = |raw| ItemId::new(EntityId::from_raw(raw), EntityType::Item).expect("an item");
        let entry =
            |raw, left: u32| serde_json::json!({ "item": item(raw), "left": left, "of": 3 });
        let list = |entries: Vec<serde_json::Value>| {
            serde_json::from_value::<OpenedUnits>(serde_json::json!({ "opened": entries }))
        };
        let sorted = list(vec![entry(4, 2), entry(9, 1)]).expect("a sorted list loads");
        assert_eq!(sorted.of(item(9)).map(|o| o.left().get()), Some(1));
        for (what, entries) in [
            ("unsorted", vec![entry(9, 1), entry(4, 2)]),
            ("a kind twice", vec![entry(4, 2), entry(4, 1)]),
        ] {
            let refused = list(entries).expect_err(what).to_string();
            assert!(
                refused.contains("opened-units must list each kind once, in item order"),
                "{what}: {refused}"
            );
        }
        assert!(list(Vec::new()).expect("empty").is_empty());
    }
}
