//! Removability (`pr-messages-pack.md` §11): the same town without `messages` is valid, and the same
//! acts give the same history, but for the pack's own genesis fact; nobody is offered a letter.

mod support;

use mineworld_contracts::EventEnvelope;
use support::{DAY, HOUR, Recipe, Town};

/// The same day in a town: people walk home and out again; one observation each.
fn day(town: &mut Town) -> Vec<String> {
    for (person, home) in [("ana", "flats"), ("cy", "cottage"), ("dee", "farm")] {
        town.walk(person, home, 9 * HOUR);
    }
    town.walk("ana", "street", 12 * HOUR);
    town.advance(DAY);
    ["ana", "cy", "vic"]
        .iter()
        .flat_map(|person| {
            let seen = town.observe(person, DAY + HOUR);
            seen.affordances()
                .iter()
                .map(|offer| offer.action_type().as_str().to_owned())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The log as (type, payload) pairs, without `messages-configured`.
fn history(log: &[EventEnvelope]) -> Vec<(String, Vec<u8>)> {
    log.iter()
        .filter(|fact| fact.event_type().as_str() != "messages-configured")
        .map(|fact| {
            (
                fact.event_type().as_str().to_owned(),
                serde_json::to_vec(fact.payload()).expect("encodes"),
            )
        })
        .collect()
}

#[test]
fn the_same_town_without_messages_is_valid_and_its_history_unchanged() {
    let mut with = Town::begin(&Recipe::default());
    let mut without = Town::begin(&Recipe {
        with_messages: false,
        ..Recipe::default()
    });
    let offered_with = day(&mut with);
    let offered_without = day(&mut without);
    assert_eq!(history(&with.log), history(&without.log));
    assert!(offered_with.iter().any(|kind| kind == "send-message"));
    assert!(
        offered_without
            .iter()
            .all(|kind| kind != "send-message" && kind != "read-message")
    );
    let messages_facts = with
        .log
        .iter()
        .filter(|fact| fact.provenance().emitted_by().as_str() == "messages")
        .count();
    assert_eq!(messages_facts, 1, "only messages-configured, at genesis");
}
