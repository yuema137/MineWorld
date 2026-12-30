//! Doorways stay passable (`DECISIONS.md` `ARC-330`; S35 N-f).
//!
//! Two behaviour models from games, adopted as data-free rules that read only a place's own geometry:
//!
//! ```text
//! R1  arrival spot   a walk to a place as a whole ends at the first free point of the 50 mm lattice,
//!                    in entry's E3 order from where the walker entered, that is THRESHOLD_CLEAR from
//!                    every doorway point of the place, free by the route planner's own test, and two
//!                    radii and a gap from everyone else standing there; none → the walk ends on
//!                    entering (movement's Wayfinder::arrival_spot, answered in route.rs)
//! R2  give way       a walker's stride blocked by people who rank lower — no walk in progress, or
//!                    (`ARC-333` R1) a walk that started later, ties to the higher id — moves each of
//!                    them, nearest the walker first, to the nearest free lattice point out of the
//!                    walker's corridor, within GIVE_WAY_MAX, reached without crossing a solid, from
//!                    which a route can start and lead back (route.rs Starts; Q-S34d1-3, F-Ni-3) —
//!                    THRESHOLD_CLEAR from every doorway point when such a point exists; a person in
//!                    the way with no such point may take one that up to two idle neighbours step
//!                    aside from, by the same rule (F-Ni-4); the result is verified (V1–V4) like every
//!                    candidate (stride.rs)
//! ```
//!
//! Neither rule names a place, a person or a world. Integers only.

use mineworld_contracts::{Millimetres, PlaceId};
use mineworld_kernel::WorldRead;
use mineworld_movement::Passages;

use crate::entry::nearest_free_within;
use crate::footprint::{Footprint, Placed};
use crate::geometry::{
    GAP, LATTICE, NUDGED_MAX, PERSON_RADIUS, Point, Room, TOLERANCE, distance2, segment_clear_of,
};
use crate::pace::{Second, Way};
use crate::resolve::Here;
use crate::route::Starts;

/// How far, centre to centre, an arrival spot and a give-way point keep from every doorway point:
/// one person standing (R 250) plus a passing lane of one person's width (0.6 m) plus the gap. The
/// minimum clear door width of 815 mm (ADA 2010 §404.2.3) plus a body's radius each side; Fruin (1971)
/// level-of-service A gives a standing pedestrian about 1.2 m².
pub const THRESHOLD_CLEAR: Millimetres = Millimetres::new(1_200);

/// The farthest a person who is not walking steps aside for one who is: one comfortable step aside
/// and back, the same 1.2 m as [`THRESHOLD_CLEAR`].
pub const GIVE_WAY_MAX: Millimetres = Millimetres::new(1_200);

/// Every doorway point of `place` in its own frame: the near side of each of movement's passages out
/// of it. A side the world does not model has no point.
pub(crate) fn doors(world: &WorldRead<'_>, place: PlaceId) -> Vec<Point> {
    world
        .component::<Passages>(place.entity_id())
        .into_iter()
        .flat_map(Passages::iter)
        .filter_map(|passage| passage.here())
        .map(|at| Point::new(at.x().value(), at.y().value()))
        .collect()
}

/// Whether `p` keeps [`THRESHOLD_CLEAR`] from every point of `doors`.
pub(crate) fn off_the_threshold(p: Point, doors: &[Point]) -> bool {
    let clear = i64::from(THRESHOLD_CLEAR.value());
    doors
        .iter()
        .all(|door| distance2(p, *door) >= clear * clear)
}

/// The most people one stride's give-way may move: twice a nudge's bound, since a cluster round a
/// doorway is what this rule exists for.
const GIVE_WAY_PEOPLE: usize = 2 * NUDGED_MAX;

/// The most idle neighbours who may step aside so that one blocked-in person in the way can take
/// their place's neighbourhood (`ARC-330` R2, F-Ni-4 note): two, one generation — a neighbour steps
/// aside only to a point that is already free, never by moving somebody else in turn.
const MAKE_ROOM_MAX: usize = 2;

