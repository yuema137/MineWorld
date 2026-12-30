//! Occupancy against real geometry (`DECISIONS.md` `ARC-394`; design `pr-lt-a-occupancy.md` §3.3,
//! §3.4; parent P-11): `place-full` at the door, residents always admitted, and the genesis count
//! `min(reach, limit + residents)`.
//!
//! ```text
//! street  (0, 0)–(20 000, 6 000), no limit; doorways at (3 000, 5 600), (9 000, 5 600), (15 000, 5 600)
//! shop    (0, 0)–(6 000, 5 000), occupancy 2 (stated)       doorway (3 000, 400)
//! home    (0, 0)–(6 000, 6 000), occupancy 1 (IBC 2021      doorway (3 000, 400); ann and ben live here:
//!         residential): effective limit 1 + 2 = 3                 3 guests, then both residents
//! flat    (0, 0)–(6 000, 6 000), occupancy 1                 doorway (3 000, 400); carl lives here
//! ```
//!
//! Everyone starts in the street at y = 4 000, 1 000 mm apart; a crossing is two `move`s — to the street
//! side of a doorway, then through it to the place side — as a client's key-walk sends them.

mod support;

use mineworld_bodies::PlaceShape;
use mineworld_contracts::{ActionResult, Rejection, RejectionCode};
use mineworld_kernel::KernelError;
use support::{Plan, Yard};

const STREET_DOOR: [(i32, i32); 3] = [(3_000, 5_600), (9_000, 5_600), (15_000, 5_600)];
const PLACE_DOOR: (i32, i32) = (3_000, 400);
const PLACE_FULL: RejectionCode = RejectionCode::from_static("place-full");

/// A rectangular floor with no solids and this occupancy (as stored: `{ load, basis }`), or none.
fn room(x: i32, y: i32, occupancy: Option<serde_json::Value>) -> PlaceShape {
    let mut shape = serde_json::json!({
        "floor": { "min": { "x": 0, "y": 0 }, "max": { "x": x, "y": y } },
        "solids": [],
    });
    if let Some(occupancy) = occupancy {
        shape["occupancy"] = occupancy;
    }
    serde_json::from_value(shape).expect("a valid shape")
}

fn stated(load: u32) -> Option<serde_json::Value> {
    Some(serde_json::json!({ "load": load, "basis": "stated" }))
}

fn residential(load: u32) -> Option<serde_json::Value> {
    Some(serde_json::json!({ "load": load, "basis": { "ibc-2021": "residential" } }))
}

const PEOPLE: [&str; 10] = [
    "ann", "ben", "carl", "gia", "gil", "gus", "gwen", "sam", "sid", "sue",
];

fn town() -> Yard {
    let places = ["shop", "home", "flat"];
    Yard::new(&Plan {
        places: vec![
            ("street", Some(room(20_000, 6_000, None))),
            ("shop", Some(room(6_000, 5_000, stated(2)))),
            ("home", Some(room(6_000, 6_000, residential(1)))),
            ("flat", Some(room(6_000, 6_000, residential(1)))),
        ],
        people: PEOPLE
            .iter()
            .enumerate()
            .map(|(i, key)| {
                let x = 1_000 + 1_000 * i32::try_from(i).expect("small");
                (*key, "street", Some((x, 1_000)))
            })
            .collect(),
        passages: places
            .iter()
            .zip(STREET_DOOR)
            .map(|(place, door)| (("street", door), (*place, PLACE_DOOR)))
            .collect(),
        homes: vec![("ann", "home"), ("ben", "home"), ("carl", "flat")],
        ..Plan::default()
    })
}

