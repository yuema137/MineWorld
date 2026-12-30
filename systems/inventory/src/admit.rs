//! What holdings may take: the one rule, asked by every pack that decides a change and by this pack
//! again when it reduces one (`ARC-26`).

use mineworld_contracts::{
    EntityId, EntityType, ItemId, LifecycleState, PlaceId, Rejection, Visibility,
};
use mineworld_kernel::{Emission, WorldRead};
use mineworld_sdk::participants::people;

use crate::codec;
use crate::component::Holdings;
use crate::event::{ItemsConsumed, ItemsProduced, ItemsTransferred, Stocked};
use crate::opened::admit_intact;

/// How many items a person can carry, every kind together.
///
/// An organization is not bounded. The bound exists because nothing in MVP-0 uses an item up: a person
/// nobody drives is given things and never gives, and without a bound such a person absorbs the
/// town's items within a month (step-10 F-39). With six, every seat keeps giving and the undriven
/// person ends holding six (`ARC-37` item 5). A published constant, not world configuration (the
/// `ARC-26` note's rule).
pub const PERSON_CAPACITY: u32 = 6;

/// Whether `entity` may hold anything: a living Person, Organization or Place.
///
/// A Place holds what has been put down in it (S35 N-h R4): a bound on carrying with no way to put a
/// thing down leaves a full person stuck for ever (F-Ng-2), and every carrying model compared in the
/// design has one.
pub(crate) fn is_holder(world: &WorldRead<'_>, entity: EntityId) -> bool {
    world.entity(entity).is_some_and(|record| {
        matches!(
            record.entity_type(),
            EntityType::Person | EntityType::Organization | EntityType::Place
        ) && record.lifecycle() != LifecycleState::Destroyed
    })
}

/// How many items `holder` can carry in all, every kind together: [`PERSON_CAPACITY`] for a Person,
/// [`None`] (unbounded) for an Organization or a Place. What inventory discloses as `capacity`, so no
/// controller hard-codes the bound.
pub fn capacity(world: &WorldRead<'_>, holder: EntityId) -> Option<u32> {
    world
        .entity(holder)
        .is_some_and(|record| record.entity_type() == EntityType::Person)
        .then_some(PERSON_CAPACITY)
}

/// Whether `holder` can take `count` more items: a living Organization or Place always, a living
/// Person only within [`PERSON_CAPACITY`], anything else never.
///
/// The question a pack asks to say whether somebody is available to be given to, without asking
/// anything else about the transfer.
pub fn can_take(world: &WorldRead<'_>, holder: EntityId, count: u32) -> bool {
    let Some(record) = world.entity(holder) else {
        return false;
    };
    if !is_holder(world, holder) {
        return false;
    }
    if record.entity_type() != EntityType::Person {
        return true;
    }
    let held = world
        .component::<Holdings>(holder)
        .map_or(0, Holdings::total);
    held + u64::from(count) <= u64::from(PERSON_CAPACITY)
}

/// Whether holdings may take this transfer: the whole of what this pack refuses about one.
///
/// Asked at three moments — by a deciding pack's `validate`, by [`transfer`] before a fact is built,
/// and by this pack's reduction before anything is written — so the three cannot come to disagree.
/// It reads only.
///
/// # Errors
///
/// - [`Rejection::PreconditionFailed`]: a count of zero; `from` and `to` the same; either not a living
///   Person or Organization; `item` not a declared kind; `from` holding fewer than `count`.
/// - [`Rejection::System`] [`UNIT_OPENED`](crate::UNIT_OPENED): `from` holds `count` only by counting
///   its opened unit of `item`, which stays with it (`ARC-375`): only intact units move.
/// - [`Rejection::TargetUnavailable`]: `to` cannot take `count` more ([`can_take`]).
pub fn admit_transfer(
    world: &WorldRead<'_>,
    from: EntityId,
    to: EntityId,
    item: ItemId,
    count: u32,
) -> Result<(), Rejection> {
    if count == 0 || from == to || !is_holder(world, from) || !is_holder(world, to) {
        return Err(Rejection::PreconditionFailed);
    }
    if !mineworld_item::is_declared(world, item) {
        return Err(Rejection::PreconditionFailed);
    }
    admit_intact(world, from, item, count)?;
    if !can_take(world, to, count) {
        return Err(Rejection::TargetUnavailable);
    }
    Ok(())
}

