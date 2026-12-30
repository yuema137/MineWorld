//! This pack's answer to movement's question: how does a person get from here to there in a shaped
//! place (`DECISIONS.md` `ARC-75`, `DEP-34`, `ARC-39` note 5; step-11 SD-N3 … SD-N5, SD-N9).
//!
//! ```text
//! inert       the place has no shape                                     → None
//! obstacles   every solid's footprint and every loose object's (a ball as its bounding square), each
//!             grown by M = PERSON_RADIUS + GAP + PLAN_MARGIN on every side; the floor shrunk by M
//! people      each person to go round, as the round body they are (`round`), 2 × PERSON_RADIUS + GAP from
//!             their centre: the distance the resolver itself keeps two people apart
//! goal        inside a grown box or outside the shrunk floor → the nearest free point of the 50 mm
//!             lattice (distance, then y, then x: entry's E3 order); none → Unreachable
//! start       not free (in a grown box or outside the shrunk floor) → the same snap: the route first
//!             steps to the nearest free point and is planned from there (§21.15 M-3)
//! fast path   from → goal meets no grown box's open interior               → [goal]
//! graph       nodes: from, goal, then every grown corner strictly inside the shrunk floor and
//!             outside every other grown box (solids, objects, the avoided person; SW, SE, NE, NW);
//!             an edge when its segment meets no grown box's open interior; cost ⌈|d|⌉, heuristic
//!             ⌊|goal − n|⌋; pathfinding's A*, successors in node order, edges decided as a node is
//!             expanded
//! answer      the path without its start — at most WAYPOINTS_MAX — else Unreachable
//! ```
//!
//! A start inside a grown box (somebody standing at the counter, nearer it than M) is snapped to the
//! nearest free point, which lies on the near side of the solid, never across it. Only when the place
//! has no free point at all is the start kept, and then, for edges from the start only, a box holding
//! it is replaced by its core — the box shrunk until the start lies on its edge — so the start can
//! step away from the solid but never through it (§21.15 N-D7). The core rule alone left a start
//! pinned between a wall and a solid's corner with no edge out (M-3: alice at the café's bench).
//!
//! Integers only: every predicate is a cross product in `i128`, every length an `isqrt`. No float, no
//! hash map, nothing kept between calls: the answer is a function of the place's shape, its objects,
//! the person to avoid and the two points (`ARC-25`). The only file that names `pathfinding`.

use std::cell::OnceCell;

use mineworld_contracts::{
    EntityId, ItemId, LocalPosition, Location, Millimetres, PersonId, PlaceId,
};
use mineworld_kernel::WorldRead;
use mineworld_movement::{RouteAnswer, RouteAsk, Wayfinder, Waypoints};
use pathfinding::directed::astar::astar;

use crate::anchoring::holds;
use crate::component::{BodyShape, PlaceShape};
use crate::doorway::{doors, off_the_threshold};
use crate::entry::{nearest_free, nearest_free_within};
use crate::footprint::Placed;
use crate::geometry::{Area, GAP, PERSON_RADIUS, Point, Room, blocks, corners, segment_clear_of};
use crate::objects::{lying_in, where_lies};
use crate::system::BodiesSystem;
use crate::system::standing_in;
use mineworld_kernel::SystemIdentity;

/// The clearance a route keeps beyond a body's radius and the controller's gap: one lattice step, so
/// that a routed stride's corridor is clear and the resolver takes its integer fast path (step-11
/// SD-N4, F-N7).
pub const PLAN_MARGIN: Millimetres = Millimetres::new(50);

/// The most waypoints one route may have; a longer one is `unreachable`, never truncated.
pub const WAYPOINTS_MAX: usize = 64;

/// How far every obstacle is grown, and the floor shrunk: R + GAP + PLAN_MARGIN, 310 mm at R 250 (360
/// at R 300).
const GROWN: i32 = PERSON_RADIUS.value() + GAP.value() + PLAN_MARGIN.value();

/// The nearest two people's centres may be, by the resolver's own rule: two radii and the gap, 510 mm at
/// R 250.
const APART: i32 = 2 * PERSON_RADIUS.value() + GAP.value();
impl Wayfinder for BodiesSystem {
    fn wayfinder_of(&self) -> mineworld_contracts::SystemId {
        Self::ID
    }

