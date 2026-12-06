//! `shove`: whether one may happen, and what it becomes (step-11 SD-O15; QB-8: no `Busy`).
//!
//! ```text
//! validate   the payload decodes                                          PreconditionFailed
//!            the actor is a living Person with a position                 PreconditionFailed
//!            the target is a different, living Person                     NoSupportedInteraction
//!            the target stands at a position in a shaped place            TargetUnavailable
//!            the declared requirement: same place, within 1 000 mm        TooFarAway
//! resolve    person-shoved { by, person }, then presence's arrivals() for the target 500 mm on,
//!            straight away from the shover — resolved by the registered resolvers like any arrival;
//!            where that lands the target at no point a route can start from and lead back from
//!            ([`Starts`], Q-S34d1-3, F-Ni-3),
//!            the shove is shortened in LATTICE (50 mm) steps to the farthest such point, and with
//!            none it moves nobody (person-shoved alone)
//! ```
//!
//! Bodies never writes a position: presence records the shoved person's arrival, and presence's
//! constructor asks this pack's own resolver first, so walls stop them, the people behind them are
//! nudged within the bounds of `ARC-39`'s note, and objects are pushed or block (`ARC-39` note 2).

use mineworld_contracts::{
    ActionIntent, EntityId, EntityType, Event, LifecycleState, LocalPosition, Location,
    Millimetres, PersonId, Rejection,
};
use mineworld_kernel::{Emission, KernelError, SystemIdentity, WorldRead};
use mineworld_presence::{Arrived, Presence, PresenceSystem, arrivals};

use crate::action::{Shove, shove_requirement};
use crate::anchoring::holds;
use crate::codec;
use crate::component::PlaceShape;
use crate::event::{PersonShoved, person_shoved};
use crate::footprint::Placed;
use crate::geometry::{LATTICE, Point, SHOVE_DISTANCE, distance2, scaled_down};
use crate::launch::{read, standing};
use crate::objects::lying_in;
use crate::route::Starts;
use crate::system::refused;

/// Whether `target` is somebody a person could shove: a living Person other than `actor`.
fn shovable(world: &WorldRead<'_>, actor: EntityId, target: EntityId) -> bool {
    target != actor
        && world.entity(target).is_some_and(|record| {
            record.entity_type() == EntityType::Person
                && record.lifecycle() != LifecycleState::Destroyed
        })
}

/// Where `target` stands, and whether a shove can move them: a position, in a shaped place, and not
/// held there by an anchoring pack (SD-b-4). `validate` and the offer both ask this (I-b-2).
pub(crate) fn has_body(world: &WorldRead<'_>, target: EntityId) -> (Option<Location>, bool) {
    let there = world.component::<Presence>(target).map(Presence::location);
    let available = there.is_some_and(|location| {
        location.local().is_some()
            && world
                .component::<PlaceShape>(location.place().entity_id())
                .is_some()
    }) && !holds(world, target);
    (there, available)
}

/// SD-O15's `validate`, in order.
pub(crate) fn validate(world: &WorldRead<'_>, intent: &ActionIntent) -> Result<(), Rejection> {
    let _: Shove = read(intent)?;
    let here = standing(world, intent.actor())?;
    let target = intent.target().ok_or(Rejection::NoSupportedInteraction)?;
    if !shovable(world, intent.actor(), target) {
        return Err(Rejection::NoSupportedInteraction);
    }
    let (there, available) = has_body(world, target);
    shove_requirement().evaluate(&here, there.as_ref(), available)
}

