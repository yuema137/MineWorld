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
pub(crate) fn give_way(
    here: &Here,
    others: &[Point],
    yields: &[bool],
    objects: &[Footprint],
    start: Point,
    target: Point,
) -> Option<Vec<(usize, Point)>> {
    let placed: Vec<Placed> = here.objects.iter().map(|(_, placed)| *placed).collect();
    let aside = Aside {
        room: &here.room,
        doors: &here.doors,
        starts: Starts::new(&here.room, &placed),
        objects,
        start,
        target,
    };
    let mut now = others.to_vec();
    let mut moved: Vec<(usize, Point)> = Vec::new();
    loop {
        let in_the_way = (0..now.len())
            .filter(|index| !segment_clear_of(start, target, now[*index], APART))
            .min_by_key(|index| (along(start, target, now[*index]), *index));
        let Some(index) = in_the_way else {
            return (!moved.is_empty() && here.room.passable(start, target, &now)).then_some(moved);
        };
        if moved.len() >= GIVE_WAY_PEOPLE
            || !yields[index]
            || moved.iter().any(|(done, _)| *done == index)
        {
            return None;
        }
        let steps = match aside.spot(index, &now) {
            Some(to) => vec![(index, to)],
            None => aside.make_room(index, &now, yields, &moved)?,
        };
        if moved.len() + steps.len() > GIVE_WAY_PEOPLE {
            return None;
        }
        for (person, to) in steps {
            now[person] = to;
            moved.push((person, to));
        }
    }
}

/// Two radii and a gap: how far apart two people stand, and how far a person keeps from a corridor.
const APART: i32 = 2 * PERSON_RADIUS.value() + GAP.value();

/// One stride's give-way rule: where a person may step aside to, out of the corridor from `start` to
/// `target`.
struct Aside<'a> {
    room: &'a Room,
    doors: &'a [Point],
    starts: Starts<'a>,
    objects: &'a [Footprint],
    start: Point,
    target: Point,
}

impl Aside<'_> {
    /// Whether a person standing at `from` may step aside to `p`, everybody else aside: within
    /// [`GIVE_WAY_MAX`], a radius inside the floor and from every solid, out of the corridor, a radius
    /// clear of every object, reached by a segment that meets no solid, and a point the moved person can
    /// set off from ([`Starts`]).
    fn allows(&self, from: Point, p: Point) -> bool {
        let reach = i64::from(GIVE_WAY_MAX.value());
        distance2(p, from) <= reach * reach
            && self.room.free_at(p, &[self.start])
            && segment_clear_of(self.start, self.target, p, APART)
            && self
                .objects
                .iter()
                .all(|footprint| !footprint.within(p, PERSON_RADIUS.value()))
            && clear_of_solids(self.room, from, p)
            && self.starts.lands(from, p)
    }

    /// R2's point for person `who` of `positions`: the nearest point [`Aside::allows`] that is also
    /// two radii and a gap from everyone else in `positions` — [`THRESHOLD_CLEAR`] from every doorway
    /// when such a point exists — or [`None`].
    fn spot(&self, who: usize, positions: &[Point]) -> Option<Point> {
        let from = positions[who];
        let reach = i64::from(GIVE_WAY_MAX.value());
        let everyone: Vec<Point> = positions
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != who)
            .map(|(_, at)| *at)
            .collect();
        let free = |p: Point| self.allows(from, p) && self.room.free_at(p, &everyone);
        nearest_free_within(self.room, from, reach, &|p| {
            free(p) && off_the_threshold(p, self.doors)
        })
        .or_else(|| nearest_free_within(self.room, from, reach, &free))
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
    fn make_room(
        &self,
        who: usize,
        positions: &[Point],
        yields: &[bool],
        moved: &[(usize, Point)],
    ) -> Option<Vec<(usize, Point)>> {
        let from = positions[who];
        let reach = i64::from(GIVE_WAY_MAX.value());
        let apart2 = i64::from(APART) * i64::from(APART);
        let found = std::cell::RefCell::new(None);
        nearest_free_within(self.room, from, reach, &|p| {
            if !self.allows(from, p) {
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
            let mut steps = vec![(who, p)];
            for n in near {
                let Some(to) = self.spot(n, &after) else {
                    return false;
                };
                after[n] = to;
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
