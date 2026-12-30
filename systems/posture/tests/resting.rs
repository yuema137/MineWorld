//! A person who does nothing but rest, consulted once a minute, in rooms where a seat is blocked (#1069):
//! what the world answers and what the rule controller's rest rule does with it, together.
//!
//! ```text
//! the table    the only chair is across a table                     walks round, sits
//! the box      a box lies on the nearer chair's spot, one is free   sits on the free one, never sets off for
//!                                                                   the other
//! only a box   the only chair has the box on its spot               never sets off
//! only a ball  the only chair has a ball on its spot                never sets off: the chair stays empty until
//!                                                                   somebody moves the ball
//! the slot     the only chair stands in a slot no walk ends in      sets off, and from then on stands still
//! ```

mod support;

use mineworld_movement::{Destination, WalkTo};
use mineworld_rule_controller::rest;
use mineworld_test_support::Scratch;
use support::{Layout, Town, accepted};

const MINUTES: i64 = 60;

/// The things that lie on a chair's spot, as an item's shape.
const BOX: &str = "{ box: { x: 200, y: 200, z: 200 } }";
const BALL: &str = "{ ball: 110 }";

const TABLE: &str = "    - { min: { x: 2600, y: 3260 }, max: { x: 3400, y: 3460 }, height: 740 }\n";
/// Thin walls west, east and south of the chair, 2 m long: the nearest point a walk may end at is outside.
const SLOT: &str = "    - { min: { x: 2690, y: 2700 }, max: { x: 2740, y: 5000 }, height: 1000 }
    - { min: { x: 3260, y: 2700 }, max: { x: 3310, y: 5000 }, height: 1000 }
    - { min: { x: 2740, y: 2690 }, max: { x: 3260, y: 2740 }, height: 1000 }\n";

/// One room, one person, what lies on the near chair's spot if anything does, as a World Pack on disk.
fn room(
    name: &str,
    solids: &str,
    chairs: &[(&str, i32, i32)],
    ann: (i32, i32),
    lying: Option<&str>,
) -> Scratch {
    let points: String = chairs
        .iter()
        .map(|(key, x, y)| format!("  - {{ key: {key}, at: {{ x: {x}, y: {y} }}, facing: 0 }}\n"))
        .collect();
    let place = format!(
        "tags: [cafe]\nbody:\n  floor: {{ min: {{ x: 0, y: 0 }}, max: {{ x: 10000, y: 10000 }} }}\n  \
         solids:\n{solids}sit-points:\n{points}"
    );
    let layout = Layout {
        systems: vec!["presence", "movement", "bodies", "posture"],
        places: vec![("cafe", Box::leak(place.into_boxed_str()))],
        people: Box::leak(Box::new([("ann", "cafe", ann.0, ann.1)])),
        posture: None,
    };
    let scratch = layout.write(name);
    if let Some(shape) = lying {
        let root = scratch.path();
        std::fs::create_dir_all(root.join("items")).expect("writable");
        std::fs::write(
            root.join("items/crate.yaml"),
            format!("body:\n  shape: {shape}\n  at: {{ place: cafe, x: 3000, y: 3050 }}\n"),
        )
        .expect("writable");
        let world = root.join("world.yaml");
        let text = std::fs::read_to_string(&world).expect("readable");
        std::fs::write(&world, format!("{text}items:\n  - crate\n")).expect("writable");
    }
    scratch
}

/// What ann did in an hour: where each walk she asked for went, how often she moved between two
/// consults, and the chair she sat on.
#[derive(Debug, Default)]
struct Hour {
    walks: Vec<(i32, i32)>,
    moved: usize,
    seat: Option<String>,
}

fn an_hour(scratch: &Scratch) -> Hour {
    let mut town = Town::open(scratch.path());
    let mut hour = Hour::default();
    for minute in 1..=MINUTES {
        let before = town.location("ann");
        let seen = town.observation("ann", minute * 60);
        if let Some(Some(request)) =
            rest::choose(&seen).and_then(|choice| rest::request(&seen, &choice))
        {
            let record = request.payload().clone();
            if let Ok(walk) = serde_json::from_slice::<WalkTo>(record.payload())
                && let Destination::Place(to) = walk.to()
            {
                let to = to.local().expect("a seat's position");
                hour.walks.push((to.x().value(), to.y().value()));
            }
            let (result, _) = town.submit(minute * 60, "ann", record);
            assert!(accepted(&result), "minute {minute}: {result:?}");
        }
        town.advance(minute * 60 + 59);
        hour.moved += usize::from(town.location("ann") != before);
        if let Some(row) = town.posture("ann") {
            hour.seat = Some(row.point().as_str().to_owned());
            break;
        }
    }
    println!("{hour:?}");
    hour
}

#[test]
fn a_chair_across_a_table_is_walked_round_to_and_sat_on() {
    let hour = an_hour(&room(
        "resting-table",
        TABLE,
        &[("near", 3_000, 3_000)],
        (3_000, 3_721),
        None,
    ));
    assert_eq!(hour.seat.as_deref(), Some("near"));
    assert_eq!(hour.walks, [(3_000, 3_000)], "one walk round");
}

#[test]
fn with_a_box_on_the_near_chairs_spot_the_free_chair_farther_off_is_taken() {
    let chairs = [("near", 3_000, 3_000), ("other", 7_000, 7_000)];
    // From across the table (in reach of the near chair), and from out of reach of both.
    for (name, from) in [
        ("resting-box-near", (3_000, 3_721)),
        ("resting-box-far", (1_000, 1_000)),
    ] {
        let hour = an_hour(&room(name, TABLE, &chairs, from, Some(BOX)));
        assert_eq!(hour.seat.as_deref(), Some("other"), "{name}");
        assert_eq!(hour.walks, [(7_000, 7_000)], "{name}");
    }
}

#[test]
fn with_a_box_or_a_ball_on_the_only_chairs_spot_nobody_sets_off() {
    for (name, from, lying) in [
        ("resting-only-near", (3_000, 3_721), BOX),
        ("resting-only-far", (1_000, 1_000), BOX),
        ("resting-ball-near", (3_000, 3_721), BALL),
        ("resting-ball-far", (1_000, 1_000), BALL),
    ] {
        let hour = an_hour(&room(
            name,
            TABLE,
            &[("near", 3_000, 3_000)],
            from,
            Some(lying),
        ));
        assert_eq!(
            (hour.seat, hour.walks.len(), hour.moved),
            (None, 0, 0),
            "{name}"
        );
    }
}

#[test]
fn a_chair_no_walk_ends_at_moves_the_person_once_at_most() {
    let hour = an_hour(&room(
        "resting-slot",
        SLOT,
        &[("near", 3_000, 3_000)],
        (1_000, 3_000),
        None,
    ));
    assert_eq!(hour.seat, None);
    assert!(hour.moved <= 1, "walks there once, then stands: {hour:?}");
}

/// The rest rule's standing room is bodies' own: a person's radius and the gap kept from furniture.
#[test]
fn the_standing_room_a_resident_looks_for_is_bodies_own() {
    let own = mineworld_bodies::PERSON_RADIUS.value() + mineworld_bodies::GAP.value();
    assert_eq!(rest::STANDING_ROOM, i64::from(own));
}
