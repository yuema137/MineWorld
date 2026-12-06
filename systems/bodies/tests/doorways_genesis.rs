//! A doorway point must lie where a person fits (step-11 §19, SD-D5, F-B7; `ARC-39` note 7): at
//! genesis, every doorway point of a shaped place — the `here` of each passage out of it and the
//! `there` of each passage into it — lies inside the floor shrunk by R + GAP (250 + 10 = 260 mm; 310
//! while R was 300) and at least 260 mm from every solid, or the place is refused, `bodies-doorway`,
//! naming both places, the point and the distance.
//!
//! ```text
//! here, 200 mm from the front wall          the café's door where the towns had it  → refused
//! there, 100 mm from the street's façade    a street side the street does not hold   → refused
//! here, inside the counter                                                           → refused
//! here, outside the floor                                                            → refused
//! the bounds                                259 refused, 260 loads; from a solid too
//! here and there 400 mm inside              the towns' new points                    → loads
//! an unshaped place                         nothing to check                          → loads
//! ```
//!
//! The real binary's half — `mineworld validate` on copies of the towns — is
//! `tools/cli/tests/town_bodies.rs` (TD-2).

mod support;

use mineworld_bodies::{BodiesSystem, PlaceShape, PlaceShaped};
use mineworld_contracts::{Event, Rejection};
use mineworld_kernel::{KernelError, SystemIdentity};
use support::{GAP, Plan, R, Side, Yard, cafe, shape};

/// A street 10 m wide whose north façade is y 3 200, like the towns'.
fn street() -> PlaceShape {
    shape((-5_000, -3_000, 5_000, 3_200), &[])
}

/// The café (shaped as `support::cafe`: floor 8 320 × 10 320, the counter (3 860, 6 570)–(8 320,
/// 7 170)) opening onto `street` through one doorway, with alice standing clear of everything.
fn plan(street: Option<PlaceShape>, here: (i32, i32), there: (i32, i32)) -> Plan {
    let doorway: (Side, Side) = (("cafe", here), ("street", there));
    Plan {
        places: vec![("cafe", Some(cafe())), ("street", street)],
        people: vec![("alice", "cafe", Some((5_000, 3_000)))],
        passages: vec![doorway],
        ..Plan::default()
    }
}

/// The refusal a plan's genesis must end in: its code and its detail.
fn refused(plan: &Plan) -> (String, String) {
    let Err(error) = Yard::try_new(plan) else {
        panic!("this genesis must be refused");
    };
    match error {
        KernelError::FactRefusedByOwner {
            system,
            event_type,
            reason: Rejection::System { code, detail },
        } => {
            assert_eq!(system, BodiesSystem::ID, "refused by the owner");
            assert_eq!(event_type, PlaceShaped::EVENT_TYPE, "at the place's shape");
            let detail = detail.expect("a detail");
            println!("refused {code}: {detail}");
            (code.as_str().to_owned(), detail)
        }
        other => panic!("refused by the owner with a system code, not {other:?}"),
    }
}

fn assert_names(detail: &str, words: &[&str]) {
    for word in words {
        assert!(detail.contains(word), "names {word}: {detail}");
    }
}

#[test]
fn a_here_200_mm_from_the_front_wall_is_refused_naming_both_places_the_point_and_the_distance() {
    let (code, detail) = refused(&plan(None, (1_610, 200), (0, 2_800)));
    assert_eq!(code, "bodies-doorway");
    assert_names(
        &detail,
        &[
            "cafe",
            "street",
            "(1610, 200)",
            "200 mm from its floor's edge",
        ],
    );
}

#[test]
fn a_there_100_mm_from_the_facade_is_refused_in_the_place_it_lies_in() {
    let (code, detail) = refused(&plan(Some(street()), (1_610, 400), (0, 3_100)));
    assert_eq!(code, "bodies-doorway");
    assert_names(
        &detail,
        &[
            "street",
            "cafe",
            "(0, 3100) in street",
            "100 mm from its floor's edge",
        ],
    );
}

#[test]
fn a_doorway_inside_a_solid_is_refused() {
    // 130 mm inside the counter's south face (y 6 570).
    let (code, detail) = refused(&plan(None, (5_000, 6_700), (0, 2_800)));
    assert_eq!(code, "bodies-doorway");
    assert_names(&detail, &["cafe", "(5000, 6700)", "0 mm from a solid"]);
}

#[test]
fn a_doorway_outside_the_floor_is_refused() {
    let (code, detail) = refused(&plan(None, (1_610, -50), (0, 2_800)));
    assert_eq!(code, "bodies-doorway");
    assert_names(
        &detail,
        &["cafe", "(1610, -50)", "outside its floor by 50 mm"],
    );
}