    /// An object is where its place's row lists it; one that is carried or used up lies nowhere.
    fn lies_at(&self, world: &WorldRead<'_>, thing: EntityId) -> Option<Location> {
        let object = ItemId::new(thing, world.entity(thing)?.entity_type()).ok()?;
        let (place, placed) = where_lies(world, object)?;
        let (_, at) = as_planned(&placed);
        Some(Location::in_place(place).with_local(at))
    }

    fn route(&self, world: &WorldRead<'_>, ask: &RouteAsk) -> Option<RouteAnswer> {
        let place = ask.place();
        let shape = world.component::<PlaceShape>(place.entity_id())?;
        let objects = objects_in(world, place);
        let avoid = ask
            .avoid()
            .and_then(|person| {
                world
                    .component::<mineworld_presence::Presence>(person.entity_id())
                    .map(mineworld_presence::Presence::location)
            })
            .filter(|location| location.place() == place)
            .and_then(|location| location.local());
        // S34-b A1 (SD-b-A1): a seated person, held where they sit, is a static obstacle from the first
        // plan of every leg, so walkers go round them instead of being stopped short stride after stride.
        let seated = seated_in(world, ask);
        // Stopped by somebody: plan round everybody else here too, so the next stop is not
        // just the next person of the same group (S35 N-h round 3: a walker kept stopped by a group
        // standing in a corridor, one member at a time, until her walk stalled). No way round them all,
        // round the sitters and the one who stopped me; then round the one who stopped me, as before.
        let mut tries: Vec<Vec<LocalPosition>> = Vec::new();
        if let Some(stopper) = avoid {
            let mut standing = still_people(world, ask);
            standing.push(stopper);
            standing.extend(seated.iter().copied());
            tries.push(standing);
        }
        if !seated.is_empty() {
            tries.push(seated.into_iter().chain(avoid).collect());
        }
        for around in tries {
            let planned = route_among(shape, &objects, ask.from(), ask.to(), &around);
            if matches!(planned, RouteAnswer::Waypoints(_)) {
                return Some(planned);
            }
        }
        // No way round the sitters (one blocks the only passage): plan without them, and the walker is
        // stopped short at the sitter, as S34-b's frozen behaviour does (A1 item 1).
        Some(route_in(shape, &objects, ask.from(), ask.to(), avoid))
    }

    /// `ARC-330` R1 (`doorway.rs`): the first point of the 50 mm lattice, in entry's E3 order from
    /// `entered_at`, that is free by this planner's own test, [`THRESHOLD_CLEAR`](crate::THRESHOLD_CLEAR) from every doorway
    /// point of the place, and two radii and a gap from everyone else standing in it. [`None`] for a
    /// place without a shape, or when no such point exists.
    fn arrival_spot(
        &self,
        world: &WorldRead<'_>,
        person: PersonId,
        place: PlaceId,
        entered_at: LocalPosition,
    ) -> Option<LocalPosition> {
        let shape = world.component::<PlaceShape>(place.entity_id())?;
        let room = shape.room();
        let objects = objects_in(world, place);
        let boxes = obstacles(&room, &objects, GROWN);
        let floor = grow(room.floor, -GROWN);
        if floor.min.x > floor.max.x || floor.min.y > floor.max.y {
            return None;
        }
        let doors = doors(world, place);
        let people: Vec<Point> = standing_in(world, place)
            .into_iter()
            .filter(|(other, _)| *other != person.entity_id())
            .map(|(_, at)| at)
            .collect();
        let spot = nearest_free(&room, point(entered_at), &|p| {
            free(floor, &boxes, p) && off_the_threshold(p, &doors) && room.free_at(p, &people)
        })?;
        Some(LocalPosition::new(
            Millimetres::new(spot.x),
            Millimetres::new(spot.y),
            entered_at.z(),
        ))
    }
}

/// The loose objects lying in `place`, each one's shape and where its centre lies.
fn objects_in(world: &WorldRead<'_>, place: PlaceId) -> Vec<(BodyShape, LocalPosition)> {
    lying_in(world, place)
        .iter()
        .map(|(_, placed)| as_planned(placed))
        .collect()
}

/// A loose object as the planner takes it: its shape and the ground point under its centre.
fn as_planned(placed: &Placed) -> (BodyShape, LocalPosition) {
    (
        placed.shape,
        LocalPosition::on_ground(
            Millimetres::new(placed.centre.x),
            Millimetres::new(placed.centre.y),
        ),
    )
}

/// The most seated people one plan goes round: the nearest the walker first. Bounds the plan's cost
/// (each adds two boxes and their corners to the visibility graph) however many sit in a place.
const SEATED_MAX: usize = 16;

