//! R2's make-room step (`ARC-330` F-Ni-4 note), on hand-built scenes: a walker striding east along a
//! room's south wall, one idle person in its corridor, and idle people filling the band beside it.

use mineworld_contracts::EntityId;

use super::*;
use crate::geometry::Area;

/// An empty room `width` × 3 000 mm, with no doorway and no object.
fn here(width: i32, people: usize) -> Here {
    Here {
        room: Room {
            floor: Area {
                min: Point::new(0, 0),
                max: Point::new(width, 3_000),
            },
            solids: Vec::new(),
        },
        // The walker alone: the rule is handed the others.
        standing: vec![(EntityId::from_raw(1), START)],
        objects: Vec::new(),
        walking: vec![None; people],
        doors: Vec::new(),
        anchored: vec![false; people],
        second: None,
    }
}

const START: Point = Point::new(300, 350);
const TARGET: Point = Point::new(2_300, 350);

/// `others[0]` is the person in the corridor; the rest are idle and yield.
fn give(width: i32, others: &[Point]) -> Option<Vec<(usize, Point)>> {
    give_among(width, others, &vec![true; others.len()], TARGET)
}

/// [`give_way`]'s steps, with those of `yields` yielding, toward `target`.
fn give_among(
    width: i32,
    others: &[Point],
    yields: &[bool],
    target: Point,
) -> Option<Vec<(usize, Point)>> {
    match give_way(&here(width, others.len()), 0, others, yields, &[], target) {
        GiveWay::Steps(steps) => Some(steps),
        _ => None,
    }
}

fn p(x: i32, y: i32) -> Point {
    Point::new(x, y)
}

/// The person in the corridor has no free point within GIVE_WAY_MAX: the band north of the corridor is
/// two rows of idle people 520 mm apart. The nearest point off the corridor, (1 050, 900), has exactly
/// two of them nearer than two radii and a gap; each steps aside by R2's own rule with her already
/// there. The answer is the chain, the person in the way first, then the neighbours in index order.
#[test]
fn a_blocked_in_person_takes_a_point_two_neighbours_make_room_for() {
    let (_, width, scene) = scene("two");
    assert_eq!(
        give(width, &scene),
        Some(vec![
            (0, p(1_050, 900)),
            (2, p(600, 2_150)),
            (3, p(1_500, 2_150))
        ])
    );
}

/// The same band, four rows deep, in a room too narrow to step past the walker's target: every point
/// the person in the way could take has neighbours, and none of them has a point of their own. The
/// give-way answers None, and the walker's stride falls back as before (blocked at contact).
#[test]
fn when_no_neighbour_can_step_aside_nobody_gives_way() {
    let (_, width, scene) = scene("full");
    assert_eq!(give(width, &scene), None);
}

/// The nearest point off the corridor, (1 050, 900), has three neighbours: one more stands at
/// (1 050, 1 400). It is passed over for the nearest point with two, (900, 900).
#[test]
fn no_more_than_two_neighbours_make_room() {
    let (_, width, scene) = scene("three");
    assert_eq!(
        give(width, &scene),
        Some(vec![
            (0, p(900, 900)),
            (2, p(550, 1_600)),
            (3, p(1_550, 1_600))
        ])
    );
}

/// The same scene gives the same answer every time: the points are taken in entry's E3 order
/// (distance, then y, then x) from where each person stands, and the neighbours in index order, so
/// nothing depends on iteration order or on anything outside the scene.
#[test]
fn making_room_is_deterministic() {
    for (name, width, scene) in scenes() {
        let first = give(width, &scene);
        for _ in 0..3 {
            assert_eq!(give(width, &scene), first, "{name}");
        }
    }
}

/// Scene "two", but the neighbour at (780, 1 150) does not yield (an anchored person, or a walker who
/// ranks higher): the point it stands too near, (1 050, 900), is passed over for the next one, which
/// only the neighbour at (1 300, 1 150) stands too near.
#[test]
fn a_neighbour_who_does_not_yield_is_never_moved_to_make_room() {
    let (_, width, scene) = scene("two");
    let mut yields = vec![true; scene.len()];
    yields[2] = false;
    assert_eq!(
        give_among(width, &scene, &yields, TARGET),
        Some(vec![(0, p(1_250, 900)), (3, p(1_100, 2_150))])
    );
}

