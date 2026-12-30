//! Two ways in one second, on hand-computed cases. The radius is two radii and a gap, 510 mm.

use super::*;

const SPEED: u32 = 1_340;

fn way(from: (i32, i32), to: (i32, i32), speed: u32) -> Way {
    Way {
        from: point(from),
        to: point(to),
        speed,
    }
}

fn both(a: Way, b: Way) -> bool {
    assert_eq!(a.clear_of(&b), b.clear_of(&a), "the rule has no order");
    a.clear_of(&b)
}

/// East along y = 0 and north along x = 670 at one speed: both are at (670, 0) after half a second. Where each
/// ends is 670 mm and more from the other's end and start, so only the ways show it.
#[test]
fn two_who_cross_in_the_same_second_are_not_clear() {
    let east = way((0, 0), (1_340, 0), SPEED);
    assert!(!both(east, way((670, -670), (670, 670), SPEED)));
    // 1 330 mm later at the crossing: never nearer than 1 330 / √2 = 940 mm.
    assert!(both(east, way((670, -2_000), (670, -660), SPEED)));
}

/// The same two lines, but the one going north is slow: at 300 mm/s they reach the crossing after 2.3 s, when
/// the other has long passed and stands 670 mm east of it.
#[test]
fn how_fast_each_goes_decides() {
    let east = way((0, 0), (1_340, 0), SPEED);
    assert!(both(east, way((670, -700), (670, 0), 300)));
    assert!(!both(east, way((670, -700), (670, 0), SPEED)));
}

/// One goes 100 mm and stands; the other goes on, past where the first now stands. Only the second piece of the
/// motion shows it: when the first arrives the two are still 640 mm apart.
#[test]
fn whoever_arrives_first_stands_for_the_rest() {
    let short = way((0, 0), (100, 0), SPEED);
    assert!(!both(short, way((840, 0), (-840, 0), SPEED)));
    assert!(both(short, way((840, 520), (-840, 520), SPEED)));
}

/// 510 mm is far enough, 508 mm is not; one millimetre is the rounding the rule allows.
#[test]
fn two_radii_and_a_gap_are_the_limit() {
    let still = way((0, 0), (0, 0), SPEED);
    assert!(both(still, way((-900, 510), (900, 510), SPEED)));
    assert!(!both(still, way((-900, 508), (900, 508), SPEED)));
}

/// Two who begin the second 500 mm apart may walk side by side, or apart, but not nearer.
#[test]
fn whoever_is_already_nearer_may_not_come_nearer_still() {
    let one = way((0, 0), (0, 1_340), SPEED);
    assert!(both(one, way((500, 0), (500, 1_340), SPEED)));
    assert!(both(one, way((500, 0), (1_200, 1_000), SPEED)));
    assert!(!both(one, way((500, 0), (450, 1_340), SPEED)));
}

/// Head-on is against each other and on one line, within a third of a person's breadth (166 mm).
#[test]
fn meeting_head_on_is_against_each_other_on_one_line() {
    let (asked, start) = (point((1_340, 0)), point((0, 0)));
    let theirs = |from, to| way(from, to, SPEED);
    assert!(meets_head_on(
        asked,
        start,
        &theirs((2_000, 100), (900, 100))
    ));
    assert!(!meets_head_on(
        asked,
        start,
        &theirs((2_000, 300), (900, 300))
    ));
    assert!(!meets_head_on(
        asked,
        start,
        &theirs((900, 100), (2_000, 100))
    ));
}

/// An open room, `standing` in it with ranks in their order, the first of them about to stride; `ways` are the ways of the
/// others so far, `kept` the strides that somebody waits to take.
fn paced(standing: &[(i32, i32)], ways: &[Way], kept: Vec<Kept>, target: (i32, i32)) -> Answer {
    ranked(standing, ways, kept, target, 100, 1)
}