/// `person` walks to the street side of `place`'s doorway, then asks to cross: the crossing's result.
fn enter(yard: &mut Yard, person: &str, place: &str) -> ActionResult {
    let door = match place {
        "shop" => STREET_DOOR[0],
        "home" => STREET_DOOR[1],
        _ => STREET_DOOR[2],
    };
    // At most 1.8 m a move, each from where the world says the person stands (a stride stopped short by
    // somebody in the way is walked on from where it ended): to the lane at y = 3 000 beneath the door,
    // then up to the door.
    let x = support::xy(yard.location(person)).0;
    for waypoint in [(x, 3_000), (door.0, 3_000), (door.0, 4_800), door] {
        for _ in 0..20 {
            let (x, y) = support::xy(yard.location(person));
            if (x, y) == waypoint {
                break;
            }
            let (dx, dy) = (f64::from(waypoint.0 - x), f64::from(waypoint.1 - y));
            let scale = (1_800.0 / dx.hypot(dy)).min(1.0);
            #[allow(clippy::cast_possible_truncation)]
            let to = (x + (dx * scale) as i32, y + (dy * scale) as i32);
            let to = yard.at("street", to);
            // A step a second (`ARC-431`).
            yard.tick();
            let (result, _) = yard.r#move(person, to);
            assert!(
                matches!(result, ActionResult::Accepted { .. }),
                "{person} walks: {result:?}"
            );
        }
    }
    let to = yard.at(place, PLACE_DOOR);
    yard.r#move(person, to).0
}

fn place_full(result: &ActionResult) -> bool {
    matches!(result, ActionResult::Rejected(Rejection::System { code, .. }) if *code == PLACE_FULL)
}

fn inside(yard: &Yard, place: &str) -> usize {
    yard.standing(place).len()
}

#[test]
fn the_limit_plus_one_th_non_resident_is_refused_place_full() {
    let mut yard = town();
    assert!(matches!(
        enter(&mut yard, "sam", "shop"),
        ActionResult::Accepted { .. }
    ));
    assert!(matches!(
        enter(&mut yard, "sid", "shop"),
        ActionResult::Accepted { .. }
    ));
    let third = enter(&mut yard, "sue", "shop");
    match &third {
        ActionResult::Rejected(Rejection::System { code, detail }) => {
            assert_eq!(*code, PLACE_FULL);
            assert_eq!(detail.as_deref(), Some("shop holds its occupancy of 2"));
        }
        other => panic!("the third shopper is refused at the door: {other:?}"),
    }
    assert_eq!(inside(&yard, "shop"), 2);
    assert_eq!(yard.location("sue").place(), yard.places["street"]);
}

