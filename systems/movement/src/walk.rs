//! A walk, decided (`DECISIONS.md` `ARC-75`; step-11 SD-N1 … SD-N10): which places it passes through,
//! the route of each leg, and what one stride of the stride clock does (`ARC-391`).
//!
//! ```text
//! begin   walk-to:   the place chain (breadth-first over Passages, places in PlaceId order) and the
//!                    first leg's route; refused no-route when either is missing
//! step    a stride:  account the last stride (stopped short or displaced → re-plan; < 50 mm → a
//!                    stall); arrived? ; plan the leg if it is not planned; then one stride toward
//!                    the next waypoint, at most the walker's speed × 1 s and never past it, or the crossing at a
//!                    doorway — or the end of the walk
//! arrived the walker's own recorded arrival ends the walk when it is the destination
//! stand   a person's last leg ends at the stand point near them with the least walk + remaining
//!         gap, within PERSON_REACH (ARC-75 amendment 1)
//! ```
//!
//! Pure functions of the world as it stands and the walk as stored: nothing here reads a clock, the
//! time scale or a random source, and nothing writes. Integers only — squares in `i128`, roots by
//! `isqrt`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use mineworld_contracts::{
    EntityId, EntityType, LifecycleState, LocalPosition, Location, Millimetres, PersonId, PlaceId,
    Rejection, RejectionCode, Tag,
};
use mineworld_kernel::WorldRead;
use mineworld_presence::Presence;

use crate::action::{
    DOORWAY_REACH, Destination, PERSON_APPROACH, PERSON_REACH, REPLANS_MAX, STALL_PROGRESS,
    STALLS_MAX, TARGET_MOVED,
};
use crate::component::{Asked, DISCLOSED_WAYS, Passages, Walking, Way};
use crate::event::Ended;
use crate::settings::settings;
use crate::wayfinder::{self, RouteAnswer, RouteAsk};

/// Why a walk is refused when no way leads to its destination (step-11 note N-1): part of this pack's
/// public vocabulary, never renamed.
pub const NO_ROUTE: RejectionCode = RejectionCode::from_static("no-route");

/// The refusal for a destination no way leads to.
pub(crate) fn no_route(detail: &str) -> Rejection {
    Rejection::System {
        code: NO_ROUTE,
        detail: Some(detail.to_owned()),
    }
}

/// What one stride does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Step {
    /// One stride — or the crossing at a doorway — to `to`, the walk then stored as `walking`.
    Stride { to: Location, walking: Box<Walking> },
    /// The walk ends.
    End(Ended),
}

/// Where `person` is, as presence records it.
pub(crate) fn presence(world: &WorldRead<'_>, person: EntityId) -> Option<Location> {
    world.component::<Presence>(person).map(Presence::location)
}

/// The places to enter, in order, to get from `from` to `to` through passages — empty when they are
/// one place — or [`None`] when no chain of passages joins them. Breadth-first, neighbours in
/// `PlaceId` order, so the chain is the shortest and the same on every run.
pub(crate) fn places_to(world: &WorldRead<'_>, from: PlaceId, to: PlaceId) -> Option<Vec<PlaceId>> {
    if from == to {
        return Some(Vec::new());
    }
    let mut came_from: BTreeMap<PlaceId, PlaceId> = BTreeMap::new();
    let mut seen = BTreeSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some(place) = queue.pop_front() {
        let Some(passages) = world.component::<Passages>(place.entity_id()) else {
            continue;
        };
        for passage in passages.iter() {
            let next = passage.to();
            if !seen.insert(next) {
                continue;
            }
            came_from.insert(next, place);
            if next == to {
                let mut chain = vec![to];
                let mut at = to;
                while let Some(previous) = came_from.get(&at).copied().filter(|p| *p != from) {
                    chain.push(previous);
                    at = previous;
                }
                chain.reverse();
                return Some(chain);
            }
            queue.push_back(next);
        }
    }
    None
}