/// R2 (`ARC-330`), widened by `ARC-333` R1 and by the F-Ni-4 note (make room): the people of `others`
/// (indexes, with their new points) who give way so that a walker at `start` can stride to `target`
/// along a clear corridor — or [`None`] when one of the people in the way does not yield to this
/// walker (`yields[index]` false: a walker whose walk ranks higher, or an anchored person), has no point
/// to go to and nobody can make room for one, or the corridor still is not clear after
/// [`GIVE_WAY_PEOPLE`] of them moved.
///
/// The people in the way are taken nearest the walker first (by their projection on the stride, then
/// by index). Each goes to the nearest point (entry's E3 order from where they stand: distance, then
/// y, then x) within [`GIVE_WAY_MAX`] that is free (a radius inside the floor and from every solid, two
/// radii and a gap from everyone, a radius from every object), out of the walker's corridor and reached
/// by a segment that meets no solid — preferring a point [`THRESHOLD_CLEAR`] from every doorway, and
/// taking the nearest one off the corridor only when none is. Every such point is one a route can start
/// from and lead back to where they stood ([`Starts`]): a person who gives way can always set off
/// again (Q-S34d1-3, F-Ni-3). Like a nudge, the step aside sweeps against the fixed geometry only; the
/// result is verified against everyone by the caller.
///
/// When no such point exists (F-Ni-4: a sleeper on the walker's way along a wall, the band beside the
/// corridor full of other sleepers), [`Aside::make_room`] lets the person take the nearest point that
/// only up to [`MAKE_ROOM_MAX`] idle neighbours stand too near, each of whom then steps aside by the
/// same rule, with the person already there.
///
/// For a walker who waits for the room (`ARC-427`), a way aside that keeps clear of where they wait and of the
/// ways already gone in this second is preferred, and a point in the stride another walker is waiting to take
/// is no point at all: when only that stands against it, the answer is [`GiveWay::KeptOff`].
pub(crate) fn give_way(
    here: &Here,
    me: usize,
    others: &[Point],
    yields: &[bool],
    objects: &[Footprint],
    target: Point,
) -> GiveWay {
    let start = here.standing[me].1;
    let second = here.second.as_ref().filter(|second| second.wait > 0);
    if let Some(steps) = steps_aside(here, me, second, others, yields, objects, target) {
        return GiveWay::Steps(steps);
    }
    let unkept = second
        .filter(|second| !second.kept.is_empty())
        .map(|second| Second {
            kept: Vec::new(),
            ..second.clone()
        });
    let possible = unkept.is_some_and(|second| {
        steps_aside(here, me, Some(&second), others, yields, objects, target).is_some()
    });
    match in_the_way(start, target, others) {
        Some(index) if possible => GiveWay::KeptOff(index),
        _ => GiveWay::No,
    }
}

/// What [`give_way`] answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GiveWay {
    /// These people step aside, to these points.
    Steps(Vec<(usize, Point)>),
    /// They could, but only into the stride another walker is waiting to take; this one is the nearest.
    KeptOff(usize),
    /// They cannot.
    No,
}

/// Who of `positions` is in the way of a stride: the nearest to the walker, then the lowest index.
fn in_the_way(start: Point, target: Point, positions: &[Point]) -> Option<usize> {
    (0..positions.len())
        .filter(|index| !segment_clear_of(start, target, positions[*index], APART))
        .min_by_key(|index| (along(start, target, positions[*index]), *index))
}

/// [`give_way`]'s people and their points, under the rules of `second` when the walker waits.
fn steps_aside(
    here: &Here,
    me: usize,
    second: Option<&Second>,
    others: &[Point],
    yields: &[bool],
    objects: &[Footprint],
    target: Point,
) -> Option<Vec<(usize, Point)>> {
    let start = here.standing[me].1;
    let placed: Vec<Placed> = here.objects.iter().map(|(_, placed)| *placed).collect();
    let aside = Aside {
        room: &here.room,
        doors: &here.doors,
        starts: Starts::new(&here.room, &placed),
        objects,
        start,
        target,
        waits: second.map(|second| (second, second.ways[me])),
    };
    let mut now = others.to_vec();
    // The others' ways of this second, in `others`' order: the walker is not one of them.
    let mut ways: Vec<Way> = second.map_or_else(Vec::new, |second| {
        let mut ways = second.ways.clone();
        ways.remove(me);
        ways
    });
    let mut moved: Vec<(usize, Point)> = Vec::new();
    loop {
        let Some(index) = in_the_way(start, target, &now) else {
            return (!moved.is_empty() && here.room.passable(start, target, &now)).then_some(moved);
        };
        if moved.len() >= GIVE_WAY_PEOPLE
            || !yields[index]
            || moved.iter().any(|(done, _)| *done == index)
        {
            return None;
        }
        let steps = match aside.spot(index, &now, &ways) {
            Some(to) => vec![(index, to)],
            None => aside.make_room(index, &now, &ways, yields, &moved)?,
        };
        if moved.len() + steps.len() > GIVE_WAY_PEOPLE {
            return None;
        }
        for (person, to) in steps {
            now[person] = to;
            if let Some(way) = ways.get_mut(person) {
                way.to = to;
            }
            moved.push((person, to));
        }
    }
}