/// Where the people held in place (`anchoring.rs`: seated, today) stand in the leg's place near its
/// line — within [`AROUND`] of the straight segment from `from` to `to` — the walker excepted, at most
/// [`SEATED_MAX`] of them, nearest `from` first: the planner goes round each of them (S34-b A1,
/// SD-b-A1). A sitter farther off is met, if at all, by a later leg's plan.
fn seated_in(world: &WorldRead<'_>, ask: &RouteAsk) -> Vec<LocalPosition> {
    let (from, to) = (point(ask.from()), point(ask.to()));
    let near = i32::try_from(AROUND).expect("3 m fits");
    let mut seated: Vec<Point> = standing_in(world, ask.place())
        .into_iter()
        .filter(|(person, at)| {
            *person != ask.person().entity_id()
                && !segment_clear_of(from, to, *at, near)
                && holds(world, *person)
        })
        .map(|(_, at)| at)
        .collect();
    seated.sort_by_key(|at| (length2(*at, from), at.y, at.x));
    seated.truncate(SEATED_MAX);
    seated
        .into_iter()
        .map(|at| LocalPosition::on_ground(Millimetres::new(at.x), Millimetres::new(at.y)))
        .collect()
}

/// How near the walker another person must stand to be planned round after a stop: 3 m, a few strides.
/// Those farther off move on or are met later, and planning round a whole room is slow.
const AROUND: i64 = 3_000;

/// Where everybody else stands within [`AROUND`] of the walker in the leg's place: the replan goes
/// round each of them.
fn still_people(world: &WorldRead<'_>, ask: &RouteAsk) -> Vec<LocalPosition> {
    world
        .components::<mineworld_presence::Presence>()
        .filter(|(entity, _)| *entity != ask.person().entity_id())
        .map(|(_, presence)| presence.location())
        .filter(|location| location.place() == ask.place())
        .filter_map(|location| location.local())
        .filter(|at| length2(point(*at), point(ask.from())) <= AROUND * AROUND)
        .collect()
}

/// The route this pack plans from `from` to `to` in a place of `shape` holding `objects` (each one's
/// shape and where its centre lies), planning round a person standing at `avoid` — the computation the
/// wayfinder runs, for tests and tools. Waypoints carry `to`'s height.
pub fn route_in(
    shape: &PlaceShape,
    objects: &[(BodyShape, LocalPosition)],
    from: LocalPosition,
    to: LocalPosition,
    avoid: Option<LocalPosition>,
) -> RouteAnswer {
    route_among(shape, objects, from, to, avoid.as_slice())
}

/// [`route_in`], planning round every person standing at one of `avoid`, as close as the resolver lets
/// two people be: that is how a person gets out between others (ARC-75 amendment 3).
fn route_among(
    shape: &PlaceShape,
    objects: &[(BodyShape, LocalPosition)],
    from: LocalPosition,
    to: LocalPosition,
    avoid: &[LocalPosition],
) -> RouteAnswer {
    let room = shape.room();
    let mut boxes = obstacles(&room, objects, GROWN);
    boxes.extend(avoid.iter().flat_map(|at| round(point(*at), APART)));
    let floor = grow(room.floor, -GROWN);
    let height = to.z();
    let Some(path) = plan(&room, floor, &boxes, point(from), point(to)) else {
        return RouteAnswer::Unreachable;
    };
    let waypoints = path
        .into_iter()
        .map(|p| LocalPosition::new(Millimetres::new(p.x), Millimetres::new(p.y), height))
        .collect();
    Waypoints::new(waypoints).map_or(RouteAnswer::Unreachable, RouteAnswer::Waypoints)
}

/// The planner itself, on obstacles already grown: the points of the route from `start` to `to`
/// after `start` — the start snap's step first when there is one — or [`None`] when the goal has no
/// free point, the search finds no way, or the way has more than [`WAYPOINTS_MAX`] points. The one
/// computation behind both the wayfinder's answer and [`Starts`], so that "a route can be planned
/// from here" means the same thing to both.
fn plan(room: &Room, floor: Area, boxes: &[Area], start: Point, to: Point) -> Option<Vec<Point>> {
    let goal = goal(room, floor, boxes, to)?;
    // A start that is not free first steps out of the margin (`begin`); a start with no free point
    // that near is held where it is, and N-D7's core rule lets it leave the box holding it.
    let snapped = begin(room, floor, boxes, start).filter(|p| *p != start);
    let graph = Graph::new(snapped.unwrap_or(start), goal, floor, boxes.to_vec());
    let mut path = graph.search()?;
    if let Some(first) = snapped
        && path.first() != Some(&first)
    {
        path.insert(0, first);
    }
    (path.len() <= WAYPOINTS_MAX).then_some(path)
}

