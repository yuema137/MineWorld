//! Nobody's own steps carry them faster than a person goes (`DECISIONS.md` `ARC-431`): the reach, what takes it off,
//! what does not, and that a step may not drop the point it could have named.
//!
//! ```text
//! the defaults   1 340 × 2 250 ÷ 1 000 = 3 015 mm a world second; at most 2 000 + 4 × 3 015 = 14 060 mm
//! ```
//!
//! Every number is worked out here from the settings, never read from the code under test (`ARC-23` rule 2).

mod support;

use mineworld_contracts::{
    ActionRecord, ActionResult, EntityId, EntityType, Location, PersonId, PlaceId, Rejection,
    WorldTime,
};
use mineworld_movement::{
    Destination, Gait, GaitDeclared, Move, MovementConfiguration, MovementConfigured, NO_POINT,
    TOO_FAST, WalkTo, WalkingSpeed, passage,
};
use mineworld_persistence::{Creation, Durability, PersistentWorld, SqliteBackend};
use mineworld_presence::arrival;
use support::{Layout, Movement, NOW, Town, at, compose, encode};

const PACE: i32 = 3_015;
const MOST: i32 = 14_060;

fn code(result: &ActionResult) -> Option<&str> {
    match result {
        ActionResult::Rejected(Rejection::System { code, .. }) => Some(code.as_str()),
        _ => None,
    }
}

fn accepted(result: &ActionResult) -> bool {
    matches!(result, ActionResult::Accepted { .. })
}

/// The visitor at the street's far corner, away from its door.
fn street() -> Town {
    Town::joined(|town| at(town.street, 0, 0))
}

/// The town with extra genesis facts.
fn town_with(extra: impl FnOnce(&Town) -> Vec<mineworld_kernel::Emission>) -> Town {
    let (mut town, mut facts) = Town::assemble(Movement::Enabled, Layout::Joined, |town| {
        at(town.street, 0, 0)
    });
    facts.extend(extra(&town));
    town.genesis = town.world.genesis(NOW, facts).expect("the town begins");
    town
}

fn configured(movement_yaml: &str) -> mineworld_kernel::Emission {
    let read: MovementConfiguration = serde_saphyr::from_str(movement_yaml).expect("reads");
    MovementConfigured::new(read).emission()
}

/// How many steps of `step` mm east `who` is granted now, one after the other, and where that leaves them.
fn granted(town: &mut Town, who: EntityId, place: PlaceId, step: i32) -> usize {
    for count in 0..1_000 {
        let here = town
            .presence(who)
            .and_then(|here| here.local())
            .expect("a point");
        let to = at(place, here.x().value() + step, here.y().value());
        let (result, _) = town.r#move(who, to);
        if !accepted(&result) {
            assert_eq!(code(&result), Some(TOO_FAST.as_str()), "{result:?}");
            assert_eq!(
                town.presence(who).and_then(|at| at.local()),
                Some(here),
                "nobody moves"
            );
            return count;
        }
    }
    panic!("a thousand steps of {step} mm in one instant")
}

/// Seven steps of 2 m are 14 m of the 14.06 m; the eighth is too fast. A second later 3,015 mm more are there.
#[test]
fn steps_of_two_metres_in_one_instant_stop_at_the_reach_and_come_back_with_time() {
    let mut town = street();
    let (place, visitor) = (town.street, town.visitor);
    assert_eq!(granted(&mut town, visitor, place, 2_000), 7);
    town.tick();
    // 60 + 3 015 = 3 075, then 1 075.
    assert_eq!(granted(&mut town, visitor, place, 2_000), 1);
    assert_eq!(granted(&mut town, visitor, place, 1_076), 0);
    assert_eq!(granted(&mut town, visitor, place, 1_075), 1);
    // However long somebody stands, never more than the whole reach.
    for _ in 0..60 {
        town.tick();
    }
    assert_eq!(granted(&mut town, visitor, place, 1_000), 14);
}

/// Asked as fast as granted for ten seconds: never beyond the pace for that time and one reach.
#[test]
fn over_time_nobody_outruns_the_pace_and_one_reach() {
    let mut town = street();
    let (place, visitor) = (town.street, town.visitor);
    for second in 0..=10 {
        granted(&mut town, visitor, place, 500);
        let x = town
            .presence(visitor)
            .and_then(|at| at.local())
            .expect("a point")
            .x()
            .value();
        assert!(x <= MOST + PACE * second, "{x} mm after {second} s");
        assert!(
            x > PACE * second,
            "and it is not the walking speed: {x} mm after {second} s"
        );
        town.tick();
    }
}