/// The checked constructor: `count` of `item` from `from` to `to`, as this pack's
/// [`ItemsTransferred`], ready to record.
///
/// The only way another pack states the fact (`ARC-26`): it must declare the emission and depend on
/// this pack, and it gets the bytes, the audience and the participants from here. Asks
/// [`admit_transfer`] first, so a pack that follows the contract cannot record a transfer this pack
/// would refuse.
///
/// # Errors
///
/// What [`admit_transfer`] refuses.
pub fn transfer(
    world: &WorldRead<'_>,
    from: EntityId,
    to: EntityId,
    item: ItemId,
    count: u32,
) -> Result<Emission, Rejection> {
    admit_transfer(world, from, to, item, count)?;
    Ok(Emission::new::<ItemsTransferred>(
        codec::encode(&ItemsTransferred::new(from, to, item, count)),
        Visibility::Participants,
    )
    .about(vec![from, to])
    .with_participants(people(world, [from, to])))
}

/// The checked constructor of a transfer **heard in `place`**: [`transfer`]'s fact, heard by everybody
/// in the place and located there. For putting a thing down in a place and picking one up from it
/// (S35 N-h R4), which happen in plain view.
///
/// # Errors
///
/// What [`admit_transfer`] refuses.
pub fn transfer_in_place(
    world: &WorldRead<'_>,
    from: EntityId,
    to: EntityId,
    item: ItemId,
    count: u32,
    place: PlaceId,
) -> Result<Emission, Rejection> {
    admit_transfer(world, from, to, item, count)?;
    Ok(Emission::new::<ItemsTransferred>(
        codec::encode(&ItemsTransferred::new(from, to, item, count)),
        Visibility::Place(place),
    )
    .about(vec![from, to])
    .with_participants(people(world, [from, to]))
    .at_place(place))
}

/// Whether holdings may take `count` of `item` coming into being in `holder`'s hands: the whole of
/// what this pack refuses about production (`ARC-38` item 1).
///
/// Asked by a producing pack before it states the fact, by [`produce`], and again by this pack's
/// reduction. A person still carries at most [`PERSON_CAPACITY`]: production is not a way past it.
///
/// # Errors
///
/// - [`Rejection::PreconditionFailed`]: a count of zero; `holder` not a living Person or Organization;
///   `item` not a declared kind.
/// - [`Rejection::TargetUnavailable`]: `holder` cannot take `count` more ([`can_take`]).
pub fn admit_production(
    world: &WorldRead<'_>,
    holder: EntityId,
    item: ItemId,
    count: u32,
) -> Result<(), Rejection> {
    // A place holds what is put down in it, never what is made: no producing pack makes things into a room.
    let is_place = world
        .entity(holder)
        .is_some_and(|record| record.entity_type() == EntityType::Place);
    if count == 0
        || is_place
        || !is_holder(world, holder)
        || !mineworld_item::is_declared(world, item)
    {
        return Err(Rejection::PreconditionFailed);
    }
    if !can_take(world, holder, count) {
        return Err(Rejection::TargetUnavailable);
    }
    Ok(())
}