/// The way from `here` to every place a chain of passages reaches (`ARC-281`): breadth-first in
/// [`places_to`]'s order, so each place's chain is the one a walk would take; its doorway count, and
/// the sum of straight segments — from `here` to the first doorway, doorway to doorway through each
/// place between, 0 in the destination (a walk to a place ends on entering it). A segment with an
/// unmodelled end counts 0, so the length is a lower bound. Ascending by (doors, place), at most
/// [`DISCLOSED_WAYS`]; `here`'s own place is not listed. Each carries its place's tags ([`tags_of`]).
pub(crate) fn ways_from(world: &WorldRead<'_>, here: &Location) -> Vec<Way> {
    // The queue holds each place reached with its way so far and where its doorway in stands (the
    // next segment's start).
    let start = here.place();
    let mut ways = Vec::new();
    let mut queue = VecDeque::from([(start, 0_u8, 0_i64, here.local())]);
    let mut seen = BTreeSet::from([start]);
    while let Some((place, doors, length, entered_at)) = queue.pop_front() {
        let Some(passages) = world.component::<Passages>(place.entity_id()) else {
            continue;
        };
        for passage in passages.iter() {
            let next = passage.to();
            if !seen.insert(next) {
                continue;
            }
            let segment = match (entered_at, passage.here()) {
                (Some(from), Some(door)) => {
                    i64::try_from(distance2(from, door).isqrt()).unwrap_or(i64::MAX)
                }
                _ => 0,
            };
            let doors = doors.saturating_add(1);
            let length = length.saturating_add(segment);
            ways.push(Way {
                place: next,
                doors,
                length: Millimetres::new(i32::try_from(length).unwrap_or(i32::MAX)),
                tags: Vec::new(),
            });
            queue.push_back((next, doors, length, passage.there()));
        }
    }
    ways.sort_by_key(|way| (way.doors, way.place));
    ways.truncate(DISCLOSED_WAYS);
    for way in &mut ways {
        way.tags = tags_of(world, way.place);
    }
    ways
}

/// What kind of place `place` is: its tags as they stand now, in order. All that a doorway or a way tells
/// about where it leads (`ARC-82`, `ARC-281`).
pub(crate) fn tags_of(world: &WorldRead<'_>, place: PlaceId) -> Vec<Tag> {
    world
        .entity(place.entity_id())
        .map(|place| place.tags().iter().cloned().collect())
        .unwrap_or_default()
}

/// Where the current leg ends, as the world stands: the doorway into the next place, or the
/// destination in its own place. `Err` ends the walk.
struct Target {
    /// The doorway's position here, or the destination's, when the world models one.
    at: Option<LocalPosition>,
    /// The next place and the doorway's position in it, when the leg ends at a doorway.
    crossing: Option<(PlaceId, Option<LocalPosition>)>,
}

/// Where a walk to a place as a whole ends once its walker has entered that place (`ARC-330` R1): the
/// leg's goal once it is planned; else, at the first step after the crossing, the registered
/// wayfinder's arrival spot, measured from where the crossing asked to land. [`None`] — the walk ends
/// where the walker stands — for any other walk, a walk that began in its own destination, and a place
/// no wayfinder answers for.
fn arrival_spot(
    world: &WorldRead<'_>,
    person: PersonId,
    walking: &Walking,
    here: &Location,
) -> Option<LocalPosition> {
    if !settling(walking, here) {
        return None;
    }
    if walking.goal.is_some() {
        return walking.goal;
    }
    let last = walking.progress?;
    if last.from.place() == here.place() {
        return None;
    }
    let entered_at = last.to.local().or_else(|| here.local())?;
    wayfinder::arrival_spot(world, person, here.place(), entered_at)
}

/// Whether `walking` is in its last leg toward a place as a whole: no more places to enter, the
/// walker in the destination's place, and the destination without a position.
fn settling(walking: &Walking, here: &Location) -> bool {
    walking.legs.is_empty()
        && matches!(walking.destination, Destination::Place(location)
            if location.local().is_none() && location.place() == here.place())
}

fn target(
    world: &WorldRead<'_>,
    person: PersonId,
    walking: &Walking,
    here: &Location,
) -> Result<Target, Ended> {
    if let Some(next) = walking.legs.first().copied() {
        let passage = world
            .component::<Passages>(here.place().entity_id())
            .and_then(|passages| passages.to(next))
            .ok_or(Ended::NoRoute)?;
        return Ok(Target {
            at: passage.here(),
            crossing: Some((next, passage.there())),
        });
    }
    match walking.destination {
        Destination::Place(location) => {
            if location.place() != here.place() {
                return Err(Ended::NoRoute);
            }
            Ok(Target {
                at: location
                    .local()
                    .or_else(|| arrival_spot(world, person, walking, here)),
                crossing: None,
            })
        }
        Destination::Person(person) => {
            let there = person_in(world, person, here.place()).ok_or(Ended::NoRoute)?;
            Ok(Target {
                at: there.local(),
                crossing: None,
            })
        }
    }
}