/// The shove: who shoved whom, then the shoved person's arrival 500 mm on, through presence.
pub(crate) fn resolve(
    world: &WorldRead<'_>,
    intent: &ActionIntent,
) -> Result<Vec<Emission>, KernelError> {
    validate(world, intent).map_err(|reason| refused(PersonShoved::EVENT_TYPE, reason))?;
    let here = standing(world, intent.actor())
        .map_err(|reason| refused(PersonShoved::EVENT_TYPE, reason))?;
    let target = intent.target().expect("a target, checked by validate");
    let there = world
        .component::<Presence>(target)
        .map(Presence::location)
        .expect("the target stands somewhere, checked by validate");
    let (from, at) = (ground(&here), ground(&there));
    // Scaled by 500 / ⌈|d|⌉, each component truncated toward zero, so the shove asks for at most
    // SHOVE_DISTANCE (a floor of |d| could make it a fraction of a millimetre longer).
    let d = at.minus(from);
    let squared = distance2(d, Point::new(0, 0));
    let floor = squared.isqrt();
    let length = if floor * floor == squared {
        floor
    } else {
        floor + 1
    }
    .max(1);
    let local = there.local().expect("a position, checked by validate");
    let toward = |distance: i32| {
        let on = at.plus(scaled_down(d, i64::from(distance), length));
        let to = Location::in_place(there.place()).with_local(LocalPosition::new(
            Millimetres::new(on.x),
            Millimetres::new(on.y),
            local.z(),
        ));
        match there.facing() {
            Some(facing) => to.with_facing(facing),
            None => to,
        }
    };
    let person = |entity| {
        PersonId::new(entity, EntityType::Person)
            .map_err(|_| refused(PersonShoved::EVENT_TYPE, Rejection::PreconditionFailed))
    };
    let (by, shoved) = (person(intent.actor())?, person(target)?);
    let mut facts = vec![person_shoved(by, shoved, there.place())];
    facts.extend(startable_arrival(world, shoved, &there, toward)?);
    Ok(facts)
}

/// The shoved person's arrival facts. A person moved by someone else lands only where a route can start
/// and lead back to where they stood (Q-S34d1-3; `ARC-330` notes 2026-11-29 and F-Ni-3): the full shove
/// as presence's resolvers resolve it when its landing passes [`Starts`]; otherwise the farthest shorter
/// shove along the same line whose resolved landing passes, tried every [`LATTICE`] (the planner's own
/// point spacing, so no startable point is stepped over at a finer grain than the planner sees); with
/// none, no arrival — the shove moves nobody.
///
/// The full shove's refusal is the shove's refusal; a shorter try that presence refuses is skipped.
fn startable_arrival(
    world: &WorldRead<'_>,
    shoved: PersonId,
    there: &Location,
    toward: impl Fn(i32) -> Location,
) -> Result<Vec<Emission>, KernelError> {
    let full = arrivals(world, shoved, toward(SHOVE_DISTANCE.value())).map_err(|reason| {
        KernelError::FactRefusedByOwner {
            system: PresenceSystem::ID,
            event_type: Arrived::EVENT_TYPE,
            reason,
        }
    })?;
    let (place, was) = (there.place(), ground(there));
    let room = world
        .component::<PlaceShape>(place.entity_id())
        .expect("a shaped place, checked by validate")
        .room();
    let placed: Vec<Placed> = lying_in(world, place)
        .into_iter()
        .map(|(_, placed)| placed)
        .collect();
    let starts = Starts::new(&room, &placed);
    let passes =
        |emitted: &[Emission]| landed(emitted).is_some_and(|reached| starts.lands(was, reached));
    if passes(&full) {
        return Ok(full);
    }
    let step = LATTICE.value();
    Ok((1..SHOVE_DISTANCE.value() / step)
        .rev()
        .map(|steps| steps * step)
        .filter_map(|distance| arrivals(world, shoved, toward(distance)).ok())
        .find(|emitted| passes(emitted))
        .unwrap_or_default())
}

/// Where the shoved person's own arrival puts them: the first `arrived` [`arrivals`] returns, in the
/// planner's points. First by presence's contract: `arrivals` states `arrived { person, reached }` before
/// any other person moved or `stopped-short` (`mineworld_presence::arrivals`, its fact order, item 4).
fn landed(emitted: &[Emission]) -> Option<Point> {
    let first = emitted.first()?;
    let arrived: Arrived = codec::event_payload(first.record()).ok()?;
    let local = arrived.location().local()?;
    Some(Point::new(local.x().value(), local.y().value()))
}

fn ground(location: &Location) -> Point {
    let local = location.local().expect("a position, checked by validate");
    Point::new(local.x().value(), local.y().value())
}
