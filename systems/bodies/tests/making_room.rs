//! Whoever asks for room waits for it, and nobody walks through a way somebody has just gone
//! (`DECISIONS.md` `ARC-427`).
//!
//! ```text
//! the witness   every second of every scene is drawn again here, in steps of 1/200 s: each person goes straight
//!               from where they began it to where they ended it, at their own speed, and stands. Whoever strode
//!               may come no nearer to anybody who also moved in it than 510 mm, or than the two began the
//!               second. How somebody who only stands is passed is an older rule and not looked at here
//! ```
//!
//! Walks started at one instant rank by entity id: the person listed first ranks higher.

mod support;

use std::collections::BTreeMap;

use mineworld_bodies::Shove;
use mineworld_contracts::{ActionRecord, EntityId, Location};
use mineworld_movement::{Destination, Ended, Move, WalkEnded, WalkTo};
use mineworld_presence::StoppedShort;
use support::{CLEAR, Moved, Plan, Yard, distance2, encode, shape};

type Xy = (i32, i32);

/// What people walk at who have no gait of their own.
const DEFAULT_SPEED: u32 = 1_340;

/// One second of a scene.
struct Second {
    before: BTreeMap<&'static str, Xy>,
    after: BTreeMap<&'static str, Xy>,
    moved: Moved,
    now: i64,
}

impl Second {
    /// Until when, in seconds after this one, `person` was told to wait.
    fn waits(&self, yard: &Yard, person: &str) -> Option<i64> {
        self.stopped(yard, person)
            .and_then(|stopped| stopped.waits_until())
            .map(|until| until.seconds() - self.now)
    }

    fn stopped(&self, yard: &Yard, person: &str) -> Option<StoppedShort> {
        self.moved
            .events
            .iter()
            .filter_map(|event| event.payload().payload_for::<StoppedShort>().ok())
            .map(|bytes| serde_json::from_slice::<StoppedShort>(bytes).expect("decodes"))
            .find(|stopped| stopped.person().entity_id() == yard.people[person])
    }

    /// Who was moved aside in this second, and for whom.
    fn moved_aside(&self, yard: &Yard) -> Vec<(&'static str, &'static str)> {
        self.moved
            .events
            .iter()
            .filter(|event| event.event_type().as_str() == "arrived")
            .filter_map(|event| match event.participants() {
                [who, mover] => Some((yard.key_of(*who), yard.key_of(*mover))),
                _ => None,
            })
            .collect()
    }

    fn went(&self, person: &str) -> bool {
        self.before.get(person) != self.after.get(person)
    }

    fn ended(&self, yard: &Yard, person: &str) -> Option<Ended> {
        self.moved
            .events
            .iter()
            .filter_map(|event| event.payload().payload_for::<WalkEnded>().ok())
            .map(|bytes| serde_json::from_slice::<WalkEnded>(bytes).expect("decodes"))
            .find(|ended| ended.person().entity_id() == yard.people[person])
            .map(|ended| ended.outcome())
    }
}

fn points(yard: &Yard, place: &str) -> BTreeMap<&'static str, Xy> {
    yard.standing(place).into_iter().collect()
}

fn walk_to(yard: &mut Yard, person: &str, to: Location) {
    let walk = ActionRecord::new::<WalkTo>(encode(&WalkTo::new(Destination::Place(to))));
    let asked = yard.submit(person, walk);
    assert!(asked.accepted(), "{person}: {:?}", asked.result);
}

/// How near two people come as they are drawn, in mm.
fn drawn(a: (Xy, Xy, u32), b: (Xy, Xy, u32)) -> f64 {
    let at = |(from, to, speed): (Xy, Xy, u32), t: f64| {
        let (dx, dy) = (f64::from(to.0 - from.0), f64::from(to.1 - from.1));
        let whole = dx.hypot(dy);
        let share = if whole == 0.0 {
            0.0
        } else {
            (f64::from(speed) * t / whole).min(1.0)
        };
        (
            f64::from(from.0) + dx * share,
            f64::from(from.1) + dy * share,
        )
    };
    // Seven seconds: the longest way of one second is 2 000 mm, at 300 mm/s.
    (0..=1_400)
        .map(|step| f64::from(step) / 200.0)
        .map(|t| {
            let (p, q) = (at(a, t), at(b, t));
            (p.0 - q.0).hypot(p.1 - q.1)
        })
        .fold(f64::INFINITY, f64::min)
}