/// Where a living `person` stands, when it is in `place`.
fn person_in(world: &WorldRead<'_>, person: PersonId, place: PlaceId) -> Option<Location> {
    let living = world.entity(person.entity_id()).is_some_and(|entity| {
        entity.entity_type() == EntityType::Person
            && entity.lifecycle() != LifecycleState::Destroyed
    });
    presence(world, person.entity_id()).filter(|location| living && location.place() == place)
}

/// The waypoints of one leg in `place`, from `from` to `to`, planning round `avoid`: the first
/// registered wayfinder's answer, or the straight segment when none answers. `Err` when the
/// wayfinder answers that no way leads there.
fn plan(
    world: &WorldRead<'_>,
    person: PersonId,
    place: PlaceId,
    from: LocalPosition,
    to: LocalPosition,
    avoid: Option<EntityId>,
) -> Result<Vec<LocalPosition>, ()> {
    let avoid = avoid.and_then(|entity| PersonId::new(entity, EntityType::Person).ok());
    let ask = RouteAsk::new(person, place, from, to, avoid);
    match wayfinder::route(world, &ask) {
        None => Ok(vec![to]),
        Some(RouteAnswer::Waypoints(waypoints)) => Ok(waypoints.into_points()),
        Some(RouteAnswer::Unreachable) => Err(()),
    }
}

/// The sixteen compass directions, 22.5° apart from east, as (cos, sin) × 10 000, truncated: the stand
/// points round a person (`stand`). Fixed integers, so every run asks the same points.
const DIRECTIONS: [(i32, i32); 16] = [
    (10_000, 0),
    (9_238, 3_826),
    (7_071, 7_071),
    (3_826, 9_238),
    (0, 10_000),
    (-3_826, 9_238),
    (-7_071, 7_071),
    (-9_238, 3_826),
    (-10_000, 0),
    (-9_238, -3_826),
    (-7_071, -7_071),
    (-3_826, -9_238),
    (0, -10_000),
    (3_826, -9_238),
    (7_071, -7_071),
    (9_238, -3_826),
];

/// The waypoints of a walk's last leg to a person standing at `at` (`ARC-75` amendment 1): where to
/// stand, chosen by the routes the wayfinders answer, never by what stands in the place.
///
/// ```text
/// candidates  the point PERSON_APPROACH short of them on the line from the walker (`approach`), then
///             the point PERSON_APPROACH from them in each of DIRECTIONS
/// each        routed by `plan`; a wayfinder moves a point that lies in furniture to the nearest free
///             one, so a point inside a counter becomes the counter's edge on one side or the other
/// kept        a route whose end is within PERSON_REACH of them
/// best        the least walk + remaining gap (route length from `from`, plus the end's distance to
///             them); then the smaller gap; then the earlier candidate
/// ```
///
/// With nothing in the way the first candidate is the only one whose walk + gap equals the straight
/// distance, so the walk is the direct approach it always was. With a counter between, its near edge
/// (1.7 m from a barista behind it) costs far less than the way round to her side, so the walk ends at
/// the counter. `Err` when no candidate is reachable within PERSON_REACH.
fn stand(
    world: &WorldRead<'_>,
    person: PersonId,
    place: PlaceId,
    from: LocalPosition,
    at: LocalPosition,
    avoid: Option<EntityId>,
) -> Result<Vec<LocalPosition>, ()> {
    let reach = PERSON_APPROACH.value();
    let ring = DIRECTIONS.iter().map(|(cos, sin)| {
        let axis = |o: Millimetres, unit: i32| Millimetres::new(o.value() + unit * reach / 10_000);
        LocalPosition::new(axis(at.x(), *cos), axis(at.y(), *sin), at.z())
    });
    let mut best: Option<((i128, i128, usize), Vec<LocalPosition>)> = None;
    for (index, candidate) in std::iter::once(approach(from, at)).chain(ring).enumerate() {
        let Ok(waypoints) = plan(world, person, place, from, candidate, avoid) else {
            continue;
        };
        let Some(end) = waypoints.last().copied() else {
            continue;
        };
        let gap2 = distance2(end, at);
        if gap2 > square(PERSON_REACH) {
            continue;
        }
        let gap = ceil_root(gap2);
        let key = (route_length(from, &waypoints) + gap, gap, index);
        if best.as_ref().is_none_or(|(kept, _)| key < *kept) {
            best = Some((key, waypoints));
        }
    }
    best.map(|(_, waypoints)| waypoints).ok_or(())
}