/// Two radii and a gap: how far apart two people stand, and how far a person keeps from a corridor.
pub(crate) const APART: i32 = 2 * PERSON_RADIUS.value() + GAP.value();

/// One stride's give-way rule: where a person may step aside to, out of the corridor from `start` to
/// `target`.
struct Aside<'a> {
    room: &'a Room,
    doors: &'a [Point],
    starts: Starts<'a>,
    objects: &'a [Footprint],
    start: Point,
    target: Point,
    /// The second in which the walker waits for the room, and where they stand in it; [`None`] when they go in
    /// the same second.
    waits: Option<(&'a Second, Way)>,
}

impl Aside<'_> {
    /// Whether person `who`, going to `p`, keeps clear of the waiting walker and of every way already gone in
    /// this second. Always, when the walker does not wait.
    fn clear_way(&self, who: usize, p: Point, ways: &[Way]) -> bool {
        self.waits.is_none_or(|(_, walker)| {
            let mine = Way { to: p, ..ways[who] };
            mine.clear_of(&walker)
                && ways
                    .iter()
                    .enumerate()
                    .filter(|(other, way)| *other != who && way.moves())
                    .all(|(_, way)| mine.clear_of(way))
        })
    }

    /// Whether a person standing at `from` may step aside to `p`, everybody else aside: within
    /// [`GIVE_WAY_MAX`], a radius inside the floor and from every solid, out of the corridor, a radius
    /// clear of every object, reached by a segment that meets no solid, and a point the moved person can
    /// set off from ([`Starts`]).
    fn allows(&self, from: Point, p: Point) -> bool {
        let reach = i64::from(GIVE_WAY_MAX.value());
        distance2(p, from) <= reach * reach
            && self.room.free_at(p, &[self.start])
            && segment_clear_of(self.start, self.target, p, APART)
            && self.waits.is_none_or(|(second, _)| second.keeps_off(p))
            && self
                .objects
                .iter()
                .all(|footprint| !footprint.within(p, PERSON_RADIUS.value()))
            && clear_of_solids(self.room, from, p)
            && self.starts.lands(from, p)
    }

    /// R2's point for person `who` of `positions`: the nearest point [`Aside::allows`] that is also
    /// two radii and a gap from everyone else in `positions` — [`THRESHOLD_CLEAR`] from every doorway
    /// when such a point exists — or [`None`]. Of each kind, one with a clear way there first
    /// ([`Aside::clear_way`]): off every doorway comes before a clear way, so nobody ends up in a doorway to
    /// spare a walker one second.
    fn spot(&self, who: usize, positions: &[Point], ways: &[Way]) -> Option<Point> {
        let from = positions[who];
        let reach = i64::from(GIVE_WAY_MAX.value());
        let everyone: Vec<Point> = positions
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != who)
            .map(|(_, at)| *at)
            .collect();
        let free = |p: Point| self.allows(from, p) && self.room.free_at(p, &everyone);
        let nearest = |off: bool, clear: bool| {
            nearest_free_within(self.room, from, reach, &|p| {
                (!off || off_the_threshold(p, self.doors))
                    && (!clear || self.clear_way(who, p, ways))
                    && free(p)
            })
        };
        let kinds = [(true, true), (true, false), (false, true), (false, false)];
        kinds
            .into_iter()
            .filter(|(_, clear)| !clear || self.waits.is_some())
            .find_map(|(off, clear)| nearest(off, clear))
    }

    /// F-Ni-4: room for person `who`, who has no [`Aside::spot`]. The nearest point (E3 order from where
    /// they stand) that [`Aside::allows`] and that at most [`MAKE_ROOM_MAX`] other people stand nearer
    /// than two radii and a gap to — each of whom yields, has not moved in this give-way yet, and has a
    /// [`Aside::spot`] of their own with `who` already at that point (taken in `positions` order, each
    /// with those before already moved). The point and the neighbours' points, `who` first; [`None`]
    /// when no point qualifies.
    ///
    /// Terminates without cycles: a neighbour steps aside only by [`Aside::spot`], never by making room
    /// in turn (one generation), and a person already moved in this give-way is never a neighbour, so
    /// nobody moves twice in one resolution.
    ///
    /// A point with a clear way there comes first ([`Aside::clear_way`]).
    fn make_room(
        &self,
        who: usize,
        positions: &[Point],
        ways: &[Way],
        yields: &[bool],
        moved: &[(usize, Point)],
    ) -> Option<Vec<(usize, Point)>> {
        self.waits
            .is_some()
            .then(|| self.room_from_neighbours(who, positions, ways, yields, moved, true))
            .flatten()
            .or_else(|| self.room_from_neighbours(who, positions, ways, yields, moved, false))
    }

    /// [`Aside::make_room`], among the points with a clear way there only when `clear`.
    fn room_from_neighbours(
        &self,
        who: usize,
        positions: &[Point],
        ways: &[Way],
        yields: &[bool],
        moved: &[(usize, Point)],
        clear: bool,
    ) -> Option<Vec<(usize, Point)>> {
        let from = positions[who];
        let reach = i64::from(GIVE_WAY_MAX.value());
        let apart2 = i64::from(APART) * i64::from(APART);
        let found = std::cell::RefCell::new(None);
        nearest_free_within(self.room, from, reach, &|p| {
            if clear && !self.clear_way(who, p, ways) || !self.allows(from, p) {
                return false;
            }
            let near: Vec<usize> = (0..positions.len())
                .filter(|other| *other != who && distance2(positions[*other], p) < apart2)
                .collect();
            if near.len() > MAKE_ROOM_MAX
                || near
                    .iter()
                    .any(|n| !yields[*n] || moved.iter().any(|(done, _)| done == n))
            {
                return false;
            }
            let mut after = positions.to_vec();
            after[who] = p;
            let mut gone = ways.to_vec();
            if let Some(way) = gone.get_mut(who) {
                way.to = p;
            }
            let mut steps = vec![(who, p)];
            for n in near {
                let Some(to) = self.spot(n, &after, &gone) else {
                    return false;
                };
                after[n] = to;
                if let Some(way) = gone.get_mut(n) {
                    way.to = to;
                }
                steps.push((n, to));
            }
            *found.borrow_mut() = Some(steps);
            true
        })?;
        found.into_inner()
    }
}