/// One player whose body goes `speed` mm a world second and who reports every `report` mm, as the reference clients do. World time runs
/// `scale` times wall time. For `held_ms` of wall time, once, the line stands still and everything sent then arrives at its end.
fn refused_with(scale: i64, speed: i64, report: i64, held_ms: i64, phase_ms: i64) -> usize {
    let mut town = street();
    let (place, visitor) = (town.street, town.visitor);
    let (hold_from, hold_to) = (20_000 + phase_ms, 20_000 + phase_ms + held_ms * scale);
    let mut refused = 0;
    let mut n = 0;
    loop {
        n += 1;
        let sent = n * report * 1_000 / speed;
        if sent > 60_000 {
            return refused;
        }
        let handled = if (hold_from..hold_to).contains(&sent) {
            hold_to
        } else {
            sent
        };
        while town.world.now().seconds() < NOW.seconds() + handled / 1_000 {
            town.tick();
        }
        let to = at(place, i32::try_from(n * report).expect("fits"), 0);
        let (result, _) = town.r#move(visitor, to);
        refused += usize::from(!accepted(&result));
    }
}

/// An honest player at a walk and at the 3D jog, whose keys go at most 19 m of wall-clock speed.
#[test]
fn honest_reports_are_never_refused_not_even_after_a_hold_up() {
    for scale in [1, 8, 12, 24] {
        for pace in [1_340, 1_340 * 2_138 / 1_000] {
            let speed = i64::min(pace, 19_000 / scale);
            for phase in (0..1_000).step_by(100) {
                for (report, held) in [(500, 0), (500, 300), (1_900, 300)] {
                    let refused = refused_with(scale, speed, report, held, phase);
                    assert_eq!(
                        refused, 0,
                        "x{scale}, {speed} mm/s, {held} ms held, phase {phase}"
                    );
                }
            }
        }
    }
    // The check can fail: the same player after three seconds of standing line at x12.
    assert!(refused_with(12, 1_583, 500, 3_000, 0) > 0);
}

/// A walk takes the same way off as a `move`, so changing between the two gains nothing; and it is never refused.
#[test]
fn a_walk_costs_what_its_strides_go() {
    let mut town = street();
    let (place, visitor) = (town.street, town.visitor);
    assert_eq!(granted(&mut town, visitor, place, 2_000), 7);
    let (result, _) = town.submit(
        visitor,
        ActionRecord::new::<WalkTo>(encode(&WalkTo::new(Destination::Place(at(
            place, 40_000, 0,
        ))))),
    );
    assert!(accepted(&result), "{result:?}");
    town.tick();
    town.tick();
    let (here, _) = (town.presence(visitor), ());
    assert_eq!(
        here,
        Some(at(place, 14_000 + 2 * 1_340, 0)),
        "strides with an empty reach"
    );
    // 60 + 2 × 3 015 − 2 × 1 340 = 3 410.
    assert_eq!(granted(&mut town, visitor, place, 1_705), 2);
    assert_eq!(granted(&mut town, visitor, place, 1), 0);
}

/// A person's own `gait`, and a world with other numbers than the defaults: 900 mm/s, 1.5 times, two seconds. The reach is 2 000 + 2 × 1 350 = 4 700.
#[test]
fn a_persons_own_gait_and_a_worlds_own_numbers_set_the_reach() {
    let world = "walking_speed_mm_s: 900\nfastest_to_walking_permille: 1500\nreach_seconds: 2\n";
    let mut town = town_with(|_| vec![configured(world)]);
    let (place, visitor) = (town.street, town.visitor);
    assert_eq!(granted(&mut town, visitor, place, 100), 47);
    town.tick();
    assert_eq!(granted(&mut town, visitor, place, 50), 27);

    // 700 × 2 250 ÷ 1 000 = 1 575 a second: 2 000 + 6 300 = 8 300.
    let mut town = town_with(|town| {
        let visitor = PersonId::new(town.visitor, EntityType::Person).expect("a person");
        let slow = Gait::new(WalkingSpeed::new(700).expect("in range"));
        vec![GaitDeclared::new(visitor, slow).emission()]
    });
    let (place, visitor) = (town.street, town.visitor);
    assert_eq!(granted(&mut town, visitor, place, 100), 83);
}

/// Naming no point and then any point would go any distance: both are refused, and nobody has moved.
#[test]
fn a_step_may_not_drop_its_point() {
    let mut town = Town::joined(|town| at(town.cafe, 4_000, 2_000));
    let (cafe, street, visitor) = (town.cafe, town.street, town.visitor);
    let start = town.presence(visitor);
    for to in [Location::in_place(cafe), Location::in_place(street)] {
        let (result, _) = town.r#move(visitor, to);
        assert_eq!(code(&result), Some(NO_POINT.as_str()), "{result:?}");
    }
    let (far, _) = town.r#move(visitor, at(cafe, 4_000, 9_000));
    assert_eq!(far, ActionResult::Rejected(Rejection::TooFarAway));
    assert_eq!(town.presence(visitor), start);
}