/// Where a route from `start` begins (SD-N5; step-11 §21.15 M-3): `start` itself when it is free;
/// else — within the margin of the floor's edge or of a grown box, where the resolver may legally have
/// left a person — the nearest free point, the goal's own snap, when it lies within the margin's own
/// width (GROWN) of `start`: a short step out of the margin, which the resolver resolves like any
/// stride. [`None`] when there is no free point that near. The search is bounded by GROWN: it never
/// looks past the margin.
fn begin(room: &Room, floor: Area, boxes: &[Area], start: Point) -> Option<Point> {
    if free(floor, boxes, start) {
        return Some(start);
    }
    nearest_free_within(room, start, i64::from(GROWN), &|p| free(floor, boxes, p))
}

/// Where a person moved by somebody else may land, in one place as its solids and loose objects
/// stand. A person nudged (step-11 SD-B7), giving way (`ARC-330` R2) or shoved is only ever moved to a
/// point from which they can set off again (Q-S34d1-3, F-Ni-3):
///
/// ```text
/// start   the point is free, or its nearest free point lies within GROWN (the start snap, `begin`)
/// back    the planner — the wayfinder's own `plan`, not a copy — finds a route from there to the point
///         the person was moved from
/// ```
///
/// `start` alone was the rule until F-Ni-3: Market Town's wanderer, given way through the 541 mm slot
/// between a terrace table and a bollard, landed in a pocket of the street that the planner's grown
/// obstacles seal off (a body fits through the slot; the planner's margin does not). Every point of the
/// pocket had a free point within GROWN, and no route led out of it, so every walk from there was
/// refused `no-route` for the rest of the run.
///
/// What the rule guarantees is exactly `back`: the moved person's next walk can at least lead back to
/// where they stood. The stronger property — the move cuts them off from nowhere `was` reaches — follows
/// from it only approximately (a route `at → was` joined to one `was → x` is a path in the planner's
/// graph, but the joined path may exceed [`WAYPOINTS_MAX`], and `x`'s goal snap is not `was`'s start
/// snap), so it is a tested property (`route/landing_tests.rs`, every shipped shaped place), not a
/// guarantee. Checking reference points here as well was rejected: a full search across a large place
/// per candidate landing, in the stride's hot path, for a gap the test has not found.
///
/// The direction is the next walk's: the plan starts at `at`, as the moved person's own next route
/// will, so `lands` asks the wayfinder the very question it will be asked. Under the `start` clause
/// the reverse plan (`was → at`) gives the same answer except when `was` itself has no free point
/// within GROWN; for a sealed pocket both directions fail, so the tests do not tell them apart.
///
/// Deliberately stricter than the planner in one respect: a start with no free point within GROWN is
/// held by N-D7's core rule, which only sometimes finds an edge out (step-11 §21.15 M-3); such a point
/// is not offered. Other people are not obstacles here: they move, and a re-plan plans round them.
///
/// Lazy: the grown obstacles are built the first time a point is asked about, so a stride that moves
/// nobody pays nothing. A landing in the open sees the point it came from (a step of at most
/// [`GIVE_WAY_MAX`](crate::GIVE_WAY_MAX), swept clear of every solid), so the search ends on its fast
/// path; only a landing in a sealed pocket searches, and then only the pocket's own corners.
pub(crate) struct Starts<'a> {
    room: &'a Room,
    objects: &'a [Placed],
    plan: OnceCell<(Area, Vec<Area>)>,
}

impl<'a> Starts<'a> {
    /// The landing rule for `room` holding `objects`, as the wayfinder plans in it.
    pub(crate) const fn new(room: &'a Room, objects: &'a [Placed]) -> Self {
        Self {
            room,
            objects,
            plan: OnceCell::new(),
        }
    }

    /// Whether a person who stood at `was` may be moved to `at` by somebody else: a route can start
    /// at `at`, and the wayfinder can plan one from there back to `was`.
    pub(crate) fn lands(&self, was: Point, at: Point) -> bool {
        let (floor, boxes) = self.plan.get_or_init(|| {
            let objects: Vec<(BodyShape, LocalPosition)> =
                self.objects.iter().map(as_planned).collect();
            (
                grow(self.room.floor, -GROWN),
                obstacles(self.room, &objects, GROWN),
            )
        });
        floor.min.x <= floor.max.x
            && floor.min.y <= floor.max.y
            && begin(self.room, *floor, boxes, at).is_some()
            && plan(self.room, *floor, boxes, at, was).is_some()
    }
}