/// Two people in the corridor. The first takes (1 050, 900), two neighbours making room. The nearest
/// make-room point for the second, (1 550, 900), would need the first to move again; it is passed over
/// for (1 600, 900), and nobody moves twice in one give-way.
#[test]
fn nobody_moves_twice_in_one_give_way() {
    let mut scene = vec![p(1_040, 350), p(1_560, 350)];
    scene.extend(row(1_150, 2_860));
    scene.extend(row(1_670, 2_860));
    let moved = give(4_000, &scene).expect("both give way");
    assert_eq!(
        moved,
        vec![
            (0, p(1_050, 900)),
            (3, p(600, 2_150)),
            (4, p(1_500, 2_150)),
            (1, p(1_600, 900)),
            (5, p(2_050, 2_150)),
        ]
    );
    let mut people: Vec<usize> = moved.iter().map(|(person, _)| *person).collect();
    people.sort_unstable();
    people.dedup();
    assert_eq!(people.len(), moved.len(), "nobody moves twice: {moved:?}");
}

/// Three people in a long corridor, each hemmed in by three rows of idle people: each gives way only
/// with two neighbours making room, nine people in all — over `GIVE_WAY_PEOPLE` (8), so nobody gives
/// way and the stride falls back as before.
#[test]
fn a_give_way_that_would_move_more_than_eight_people_is_refused() {
    let mut scene = vec![p(820, 350), p(1_340, 350), p(1_860, 350)];
    for y in [1_150, 1_670, 2_190] {
        scene.extend(row(y, 3_900));
    }
    let yields = vec![true; scene.len()];
    assert_eq!(give_among(4_000, &scene, &yields, p(3_700, 350)), None);
}

fn scene(name: &str) -> (&'static str, i32, Vec<Point>) {
    scenes()
        .into_iter()
        .find(|(n, _, _)| *n == name)
        .expect("a scene")
}

/// Idle people 520 mm apart along `y`, from x 260 to `to`.
fn row(y: i32, to: i32) -> Vec<Point> {
    (0..)
        .map(|k| p(260 + 520 * k, y))
        .take_while(|q| q.x <= to)
        .collect()
}

fn scenes() -> Vec<(&'static str, i32, Vec<Point>)> {
    let mut two = vec![p(1_040, 350)];
    two.extend(row(1_150, 2_340));
    two.extend(row(1_670, 2_340));
    let mut full = vec![p(1_040, 350)];
    for y in [1_150, 1_670, 2_190, 2_710] {
        full.extend(row(y, 2_340));
    }
    let mut three = vec![p(1_040, 350)];
    three.extend(row(1_150, 2_340));
    three.push(p(1_050, 1_400));
    vec![
        ("two", 4_000, two),
        ("full", 2_600, full),
        ("three", 4_000, three),
    ]
}

/// Through the stride itself, which decides who yields to a walker (`ARC-333` R1, SD-b-2): scene
/// "two" with entity 1 walking from START to TARGET (its walk started at second 100), entity 2 idle in
/// its corridor and the rows idle — except that the row person at (780, 1 150), entity 4, either sits
/// (anchored) or is a walker whose walk started earlier (second 50). Neither yields, so neither is
/// moved to make room: (1 050, 900) is passed over for (1 250, 900), which only entity 5 at (1 300,
/// 1 150) stands too near, and the walker strides on.
fn stride_with_neighbour(kind: &str) -> crate::resolve::Answer {
    use crate::resolve::{PRODUCTION, Rank};
    use mineworld_contracts::{EntityId, WorldTime};

    let (_, width, scene) = scene("two");
    let mut standing = vec![(EntityId::from_raw(1), START)];
    standing.extend(
        scene
            .iter()
            .enumerate()
            .map(|(index, at)| (EntityId::from_raw(2 + index as u64), *at)),
    );
    let mut here = here(width, standing.len());
    let rank = |second, person| {
        Some(Rank {
            started: WorldTime::from_seconds(second),
            person: EntityId::from_raw(person),
        })
    };
    here.walking[0] = rank(100, 1);
    match kind {
        "anchored" => here.anchored[3] = true,
        "walking" => here.walking[3] = rank(50, 4),
        _ => {}
    }
    here.standing = standing;
    crate::stride::stride(&here, EntityId::from_raw(1), START, TARGET, PRODUCTION)
}