/// Through a doorway with known ends the way to it and from it count: 600 mm + 1 000 mm.
#[test]
fn a_doorway_costs_the_way_to_it_and_from_it() {
    let mut town = Town::joined(|town| at(town.cafe, 4_000, 2_000));
    let (street, visitor) = (town.street, town.visitor);
    let (through, _) = town.r#move(visitor, at(street, 1_000, 2_000));
    assert!(accepted(&through), "{through:?}");
    // 14 060 − 1 600 = 12 460.
    assert_eq!(granted(&mut town, visitor, street, 1_246), 10);
    assert_eq!(granted(&mut town, visitor, street, 1), 0);
}

/// A passage whose ends nobody wrote down: each crossing from a point costs a whole stride, so 14 060 mm are seven crossings. And
/// where nothing has a point, nothing is measured.
#[test]
fn unknown_ends_cost_a_whole_stride_and_a_world_without_points_nothing() {
    let (mut town, mut facts) = Town::assemble(Movement::Enabled, Layout::CafeOnly, |town| {
        at(town.cafe, 500, 500)
    });
    facts.push(passage(town.cafe, None, town.street, None));
    town.genesis = town.world.genesis(NOW, facts).expect("begins");
    let (cafe, street, visitor) = (town.cafe, town.street, town.visitor);
    let results: Vec<bool> = (0..8)
        .map(|n| at(if n % 2 == 0 { street } else { cafe }, 500, 500))
        .map(|to| accepted(&town.r#move(visitor, to).0))
        .collect();
    assert_eq!(results, [true, true, true, true, true, true, true, false]);

    let mut town = Town::new(Movement::Enabled, Layout::Semantic, |town| {
        Location::in_place(town.cafe)
    });
    let (cafe, street, visitor) = (town.cafe, town.street, town.visitor);
    for n in 0..40 {
        let to = Location::in_place(if n % 2 == 0 { street } else { cafe });
        assert!(accepted(&town.r#move(visitor, to).0), "crossing {n}");
    }
}

/// The reach is part of a save: whoever has used it up has still used it up after a restart, and it grows on from there.
#[test]
fn a_restart_does_not_give_the_reach_back() {
    let answers = |restart: bool| {
        let scratch = mineworld_test_support::scratch!(empty if restart { "cut" } else { "whole" });
        let (town, facts) = Town::assemble(Movement::Enabled, Layout::CafeOnly, |town| {
            at(town.cafe, 0, 5_000)
        });
        let (cafe, visitor) = (town.cafe, town.visitor);
        assert!(
            arrival(
                &town.world.read(),
                PersonId::new(visitor, EntityType::Person).expect("a person"),
                at(cafe, 0, 5_000)
            )
            .is_ok()
        );
        let backend = SqliteBackend::create(&scratch, Durability::ProcessCrash).expect("creates");
        let creation = Creation {
            instance: 0x431,
            pack: "movement-test".to_owned(),
            at: NOW,
            facts,
        };
        let (mut world, _) =
            PersistentWorld::create(Box::new(backend), town.world, creation).expect("saved");
        let mut x = 0;
        let mut answers = Vec::new();
        for n in 1..=20 {
            if n == 10 {
                if restart {
                    drop(world);
                    let backend =
                        SqliteBackend::open(&scratch, Durability::ProcessCrash).expect("opens");
                    world =
                        PersistentWorld::resume(Box::new(backend), compose(Movement::Enabled).0)
                            .expect("resumes")
                            .0;
                }
                let next = WorldTime::from_seconds(NOW.seconds() + 1);
                let _ = world.advance_to(next).expect("advances");
            }
            let now = world.world().now();
            let intent = mineworld_contracts::ActionIntent::new(
                mineworld_contracts::ActionId::from_raw(n),
                visitor,
                ActionRecord::new::<Move>(encode(&Move::new(at(cafe, x + 1_500, 5_000)))),
                now,
            );
            let done = world.dispatch(&intent, now).expect("answers");
            let yes = accepted(done.result());
            x += if yes { 1_500 } else { 0 };
            answers.push(yes);
        }
        answers
    };
    let whole = answers(false);
    // 14 060 ÷ 1 500 = 9 steps and 560 left; a second later 3 575: two more.
    assert_eq!(whole.iter().filter(|yes| **yes).count(), 11, "{whole:?}");
    assert_eq!(answers(true), whole);
}

#[test]
fn a_setting_out_of_bounds_is_refused_by_name_and_each_may_stand_alone() {
    for (bad, says) in [
        ("fastest_to_walking_permille: 999\n", "1000 … 10000"),
        ("fastest_to_walking_permille: 10001\n", "1000 … 10000"),
        ("reach_seconds: 0\n", "1 … 60"),
        ("reach_seconds: 61\n", "1 … 60"),
    ] {
        let refused = serde_saphyr::from_str::<MovementConfiguration>(bad)
            .expect_err("out of bounds")
            .to_string();
        assert!(refused.contains(says), "{bad}: {refused}");
    }
    for alone in ["fastest_to_walking_permille: 1000\n", "reach_seconds: 60\n"] {
        serde_saphyr::from_str::<MovementConfiguration>(alone)
            .expect("the others keep their defaults");
    }
}