/// Every thing in the way of the plan, each grown by `by` on every side: the place's solids and its
/// loose objects (a ball as its bounding square).
fn obstacles(room: &Room, objects: &[(BodyShape, LocalPosition)], by: i32) -> Vec<Area> {
    let square = |centre: Point, hx: i32, hy: i32| Area {
        min: Point::new(centre.x - hx, centre.y - hy),
        max: Point::new(centre.x + hx, centre.y + hy),
    };
    let mut boxes: Vec<Area> = room
        .solids
        .iter()
        .map(|(area, _)| grow(*area, by))
        .collect();
    boxes.extend(objects.iter().map(|(object, at)| {
        let (hx, hy) = object.half_footprint();
        grow(square(point(*at), hx, hy), by)
    }));
    boxes
}

/// The disc of radius `clearance` round `at`, where a walker's centre may not be, covered by two boxes:
///
/// ```text
///      ┌──┐       each reaches `clearance` one way and clearance ÷ √2, rounded up, the other way.
///   ┌──┼──┼──┐    A point of the disc is within ÷ √2 of the centre on one axis at least, so one of
///   │  │  │  │    the two holds it: no route comes nearer than `clearance`. The farthest corner is
///   └──┼──┼──┘    √1.5 × clearance out (625 mm at 510), where a square's is √2 × (721 mm).
///      └──┘
/// ```
fn round(at: Point, clearance: i32) -> [Area; 2] {
    let half = (i64::from(clearance).pow(2) + 1) / 2;
    let near = i32::try_from(ceil_length(half)).expect("shorter than the clearance");
    let reaching = |x: i32, y: i32| Area {
        min: Point::new(at.x - x, at.y - y),
        max: Point::new(at.x + x, at.y + y),
    };
    [reaching(clearance, near), reaching(near, clearance)]
}

/// A position's ground point.
fn point(at: LocalPosition) -> Point {
    Point::new(at.x().value(), at.y().value())
}

/// `area` grown by `by` on every side (shrunk when `by` is negative).
const fn grow(area: Area, by: i32) -> Area {
    Area {
        min: Point::new(area.min.x - by, area.min.y - by),
        max: Point::new(area.max.x + by, area.max.y + by),
    }
}

/// Whether `p` lies in the open interior of `area`.
const fn inside(area: &Area, p: Point) -> bool {
    p.x > area.min.x && p.x < area.max.x && p.y > area.min.y && p.y < area.max.y
}

/// Whether `p` is a point a route may end at: in the shrunk floor, edges included, and in no grown
/// box's open interior.
fn free(floor: Area, boxes: &[Area], p: Point) -> bool {
    floor.holds(p, 0) && !boxes.iter().any(|area| inside(area, p))
}

/// Where the route ends: `to` when it is free, else the nearest free point of the 50 mm lattice
/// (step-11 SD-N5), [`None`] when there is none.
fn goal(room: &Room, floor: Area, boxes: &[Area], to: Point) -> Option<Point> {
    if floor.min.x > floor.max.x || floor.min.y > floor.max.y {
        return None;
    }
    if free(floor, boxes, to) {
        return Some(to);
    }
    nearest_free(room, to, &|p| free(floor, boxes, p))
}
/// `area` shrunk until `start`, which lies in its open interior, lies on its edge: the part of the box
/// a start inside it may not cross.
fn core(area: &Area, start: Point) -> Area {
    let depth = (start.x - area.min.x)
        .min(area.max.x - start.x)
        .min(start.y - area.min.y)
        .min(area.max.y - start.y);
    grow(*area, -depth)
}

/// ⌊√v⌋ and ⌈√v⌉ of a squared length.
fn floor_length(v: i64) -> i64 {
    v.isqrt()
}

fn ceil_length(v: i64) -> i64 {
    let root = v.isqrt();
    if root * root == v { root } else { root + 1 }
}

fn length2(a: Point, b: Point) -> i64 {
    let dx = i64::from(a.x) - i64::from(b.x);
    let dy = i64::from(a.y) - i64::from(b.y);
    dx * dx + dy * dy
}