/// P-11 (parent §7.5): a home full of guests admits each of its residents, the next guest is refused,
/// and the floor holds everyone — no E3 failure, nobody closer than the clearance.
#[test]
fn a_home_full_of_guests_still_admits_its_residents() {
    let mut yard = town();
    for guest in ["gia", "gil", "gus"] {
        let result = enter(&mut yard, guest, "home");
        assert!(
            matches!(result, ActionResult::Accepted { .. }),
            "{guest}: {result:?}"
        );
    }
    assert!(
        place_full(&enter(&mut yard, "gwen", "home")),
        "load 1 + 2 residents = 3 guests"
    );
    for resident in ["ann", "ben"] {
        let result = enter(&mut yard, resident, "home");
        assert!(
            matches!(result, ActionResult::Accepted { .. }),
            "{resident} is admitted to their own home although it holds its limit: {result:?}"
        );
    }
    assert_eq!(inside(&yard, "home"), 5, "three guests and both residents");
    let gwen = yard.at("home", PLACE_DOOR);
    assert!(
        place_full(&yard.r#move("gwen", gwen).0),
        "still full for a guest"
    );
    if let Some((a, b, distance2)) = yard.closest("home") {
        assert!(
            distance2 >= i64::from(support::CLEAR) * i64::from(support::CLEAR),
            "{a} and {b} overlap"
        );
    }
}

/// M-a7: the exemption is "this is your home", not "you have a home".
#[test]
fn a_resident_of_another_home_is_a_guest_here() {
    let mut yard = town();
    for guest in ["gia", "gil", "gus"] {
        assert!(matches!(
            enter(&mut yard, guest, "home"),
            ActionResult::Accepted { .. }
        ));
    }
    assert!(
        place_full(&enter(&mut yard, "carl", "home")),
        "carl lives in the flat: at ann's full home he is a guest"
    );
    assert!(matches!(
        enter(&mut yard, "carl", "flat"),
        ActionResult::Accepted { .. }
    ));
}

/// A world of `people` in one street (1 000 mm apart, rows of 30) and a 6 × 5 m shop with this
/// occupancy: the genesis capacity check's answer.
fn crowded(people: usize, occupancy: Option<serde_json::Value>) -> Result<Yard, KernelError> {
    let keys: Vec<&'static str> = (0..people)
        .map(|i| &*Box::leak(format!("p{i:03}").into_boxed_str()))
        .collect();
    Yard::try_new(&Plan {
        places: vec![
            ("street", Some(room(40_000, 10_000, None))),
            ("shop", Some(room(6_000, 5_000, occupancy))),
        ],
        people: keys
            .iter()
            .enumerate()
            .map(|(i, key)| {
                let (column, row) = (
                    i32::try_from(i % 30).expect("small"),
                    i32::try_from(i / 30).expect("small"),
                );
                (
                    *key,
                    "street",
                    Some((1_000 + 1_000 * column, 1_000 + 1_000 * row)),
                )
            })
            .collect(),
        passages: vec![(("street", (3_000, 9_600)), ("shop", PLACE_DOOR))],
        ..Plan::default()
    })
}

/// M-6: a 100-reach town whose shop has a limit loads; the same shop without one is refused.
#[test]
fn a_hundred_people_fit_a_town_whose_shop_has_a_limit() {
    crowded(100, stated(10)).expect("held = min(100, 10 + 0) = 10: 37 points");
    match crowded(100, None) {
        Err(KernelError::FactRefusedByOwner {
            reason: Rejection::System { code, .. },
            ..
        }) => assert_eq!(code.as_str(), "bodies-capacity"),
        Err(other) => panic!("refused for another reason: {other:?}"),
        Ok(_) => panic!("without a limit, the shop's floor must hold everyone who can reach it"),
    }
}

/// §3.4 "Order" and M-a3: a home's residents are known only once their `housed` facts are reduced, after
/// its `place-shaped`; its floor is checked again in generation 2 (`occupancy-checked`, DEV-a-1 ruling A), against `min(reach, load + 2 · residents)` — the
/// guests up to the effective limit `load + residents`, and every resident on top.
///
/// Two residents, load 1: 1 + 2 · 2 = 5 people, `4 · 4 + 1 = 17` points of the 650 mm grid. A 2.6 m square
/// floor has `(⌊2 100 / 650⌋ + 1)² = 16`: refused, when the residents are housed (with only `load +
/// residents` = 3 counted it would need 9 and load). A 3.2 m square has `(⌊2 700 / 650⌋ + 1)² = 25`: loads.
#[test]
fn a_home_is_checked_for_its_guests_and_every_resident_once_they_are_housed() {
    let people: Vec<support::Resident> = ["r1", "r2", "o1", "o2", "o3"]
        .iter()
        .enumerate()
        .map(|(i, key)| {
            let x = 1_000 + 1_000 * i32::try_from(i).expect("small");
            (*key, "street", Some((x, 4_000)))
        })
        .collect();
    let plan = |side: i32| Plan {
        places: vec![
            ("street", Some(room(20_000, 6_000, None))),
            ("home", Some(room(side, side, residential(1)))),
        ],
        people: people.clone(),
        passages: vec![(("street", (3_000, 5_600)), ("home", (side / 2, 400)))],
        homes: vec![("r1", "home"), ("r2", "home")],
        ..Plan::default()
    };
    match Yard::try_new(&plan(2_600)) {
        Err(KernelError::FactRefusedByOwner {
            system,
            event_type,
            reason: Rejection::System { code, detail },
        }) => {
            assert_eq!(system.as_str(), "bodies");
            assert_eq!(
                event_type.as_str(),
                "occupancy-checked",
                "refused in generation 2, once the residents are known"
            );
            assert_eq!(code.as_str(), "bodies-capacity");
            let detail = detail.unwrap_or_default();
            assert!(
                detail.contains("16 points") && detail.contains("needs 17"),
                "{detail}"
            );
        }
        Err(other) => panic!("refused for another reason: {other:?}"),
        Ok(_) => panic!("5 people need 17 points; a 2.6 m square floor has 16"),
    }
    Yard::try_new(&plan(3_200)).expect("a 3.2 m square floor has 25 points");
}

/// A 6 m square home (load 1 here) whose residents and these `guests` are authored inside it at genesis,
/// people 1 000 mm apart; and a 6 × 5 m shop (limit 2) with `shoppers` inside.
fn authored_inside(residents: usize, guests: usize, shoppers: usize) -> Result<Yard, KernelError> {
    let key = |prefix: &str, i: usize| &*Box::leak(format!("{prefix}{i}").into_boxed_str());
    let spot = |i: usize| {
        let i = i32::try_from(i).expect("small");
        (1_000 + 1_000 * (i % 5), 1_500 + 1_000 * (i / 5))
    };
    let mut people: Vec<support::Resident> = Vec::new();
    let mut homes = Vec::new();
    for i in 0..residents {
        people.push((key("r", i), "home", Some(spot(i))));
        homes.push((key("r", i), "home"));
    }
    for i in 0..guests {
        people.push((key("g", i), "home", Some(spot(residents + i))));
    }
    for i in 0..shoppers {
        people.push((key("s", i), "shop", Some(spot(i))));
    }
    Yard::try_new(&Plan {
        places: vec![
            ("street", Some(room(20_000, 6_000, None))),
            ("home", Some(room(6_000, 6_000, residential(1)))),
            ("shop", Some(room(6_000, 5_000, stated(2)))),
        ],
        people,
        passages: vec![
            (("street", STREET_DOOR[0]), ("home", PLACE_DOOR)),
            (("street", STREET_DOOR[1]), ("shop", PLACE_DOOR)),
        ],
        homes,
        ..Plan::default()
    })
}

fn over_occupied(answer: Result<Yard, KernelError>) -> String {
    match answer {
        Err(KernelError::FactRefusedByOwner {
            system,
            event_type,
            reason: Rejection::System { code, detail },
        }) => {
            assert_eq!(system.as_str(), "bodies");
            assert_eq!(event_type.as_str(), "occupancy-checked");
            assert_eq!(code.as_str(), "bodies-over-occupancy");
            detail.unwrap_or_default()
        }
        Err(other) => panic!("refused for another reason: {other:?}"),
        Ok(_) => panic!("must be refused bodies-over-occupancy"),
    }
}

/// DEV-a-1 ruling A (design §3.4, F-a-3): more non-residents authored into a place than its effective
/// limit is refused in generation 2, when every home is known — and a household bigger than its home's
/// load, authored at home (Larkfield's people start at home), is not.
#[test]
fn authored_over_occupancy_is_refused_once_every_home_is_known() {
    authored_inside(4, 0, 0)
        .expect("four residents at home in a load-1 home: residents always fit");
    authored_inside(2, 3, 2)
        .expect("three guests (1 + 2 residents) and two shoppers (limit 2) fit");
    let detail = over_occupied(authored_inside(2, 4, 0));
    assert!(
        detail.contains("4 non-residents")
            && detail.contains("home")
            && detail.contains("admits 3"),
        "{detail}"
    );
    let detail = over_occupied(authored_inside(0, 0, 3));
    assert!(
        detail.contains("3 non-residents")
            && detail.contains("shop")
            && detail.contains("admits 2"),
        "{detail}"
    );
}
