//! The `scheduled:` section read through a catalog that installs the real `publish-notice` adapter: what is
//! accepted and how it resolves, and every read-time refusal of `pr-scheduled-acts.md` §4.1 by name, with
//! its line and column (C1).

use std::collections::BTreeSet;
use std::path::Path;

use mineworld_contracts::{ActionRequest, EntityKey};
use mineworld_decision::{
    ClassRef, Consult, DecisionList, DecisionModel, DecisionsError, Origin, ResolvedDecisions,
    ResolvedDecisionsJson, Roster, SeatEntry,
};
use serde_json::json;

/// Stands in for `rule`, the implicit default, which this crate does not depend on.
#[derive(Default)]
struct RuleLike;

impl DecisionModel for RuleLike {
    const ID: &'static str = "rule";
    const PACKAGE: mineworld_decision::Package = mineworld_scheduled::PACKAGE;
    type Parameters = ();

    fn decide(&self, (): &(), _: &Consult<'_>) -> Option<ActionRequest> {
        None
    }

    fn step(&self, (): &(), _: &Consult<'_>) -> Option<ActionRequest> {
        None
    }

    fn busiest_draw(&self, (): &()) -> mineworld_decision::PerHour {
        mineworld_decision::PerHour::ZERO
    }

    fn addressed(
        &self,
        (): &(),
        _: mineworld_contracts::EntityId,
        _: &mineworld_contracts::EventEnvelope,
    ) -> Option<mineworld_contracts::WorldTime> {
        None
    }
}

mod catalog {
    mineworld_decision::models! {
        Rule => super::RuleLike,
        act mineworld_scheduled::PublishNoticeAct,
    }
}

use catalog::Model;

fn key(text: &str) -> EntityKey {
    EntityKey::new(text).expect("a key")
}

/// clerk and alice are seats; bob is a person but no seat.
fn roster() -> Roster {
    let class = |text: &str| ClassRef::new(text).expect("a class");
    let seat = |name: &str| SeatEntry {
        seat: key(name),
        class: class("person"),
    };
    Roster {
        seats: vec![seat("clerk"), seat("alice")],
        classes: BTreeSet::new(),
        implicit: ["person", "place", "item", "organization"]
            .into_iter()
            .map(class)
            .collect(),
        people: ["clerk", "alice", "bob"].into_iter().map(key).collect(),
    }
}

fn parse(text: &str) -> Result<DecisionList<Model>, DecisionsError> {
    DecisionList::parse(
        text,
        Path::new("w/decisions.yaml"),
        "decisions.yaml",
        &roster(),
    )
}

fn resolved(text: &str) -> ResolvedDecisions {
    parse(text)
        .expect("a valid list")
        .resolve(&roster(), Origin::Pack, &[])
        .expect("resolves")
}

/// The refusal of `text`, which must name `fragment` at `line`:`column`.
fn refused(text: &str, fragment: &str, line: u64, column: u64) {
    let error = parse(text).expect_err(fragment);
    assert!(
        error.detail.contains(fragment),
        "expected '{fragment}' in: {error}"
    );
    assert_eq!(
        (error.line, error.column),
        (line, column),
        "position of: {error}"
    );
}

/// One act of the clerk's, written as a flow mapping on line 3.
fn one(act: &str) -> String {
    format!("scheduled:\n  - seat: clerk\n    acts:\n      - {{ {act} }}\n")
}

const RAIL: &str = "day: 19742, at: \"07:30\", act: publish-notice, topic: rail, \
                    text: \"The 08:10 to the coast is cancelled.\", valid_for_minutes: 240";

#[test]
fn a_scheduled_notice_resolves_to_its_instant_window_and_fields() {
    let text = format!("{}      - {{ {RAIL2} }}\n", one(RAIL), RAIL2 = RAIL2);
    let resolved = resolved(&text);
    let clerk = &resolved.seats()[0];
    assert_eq!(clerk.scheduled.len(), 2);
    let first = &clerk.scheduled[0];
    assert_eq!(
        first.instant().seconds(),
        19_742 * 86_400 + 7 * 3_600 + 30 * 60
    );
    assert_eq!(
        first.window().seconds(),
        3_600,
        "the default window, 60 minutes"
    );
    assert_eq!(first.clock(), "07:30");
    assert_eq!(first.act.name(), "publish-notice");
    assert_eq!(
        serde_json::Value::Object(first.act.fields().clone()),
        json!({ "topic": "rail", "text": "The 08:10 to the coast is cancelled.", "valid_for_minutes": 240 })
    );
    assert!(resolved.seats()[1].scheduled.is_empty(), "alice has none");
    assert!(first.covers(first.instant()));
    let end = first.instant().seconds() + first.window().seconds();
    assert!(first.covers(mineworld_contracts::WorldTime::from_seconds(end)));
    assert!(!first.covers(mineworld_contracts::WorldTime::from_seconds(end + 1)));
    assert!(!first.covers(mineworld_contracts::WorldTime::from_seconds(
        first.instant().seconds() - 1
    )));
}

