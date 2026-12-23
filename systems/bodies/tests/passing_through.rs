//! People passing through may cross (`DECISIONS.md` `ARC-394` note of 2026-12-14; design
//! `pr-lt-a-occupancy.md` §3.3a, operator ruling (a) of DEV-a-9): an occupancy limit governs only people who
//! stop in a place. A walker whose walk enters a place next and goes on is admitted when the next place admits
//! them, along the rest of the route, and while the place's floor has room.
//!
//! ```text
//! street  (0, 0)–(20 000, 6 000), no limit; a door to landing-1 at (3 000, 5 600)
//! landing-1  6 × 6 m, limit 1, sam stopped in it; doors: street (3 000, 400), flat-1 (3 000, 5 600),
//!            landing-2 (5 600, 3 000), attic (400, 3 000)
//! landing-2  6 × 6 m, limit 1, sid stopped in it; doors: landing-1 (400, 3 000), flat-2 (3 000, 5 600)
//! flat-1     ann's home, limit 1        flat-2   ben's home, limit 1
//! attic      6 × 6 m, limit 1, sue stopped in it
//! ```
//!
//! ann, ben, cal and dan start in the street. Every request is at `support::NOW`.

mod support;

use mineworld_bodies::PlaceShape;
use mineworld_contracts::{ActionRecord, ActionResult, Location, Rejection};
use mineworld_movement::{Destination, Ended, WalkEnded, WalkStep, WalkTo};
use support::{Moved, Plan, Yard, encode};

fn room(x: i32, y: i32, limit: u32) -> PlaceShape {
    serde_json::from_value(serde_json::json!({
        "floor": { "min": { "x": 0, "y": 0 }, "max": { "x": x, "y": y } },
        "solids": [],
        "occupancy": { "load": limit, "basis": "stated" },
    }))
    .expect("a valid shape")
}

fn open(x: i32, y: i32) -> PlaceShape {
    serde_json::from_value(serde_json::json!({
        "floor": { "min": { "x": 0, "y": 0 }, "max": { "x": x, "y": y } },
        "solids": [],
    }))
    .expect("a valid shape")
}

fn town() -> Yard {
    Yard::new(&Plan {
        places: vec![
            ("street", Some(open(20_000, 6_000))),
            ("landing-1", Some(room(6_000, 6_000, 1))),
            ("landing-2", Some(room(6_000, 6_000, 1))),
            ("flat-1", Some(room(6_000, 6_000, 1))),
            ("flat-2", Some(room(6_000, 6_000, 1))),
            ("attic", Some(room(6_000, 6_000, 1))),
        ],
        people: vec![
            ("ann", "street", Some((2_000, 4_000))),
            ("ben", "street", Some((4_000, 4_000))),
            ("cal", "street", Some((6_000, 4_000))),
            ("dan", "street", Some((8_000, 4_000))),
            ("sam", "landing-1", Some((1_500, 1_500))),
            ("sid", "landing-2", Some((4_500, 1_500))),
            ("sue", "attic", Some((1_500, 1_500))),
        ],
        passages: vec![
            (("street", (3_000, 5_600)), ("landing-1", (3_000, 400))),
            (("landing-1", (3_000, 5_600)), ("flat-1", (3_000, 400))),
            (("landing-1", (5_600, 3_000)), ("landing-2", (400, 3_000))),
            (("landing-1", (400, 3_000)), ("attic", (5_600, 3_000))),
            (("landing-2", (3_000, 5_600)), ("flat-2", (3_000, 400))),
        ],
        homes: vec![("ann", "flat-1"), ("ben", "flat-2")],
        ..Plan::default()
    })
}

fn outcome(moved: &Moved) -> Option<Ended> {
    moved.events.iter().find_map(|event| {
        event
            .payload()
            .payload_for::<WalkEnded>()
            .ok()
            .map(|payload| {
                serde_json::from_slice::<WalkEnded>(payload)
                    .expect("movement's encoding")
                    .outcome()
            })
    })
}