#[test]
fn the_bounds_are_a_radius_and_the_gap_inclusive() {
    // The bound is R + GAP = 250 + 10 = 260 mm (310 while R was 300).
    const BOUND: i32 = R + GAP;
    // From the floor's edge: 259 mm is refused, 260 loads.
    let (code, detail) = refused(&plan(None, (1_610, BOUND - 1), (0, 2_800)));
    assert_eq!(code, "bodies-doorway");
    assert_names(&detail, &["259 mm from its floor's edge"]);
    Yard::try_new(&plan(None, (1_610, BOUND), (0, 2_800))).expect("260 mm from the wall loads");

    // From a solid: 259 mm below the counter's south face (y 6 570) is refused, 260 loads.
    let (code, detail) = refused(&plan(None, (5_000, 6_570 - (BOUND - 1)), (0, 2_800)));
    assert_eq!(code, "bodies-doorway");
    assert_names(&detail, &["259 mm from a solid"]);
    Yard::try_new(&plan(None, (5_000, 6_570 - BOUND), (0, 2_800)))
        .expect("260 mm from the counter loads");
}

#[test]
fn doorway_points_400_mm_inside_load_and_an_unshaped_place_has_nothing_to_check() {
    Yard::try_new(&plan(Some(street()), (1_610, 400), (0, 2_800)))
        .expect("the towns' new points load");
    // The street unshaped: its side of the doorway is outside any floor, and nothing is checked.
    Yard::try_new(&plan(None, (1_610, 400), (0, 3_100)))
        .expect("an unshaped street is not checked");
}

/// A yard 6 × 4 m whose north part is a pocket the route planner seals: a bar across it from x 1 000
/// to the east wall and a post against the west wall leave a 541 mm slot — a body fits it (2 × 260),
/// the planner's grown obstacles (2 × 310) do not — like Market Town's terrace table and bollard
/// (F-Ni-3). Its one doorway is in the open south part.
fn yard_with_a_pocket() -> PlaceShape {
    shape(
        (0, 0, 6_000, 4_000),
        &[
            ((1_000, 2_000, 6_000, 2_400), 850),
            ((0, 2_000, 459, 2_400), 850),
        ],
    )
}

fn pocket_plan(alice: (i32, i32), doorways: Vec<(Side, Side)>) -> Plan {
    Plan {
        places: vec![
            ("yard", Some(yard_with_a_pocket())),
            ("street", None),
            ("lane", None),
        ],
        people: vec![("alice", "yard", Some(alice))],
        passages: doorways,
        ..Plan::default()
    }
}

/// F-Ni-3's closure at load: a person authored where no route leads to any doorway of the place is
/// refused by name, `bodies-sealed-in` — alice in the pocket, whose only door is in the open part.
#[test]
fn a_person_in_a_part_with_no_door_is_refused() {
    let south = (("yard", (3_000, 400)), ("street", (0, 0)));
    let (code, detail) = refused(&pocket_plan((3_000, 3_200), vec![south]));
    assert_eq!(code, "bodies-sealed-in");
    assert_names(&detail, &["alice", "(3000, 3200)", "yard", "doorway"]);
    Yard::try_new(&pocket_plan((3_000, 1_200), vec![south]))
        .expect("alice in the open part, by the door: loads");
}

/// A framework world may split a place into parts, each with its own door (a back room, the space
/// behind a counter): the yard's open south part and its north pocket, a door in each. It loads with
/// alice in either part — each can walk out through its own door — though no route joins the two.
#[test]
fn a_place_in_two_parts_each_with_a_door_loads() {
    let south = (("yard", (3_000, 400)), ("street", (0, 0)));
    let north = (("yard", (3_000, 3_400)), ("lane", (0, 0)));
    for alice in [(3_000, 3_200), (3_000, 1_200)] {
        Yard::try_new(&pocket_plan(alice, vec![south, north]))
            .unwrap_or_else(|error| panic!("alice at {alice:?}, a door in each part: {error:?}"));
    }
}

/// A doorway point where no route can start — in the 541 mm slot, which a body fits and the route
/// planner's margin does not — is refused by name: whoever arrives there could not walk on.
#[test]
fn a_doorway_where_no_route_starts_is_refused() {
    let south = (("yard", (3_000, 400)), ("street", (0, 0)));
    let slot = (("yard", (730, 2_200)), ("lane", (0, 0)));
    let (code, detail) = refused(&pocket_plan((3_000, 1_200), vec![south, slot]));
    assert_eq!(code, "bodies-sealed-in");
    assert_names(&detail, &["the doorway to lane", "(730, 2200)", "yard"]);
}
