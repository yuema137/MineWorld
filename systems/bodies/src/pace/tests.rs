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
    let still = Way::standing(point((0, 0)), SPEED);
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