/// `person` walks to `to` until the walk ends; how it ended.
fn walk(yard: &mut Yard, person: &str, to: Location) -> Ended {
    let set_out = yard.submit(
        person,
        ActionRecord::new::<WalkTo>(encode(&WalkTo::new(Destination::Place(to)))),
    );
    assert!(
        set_out.accepted(),
        "{person} sets out: {:?}",
        set_out.result
    );
    for _ in 0..80 {
        let moved = yard.submit(
            person,
            ActionRecord::new::<WalkStep>(encode(&WalkStep::default())),
        );
        assert!(moved.accepted(), "{person}'s stride: {:?}", moved.result);
        if let Some(ended) = outcome(&moved) {
            return ended;
        }
    }
    panic!("{person}'s walk did not end in 80 strides");
}

fn place_of(yard: &Yard, person: &str) -> mineworld_contracts::PlaceId {
    yard.location(person).place()
}

#[test]
fn a_resident_passes_through_a_full_landing_to_her_flat() {
    let mut yard = town();
    let to = yard.at("flat-1", (3_000, 3_000));
    assert_eq!(walk(&mut yard, "ann", to), Ended::Arrived);
    assert_eq!(place_of(&yard, "ann"), yard.places["flat-1"]);
}

#[test]
fn a_chain_of_two_full_landings_is_crossed_on_the_way_home() {
    let mut yard = town();
    let to = yard.at("flat-2", (3_000, 3_000));
    assert_eq!(
        walk(&mut yard, "ben", to),
        Ended::Arrived,
        "landing-1 and landing-2 each hold their limit, and ben only passes through them"
    );
    assert_eq!(place_of(&yard, "ben"), yard.places["flat-2"]);
}

#[test]
fn when_the_next_place_refuses_the_walker_is_not_admitted_here_either() {
    let mut yard = town();
    let to = yard.at("attic", (3_000, 3_000));
    assert_eq!(
        walk(&mut yard, "cal", to),
        Ended::TurnedAway,
        "the attic holds its limit, so cal is turned away at the first door, not stranded on the landing"
    );
    assert_eq!(place_of(&yard, "cal"), yard.places["street"]);
}

#[test]
fn someone_stopping_on_a_full_landing_is_still_refused() {
    let mut yard = town();
    let to = yard.at("landing-1", (4_500, 4_500));
    assert_eq!(walk(&mut yard, "dan", to), Ended::TurnedAway);
    assert_eq!(place_of(&yard, "dan"), yard.places["street"]);
}

/// The floor guard (§3.3a): a landing of 1.2 m square holds `(⌊700 / 650⌋ + 1)² = 4` points, so its floor
/// holds `⌊3 / 4⌋ + 1 = 1` person. With sam on it, nobody can pass through: E3's guarantee before the limit.
#[test]
fn nobody_passes_through_a_floor_already_holding_all_it_can() {
    let mut yard = Yard::new(&Plan {
        places: vec![
            ("street", Some(open(20_000, 6_000))),
            ("landing", Some(room(1_200, 1_200, 1))),
            ("flat", Some(room(6_000, 6_000, 1))),
        ],
        people: vec![
            ("ann", "street", Some((2_000, 4_000))),
            ("sam", "landing", Some((600, 600))),
        ],
        passages: vec![
            (("street", (3_000, 5_600)), ("landing", (600, 300))),
            (("landing", (600, 900)), ("flat", (3_000, 400))),
        ],
        homes: vec![("ann", "flat")],
        ..Plan::default()
    });
    let to = yard.at("flat", (3_000, 3_000));
    let set_out = yard.submit(
        "ann",
        ActionRecord::new::<WalkTo>(encode(&WalkTo::new(Destination::Place(to)))),
    );
    assert!(set_out.accepted());
    let door = yard.at("landing", (600, 300));
    let refused = yard.r#move("ann", door).0;
    let detail = match refused {
        ActionResult::Rejected(Rejection::System { code, detail }) => {
            assert_eq!(code.as_str(), "place-full");
            detail.unwrap_or_default()
        }
        other => panic!("the full floor refuses ann: {other:?}"),
    };
    assert!(detail.contains("as many as its floor holds, 1"), "{detail}");
}
