//! Whoever asks for room waits for it, and nobody walks through the way somebody has just gone
//! (`DECISIONS.md` `ARC-427`).
//!
//! ```text
//! held       a walker for whom room is being made stands until the world's `make_room_wait_s` has passed
//! asks       a stride that moves somebody aside: they step aside, the walker stands, and asks again
//! kept off   nobody is moved into the stride another walker is waiting to take: whoever wants that waits.
//!            Nor does a walker of lower rank end a stride of their own in it
//! yields     a stride that would pass too near a way already gone in this second: turned right when the
//!            two meet head-on, else a half, a quarter, an eighth of it, else none
//! ```
//!
//! What is tested is what is drawn: in one second a person goes straight from where they began it to where they
//! end it, at their own speed, and then stands. So between two people there are at most two straight pieces of
//! relative motion, tested exactly on integers.
//!
//! Only the stride clock's own strides are paced. A `move` and a `shove` are not: they steer step by step, and
//! their ways count for the strides after them. Coming in through a door is not a stride (`entry.rs`).

use mineworld_contracts::{EntityId, PlaceId, WorldTime};
use mineworld_kernel::{KernelError, WorldRead, WorldView, owned_component};
use mineworld_movement::{Walking, walking_speed};
use mineworld_presence::{Arrived, StoppedShort};
use serde::{Deserialize, Serialize};

use crate::doorway::APART;
use crate::geometry::{
    Point, SNAP, YIELD_HALVINGS, cross, distance2, head_on, scaled_down, segment_clear_of,
    turned_right,
};
use crate::resolve::{Answer, Here, Outcome, Policy, Waited};
use crate::settings::make_room_wait;
use crate::system::BodiesSystem;

/// Where a person last went within a place, as this pack heard it: the way of the second `at`, and, for a
/// walker who was asked to wait, until when and for which stride. Written only from presence's `arrived` and
/// `stopped-short`; a way of an earlier second is over and says only where the person stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LastWay {
    place: PlaceId,
    at: WorldTime,
    from: (i32, i32),
    to: (i32, i32),
    #[serde(default, skip_serializing_if = "Option::is_none")]
    waits: Option<Waits>,
}

/// A walker who waits: on which walk, told by when it began, until when, and to where the stride goes that they
/// wait for. A walk begun since is another one: it waits for nobody, and nobody keeps out of the old one's stride.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Waits {
    walk: WorldTime,
    until: WorldTime,
    wants: (i32, i32),
}

owned_component! {
    component = LastWay,
    owner = BodiesSystem,
    component_type = "last-way",
    schema_version = 1,
}

const fn point((x, y): (i32, i32)) -> Point {
    Point::new(x, y)
}

fn ground(location: &mineworld_contracts::Location) -> Option<(i32, i32)> {
    location
        .local()
        .map(|local| (local.x().value(), local.y().value()))
}

/// Presence recorded an arrival: the person's way of this second goes on to where they are now. Coming from
/// another place, or without a position before, there is no way: they are there.
pub(crate) fn heard_arrived(
    world: &mut WorldView<'_, BodiesSystem>,
    arrived: &Arrived,
) -> Result<(), KernelError> {
    let person = arrived.person().entity_id();
    let place = arrived.location().place();
    let before = world.read().component::<LastWay>(person).copied();
    let Some(to) = ground(&arrived.location()) else {
        if before.is_some() {
            world.remove::<LastWay>(person)?;
        }
        return Ok(());
    };
    let now = world.at();
    let before = before.filter(|way| way.place == place);
    let from = match before {
        Some(way) if way.at == now => way.from,
        Some(way) => way.to,
        None => to,
    };
    world.insert(
        person,
        LastWay {
            place,
            at: now,
            from,
            to,
            waits: before.and_then(|way| way.waits),
        },
    )?;
    Ok(())
}

/// Presence recorded that a stride stopped short because the walker waits: until when, and for which stride.
pub(crate) fn heard_stopped_short(
    world: &mut WorldView<'_, BodiesSystem>,
    stopped: &StoppedShort,
) -> Result<(), KernelError> {
    let (Some(until), Some(wants)) = (stopped.waits_until(), ground(&stopped.wanted())) else {
        return Ok(());
    };
    let person = stopped.person().entity_id();
    let (Some(way), Some(walk)) = (
        world.read().component::<LastWay>(person).copied(),
        world
            .read()
            .component::<Walking>(person)
            .map(Walking::started),
    ) else {
        return Ok(());
    };
    world.insert(
        person,
        LastWay {
            waits: Some(Waits { walk, until, wants }),
            ..way
        },
    )?;
    Ok(())
}