/// The length of the route from `from` through `waypoints`, each segment rounded up to the millimetre.
fn route_length(from: LocalPosition, waypoints: &[LocalPosition]) -> i128 {
    let mut at = from;
    let mut length = 0;
    for next in waypoints {
        length += ceil_root(distance2(at, *next));
        at = *next;
    }
    length
}

/// The waypoints of the current leg from `from` to `to`, and, for the last leg of a walk to a person,
/// where that person stood (`to`) — the leg then ends at a stand point near them (`stand`).
fn leg(
    world: &WorldRead<'_>,
    person: PersonId,
    walking: &Walking,
    place: PlaceId,
    from: LocalPosition,
    to: LocalPosition,
    avoid: Option<EntityId>,
) -> Result<(Vec<LocalPosition>, Option<LocalPosition>), ()> {
    if matches!(walking.destination, Destination::Person(_)) && walking.legs.is_empty() {
        return stand(world, person, place, from, to, avoid).map(|waypoints| (waypoints, Some(to)));
    }
    plan(world, person, place, from, to, avoid).map(|waypoints| (waypoints, None))
}

/// The walk `walk-to` would record for `person`, standing at `here`, going to `destination` — or why
/// it is refused (`validate` and `resolve` both ask, so they cannot disagree).
///
/// ```text
/// person destination   a living person other than the walker, with a presence, else
///                      PreconditionFailed; in the walker's place, else TooFarAway
/// place destination    presence admits it (asked by the caller)
/// the chain            places_to, else no-route
/// the first leg        planned when both ends have positions; Unreachable → no-route
/// ```
pub(crate) fn begin(
    world: &WorldRead<'_>,
    person: PersonId,
    here: &Location,
    destination: Destination,
) -> Result<Walking, Rejection> {
    let place = match destination {
        Destination::Place(location) => location.place(),
        Destination::Person(other) => {
            if other == person {
                return Err(Rejection::PreconditionFailed);
            }
            let living = world.entity(other.entity_id()).is_some_and(|entity| {
                entity.entity_type() == EntityType::Person
                    && entity.lifecycle() != LifecycleState::Destroyed
            });
            let there = presence(world, other.entity_id())
                .filter(|_| living)
                .ok_or(Rejection::PreconditionFailed)?;
            if there.place() != here.place() {
                return Err(Rejection::TooFarAway);
            }
            there.place()
        }
    };
    let legs = places_to(world, here.place(), place)
        .ok_or_else(|| no_route("no chain of passages leads to the destination's place"))?;
    let mut walking = Walking {
        destination,
        started: world.at(),
        strode: world.at(),
        legs,
        waypoints: Vec::new(),
        goal: None,
        progress: None,
        stalls: 0,
        replans: 0,
        waits: 0,
        held: false,
        stopped_by: None,
        moved_by: None,
        aimed_at: None,
    };
    let target =
        target(world, person, &walking, here).map_err(|_| no_route("the destination left"))?;
    if let (Some(from), Some(to)) = (here.local(), target.at) {
        let (waypoints, aimed_at) = leg(world, person, &walking, here.place(), from, to, None)
            .map_err(|()| no_route("no way leads there inside the place"))?;
        walking.goal = waypoints.last().copied();
        walking.waypoints = waypoints;
        walking.aimed_at = aimed_at;
    }
    Ok(walking)
}

/// What one stride of at most `stride` does for `person`, standing at `here`, on `walking` (step-11
/// SD-N2, SD-N9; `ARC-391`: `stride` is the walker's speed × one world second).
///
/// The last leg of a walk to a place as a whole — from the doorway to the arrival spot (`ARC-330`
/// R1) — is a courtesy, not the walk's purpose: the walker is already in the place. So that leg never
/// ends a walk `stalled` or `no-route`; it ends `arrived` where the walker got to.
pub(crate) fn step(
    world: &WorldRead<'_>,
    person: PersonId,
    here: &Location,
    walking: &Walking,
    stride: Millimetres,
) -> Step {
    match stepped(world, person, here, walking, stride) {
        Step::End(Ended::Stalled | Ended::NoRoute) if settling(walking, here) => {
            Step::End(Ended::Arrived)
        }
        step => step,
    }
}