/// One second of the world, looked at by the witness: `free` are the people it does not hold to the rule,
/// because they moved by a `move` or a `shove` in it.
fn second(yard: &mut Yard, place: &str, plan: &Plan, before: BTreeMap<&'static str, Xy>) -> Second {
    let moved = yard.tick();
    let after = points(yard, place);
    let speed = |person: &str| {
        plan.gaits
            .iter()
            .find(|(who, _)| *who == person)
            .map_or(DEFAULT_SPEED, |(_, speed)| *speed)
    };
    let found = Second {
        before,
        after,
        moved,
        now: yard.world.now().seconds(),
    };
    let aside: Vec<&str> = found
        .moved_aside(yard)
        .into_iter()
        .map(|(who, _)| who)
        .collect();
    for (person, from) in &found.before {
        // Whoever strode by themselves in this second.
        let Some(to) = found.after.get(person).filter(|to| *to != from) else {
            continue;
        };
        if aside.contains(person) {
            continue;
        }
        for (other, theirs) in &found.before {
            let Some(end) = found.after.get(other).filter(|_| other != person) else {
                continue;
            };
            if end == theirs {
                continue;
            }
            let near = drawn((*from, *to, speed(person)), (*theirs, *end, speed(other)));
            let began = f64::from(i32::try_from(distance2(*from, *theirs).isqrt()).expect("near"));
            assert!(
                near >= began.min(510.0) - 2.0,
                "at {}: {person} {from:?} → {to:?} comes within {near:.0} mm of {other} {theirs:?} → {end:?}",
                found.now
            );
        }
    }
    if let Some((a, b, closest)) = yard.closest(place) {
        assert!(closest >= i64::from(CLEAR).pow(2), "{a} and {b} overlap");
    }
    found
}