/// One person's way in the present second: straight from `from` to `to` at `speed` mm per second, then
/// standing. Whoever has not moved in it stands: `from` is `to`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Way {
    pub(crate) from: Point,
    pub(crate) to: Point,
    pub(crate) speed: u32,
}

impl Way {
    pub(crate) fn moves(&self) -> bool {
        self.from != self.to
    }

    /// Whether two people never come nearer than two radii and a gap while both go their ways — or than they
    /// already are at the start of the second, if that is less. One straight piece while both go, one while
    /// the slower still goes. The place of the one at the instant the other arrives is rounded to a
    /// millimetre, and [`SNAP`] allows for it.
    pub(crate) fn clear_of(&self, other: &Self) -> bool {
        let time = |a: &Self, b: &Self| a.to.minus(a.from).length() * i64::from(b.speed);
        let (first, last) = if time(self, other) <= time(other, self) {
            (self, other)
        } else {
            (other, self)
        };
        let reached = match time(last, first) {
            0 => last.from,
            whole => last.from.plus(scaled_down(
                last.to.minus(last.from),
                time(first, last),
                whole,
            )),
        };
        let apart = distance2(first.from, last.from)
            .isqrt()
            .min(i64::from(APART));
        let radius = i32::try_from(apart).expect("at most APART") - SNAP.value();
        let middle = Point::new(0, 0);
        let (start, met, end) = (
            first.from.minus(last.from),
            first.to.minus(reached),
            first.to.minus(last.to),
        );
        segment_clear_of(start, met, middle, radius) && segment_clear_of(met, end, middle, radius)
    }
}

/// A stride a walker is waiting to take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Kept {
    /// Whose: their index in [`Here::standing`].
    pub(crate) by: usize,
    pub(crate) from: Point,
    pub(crate) to: Point,
}

impl Kept {
    /// Whether somebody who stands at `p` leaves it free.
    fn free_of(&self, p: Point) -> bool {
        segment_clear_of(self.from, self.to, p, APART)
    }
}

/// The second as a paced stride sees it: what everybody in the place has done in it, and who waits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Second {
    pub(crate) now: WorldTime,
    /// The world's `make_room_wait_s`.
    pub(crate) wait: u32,
    /// The walker's own hold, when they still wait for room.
    pub(crate) held: Option<WorldTime>,
    /// Everybody's way so far, parallel to [`Here::standing`].
    pub(crate) ways: Vec<Way>,
    /// The strides other walkers are waiting to take; none in a world whose wait is 0.
    pub(crate) kept: Vec<Kept>,
}

impl Second {
    /// The present second for `walker`'s stride among `standing` in `place`, or [`None`] when the arrival is
    /// not a stride of the stride clock: nobody without a walk is paced, nor a walker who has already strided
    /// at this instant — then it is a `shove` that moves them.
    pub(crate) fn of(
        world: &WorldRead<'_>,
        place: PlaceId,
        walker: EntityId,
        standing: &[(EntityId, Point)],
    ) -> Option<Self> {
        let now = world.at();
        let walk = world.component::<Walking>(walker)?;
        if walk.strode() >= now {
            return None;
        }
        let last = |person: EntityId| {
            world
                .component::<LastWay>(person)
                .filter(|way| way.place == place)
        };
        let waits = |person: EntityId| {
            let walk = world.component::<Walking>(person)?.started();
            last(person)
                .and_then(|way| way.waits)
                .filter(|waits| waits.walk == walk)
                .filter(|waits| waits.until > now)
        };
        let wait = make_room_wait(world).seconds();
        Some(Self {
            now,
            wait,
            held: waits(walker).map(|waits| waits.until),
            ways: standing
                .iter()
                .map(|(person, at)| Way {
                    from: last(*person)
                        .filter(|way| way.at == now)
                        .map_or(*at, |way| point(way.from)),
                    to: *at,
                    speed: walking_speed(world, *person).mm_per_second(),
                })
                .collect(),
            kept: standing
                .iter()
                .enumerate()
                .filter(|(_, (person, _))| wait > 0 && *person != walker)
                .filter_map(|(by, (person, at))| {
                    waits(*person).map(|waits| Kept {
                        by,
                        from: *at,
                        to: point(waits.wants),
                    })
                })
                .collect(),
        })
    }