/// The checked constructor: `count` of `item` produced into `holder`'s holdings, as this pack's
/// [`ItemsProduced`], ready to record.
///
/// The only way another pack states the fact (`ARC-26`) — `employment`, when a shift ends. Asks
/// [`admit_production`] first. Visible to the holder.
///
/// # Errors
///
/// What [`admit_production`] refuses.
pub fn produce(
    world: &WorldRead<'_>,
    holder: EntityId,
    item: ItemId,
    count: u32,
) -> Result<Emission, Rejection> {
    admit_production(world, holder, item, count)?;
    Ok(held_fact::<ItemsProduced>(
        world,
        codec::encode(&ItemsProduced::new(holder, item, count)),
        holder,
    ))
}

/// Whether holdings may give up `count` of `item` by its being used: the whole of what this pack
/// refuses about consumption (`ARC-38` item 1).
///
/// Asked by a consuming pack's `validate`, by [`consume`], and again by this pack's reduction.
///
/// # Errors
///
/// [`Rejection::PreconditionFailed`]: a count of zero; `holder` not a living Person or Organization;
/// `item` not a declared kind; `holder` holding fewer than `count`. [`Rejection::System`]
/// [`UNIT_OPENED`](crate::UNIT_OPENED) when `holder` holds `count` only by counting its opened unit:
/// a unit is used whole only intact; an opened one is used by the portion (`ARC-375`).
pub fn admit_consumption(
    world: &WorldRead<'_>,
    holder: EntityId,
    item: ItemId,
    count: u32,
) -> Result<(), Rejection> {
    if count == 0 || !is_holder(world, holder) || !mineworld_item::is_declared(world, item) {
        return Err(Rejection::PreconditionFailed);
    }
    admit_intact(world, holder, item, count)
}

/// The checked constructor: `count` of `item` used up from `holder`'s holdings, as this pack's
/// [`ItemsConsumed`], ready to record.
///
/// The only way another pack states the fact (`ARC-26`) — `consumption`, when somebody eats or
/// drinks. Asks [`admit_consumption`] first. Visible to the holder.
///
/// # Errors
///
/// What [`admit_consumption`] refuses.
pub fn consume(
    world: &WorldRead<'_>,
    holder: EntityId,
    item: ItemId,
    count: u32,
) -> Result<Emission, Rejection> {
    admit_consumption(world, holder, item, count)?;
    Ok(held_fact::<ItemsConsumed>(
        world,
        codec::encode(&ItemsConsumed::new(holder, item, count)),
        holder,
    ))
}

/// A fact about one holder's holdings: about them, and visible to them when they are a person, its only
/// participant. An organization or a place takes no part.
fn held_fact<E: mineworld_contracts::Event>(
    world: &WorldRead<'_>,
    payload: Vec<u8>,
    holder: EntityId,
) -> Emission {
    Emission::new::<E>(payload, Visibility::Participants)
        .about(vec![holder])
        .with_participants(people(world, [holder]))
}

/// Whether holdings may take a `stocked` fact: a living holder, a count of at least one, a declared
/// kind, and room for it.
///
/// Asked at reduction. The seed cannot ask about the kind, because every genesis fact is computed
/// before any is reduced (step-10 F-37); the reduction follows `item-kind-declared` in genesis order.
pub(crate) fn admit_stock(
    world: &WorldRead<'_>,
    holder: EntityId,
    item: ItemId,
    count: u32,
) -> Result<(), Rejection> {
    if count == 0 || !is_holder(world, holder) || !mineworld_item::is_declared(world, item) {
        return Err(Rejection::PreconditionFailed);
    }
    if !can_take(world, holder, count) {
        return Err(Rejection::TargetUnavailable);
    }
    Ok(())
}

/// A `stocked` fact, ready to record: visible to the holder, about the holder.
pub(crate) fn stocked(
    world: &WorldRead<'_>,
    holder: EntityId,
    item: ItemId,
    count: u32,
) -> Emission {
    Emission::new::<Stocked>(
        codec::encode(&Stocked::new(holder, item, count)),
        Visibility::Entities([holder].into_iter().collect()),
    )
    .about(vec![holder])
    .with_participants(people(world, [holder]))
}
