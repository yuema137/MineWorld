//! What takes a person's reach off, and what does not, among walls and other people (`DECISIONS.md` `ARC-431`).
//!
//! ```text
//! the defaults   3 015 mm a world second; at most 14 060 mm
//! ```

mod support;

use mineworld_bodies::Shove;
use mineworld_contracts::{ActionRecord, ActionResult, Rejection};
use support::{Moved, Plan, Yard, encode, shape};

/// A room 40 m long and 10 m wide, a wall across it from x = 10 m.
fn room(people: &[(&'static str, (i32, i32))]) -> Yard {
    Yard::new(&Plan::room(
        shape(
            (0, 0, 40_000, 10_000),
            &[((10_000, 0, 10_400, 4_000), 2_500)],
        ),
        people,
    ))
}

fn too_fast(moved: &Moved) -> bool {
    matches!(&moved.result, ActionResult::Rejected(Rejection::System { code, .. }) if code.as_str() == "too-fast")
}

/// How far east `who` still gets now, in steps of 100 mm.
fn left(yard: &mut Yard, who: &'static str) -> i32 {
    let (x, y) = yard.point(who).expect("stands");
    for n in 1..1_000 {
        let to = yard.at("room", (x + n * 100, y));
        let moved = yard.walk(who, to);
        if too_fast(&moved) {
            return (n - 1) * 100;
        }
        assert!(moved.accepted(), "{:?}", moved.result);
        assert_eq!(
            yard.point(who),
            Some((x + n * 100, y)),
            "nothing in the way"
        );
    }
    panic!("99.9 m in one instant")
}

/// Keys held against a wall for 30 s: every report asks for 1.9 m and gets nowhere, and none is refused.
#[test]
fn pressing_against_a_wall_costs_only_the_way_really_gone() {
    let mut yard = room(&[("ola", (9_000, 2_000))]);
    for second in 0..30 {
        for _ in 0..8 {
            let (x, y) = yard.point("ola").expect("stands");
            let to = yard.at("room", (x + 1_900, y));
            let moved = yard.walk("ola", to);
            assert!(moved.accepted(), "second {second}: {:?}", moved.result);
        }
        yard.tick();
    }
    let (x, _) = yard.point("ola").expect("stands");
    assert!((9_500..10_000).contains(&x), "at the wall: {x}");
}

/// Kari has used up her reach. Being pushed half a metre takes nothing off what comes back, and she walks on at once.
#[test]
fn a_push_is_not_a_step_of_ones_own() {
    let used_up = |pushed: bool| {
        let mut yard = room(&[("ola", (15_300, 7_500)), ("kari", (2_000, 6_000))]);
        assert_eq!(left(&mut yard, "kari"), 14_000);
        let beside = yard.at("room", (15_300, 6_000));
        assert!(yard.walk("ola", beside).accepted());
        yard.tick();
        if pushed {
            let kari = yard.people["kari"];
            let shove = ActionRecord::new::<Shove>(encode(&Shove {}));
            let moved = yard.submit_at("ola", shove, kari);
            assert!(moved.accepted(), "{:?}", moved.result);
            assert_eq!(yard.point("kari"), Some((16_500, 6_000)), "half a metre on");
        }
        left(&mut yard, "kari")
    };
    assert_eq!(used_up(false), 3_000);
    assert_eq!(used_up(true), 3_000);
}

/// Ola steps to where Kari stands and she is moved out of his way: his way is his, and hers costs neither.
#[test]
fn whoever_makes_room_pays_nothing_and_costs_the_walker_nothing() {
    let mut yard = room(&[("ola", (15_000, 6_000)), ("kari", (15_700, 6_000))]);
    let to = yard.at("room", (15_300, 6_000));
    let moved = yard.walk("ola", to);
    assert!(moved.accepted(), "{:?}", moved.result);
    assert_ne!(
        yard.point("kari"),
        Some((15_700, 6_000)),
        "located: she makes room"
    );
    // He went 299 mm, past her: 13 761 are left to him, and the whole 14 060 to her.
    assert_eq!(yard.point("ola"), Some((15_290, 5_928)));
    assert_eq!(left(&mut yard, "kari"), 14_000);
    assert_eq!(left(&mut yard, "ola"), 13_700);
}
