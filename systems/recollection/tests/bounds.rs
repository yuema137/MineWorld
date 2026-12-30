//! What a pack may and may not teach, with a provider that breaks every rule (T-2, T-6, T-7).

mod teller;

use mineworld_contracts::{Event, Rejection, RejectionCode, Visibility};
use mineworld_kernel::{KernelError, SystemIdentity};
use mineworld_presence::PerceptionProvider;
use mineworld_presence::lesson::{LessonValue, Referent};
use mineworld_recollection::{
    LESSON_UNBOUNDED, LESSONS_REFUSED, RecollectionDropped, RecollectionSystem, SLOT_UNDECLARED,
};
use serde_json::json;
use teller::{Audience, DAY, DECREED, KEPT, SEEN, Told, UNDECLARED, hall, told};

/// T-2: a row exists only for whoever perceived the fact. Mutant: the audience rule is skipped.
#[test]
fn a_secret_reaches_only_who_perceived_it() {
    let mut hall = hall();
    let secret = json!("the safe is under the stairs");
    hall.tells(told(&SEEN, &["safe"], secret.clone(), Audience::Room), 60)
        .expect("told");
    for present in [hall.ann, hall.ben] {
        assert_eq!(hall.rows(present)[0].value(), &LessonValue::of(&secret));
    }
    assert!(hall.rows(hall.carl).is_empty(), "he was in the yard");
    let read = hall.world.read();
    assert!(
        RecollectionSystem
            .discloses(&read, hall.carl, hall.ben)
            .is_empty()
    );

    hall.tells(told(&SEEN, &["ghost"], json!(1), Audience::Nobody), 120)
        .expect("told");
    assert_eq!(hall.rows(hall.ann).len(), 1, "nobody perceived it");
}

/// D3: a `Public` fact teaches only the slots that say so.
#[test]
fn what_everybody_hears_teaches_only_slots_that_ask_for_it() {
    let mut hall = hall();
    hall.tells(told(&SEEN, &["price"], json!(1), Audience::Everybody), 60)
        .expect("told");
    assert!(hall.rows(hall.ann).is_empty());
    hall.tells(
        told(&DECREED, &["rule"], json!(true), Audience::Everybody),
        61,
    )
    .expect("told");
    for person in [hall.ann, hall.ben, hall.carl] {
        assert_eq!(hall.rows(person).len(), 1);
    }
}

/// T-6: two hundred things seen never push out what is lasting; each that goes is stated, to nobody.
#[test]
fn what_no_longer_fits_goes_and_is_stated_to_nobody() {
    let mut hall = hall();
    hall.tells(told(&KEPT, &["vote"], json!("yes"), Audience::Room), 60)
        .expect("told");
    let mut dropped = Vec::new();
    for thing in 0..200 {
        let id = format!("thing-{thing:03}");
        let facts = hall
            .tells(
                told(&SEEN, &[&id], json!(thing), Audience::Room),
                120 + thing,
            )
            .expect("told");
        dropped.extend(
            facts
                .into_iter()
                .filter(|fact| *fact.event_type() == RecollectionDropped::EVENT_TYPE),
        );
    }
    let rows = hall.rows(hall.ben);
    assert_eq!(rows.len(), 128);
    assert!(rows.iter().any(|row| *row.slot() == KEPT));
    assert_eq!(dropped.len(), 2 * 73, "Ann's and Ben's, 201 rows for 128");
    for fact in &dropped {
        assert_eq!(*fact.visibility(), Visibility::SystemInternal);
    }
    let first: RecollectionDropped = serde_json::from_slice(
        dropped[0]
            .payload()
            .payload_for::<RecollectionDropped>()
            .expect("its type"),
    )
    .expect("decodes");
    assert_eq!(first.subject(), &Referent::named("thing", "thing-000"));
    assert_eq!(*first.slot(), SEEN);
}

/// T-7: each broken bound refuses the fact by name, and nothing is kept.
#[test]
fn a_provider_that_breaks_its_bounds_is_refused_by_name() {
    let many: Vec<String> = (0..10_000).map(|n| n.to_string()).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let long = "x".repeat(65);
    let cases: [(Told, RejectionCode, &str); 7] = [
        (
            told(&UNDECLARED, &["a"], json!(1), Audience::Room),
            SLOT_UNDECLARED,
            "teller.undeclared",
        ),
        (
            told(&SEEN, &["a"], json!("x".repeat(4_096)), Audience::Room),
            LESSON_UNBOUNDED,
            "4098 bytes",
        ),
        (
            told(&SEEN, &["a"], json!({ "price": 2.67 }), Audience::Room),
            LESSON_UNBOUNDED,
            "fraction",
        ),
        (
            told(&SEEN, &[&long], json!(1), Audience::Room),
            LESSON_UNBOUNDED,
            "a name",
        ),
        (
            told(&SEEN, &[""], json!(1), Audience::Room),
            LESSON_UNBOUNDED,
            "a name",
        ),
        (
            told(&SEEN, &many, json!(1), Audience::Room),
            LESSONS_REFUSED,
            "10000 lessons",
        ),
        (
            told(&SEEN, &["a", "a"], json!(1), Audience::Room),
            LESSONS_REFUSED,
            "twice",
        ),
    ];
    for (told, code, says) in cases {
        let mut hall = hall();
        let refusal = hall.tells(told, 60).expect_err("refused");
        let KernelError::FactRefusedByOwner {
            system,
            event_type,
            reason:
                Rejection::System {
                    code: given,
                    detail: Some(detail),
                },
        } = refusal
        else {
            panic!("refused otherwise: {refusal:?}");
        };
        assert_eq!(
            (system, event_type, given),
            (RecollectionSystem::ID, Told::EVENT_TYPE, code)
        );
        assert!(
            detail.contains("'teller'") && detail.contains(says),
            "{detail}"
        );
        assert!(hall.rows(hall.ann).is_empty());
    }
}

/// A value of exactly the most bytes is kept.
#[test]
fn the_bound_itself_is_allowed() {
    let mut hall = hall();
    let most = json!("x".repeat(62));
    hall.tells(told(&SEEN, &["a"], most, Audience::Room), DAY)
        .expect("64 bytes with its quotes");
    assert_eq!(hall.rows(hall.ann).len(), 1);
}