/// One plan's visibility graph: node 0 the start, node 1 the goal, then the usable corners.
struct Graph {
    nodes: Vec<Point>,
    boxes: Vec<Area>,
    /// For edges from the start: each box, or its core when the start lies inside it.
    from_start: Vec<Area>,
}

impl Graph {
    fn new(start: Point, goal: Point, floor: Area, boxes: Vec<Area>) -> Self {
        let mut nodes = vec![start, goal];
        for (index, area) in boxes.iter().enumerate() {
            for corner in corners(area) {
                let in_floor = corner.x > floor.min.x
                    && corner.x < floor.max.x
                    && corner.y > floor.min.y
                    && corner.y < floor.max.y;
                let in_other = boxes
                    .iter()
                    .enumerate()
                    .any(|(other, area)| other != index && inside(area, corner));
                if in_floor && !in_other {
                    nodes.push(corner);
                }
            }
        }
        let from_start = boxes
            .iter()
            .map(|area| {
                if inside(area, start) {
                    core(area, start)
                } else {
                    *area
                }
            })
            .collect();
        Self {
            nodes,
            boxes,
            from_start,
        }
    }

    /// Whether the edge from node `i` to node `j` exists.
    fn visible(&self, i: usize, j: usize) -> bool {
        let (a, b) = (self.nodes[i], self.nodes[j]);
        let boxes = if i == 0 {
            &self.from_start
        } else {
            &self.boxes
        };
        !boxes.iter().any(|area| blocks(area, a, b))
    }

    /// The shortest path's points after the start, or [`None`] when the goal cannot be reached.
    fn search(&self) -> Option<Vec<Point>> {
        let goal = self.nodes[1];
        if self.visible(0, 1) {
            return Some(vec![goal]);
        }
        let (path, _) = astar(
            &0_usize,
            |&i| {
                let from = self.nodes[i];
                (0..self.nodes.len())
                    .filter(move |&j| j != i && j != 0 && self.nodes[j] != from)
                    .filter(move |&j| self.visible(i, j))
                    .map(move |j| (j, ceil_length(length2(from, self.nodes[j]))))
                    .collect::<Vec<_>>()
            },
            |&i| floor_length(length2(self.nodes[i], goal)),
            |&i| i == 1,
        )?;
        Some(path.into_iter().skip(1).map(|i| self.nodes[i]).collect())
    }
}