const RAIL2: &str = "day: 19742, at: \"18:00\", act: publish-notice, topic: rail, \
                     text: \"Evening service as normal.\", valid_for_minutes: 120, window_minutes: 30";

/// The JSON document (format 4) carries each act with its instant, window and fields, and round-trips; a
/// list with an empty schedule keeps the digest it had without the key (§4.5).
#[test]
fn the_json_document_carries_the_schedule_and_the_digest_ignores_an_empty_one() {
    let document = resolved(&one(RAIL)).json("cafe");
    assert_eq!(document.format, 4);
    let written = serde_json::to_value(&document).expect("serializes");
    assert_eq!(
        written["seats"][0]["scheduled"],
        json!([{ "act": "publish-notice", "day": 19742, "at": "07:30",
                 "instant": 19_742_i64 * 86_400 + 27_000, "window_minutes": 60,
                 "fields": { "text": "The 08:10 to the coast is cancelled.", "topic": "rail",
                             "valid_for_minutes": 240 },
                 "source": { "file": "decisions.yaml", "line": 4, "column": 9 } }])
    );
    assert_eq!(written["seats"][1]["scheduled"], json!([]));
    let back: ResolvedDecisionsJson =
        serde_json::from_value(written).expect("round trips through the typed document");
    assert_eq!(back, document);

    let plain = resolved("default: rule\n").digest();
    let empty = resolved("default: rule\nscheduled:\n  - { seat: clerk, acts: [] }\n").digest();
    assert_eq!(
        plain, empty,
        "an empty schedule leaves the digest as it was"
    );
    assert_ne!(
        resolved(&one(RAIL)).digest(),
        plain,
        "a schedule is in the digest"
    );
}

#[test]
fn an_unknown_act_is_refused_listing_the_installed_ones() {
    refused(
        &one("day: 1, at: \"07:30\", act: say-a-line, text: hi"),
        "'say-a-line' is not an act this build installs; it installs: publish-notice",
        4,
        37,
    );
}

#[test]
fn an_unknown_key_is_refused_on_an_entry_and_on_an_act() {
    let error = parse("scheduled:\n  - seat: clerk\n    when: now\n").expect_err("unknown key");
    assert!(error.detail.contains("unknown field `when`"), "{error}");
    assert_eq!(error.line, 3);
    refused(
        &one(&format!("{RAIL}, colour: red")),
        "'colour' is not a field of publish-notice",
        4,
        140,
    );
}

/// The YAML decoder's own refusal, at the second writing.
#[test]
fn a_key_written_twice_is_refused_at_its_second_writing() {
    refused(
        &one("day: 1, at: \"07:30\", act: publish-notice, day: 2"),
        "duplicate mapping key: day",
        4,
        53,
    );
}

#[test]
fn a_missing_field_is_refused_naming_it() {
    for (act, missing) in [
        (
            "at: \"07:30\", act: publish-notice, topic: t, text: x, valid_for_minutes: 90",
            "'day'",
        ),
        (
            "day: 1, act: publish-notice, topic: t, text: x, valid_for_minutes: 90",
            "'at'",
        ),
        (
            "day: 1, at: \"07:30\", topic: t, text: x, valid_for_minutes: 90",
            "'act'",
        ),
        (
            "day: 1, at: \"07:30\", act: publish-notice, text: x, valid_for_minutes: 90",
            "'topic'",
        ),
        (
            "day: 1, at: \"07:30\", act: publish-notice, topic: t, valid_for_minutes: 90",
            "'text'",
        ),
        (
            "day: 1, at: \"07:30\", act: publish-notice, topic: t, text: x",
            "'valid_for_minutes'",
        ),
    ] {
        refused(&one(act), &format!("{missing} is missing"), 4, 9);
    }
}

#[test]
fn a_value_out_of_its_bound_is_refused_at_the_value() {
    let base = "day: 1, at: \"07:30\", act: publish-notice, topic: t, text: x";
    refused(
        &one(&format!(
            "{base}, valid_for_minutes: 90, window_minutes: 14"
        )),
        "'window_minutes' is 15 … 1440, not 14",
        4,
        111,
    );
    refused(
        &one(&format!(
            "{base}, valid_for_minutes: 9000, window_minutes: 1441"
        )),
        "'window_minutes' is 15 … 1440, not 1441",
        4,
        113,
    );
    // An act's own field is refused at its key: the adapter sees the fields after the pass.
    refused(
        &one(&format!("{base}, valid_for_minutes: 0")),
        "'valid_for_minutes' is 1 … 43200, not 0",
        4,
        72,
    );
    refused(
        &one(&format!("{base}, valid_for_minutes: 43201")),
        "'valid_for_minutes' is 1 … 43200, not 43201",
        4,
        72,
    );
    refused(
        &one(
            "day: 4294967296, at: \"07:30\", act: publish-notice, topic: t, text: x, valid_for_minutes: 90",
        ),
        "'day' is 0 … 4294967295, not 4294967296",
        4,
        16,
    );
}