fn stepped(
    world: &WorldRead<'_>,
    person: PersonId,
    here: &Location,
    walking: &Walking,
    stride: Millimetres,
) -> Step {
    let mut walking = walking.clone();
    // 1. The last stride: did it end where it was asked, and did it get anywhere?
    let mut replan = false;
    let mut waiting = false;
    let mut why = "the target moved";
    if let Some(last) = walking.progress {
        // ARC-427: a held stride keeps its route while the walker stands; whoever was turned or cut short on the
        // way plans again from where they are, and never round the person they yielded to.
        let held = std::mem::take(&mut walking.held);
        if held {
            walking.stopped_by = None;
        }
        replan = if held {
            *here != last.from
        } else {
            *here != last.to
        };
        why = if walking.moved_by.is_some() { "moved aside" } else if held { "cut short or turned for a way" }
            else if walking.stopped_by.is_some() { "stopped by a person" } else { "stopped by something else" };
        let progressed = match (last.from.local(), here.local()) {
            (Some(from), Some(now)) if last.from.place() == here.place() => {
                distance2(from, now) >= square(STALL_PROGRESS)
            }
            _ => true,
        };
        // ARC-333 R2: a stride stopped short by a walker whose walk ranks higher is waiting, not a
        // stall, and so is a held one (ARC-427); it is bounded by `waits_max` instead.
        waiting = held || !progressed && replan && outranked_by_stopper(world, person, &walking);
        if progressed {
            walking.stalls = 0;
            walking.waits = 0;
        } else if waiting {
            walking.waits += 1;
            if walking.waits >= settings(world).waits_max.strides() {
                eprintln!("WAITSOUT");
                return Step::End(Ended::Stalled);
            }
        } else {
            walking.stalls += 1;
            walking.waits = 0;
        }
        if walking.stalls >= STALLS_MAX {
            return Step::End(Ended::Stalled);
        }
    }
    // 2. Already there?
    if arrived(world, person, &walking, here) {
        return Step::End(Ended::Arrived);
    }
    let target = match target(world, person, &walking, here) {
        Ok(target) => target,
        Err(ended) => return Step::End(ended),
    };
    // 2b. Stopped short of a doorway, standing in it: step through (DOORWAY_REACH).
    if (replan || waiting)
        && let (Some((next, there)), Some(door), Some(now)) =
            (target.crossing, target.at, here.local())
        && distance2(now, door) <= square(DOORWAY_REACH)
    {
        return cross(walking, here, next, there);
    }
    // 3. A person destination that moved far from where the leg was planned for (where they stood
    //    then; a walk recorded before stand points kept only the leg's end, which was them).
    if let (Destination::Person(_), true, Some(goal), Some(now)) = (
        walking.destination,
        walking.legs.is_empty(),
        walking.aimed_at.or(walking.goal),
        target.at,
    ) && distance2(goal, now) > square(TARGET_MOVED)
    {
        replan = true;
    }
    let (Some(from), Some(to)) = (here.local(), target.at) else {
        // No positions to plan between: cross, or go straight to the destination.
        return match target.crossing {
            Some((next, there)) => cross(walking, here, next, there),
            None => match (here.local(), target.at) {
                (None, Some(at)) => stride_to(walking, here, at),
                _ => Step::End(Ended::Arrived),
            },
        };
    };
    // 4. The leg's route: planned once per leg, again when a stride went wrong or the target moved.
    if walking.goal.is_none() || replan {
        // ARC-333: a re-plan after waiting, or after being moved aside by somebody else, is not one
        // of the walk's own.
        if walking.goal.is_some() && !waiting && walking.moved_by.is_none() {
            walking.replans += 1;
            if walking.replans > REPLANS_MAX {
                return Step::End(Ended::Stalled);
            }
        }
        eprintln!("PLANNED {}", if replan { why } else { "a new leg" });
        let avoid = if replan { walking.stopped_by } else { None };
        // ARC-330 R3: when the plan round the person who stopped the walker finds no way — their
        // grown box can cover a narrow doorway — plan once more without them; the next stride meets
        // them, and a person who is not walking gives way.
        let planned = leg(world, person, &walking, here.place(), from, to, avoid).or_else(|()| {
            if avoid.is_some() {
                leg(world, person, &walking, here.place(), from, to, None)
            } else {
                Err(())
            }
        });
        match planned {
            Ok((waypoints, aimed_at)) => {
                walking.goal = waypoints.last().copied();
                walking.waypoints = waypoints;
                walking.aimed_at = aimed_at;
            }
            Err(()) => return Step::End(Ended::NoRoute),
        }
    }
    walking.stopped_by = None;
    walking.moved_by = None;
    while walking.waypoints.first() == Some(&from) {
        walking.waypoints.remove(0);
    }
    // 5. One stride, the crossing, or the end.
    match (walking.waypoints.first().copied(), target.crossing) {
        (Some(next), _) => {
            // A stand point is where to stop; a walk recorded before stand points ends at the person,
            // cut PERSON_APPROACH short.
            let aim = match walking.destination {
                Destination::Person(_)
                    if walking.waypoints.len() == 1
                        && walking.legs.is_empty()
                        && walking.aimed_at.is_none() =>
                {
                    approach(from, next)
                }
                _ => next,
            };
            stride_to(walking, here, toward(from, aim, stride))
        }
        (None, Some((next, there))) => cross(walking, here, next, there),
        (None, None) => Step::End(Ended::Arrived),
    }
}

