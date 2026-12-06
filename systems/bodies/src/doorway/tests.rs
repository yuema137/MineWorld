//! R2's make-room step (`ARC-330` F-Ni-4 note), on hand-built scenes: a walker striding east along a
//! room's south wall, one idle person in its corridor, and idle people filling the band beside it.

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
        standing: Vec::new(),
        objects: Vec::new(),
        walking: vec![None; people],
        doors: Vec::new(),
        anchored: vec![false; people],
    }
}

const START: Point = Point::new(300, 350);
const TARGET: Point = Point::new(2_300, 350);

/// `others[0]` is the person in the corridor; the rest are idle and yield.
fn give(width: i32, others: &[Point]) -> Option<Vec<(usize, Point)>> {
    give_way(
        &here(width, others.len()),
        others,
        &vec![true; others.len()],
        &[],
        START,
        TARGET,
    )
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