#[test]
fn a_malformed_time_of_day_is_refused() {
    for at in ["24:00", "7:30", "07:60", "0730"] {
        refused(
            &one(&format!(
                "day: 1, at: \"{at}\", act: publish-notice, topic: t, text: x, valid_for_minutes: 90"
            )),
            &format!("'at' is a time of day HH:MM, 00:00 … 23:59, not '{at}'"),
            4,
            23,
        );
    }
}

#[test]
fn a_text_over_its_bound_or_with_a_control_character_is_refused() {
    let long = "é".repeat(141);
    refused(
        &one(&format!(
            "day: 1, at: \"07:30\", act: publish-notice, topic: t, text: \"{long}\", valid_for_minutes: 90"
        )),
        "'text' is 1 … 280 UTF-8 bytes, not 282",
        4,
        63,
    );
    refused(
        &one(
            "day: 1, at: \"07:30\", act: publish-notice, topic: t, text: \"a\\tb\", valid_for_minutes: 90",
        ),
        "'text' holds a control character",
        4,
        63,
    );
    refused(
        &one(
            "day: 1, at: \"07:30\", act: publish-notice, topic: t, text: \"\", valid_for_minutes: 90",
        ),
        "'text' is 1 … 280 UTF-8 bytes, not 0",
        4,
        63,
    );
    let exactly = "é".repeat(140);
    parse(&one(&format!(
        "day: 1, at: \"07:30\", act: publish-notice, topic: t, text: \"{exactly}\", valid_for_minutes: 90"
    )))
    .expect("280 bytes is within the bound");
}

#[test]
fn a_seat_outside_the_roster_or_named_twice_is_refused() {
    refused(
        "scheduled:\n  - { seat: bob, acts: [] }\n",
        "'bob' is a person but not a seat",
        2,
        13,
    );
    refused(
        "scheduled:\n  - { seat: nobody, acts: [] }\n",
        "seat 'nobody' names no person of this world",
        2,
        13,
    );
    refused(
        "scheduled:\n  - { seat: clerk, acts: [] }\n  - { seat: clerk, acts: [] }\n",
        "a second entry for seat 'clerk'",
        3,
        5,
    );
}

#[test]
fn two_acts_of_one_seat_at_one_instant_are_refused() {
    let text = format!(
        "{}      - {{ day: 19742, at: \"07:30\", act: publish-notice, topic: bus, text: later, valid_for_minutes: 90 }}\n",
        one(RAIL)
    );
    refused(&text, "has the same instant, day 19742 07:30", 5, 9);
}

/// R1(a) at read: two notices of one seat on one topic, whatever their texts, may not have overlapping
/// windows; adjacent windows (the second starting the minute after the first ends) are accepted, and so
/// are overlapping windows on two topics.
#[test]
fn overlapping_windows_on_one_topic_are_refused_and_adjacent_ones_accepted() {
    let act = |at: &str, topic: &str, text: &str| {
        format!(
            "      - {{ day: 3, at: \"{at}\", act: publish-notice, topic: {topic}, text: {text}, \
             valid_for_minutes: 120, window_minutes: 60 }}\n"
        )
    };
    let head = "scheduled:\n  - seat: clerk\n    acts:\n";
    refused(
        &format!(
            "{head}{}{}",
            act("07:00", "rail", "a"),
            act("08:00", "rail", "b")
        ),
        "its window overlaps that of another publish-notice act of this seat on 'rail' (line 4)",
        5,
        9,
    );
    parse(&format!(
        "{head}{}{}",
        act("07:00", "rail", "a"),
        act("08:01", "rail", "b")
    ))
    .expect("adjacent windows are accepted");
    parse(&format!(
        "{head}{}{}",
        act("07:00", "rail", "a"),
        act("07:30", "bus", "a")
    ))
    .expect("overlapping windows on two topics are accepted");
}

/// The validity edge: `W = 60·valid_for_minutes − 60` is accepted, `W = 60·valid_for_minutes` refused, and
/// a defaulted window of 60 refused against a validity of 60 (§4.1).
#[test]
fn the_window_must_be_shorter_than_the_validity() {
    let base = "day: 1, at: \"07:30\", act: publish-notice, topic: t, text: x";
    parse(&one(&format!(
        "{base}, valid_for_minutes: 60, window_minutes: 59"
    )))
    .expect("a window one minute shorter than the validity");
    refused(
        &one(&format!(
            "{base}, valid_for_minutes: 60, window_minutes: 60"
        )),
        "'window_minutes' (60) must be less than 60",
        4,
        111,
    );
    refused(
        &one(&format!("{base}, valid_for_minutes: 60")),
        "'window_minutes' (60) must be less than 60",
        4,
        9,
    );
}