/// Whether the person who stopped `person`'s last stride short, or moved them aside since, is on a
/// walk that ranks higher than
/// `walking` (`ARC-333` R1): it started earlier, or at the same instant and their id is lower.
fn outranked_by_stopper(world: &WorldRead<'_>, person: PersonId, walking: &Walking) -> bool {
    [walking.stopped_by, walking.moved_by]
        .into_iter()
        .flatten()
        .any(|other| {
            world.component::<Walking>(other).is_some_and(|theirs| {
                (theirs.started, other) < (walking.started, person.entity_id())
            })
        })
}

/// A stride to `to` in the walker's place, the walk stored with the stride as asked.
fn stride_to(mut walking: Walking, here: &Location, to: LocalPosition) -> Step {
    let mut location = Location::in_place(here.place()).with_local(to);
    if let Some(facing) = here.facing() {
        location = location.with_facing(facing);
    }
    walking.progress = Some(Asked {
        from: *here,
        to: location,
    });
    Step::Stride {
        to: location,
        walking: Box::new(walking),
    }
}

/// The crossing into `next`, at the doorway's position there when the world models it; the next leg is
/// planned at the next step, from wherever the walker is then.
fn cross(
    mut walking: Walking,
    here: &Location,
    next: PlaceId,
    there: Option<LocalPosition>,
) -> Step {
    let mut location = Location::in_place(next);
    if let Some(there) = there {
        location = location.with_local(there);
    }
    if let Some(facing) = here.facing() {
        location = location.with_facing(facing);
    }
    walking.legs.remove(0);
    walking.waypoints.clear();
    walking.goal = None;
    walking.progress = Some(Asked {
        from: *here,
        to: location,
    });
    Step::Stride {
        to: location,
        walking: Box::new(walking),
    }
}

/// Whether a walker at `here` has arrived: in the destination's place with no more places to enter,
/// and at the leg's planned end (a place destination), or within [`PERSON_APPROACH`] of the person, or
/// at the stand point planned near them while they are within [`PERSON_REACH`].
/// A place destination without a position is reached at its arrival spot, or on entering its place
/// when it has none (`ARC-330` R1).
pub(crate) fn arrived(
    world: &WorldRead<'_>,
    walker: PersonId,
    walking: &Walking,
    here: &Location,
) -> bool {
    if !walking.legs.is_empty() {
        return false;
    }
    match walking.destination {
        Destination::Place(location) => {
            location.place() == here.place()
                && match location.local() {
                    None => arrival_spot(world, walker, walking, here)
                        .is_none_or(|spot| here.local() == Some(spot)),
                    Some(_) => walking.goal.is_some() && here.local() == walking.goal,
                }
        }
        Destination::Person(person) => {
            person_in(world, person, here.place()).is_some_and(|there| {
                match (here.local(), there.local()) {
                    (Some(mine), Some(theirs)) => {
                        let gap = distance2(mine, theirs);
                        gap <= square(PERSON_APPROACH)
                            || (walking.aimed_at.is_some()
                                && walking.goal == Some(mine)
                                && gap <= square(PERSON_REACH))
                    }
                    _ => true,
                }
            })
        }
    }
}