/// [`paced`], where the first one's walk began in the second `began` and the others' in the second 50, in a world that
/// lets them wait `wait` seconds.
fn ranked(
    standing: &[(i32, i32)],
    ways: &[Way],
    kept: Vec<Kept>,
    target: (i32, i32),
    began: i64,
    wait: u32,
) -> Answer {
    use crate::geometry::{Area, Room};
    use crate::resolve::{PRODUCTION, Rank};
    let people: Vec<(EntityId, Point)> = (1..)
        .zip(standing)
        .map(|(id, at)| (EntityId::from_raw(id), point(*at)))
        .collect();
    let me = way(standing[0], standing[0], SPEED);
    let here = Here {
        room: Room {
            floor: Area {
                min: Point::new(-5_000, -5_000),
                max: Point::new(5_000, 5_000),
            },
            solids: Vec::new(),
        },
        walking: people
            .iter()
            .enumerate()
            .map(|(index, (person, _))| {
                Some(Rank {
                    started: WorldTime::from_seconds(if index == 0 { began } else { 50 }),
                    person: *person,
                })
            })
            .collect(),
        anchored: vec![false; people.len()],
        standing: people,
        objects: Vec::new(),
        doors: Vec::new(),
        second: Some(Second {
            now: WorldTime::from_seconds(200),
            wait,
            held: None,
            ways: core::iter::once(me).chain(ways.iter().copied()).collect(),
            kept,
        }),
    };
    let (walker, start) = here.standing[0];
    stride(&here, walker, start, point(target), PRODUCTION)
}

/// Somebody has crossed 1 200 mm ahead. The whole stride would come too near; half of it keeps 530 mm off.
#[test]
fn a_stride_that_comes_too_near_is_cut_to_half() {
    let crossed = way((1_200, -670), (1_200, 670), SPEED);
    let answer = paced(&[(0, 0), (1_200, 670)], &[crossed], Vec::new(), (1_340, 0));
    assert_eq!(answer.reached, point((670, 0)));
    assert_eq!(answer.stopped_by, Some(EntityId::from_raw(2)));
    assert_eq!(answer.waits_until, Some(WorldTime::from_seconds(201)));
}

/// Somebody came towards them and went off to their own right, within 482 mm of this stride. Turned right in turn, the
/// two pass 728 mm apart.
#[test]
fn a_stride_against_somebody_who_has_come_the_other_way_turns_right() {
    let came = way((2_100, 50), (900, 580), SPEED);
    let answer = paced(&[(0, 0), (900, 580)], &[came], Vec::new(), (1_340, 0));
    assert_eq!(answer.reached, turned_right(point((1_340, 0))));
}

/// Somebody waits to go through the end of this stride. Only whoever ranks lower keeps out of it.
#[test]
fn only_the_lower_rank_keeps_out_of_an_awaited_stride() {
    let stands = way((1_340, -1_300), (1_340, -1_300), SPEED);
    let kept = || {
        vec![Kept {
            by: 1,
            from: stands.to,
            to: point((1_340, 40)),
        }]
    };
    let people = [(0, 0), (1_340, -1_300)];
    let end = |began| ranked(&people, &[stands], kept(), (1_340, 0), began, 1).reached;
    assert_eq!(end(100), point((670, 0)), "the later walk");
    assert_eq!(end(20), point((1_340, 0)), "the earlier walk");
}

/// In a world whose wait is 0, somebody comes to stand in the way and is asked aside again in the same second. The walker
/// goes: whoever was moved for this very stride does not stop it.
#[test]
fn with_no_wait_whoever_was_moved_for_the_stride_does_not_stop_it() {
    let came = way((1_000, -900), (1_000, 100), SPEED);
    let people = [(0, 0), (1_000, 100)];
    let answer = ranked(&people, &[came], Vec::new(), (1_340, 0), 20, 0);
    assert_eq!(answer.displaced.len(), 1, "located: asked aside");
    assert_eq!(answer.reached, point((1_340, 0)));
}