/// Seconds until every one of `walkers` has ended their walk, at most `bound`; every walk must end `arrived`.
fn until_arrived(
    yard: &mut Yard,
    plan: &Plan,
    walkers: &[&'static str],
    bound: usize,
) -> Vec<Second> {
    let mut seconds = Vec::new();
    let mut open: Vec<&str> = walkers.to_vec();
    for _ in 0..bound {
        let before = points(yard, "room");
        let found = second(yard, "room", plan, before);
        println!(
            "{}: {:?}; aside {:?}; waits {:?}",
            found.now,
            found.after,
            found.moved_aside(yard),
            walkers
                .iter()
                .map(|w| found.waits(yard, w))
                .collect::<Vec<_>>()
        );
        open.retain(|walker| match found.ended(yard, walker) {
            Some(ended) => {
                assert_eq!(ended, Ended::Arrived, "{walker}");
                false
            }
            None => true,
        });
        seconds.push(found);
        if open.is_empty() {
            return seconds;
        }
    }
    panic!("still walking after {bound} seconds: {open:?}");
}

fn open_room(people: &[(&'static str, Xy)]) -> Plan {
    Plan::room(shape((0, 0, 10_000, 6_000), &[]), people)
}

/// One walks past an idle person who stands in the way: in the second in which the idle one goes, the walker stands,
/// for exactly as long as the world says, and then goes. No stall and no plan is used up: the walk arrives however
/// often this happens.
#[test]
fn whoever_asks_for_room_stands_until_it_is_made() {
    for (stated, expected) in [(None, 1), (Some(1), 1), (Some(3), 3), (Some(5), 5)] {
        let mut plan = open_room(&[
            ("walker", (1_000, 3_000)),
            ("idle", (3_000, 3_000)),
            ("idler", (6_000, 3_000)),
        ]);
        plan.make_room_wait = stated;
        let mut yard = Yard::new(&plan);
        let to = yard.at("room", (9_000, 3_000));
        walk_to(&mut yard, "walker", to);
        let seconds = until_arrived(&mut yard, &plan, &["walker"], 60);
        let mut asked = 0;
        for (index, found) in seconds.iter().enumerate() {
            if found.moved_aside(&yard).is_empty() {
                continue;
            }
            asked += 1;
            assert_eq!(found.waits(&yard, "walker"), Some(expected), "{stated:?}");
            for held in &seconds[index..index + usize::try_from(expected).expect("small")] {
                assert!(!held.went("walker"), "{stated:?}: the walker stands");
                assert!(held.stopped(&yard, "walker").is_some());
            }
            let then = &seconds[index + usize::try_from(expected).expect("small")];
            assert!(then.went("walker"), "{stated:?}: and goes when it is over");
        }
        assert!(asked >= 2, "located: both idle people were asked: {asked}");
    }
}

/// The longest wait for room is shorter than the fewest waits a walk may be allowed, so no world can state a wait that
/// ends a walk by itself.
#[test]
fn no_wait_for_room_can_end_a_walk_by_itself() {
    let longest = mineworld_bodies::MakeRoomWait::LONGEST;
    let fewest = mineworld_movement::WaitsMax::FEWEST;
    assert!(longest < fewest, "{longest} s of {fewest} waits");
}

/// In a world that states 0 the walker goes in the same second, as before `ARC-427`.
#[test]
fn a_wait_of_nothing_goes_in_the_same_second() {
    let mut plan = open_room(&[("walker", (1_000, 3_000)), ("idle", (3_000, 3_000))]);
    plan.make_room_wait = Some(0);
    let mut yard = Yard::new(&plan);
    let to = yard.at("room", (9_000, 3_000));
    walk_to(&mut yard, "walker", to);
    let mut asked = 0;
    for _ in 0..7 {
        let before = points(&yard, "room");
        let moved = yard.tick();
        let found = Second {
            before,
            after: points(&yard, "room"),
            moved,
            now: yard.world.now().seconds(),
        };
        if !found.moved_aside(&yard).is_empty() {
            asked += 1;
            assert!(
                found.went("walker"),
                "in the same second: {:?}",
                found.after
            );
            assert_eq!(found.stopped(&yard, "walker"), None, "and the whole way");
        }
    }
    assert!(asked >= 1, "located: the idle person was asked");
}

/// And still yields to the way of a third person: "first" goes north through the crossing in the second in which
/// "second" is to pass it.
#[test]
fn a_wait_of_nothing_still_yields_to_a_third() {
    let mut plan = crossing();
    plan.make_room_wait = Some(0);
    let mut yard = Yard::new(&plan);
    set_off_across(&mut yard);
    let seconds = until_arrived(&mut yard, &plan, &["first", "second"], 30);
    assert!(
        seconds
            .iter()
            .any(|found| found.waits(&yard, "second") == Some(1))
    );
}

/// "first" goes north along x = 5 000, "second" east along y = 3 000. In their second stride both are to pass
/// (5 000, 3 000), and until then each stands clear of the other's stride.
fn crossing() -> Plan {
    open_room(&[("first", (5_000, 1_060)), ("second", (3_060, 3_000))])
}

fn set_off_across(yard: &mut Yard) {
    let (north, east) = (
        yard.at("room", (5_000, 5_500)),
        yard.at("room", (9_000, 3_000)),
    );
    walk_to(yard, "first", north);
    walk_to(yard, "second", east);
}

/// Two whose ways cross in the same second: the one who ranks lower yields, never the other, and both arrive without a
/// stall. Before `ARC-427` the second walked through the first: each looked only at where the other stood.
#[test]
fn the_later_of_two_crossing_strides_yields() {
    let plan = crossing();
    let mut yard = Yard::new(&plan);
    set_off_across(&mut yard);
    let seconds = until_arrived(&mut yard, &plan, &["first", "second"], 30);
    let yielded = |who: &str| {
        seconds
            .iter()
            .filter(|s| s.waits(&yard, who).is_some())
            .count()
    };
    assert!(yielded("second") >= 1, "located: the ways meet");
    assert_eq!(yielded("first"), 0, "the earlier walk goes first");
    let by = seconds
        .iter()
        .find_map(|s| s.stopped(&yard, "second"))
        .and_then(|stopped| stopped.by());
    assert_eq!(by, Some(yard.people["first"]), "and is told for whom");
}

/// "first" ends their walk in the very second in which they pass "second": they have no walk any more, and
/// their way still counts.
#[test]
fn a_way_counts_although_the_walk_ended_with_it() {
    let plan = crossing();
    let mut yard = Yard::new(&plan);
    // Two strides of 1 340 mm along x = 5 000 end exactly at the destination, past the crossing.
    let (north, east) = (
        yard.at("room", (5_000, 3_740)),
        yard.at("room", (9_000, 3_000)),
    );
    walk_to(&mut yard, "first", north);
    walk_to(&mut yard, "second", east);
    let seconds = until_arrived(&mut yard, &plan, &["first", "second"], 30);
    let ends = seconds
        .iter()
        .position(|s| s.ended(&yard, "first").is_some())
        .expect("arrives");
    assert!(
        seconds[ends].waits(&yard, "second").is_some(),
        "located: in that second the other yields"
    );
}

/// Two who meet head-on in the open pass each other, whatever their distance when the second begins, and at
/// unequal speeds.
#[test]
fn two_who_meet_head_on_pass() {
    for (gap, slow) in [(4_000, 1_340), (4_300, 1_340), (4_700, 700), (5_100, 300)] {
        let mut plan = open_room(&[("first", (2_000, 3_000)), ("second", (2_000 + gap, 3_050))]);
        plan.gaits = vec![("second", slow)];
        let mut yard = Yard::new(&plan);
        let (east, west) = (
            yard.at("room", (9_000, 3_000)),
            yard.at("room", (1_000, 3_050)),
        );
        walk_to(&mut yard, "first", east);
        walk_to(&mut yard, "second", west);
        until_arrived(&mut yard, &plan, &["first", "second"], 60);
    }
}

/// Whoever begins the second nearer than 510 mm to somebody — 500 mm, which a genesis placement may do — may walk beside
/// them or away.
#[test]
fn whoever_begins_near_somebody_can_leave() {
    let plan = open_room(&[("first", (2_000, 3_000)), ("second", (2_000, 3_500))]);
    let mut yard = Yard::new(&plan);
    let (a, b) = (
        yard.at("room", (8_000, 3_000)),
        yard.at("room", (8_000, 3_500)),
    );
    walk_to(&mut yard, "first", a);
    walk_to(&mut yard, "second", b);
    until_arrived(&mut yard, &plan, &["first", "second"], 12);
}

/// A wall with a doorway one metre wide, two walkers from both sides and an idle person in it: all pass.
#[test]
fn both_sides_of_a_door_with_somebody_idle_in_it() {
    let hall = shape(
        (0, 0, 4_000, 6_000),
        &[
            ((0, 2_500, 1_500, 3_500), 2_500),
            ((2_500, 2_500, 4_000, 3_500), 2_500),
        ],
    );
    let plan = Plan::room(
        hall,
        &[
            ("first", (2_000, 5_000)),
            ("second", (2_000, 1_000)),
            ("idle", (2_000, 3_000)),
        ],
    );
    let mut yard = Yard::new(&plan);
    let (south, north) = (
        yard.at("room", (3_000, 800)),
        yard.at("room", (1_000, 5_200)),
    );
    walk_to(&mut yard, "first", south);
    walk_to(&mut yard, "second", north);
    until_arrived(&mut yard, &plan, &["first", "second"], 60);
}

/// "upper" asks "idle" aside and waits; in the same second "lower" wants the same idle person out of the way. They are
/// not pushed back into the stride "upper" is waiting to take: once "upper" goes, nobody stands in it. ("lower" may
/// walk into it by themselves, from 1 300 mm on; then "upper" asks again.)
#[test]
fn nobody_is_moved_into_the_stride_of_somebody_who_waits() {
    for gap in [560, 700, 900, 1_100] {
        let plan = open_room(&[
            ("upper", (3_000, 3_000)),
            ("lower", (4_000, 3_000 + gap)),
            ("idle", (4_000, 3_000)),
        ]);
        let mut yard = Yard::new(&plan);
        let (east, south) = (
            yard.at("room", (9_000, 3_000)),
            yard.at("room", (4_000, 500)),
        );
        walk_to(&mut yard, "upper", east);
        walk_to(&mut yard, "lower", south);
        let seconds = until_arrived(&mut yard, &plan, &["upper", "lower"], 40);
        // Asked once, "upper" goes as soon as the second is over.
        let asked = seconds
            .iter()
            .position(|s| s.moved_aside(&yard).contains(&("idle", "upper")))
            .expect("located: the idle person was asked");
        assert!(
            seconds[asked + 1].went("upper"),
            "gap {gap}: the room stayed free"
        );
    }
}

/// Everybody's own speed decides when they are where: at one speed for both, "first" would long have crossed the line
/// that "second" takes at 1 900 mm/s; at 1 000 mm/s she is in the middle of it.
#[test]
fn a_slow_walker_is_still_there_when_a_fast_one_comes() {
    let mut plan = open_room(&[("first", (3_200, 2_600)), ("second", (2_000, 3_000))]);
    plan.gaits = vec![("first", 1_000), ("second", 1_900)];
    let mut yard = Yard::new(&plan);
    let (north, east) = (
        yard.at("room", (3_200, 5_500)),
        yard.at("room", (9_000, 3_000)),
    );
    walk_to(&mut yard, "first", north);
    walk_to(&mut yard, "second", east);
    let before = points(&yard, "room");
    let found = second(&mut yard, "room", &plan, before);
    assert_eq!(found.waits(&yard, "second"), Some(1));
}

/// The world lets them wait five seconds. After one, "walker" sets out somewhere else, and is under way until long after
/// the old wait is over: never held for it. "third", who ranks lower, ends in the stride the old walk waited to take.
#[test]
fn a_wait_ends_with_the_walk_that_asked_for_room() {
    let mut plan = open_room(&[
        ("walker", (6_000, 3_000)),
        ("idle", (7_000, 3_000)),
        ("third", (5_800, 4_400)),
    ]);
    plan.make_room_wait = Some(5);
    plan.gaits = vec![("walker", 700)];
    let mut yard = Yard::new(&plan);
    let (east, west, down) = (
        yard.at("room", (9_000, 3_000)),
        yard.at("room", (500, 3_000)),
        yard.at("room", (5_800, 3_100)),
    );
    walk_to(&mut yard, "walker", east);
    let before = points(&yard, "room");
    let asked = second(&mut yard, "room", &plan, before);
    assert_eq!(asked.waits(&yard, "walker"), Some(5), "located");
    walk_to(&mut yard, "walker", west);
    for passed in 1..=7 {
        if passed == 2 {
            walk_to(&mut yard, "third", down);
        }
        let before = points(&yard, "room");
        let found = second(&mut yard, "room", &plan, before);
        assert!(found.went("walker"), "second {passed}");
        assert_eq!(found.stopped(&yard, "third"), None, "second {passed}");
    }
    assert_eq!(yard.point("third"), Some((5_800, 3_100)));
}

/// Somebody who waits for room can be shoved like anybody else.
#[test]
fn whoever_waits_can_be_shoved() {
    let mut plan = open_room(&[
        ("walker", (2_000, 3_000)),
        ("idle", (3_000, 3_000)),
        ("player", (2_000, 2_400)),
    ]);
    plan.make_room_wait = Some(5);
    let mut yard = Yard::new(&plan);
    let east = yard.at("room", (9_000, 3_000));
    walk_to(&mut yard, "walker", east);
    let before = points(&yard, "room");
    let asked = second(&mut yard, "room", &plan, before);
    assert_eq!(asked.waits(&yard, "walker"), Some(5), "located");
    let walker = yard.people["walker"];
    let shove = ActionRecord::new::<Shove>(encode(&Shove {}));
    let shoved = yard.submit_at("player", shove, walker);
    assert!(shoved.accepted(), "{:?}", shoved.result);
    assert_eq!(yard.point("walker"), Some((2_000, 3_500)));
}

/// A player steers step by step: a `move` into the way of somebody idle pushes them in the same second and is not held,
/// and so does a `shove`.
#[test]
fn a_direct_move_is_never_held() {
    let plan = open_room(&[("player", (2_000, 3_000)), ("idle", (2_700, 3_000))]);
    let mut yard = Yard::new(&plan);
    let to = yard.at("room", (2_400, 3_000));
    let moved = yard.submit("player", ActionRecord::new::<Move>(encode(&Move::new(to))));
    assert!(moved.accepted());
    // Turned a little to the right, as every stride that meets somebody head-on.
    let (x, _) = yard.point("player").expect("placed");
    assert!(x > 2_350, "the player goes: {x}");
    assert_ne!(
        yard.point("idle"),
        Some((2_700, 3_000)),
        "pushed in the same second"
    );
    let idle: EntityId = yard.people["idle"];
    let at = yard.point("idle");
    let shoved = yard.submit_at(
        "player",
        ActionRecord::new::<Shove>(encode(&Shove {})),
        idle,
    );
    assert!(shoved.accepted(), "{:?}", shoved.result);
    assert_ne!(yard.point("idle"), at);
}

/// A player's way counts for the strides after it in the same second: "walker" does not go through it.
#[test]
fn a_player_s_way_counts_for_those_who_stride_after() {
    let plan = open_room(&[("walker", (1_000, 3_000)), ("player", (3_050, 2_000))]);
    let mut yard = Yard::new(&plan);
    let east = yard.at("room", (9_000, 3_000));
    walk_to(&mut yard, "walker", east);
    let before = points(&yard, "room");
    second(&mut yard, "room", &plan, before);
    assert_eq!(yard.point("walker"), Some((2_340, 3_000)));
    // Between two strides the player crosses the walker's line; the stride that follows is another second's.
    let to = yard.at("room", (3_050, 3_900));
    let moved = yard.submit("player", ActionRecord::new::<Move>(encode(&Move::new(to))));
    assert!(moved.accepted());
    let before = points(&yard, "room");
    let found = second(&mut yard, "room", &plan, before);
    assert!(found.went("walker"), "a way of an earlier second is over");
}