#[cfg(test)]
mod landing_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn area(min: (i32, i32), max: (i32, i32)) -> Area {
        Area {
            min: Point::new(min.0, min.1),
            max: Point::new(max.0, max.1),
        }
    }

    /// The edge test against hand-drawn cases: through, along an edge, through a corner, beside.
    #[test]
    fn a_segment_is_blocked_only_by_the_open_interior() {
        let b = area((0, 0), (10, 10));
        let p = Point::new;
        assert!(blocks(&b, p(-5, 5), p(15, 5)), "straight through");
        assert!(blocks(&b, p(2, 2), p(3, 3)), "wholly inside");
        assert!(!blocks(&b, p(-5, 0), p(15, 0)), "along the south edge");
        assert!(
            !blocks(&b, p(-5, 5), p(5, -5)),
            "through the south-west corner only"
        );
        assert!(!blocks(&b, p(-5, 11), p(15, 11)), "beside");
        assert!(
            blocks(&b, p(-5, 6), p(6, -5)),
            "across the corner, inside it"
        );
        assert!(
            !blocks(&b, p(-5, 4), p(4, -5)),
            "past the corner, outside it"
        );
    }

    /// A start inside a box may step away, along or out of it, but not across its core.
    #[test]
    fn a_start_inside_a_grown_box_may_leave_it_but_not_cross_it() {
        let b = area((0, 0), (1_000, 1_000));
        let start = Point::new(100, 500);
        let c = core(&b, start);
        assert_eq!(c, area((100, 100), (900, 900)));
        assert!(!blocks(&c, start, Point::new(-500, 500)), "away, west");
        assert!(!blocks(&c, start, Point::new(100, 2_000)), "along its edge");
        assert!(blocks(&c, start, Point::new(1_500, 500)), "across");
    }

    /// The café's window side as Market Town has it, with one person at each of two window stools and a
    /// third between them who wants to leave by the door (#920). Taken as squares with the margin, the
    /// person at the stool and the chair behind them overlap, and every such walk was Unreachable; between
    /// the round body and the chair a walker fits.
    #[test]
    fn a_way_out_past_a_round_body_is_found_where_a_square_shuts_it() {
        let shape: PlaceShape = serde_json::from_value(serde_json::json!({
            "floor": { "min": { "x": 0, "y": 0 }, "max": { "x": 8_320, "y": 10_320 } },
            "solids": [
                { "min": { "x": 2_360, "y": 950 }, "max": { "x": 8_020, "y": 1_290 }, "height": 765 },
                { "min": { "x": 2_938, "y": 1_436 }, "max": { "x": 3_382, "y": 1_884 }, "height": 751 },
                { "min": { "x": 4_517, "y": 1_415 }, "max": { "x": 5_003, "y": 1_905 }, "height": 751 },
                { "min": { "x": 3_908, "y": 2_823 }, "max": { "x": 4_492, "y": 3_297 }, "height": 975 },
                { "min": { "x": 4_443, "y": 2_743 }, "max": { "x": 5_277, "y": 3_577 }, "height": 716 },
            ],
        }))
        .expect("a shape");
        let at =
            |x: i32, y: i32| LocalPosition::on_ground(Millimetres::new(x), Millimetres::new(y));
        let others = [at(3_160, 2_144), at(4_760, 2_165)];
        let (start, door) = (at(3_640, 2_470), at(1_610, 400));
        let RouteAnswer::Waypoints(route) = route_among(&shape, &[], start, door, &others) else {
            panic!("there is a way out between the person at the stool and the chair");
        };
        assert_eq!(route.points().last(), Some(&door), "it ends at the door");
        let mut from = point(start);
        for next in route.points().iter().copied().map(point) {
            for other in others.map(point) {
                assert!(
                    segment_clear_of(from, next, other, APART),
                    "{from:?} to {next:?} comes nearer than {APART} mm to {other:?}"
                );
            }
            from = next;
        }
    }

    /// By true distance, millimetre by millimetre: no point nearer the person than the clearance is left
    /// open, and none farther than 1.25 times the clearance is shut (a square shuts up to 1.41 times).
    #[test]
    fn the_boxes_round_a_person_hold_the_whole_disc_and_little_more() {
        let at = Point::new(3_160, 2_144);
        for clearance in [APART, 300] {
            let boxes = round(at, clearance);
            for dx in -750..=750 {
                for dy in -750..=750 {
                    let p = Point::new(at.x + dx, at.y + dy);
                    let shut = boxes.iter().any(|area| inside(area, p));
                    let apart2 = i64::from(dx * dx + dy * dy);
                    let far = i64::from(clearance * 5 / 4);
                    assert!(
                        shut || apart2 >= i64::from(clearance).pow(2),
                        "({dx}, {dy}) is open, nearer than {clearance}"
                    );
                    assert!(
                        !shut || apart2 <= far * far,
                        "({dx}, {dy}) is shut, farther than {far}"
                    );
                }
            }
        }
    }

    /// A route passes a person exactly as near as the resolver lets two people be, and never nearer.
    #[test]
    fn a_route_passes_a_person_where_two_bodies_fit_and_not_a_millimetre_less() {
        let at =
            |x: i32, y: i32| LocalPosition::on_ground(Millimetres::new(x), Millimetres::new(y));
        // A person on the middle of a floor 6 m long; the walker passes from end to end.
        let nearest = |width: i32| {
            let shape: PlaceShape = serde_json::from_value(serde_json::json!({
                "floor": { "min": { "x": 0, "y": 0 }, "max": { "x": 6_000, "y": width } },
                "solids": [],
            }))
            .expect("a shape");
            let (start, person) = (at(1_000, 400), at(3_000, 400));
            let RouteAnswer::Waypoints(route) =
                route_among(&shape, &[], start, at(5_000, 400), &[person])
            else {
                return None;
            };
            let points: Vec<Point> = std::iter::once(start)
                .chain(route.points().iter().copied())
                .map(point)
                .collect();
            (1..=2_000).rev().find(|apart| {
                points
                    .windows(2)
                    .all(|leg| segment_clear_of(leg[0], leg[1], point(person), *apart))
            })
        };
        // The narrowest floor on which a corner that far from the person lies inside the shrunk floor.
        let past = |clearance: i32| 400 + clearance + GROWN + 1;
        assert_eq!(nearest(3_000), Some(510), "room to spare");
        assert_eq!(nearest(past(510)), Some(510), "just room for two bodies");
        assert_eq!(nearest(past(509)), None, "no room");
    }

    /// A new plan after a stop begins beside the person who stopped the walker, inside their boxes, and has
    /// somebody else to go round behind them. From every side of the first person: one short step out that
    /// touches nobody, then no leg nearer to either of the two than two bodies may be.
    #[test]
    fn a_walker_stopped_beside_one_person_goes_round_two() {
        let at =
            |x: i32, y: i32| LocalPosition::on_ground(Millimetres::new(x), Millimetres::new(y));
        let shape: PlaceShape = serde_json::from_value(serde_json::json!({
            "floor": { "min": { "x": 0, "y": 0 }, "max": { "x": 6_000, "y": 3_000 } },
            "solids": [],
        }))
        .expect("a shape");
        let (stopper, second, goal) = (at(2_500, 1_500), at(3_900, 1_500), at(5_400, 1_500));
        for (dx, dy) in [(508, 0), (469, 195), (359, 359), (195, 469), (0, 508)] {
            for (east, north) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let start = at(2_500 + east * dx, 1_500 + north * dy);
                for people in [[stopper, second], [second, stopper]] {
                    let RouteAnswer::Waypoints(route) =
                        route_among(&shape, &[], start, goal, &people)
                    else {
                        panic!("there is a way round both from {start:?}");
                    };
                    let points: Vec<Point> = route.points().iter().copied().map(point).collect();
                    assert_eq!(points.last(), Some(&point(goal)), "from {start:?}");
                    assert!(
                        length2(point(start), points[0]) <= i64::from(GROWN).pow(2),
                        "a short step out: {start:?} to {:?}",
                        points[0]
                    );
                    for person in people.map(point) {
                        assert!(
                            segment_clear_of(
                                point(start),
                                points[0],
                                person,
                                2 * PERSON_RADIUS.value()
                            ),
                            "the step out from {start:?} touches {person:?}"
                        );
                        for leg in points.windows(2) {
                            assert!(
                                segment_clear_of(leg[0], leg[1], person, APART),
                                "{leg:?} comes nearer than {APART} mm to {person:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// M-3 (E-NW4): the café's front corner as 12d draws it — the bench's seat slab (2 360 … 8 020,
    /// 460 … 900) and the open door leaf (751 … 1 153, 0 … 746) against the front wall — with a person
    /// left by the resolver at (2 194, 260): R + GAP from the wall and from the bench's corner, inside
    /// the planner's margin of both. The walk out first steps to the nearest free point and then goes
    /// on; before the fix every walk from here was Unreachable.
    #[test]
    fn a_start_pinned_in_the_margin_steps_out_first() {
        let shape: PlaceShape = serde_json::from_value(serde_json::json!({
            "floor": { "min": { "x": 0, "y": 0 }, "max": { "x": 8_320, "y": 10_320 } },
            "solids": [
                { "min": { "x": 2_360, "y": 460 }, "max": { "x": 8_020, "y": 900 }, "height": 470 },
                { "min": { "x": 751, "y": 0 }, "max": { "x": 1_153, "y": 746 }, "height": 2_070 },
            ],
        }))
        .expect("a shape");
        let at =
            |x: i32, y: i32| LocalPosition::on_ground(Millimetres::new(x), Millimetres::new(y));
        // R + GAP from the front wall, and just over R + GAP from the bench's south-west corner
        // (2 360, 460): at R 250 this is alice's (2 192, 260); at R 300, (2 087, 310).
        let clear = PERSON_RADIUS.value() + GAP.value();
        let rise = 460 - clear;
        let along = i32::try_from((i64::from(clear).pow(2) - i64::from(rise).pow(2)).isqrt())
            .expect("small")
            + 2;
        let start = at(2_360 - along, clear);
        let RouteAnswer::Waypoints(route) = route_in(&shape, &[], start, at(4_000, 5_000), None)
        else {
            panic!("a start in the margin has a way out: {start:?}");
        };
        let first = route.points()[0];
        let room = shape.room();
        let floor = grow(room.floor, -GROWN);
        let boxes: Vec<Area> = room.solids.iter().map(|(a, _)| grow(*a, GROWN)).collect();
        assert!(
            !free(floor, &boxes, point(start)),
            "the start is in the margin"
        );
        assert!(
            free(floor, &boxes, point(first)),
            "the first step ends free: {first:?}"
        );
        assert!(
            length2(point(start), point(first)) <= i64::from(GROWN).pow(2),
            "a short step out of the margin: {start:?} → {first:?}"
        );
        assert_eq!(
            route.points().last(),
            Some(&at(4_000, 5_000)),
            "and the walk arrives"
        );
    }
}