/// Where a stride toward a person's position `at` should aim from `from`: the point on the way that is
/// [`PERSON_APPROACH`] from `at`, or `at` itself when the walker is already that near.
fn approach(from: LocalPosition, at: LocalPosition) -> LocalPosition {
    let d2 = distance2(from, at);
    if d2 <= square(PERSON_APPROACH) {
        return at;
    }
    let length = ceil_root(d2);
    let reach = i128::from(PERSON_APPROACH.value());
    // `at + (from − at) · A / ⌈|from − at|⌉`, each axis truncated toward zero: never farther than A
    // from `at`.
    offset(at, from, reach, length)
}

/// The point at most `most` from `from` along the segment to `to`; `to` itself when it is that near.
pub(crate) fn toward(from: LocalPosition, to: LocalPosition, most: Millimetres) -> LocalPosition {
    let d2 = distance2(from, to);
    if d2 <= square(most) {
        return to;
    }
    offset(from, to, i128::from(most.value()), ceil_root(d2))
}

/// `origin + (towards − origin) · numerator / denominator`, each axis truncated toward zero — so the
/// result is never farther from `origin` than the exact scaling.
fn offset(
    origin: LocalPosition,
    towards: LocalPosition,
    numerator: i128,
    denominator: i128,
) -> LocalPosition {
    let axis = |o: Millimetres, t: Millimetres| {
        let (o, t) = (i128::from(o.value()), i128::from(t.value()));
        let moved = o + (t - o) * numerator / denominator;
        Millimetres::new(i32::try_from(moved).expect("a point between two positions fits"))
    };
    LocalPosition::new(
        axis(origin.x(), towards.x()),
        axis(origin.y(), towards.y()),
        axis(origin.z(), towards.z()),
    )
}

/// The squared distance between two positions, in square millimetres, exactly.
pub(crate) fn distance2(a: LocalPosition, b: LocalPosition) -> i128 {
    let axis = |p: Millimetres, q: Millimetres| {
        let d = i128::from(p.value()) - i128::from(q.value());
        d * d
    };
    axis(a.x(), b.x()) + axis(a.y(), b.y()) + axis(a.z(), b.z())
}

fn square(length: Millimetres) -> i128 {
    let v = i128::from(length.value());
    v * v
}

/// ⌈√v⌉ for `v > 0`.
fn ceil_root(v: i128) -> i128 {
    let root = v.isqrt();
    if root * root == v { root } else { root + 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One world second of walking at the default speed, 1 340 mm.
    const STRIDE: Millimetres = Millimetres::new(1_340);

    fn p(x: i32, y: i32) -> LocalPosition {
        LocalPosition::on_ground(Millimetres::new(x), Millimetres::new(y))
    }

    /// A stride is never longer than asked, ends exactly at a waypoint within reach, and keeps the
    /// direction: hand-computed literals.
    #[test]
    fn a_stride_is_at_most_the_walk_stride_and_ends_at_a_near_waypoint() {
        // 3 000 mm east: 1 340 mm east exactly.
        assert_eq!(toward(p(0, 0), p(3_000, 0), STRIDE), p(1_340, 0));
        // 2 000 mm east, between one and two strides: still one stride, 1 340 mm east.
        assert_eq!(toward(p(0, 0), p(2_000, 0), STRIDE), p(1_340, 0));
        // 1 000 mm away: the waypoint itself.
        assert_eq!(toward(p(0, 0), p(600, 800), STRIDE), p(600, 800));
        // (3 000, 4 000), 5 000 mm: 1 340 / 5 000 of it = (804, 1 072), exactly 1 340 mm.
        assert_eq!(toward(p(0, 0), p(3_000, 4_000), STRIDE), p(804, 1_072));
        // (1 000, 1 000), ⌈1 414.2⌉ = 1 415: 1 000 · 1 340 / 1 415 = 946.9 → 946 on each axis,
        // 1 337.9 mm — never longer than 1 340.
        assert_eq!(toward(p(0, 0), p(1_000, 1_000), STRIDE), p(946, 946));
    }

    /// The approach point lies 1 200 mm short of the person, on the line from the walker.
    #[test]
    fn a_walk_to_a_person_aims_at_personal_distance() {
        // The person at (5 000, 0), the walker at the origin: aim at (3 800, 0).
        assert_eq!(approach(p(0, 0), p(5_000, 0)), p(3_800, 0));
        // Already within 1 200 mm: the person's own position.
        assert_eq!(approach(p(4_000, 0), p(5_000, 0)), p(5_000, 0));
    }
}