#[test]
fn a_seated_neighbour_is_never_moved_to_make_room() {
    let answer = stride_with_neighbour("anchored");
    assert_eq!(
        answer.displaced,
        vec![
            (mineworld_contracts::EntityId::from_raw(2), p(1_250, 900)),
            (mineworld_contracts::EntityId::from_raw(5), p(1_100, 2_150)),
        ]
    );
    assert_eq!(answer.reached, TARGET);
}

#[test]
fn a_neighbour_walking_with_a_higher_rank_is_never_moved_to_make_room() {
    let answer = stride_with_neighbour("walking");
    assert_eq!(
        answer.displaced,
        vec![
            (mineworld_contracts::EntityId::from_raw(2), p(1_250, 900)),
            (mineworld_contracts::EntityId::from_raw(5), p(1_100, 2_150)),
        ]
    );
    assert_eq!(answer.reached, TARGET);
}

/// Where the first of `others` steps aside to for a walker at (1 000, 1 500) who wants (2 340, 1 500) and waits a second
/// for the room. `gone` is where the last of the others came from in this second; `kept` a stride they wait to take.
fn aside_for_a_waiting_walker(
    others: &[Point],
    gone: Option<Point>,
    kept: Option<(Point, Point)>,
) -> GiveWay {
    use crate::pace::Kept;
    use mineworld_contracts::WorldTime;

    let (start, target) = (p(1_000, 1_500), p(2_340, 1_500));
    let stands = |at: Point| Way {
        from: at,
        to: at,
        speed: 1_340,
    };
    let mut ways = vec![stands(start)];
    ways.extend(others.iter().map(|at| stands(*at)));
    if let Some(from) = gone {
        ways.last_mut().expect("somebody").from = from;
    }
    let mut here = here(6_000, others.len());
    here.standing[0].1 = start;
    here.second = Some(Second {
        now: WorldTime::from_seconds(100),
        wait: 1,
        held: None,
        ways,
        kept: kept
            .map(|(from, to)| Kept {
                by: others.len(),
                from,
                to,
            })
            .into_iter()
            .collect(),
    });
    let yields = vec![true; others.len()];
    give_way(&here, 0, others, &yields, &[], target)
}

/// South is nearer. Somebody has just gone past there, so she goes north.
#[test]
fn whoever_steps_aside_keeps_off_the_ways_of_others() {
    let people = [p(1_700, 1_490), p(2_300, 900)];
    let aside = |gone| aside_for_a_waiting_walker(&people, gone, None);
    assert_eq!(aside(None), GiveWay::Steps(vec![(0, p(1_700, 950))]));
    assert_eq!(
        aside(Some(p(1_100, 900))),
        GiveWay::Steps(vec![(0, p(1_700, 2_050))])
    );
}

/// The same, with somebody who waits to go through the south.
#[test]
fn nobody_steps_aside_into_an_awaited_stride() {
    let people = [p(1_700, 1_490), p(3_000, 900)];
    let kept = (people[1], p(1_660, 900));
    assert_eq!(
        aside_for_a_waiting_walker(&people, None, Some(kept)),
        GiveWay::Steps(vec![(0, p(1_700, 2_050))])
    );
}

/// Straight to the sides stand two others. The nearest point left is behind the walker, and the way there leads past
/// them at less than two radii and a gap; she takes one she can reach clear of them.
#[test]
fn whoever_steps_aside_does_not_brush_past_the_waiting_walker() {
    let people = [p(1_520, 1_500), p(1_750, 2_150), p(1_750, 850)];
    let GiveWay::Steps(steps) = aside_for_a_waiting_walker(&people, None, None) else {
        panic!("she can step aside");
    };
    let [(0, to)] = steps[..] else {
        panic!("she alone: {steps:?}");
    };
    assert!(
        segment_clear_of(people[0], to, p(1_000, 1_500), APART - 2),
        "{to:?}"
    );
}
