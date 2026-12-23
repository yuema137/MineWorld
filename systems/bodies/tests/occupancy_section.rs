//! `body.occupancy` as an author writes it (`DECISIONS.md` `ARC-394`; design `pr-lt-a-occupancy.md`
//! §3.2): exactly two forms, `ibc` or a whole number of people 1 … 10 000, decoded at the section's
//! line exactly as the World Pack loader decodes it; anything else is refused there.
//!
//! ```text
//! ibc        loads, the authored form kept for seeding
//! 12         loads, stated
//! 10000      loads; 10001 refused
//! 0, -1      refused, naming the range
//! "many"     refused
//! absent     loads with no occupancy: today's behaviour
//! object     an object's body may not carry it
//! ```

use mineworld_bodies::{AuthoredOccupancy, Body};

fn decode(yaml: &str) -> Result<Body, String> {
    serde_saphyr::from_str::<Body>(yaml).map_err(|error| error.to_string())
}

fn room(occupancy: &str) -> String {
    format!("floor: {{ min: {{ x: 0, y: 0 }}, max: {{ x: 6000, y: 5000 }} }}\n{occupancy}")
}

fn authored(yaml: &str) -> Option<AuthoredOccupancy> {
    match decode(yaml) {
        Ok(Body::Place(shape, authored)) => {
            assert_eq!(
                shape.occupancy(),
                None,
                "decoding never resolves: the limit is resolved against the place's tags at seeding"
            );
            authored
        }
        other => panic!("a place's body: {other:?}"),
    }
}

fn refused(yaml: &str, words: &[&str]) {
    let error = match decode(yaml) {
        Ok(body) => panic!("must be refused, but loaded {body:?}"),
        Err(error) => error,
    };
    for word in words {
        assert!(error.contains(word), "names {word:?}: {error}");
    }
}

#[test]
fn the_two_forms_load_and_absent_is_no_limit() {
    assert_eq!(
        authored(&room("occupancy: ibc\n")),
        Some(AuthoredOccupancy::Ibc)
    );
    assert_eq!(
        authored(&room("occupancy: 12\n")),
        Some(AuthoredOccupancy::Stated(12))
    );
    assert_eq!(
        authored(&room("occupancy: 10000\n")),
        Some(AuthoredOccupancy::Stated(10_000))
    );
    assert_eq!(authored(&room("")), None);
}

#[test]
fn every_other_value_is_refused_at_the_line() {
    refused(&room("occupancy: 0\n"), &["1 to 10000", "not 0"]);
    refused(&room("occupancy: -1\n"), &["1 to 10000", "not -1"]);
    refused(&room("occupancy: 10001\n"), &["not 10001"]);
    refused(&room("occupancy: many\n"), &[]);
    refused(&room("occupancy: 2.5\n"), &[]);
}

#[test]
fn an_objects_body_may_not_carry_an_occupancy() {
    refused(
        "shape: { ball: 110 }\nat: { place: hall, x: 3000, y: 2000 }\noccupancy: 2\n",
        &["never both"],
    );
}