/// How far along the stride from `start` to `target` the point `p` lies, unscaled.
fn along(start: Point, target: Point, p: Point) -> i64 {
    let (dx, dy) = (
        i64::from(target.x) - i64::from(start.x),
        i64::from(target.y) - i64::from(start.y),
    );
    dx * (i64::from(p.x) - i64::from(start.x)) + dy * (i64::from(p.y) - i64::from(start.y))
}

/// Whether a person stepping straight from `from` to `to` keeps clear of every solid: every point of
/// the segment, sampled at half the lattice step and at its end, a radius less the tolerance from
/// every solid. The floor is a rectangle, so a segment between two points on it stays on it.
fn clear_of_solids(room: &Room, from: Point, to: Point) -> bool {
    let length = to.minus(from).length();
    let step = i64::from(LATTICE.value() / 2);
    let steps = (length / step).max(1);
    let margin = PERSON_RADIUS.value() - TOLERANCE.value();
    (0..=steps).all(|k| {
        let at = Point::new(
            from.x + i32::try_from((i64::from(to.x - from.x) * k) / steps).expect("on the floor"),
            from.y + i32::try_from((i64::from(to.y - from.y) * k) / steps).expect("on the floor"),
        );
        room.clear_of_solids(at, margin)
    })
}

#[cfg(test)]
mod tests;
