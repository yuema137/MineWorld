//! A free seat with a table between it and the person (#1069). The straight way is blocked, a way round
//! exists: the world must say "too far away from here", which every caller answers by walking there first
//! (the clients' sit chain, the rule controller's rest rule), not "the seat is not available", which
//! every caller takes for "somebody has it" and gives up.

mod support;

use mineworld_contracts::{ActionResult, Rejection};
use mineworld_movement::{Destination, WalkTo};
use support::{Layout, Town, accepted, at, record, sit};

/// A 10 m floor, a table 800 × 200 mm, and a sit point 260 mm south of it.
const ROOM: &str = "\
tags: [cafe]
body:
  floor:
    min: { x: 0, y: 0 }
    max: { x: 10000, y: 10000 }
  solids:
    - { min: { x: 2600, y: 3260 }, max: { x: 3400, y: 3460 }, height: 740 }
sit-points:
  - { key: chair.1, at: { x: 3000, y: 3000 }, facing: 0 }
";
const CHAIR: (i32, i32) = (3_000, 3_000);

/// Both within the 750 mm reach of the chair: one on the table's other side (721 mm), one whose straight
/// way cuts the table's corner (726 mm).
const PEOPLE: &[(&str, &str, i32, i32)] = &[
    ("across", "cafe", 3_000, 3_721),
    ("corner", "cafe", 3_661, 3_300),
];

#[test]
fn a_free_seat_behind_a_table_is_walked_to_and_never_refused_as_taken() {
    for (who, ..) in PEOPLE {
        let layout = Layout {
            systems: vec!["presence", "movement", "bodies", "posture"],
            places: vec![("cafe", ROOM)],
            people: PEOPLE,
            posture: None,
        };
        let mut town = Town::begin(&layout, &format!("furniture-between-{who}"));
        let before = town.location(who);
        let offered = town
            .sit_offer(who, "chair.1", 5)
            .expect("the chair is offered")
            .unavailable_reason()
            .cloned();
        let (result, facts) = town.submit(10, who, sit("chair.1"));
        assert!(facts.is_empty(), "{who} is not carried through the table");
        assert_eq!(town.location(who), before, "{who} stays");
        assert_eq!(offered, Some(Rejection::TooFarAway), "{who}: the offer");
        assert_eq!(
            result,
            ActionResult::Rejected(Rejection::TooFarAway),
            "{who}: the answer"
        );

        // What a caller does with that answer: walk to the chair, then ask again.
        let chair = at(town.place("cafe"), CHAIR);
        let (result, _) = town.submit(20, who, record(&WalkTo::new(Destination::Place(chair))));
        assert!(accepted(&result), "{who} sets off: {result:?}");
        town.advance(40);
        let (result, _) = town.submit(41, who, sit("chair.1"));
        assert!(
            accepted(&result),
            "{who} sits after going round: {result:?}"
        );
        assert_eq!(
            town.location(who).local(),
            chair.local(),
            "{who} is on the chair"
        );
    }
}