    /// The next second.
    pub(crate) fn next(&self) -> WorldTime {
        WorldTime::from_seconds(self.now.seconds() + 1)
    }

    /// Until when a walker stands who asks for room now.
    pub(crate) fn room_made(&self) -> WorldTime {
        WorldTime::from_seconds(self.now.seconds() + i64::from(self.wait))
    }

    /// The first other person whose way in this second the walker at index `me` would come too near on their way
    /// to `to`; the people at the indexes `spared` do not count.
    fn met(&self, me: usize, to: Point, spared: &[usize]) -> Option<usize> {
        let mine = Way {
            to,
            ..self.ways[me]
        };
        (0..self.ways.len())
            .filter(|index| *index != me && !spared.contains(index))
            .filter(|index| self.ways[*index].moves())
            .find(|index| !mine.clear_of(&self.ways[*index]))
    }

    /// Whether somebody who stands at `p` leaves every stride free that a walker is waiting to take.
    pub(crate) fn keeps_off(&self, p: Point) -> bool {
        self.kept.iter().all(|kept| kept.free_of(p))
    }

    /// The first walker ranked above the walker at index `me` (`ARC-333` R1) in whose awaited stride somebody at `p`
    /// would stand. Without this, whoever just made room walks straight back, and is asked again, until the one
    /// who waits gives up. Only the lower rank yields, so no two people wait for each other.
    fn reserved(&self, here: &Here, me: usize, p: Point) -> Option<usize> {
        self.kept
            .iter()
            .filter(|kept| here.walking[kept.by] < here.walking[me])
            .find(|kept| !kept.free_of(p))
            .map(|kept| kept.by)
    }
}

/// A stride in `here`: [`crate::stride::stride`]'s answer, and for a paced one held while room is still being
/// made, or cut short of the ways others have gone in this second.
pub(crate) fn stride(
    here: &Here,
    walker: EntityId,
    start: Point,
    target: Point,
    policy: Policy,
) -> Answer {
    let resolved = |aim: Point| crate::stride::stride(here, walker, start, aim, policy);
    let Some(second) = here.second.as_ref().filter(|_| start != target) else {
        return resolved(target);
    };
    if let Some(until) = second.held {
        return Answer::waiting(start, None, until, Waited::StillForRoom);
    }
    let answer = resolved(target);
    if answer.waits_until.is_some() || answer.reached == start {
        return answer;
    }
    let me = here.index_of(walker);
    // Whoever was moved for this very stride (a wait of 0) has left its corridor: only the others' ways count.
    let spared: Vec<usize> = answer
        .displaced
        .iter()
        .map(|(person, _)| here.index_of(*person))
        .collect();
    let Some(other) = second
        .met(me, answer.reached, &spared)
        .or_else(|| second.reserved(here, me, answer.reached))
    else {
        return answer;
    };
    let asked = answer.reached.minus(start);
    let turned = (policy.bias && meets_head_on(asked, start, &second.ways[other]))
        .then(|| start.plus(turned_right(asked)));
    let shorter = (1..=YIELD_HALVINGS)
        .map(|k| start.plus(Point::new(asked.x / (1 << k), asked.y / (1 << k))));
    let by = Some(here.standing[other].0);
    turned
        .into_iter()
        .chain(shorter)
        .filter(|aim| *aim != start)
        // Resolved again: a piece of a clear stride is clear of the room, a piece of a swept one is swept.
        .map(resolved)
        .find(|piece| {
            piece.displaced.is_empty()
                && piece.waits_until.is_none()
                && piece.reached != start
                && second.met(me, piece.reached, &[]).is_none()
                && second.reserved(here, me, piece.reached).is_none()
        })
        .map_or_else(
            || Answer::waiting(start, by, second.next(), Waited::ForAWay),
            |piece| Answer {
                stopped_by: by,
                waits_until: Some(second.next()),
                outcome: Outcome {
                    waited: Waited::ForAWay,
                    ..piece.outcome
                },
                ..piece
            },
        )
}

/// Whether a stride of `asked` from `start` meets `other` head-on (step-11 SD-B10): they go against each other, and
/// the other began within the band of the stride's line.
fn meets_head_on(asked: Point, start: Point, other: &Way) -> bool {
    let theirs = other.to.minus(other.from);
    let along = i64::from(asked.x) * i64::from(theirs.x) + i64::from(asked.y) * i64::from(theirs.y);
    let off = cross(start, start.plus(asked), other.from);
    along < 0 && head_on(asked, off * off)
}

#[cfg(test)]
mod tests;
