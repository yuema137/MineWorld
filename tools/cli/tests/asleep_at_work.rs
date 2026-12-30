//! Asleep at the workplace is not at work, through the real binary (`docs/decisions/ARC-413.md`; `pr-asleep-acts.md`
//! AC-AA-1 to 3, 8, 18 and 19), in `tests/worlds/pass-gate`: its own people, hours, wages, patience and level of
//! exhaustion, and no bundled world's.
//!
//! ```text
//! three days   every shift that ended is worked out a second time from the wire of `fell-asleep`, `woke` and the person
//!              files: seconds awake and asleep in it, lateness, pay. Nobody ever leaves the workplace
//! resumed      stopped at 07:00 of day 2, while one warden sleeps through the end of a shift and another through its
//!              beginning, and run on: the same history as without the stop
//! ```

mod headless;

use std::collections::BTreeMap;
use std::path::Path;

use headless::{Tables, fresh, mineworld, stderr};
use mineworld_contracts::{EntityId, EventEnvelope, RejectionCode, WorldTime};
use mineworld_persistence::format;
use mineworld_worldpack::WorldPack;
use serde_json::Value;

const WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/pass-gate");
const DAY: i64 = 86_400;
/// `configure/employment.yaml`.
const GRACE: i64 = 25 * 60;
/// Who, from, until (seconds of the day) and the wage an hour, as the person files have them.
const WARDENS: [(&str, i64, i64, i64); 3] = [
    ("wren", 1_800, 8 * 3_600 + 900, 1_310),
    ("tarn", 4 * 3_600, 5 * 3_600 + 1_800, 1_170),
    ("moss", 6 * 3_600 + 1_200, 20 * 3_600, 1_430),
];

fn run_to(days: u64, save: &Path) {
    let output = mineworld(&[
        "run",
        WORLD,
        "--headless",
        "--seed",
        "19",
        "--days",
        &days.to_string(),
        "--save",
        save.to_str().expect("a printable path"),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
}

/// The save's facts of `kind` about `person`: the instant and the payload.
fn told(facts: &[EventEnvelope], kind: &str, person: EntityId) -> Vec<(i64, Value)> {
    facts
        .iter()
        .filter(|fact| fact.event_type().as_str() == kind && fact.subjects().contains(&person))
        .map(|fact| {
            let payload = serde_json::from_slice(fact.payload().payload()).expect("JSON");
            (fact.at().seconds(), payload)
        })
        .collect()
}

/// Which way a shift went, so that the test can say it saw every one of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Went {
    Awake,
    FellAsleep,
    AsleepAtTheStart,
    AsleepThroughout,
}

/// Holds the shift that ended at `end` against the sleeps, and says which way it went.
fn hold(
    facts: &[EventEnvelope],
    person: EntityId,
    sleeps: &[(i64, i64)],
    (start, end, wage): (i64, i64, i64),
) -> Went {
    let asleep = |from: i64, until: i64| -> i64 {
        sleeps
            .iter()
            .map(|(fell, woke)| (until.min(*woke) - from.max(*fell)).max(0))
            .sum()
    };
    let at = |kind: &str, instant: i64| -> Option<Value> {
        told(facts, kind, person)
            .into_iter()
            .find(|(at, _)| *at == instant)
            .map(|(_, payload)| payload)
    };
    let (unpaid, worked) = (asleep(start, end), end - start - asleep(start, end));
    let sleeper_at_start = sleeps
        .iter()
        .find(|(fell, woke)| *fell < start && start < *woke);

    let started = at("shift-started", start).expect("a shift that ended had begun");
    assert_eq!(started["present"], sleeper_at_start.is_none(), "{started}");
    assert_eq!(
        started["why"][0] == "asleep",
        sleeper_at_start.is_some(),
        "{started}"
    );

    let ended = at("shift-ended", end).expect("ended");
    assert_eq!(ended["worked"], worked, "{ended}");
    assert_eq!(ended["unpaid"].as_i64().unwrap_or(0), unpaid, "{ended}");
    assert_eq!(ended["why"][0] == "asleep", unpaid > 0, "{ended}");
    let paid = at("wage-due", end).map_or(0, |due| due["amount"].as_i64().expect("an amount"));
    assert_eq!(paid, wage * worked / 3_600);
    assert_eq!(
        paid + ended["unpaid_amount"].as_i64().unwrap_or(0),
        wage * (end - start) / 3_600,
        "paid and not paid are the wage of the whole shift"
    );

    let complaints: Vec<(i64, i64, bool)> = told(facts, "late-for-shift", person)
        .into_iter()
        .filter(|(_, late)| late["shift"] == start)
        .map(|(at, late)| {
            let by = late["late_by"].as_i64().expect("seconds");
            (at, by, late["absent"].as_bool().expect("a flag"))
        })
        .collect();
    match sleeper_at_start {
        Some((_, woke)) if *woke >= end => {
            assert_eq!(complaints, [(end, end - start, true)]);
            Went::AsleepThroughout
        }
        Some((_, woke)) => {
            assert_eq!(complaints, [(*woke, woke - start - GRACE, false)]);
            Went::AsleepAtTheStart
        }
        None => {
            assert!(
                complaints.is_empty(),
                "on time and then asleep is no lateness: {complaints:?}"
            );
            if unpaid > 0 {
                Went::FellAsleep
            } else {
                Went::Awake
            }
        }
    }
}

#[test]
fn whoever_sleeps_at_the_workplace_is_late_until_they_wake_and_unpaid_while_they_sleep() {
    let saves = fresh("pass-gate");
    std::fs::create_dir_all(&saves).expect("writable");
    let whole = saves.join("whole");
    run_to(3, &whole);
    let tables = Tables::read(&whole);
    let facts: Vec<EventEnvelope> = tables
        .facts
        .iter()
        .map(|(_, bytes)| format::decode(bytes, "fact").expect("a fact"))
        .collect();
    let loaded = WorldPack::read(WORLD)
        .expect("the world reads")
        .load(WorldTime::EPOCH)
        .expect("it loads");
    let ids: BTreeMap<&str, EntityId> = loaded
        .ids()
        .iter()
        .map(|(key, id)| (key.as_str(), *id))
        .collect();

    let mut went = Vec::new();
    for (name, from, until, wage) in WARDENS {
        let person = ids[name];
        assert!(
            told(&facts, "person-entered-place", person).is_empty(),
            "{name} never leaves the post"
        );
        let woke = told(&facts, "woke", person);
        let sleeps: Vec<(i64, i64)> = told(&facts, "fell-asleep", person)
            .iter()
            .enumerate()
            .map(|(index, (fell, _))| (*fell, woke.get(index).map_or(i64::MAX, |(at, _)| *at)))
            .collect();
        let ends: Vec<i64> = told(&facts, "shift-ended", person)
            .iter()
            .map(|(at, _)| *at)
            .collect();
        // Genesis is 07:00 of day 0 and the run ends at 07:00 of day 3.
        let expected: Vec<i64> = (0..=3)
            .map(|day| (day * DAY + from, day * DAY + until))
            .filter(|(start, end)| *start > 7 * 3_600 && *end <= 3 * DAY + 7 * 3_600)
            .map(|(_, end)| end)
            .collect();
        assert_eq!(ends, expected, "{name}");
        went.extend(
            ends.into_iter()
                .map(|end| hold(&facts, person, &sleeps, (end - until + from, end, wage))),
        );
    }
    went.sort();
    went.dedup();
    assert_eq!(
        went,
        [
            Went::Awake,
            Went::FellAsleep,
            Went::AsleepAtTheStart,
            Went::AsleepThroughout
        ],
        "every way a shift can go was seen"
    );
    assert_eq!(
        mineworld_presence::closing_words(&RejectionCode::from_static("asleep")),
        Some("I was asleep"),
        "the build that ran it has the words"
    );

    let stopped = saves.join("stopped");
    run_to(2, &stopped);
    let head = Tables::read(&stopped).head_instant();
    let sleeping = |name: &str| {
        let person = ids[name];
        told(&facts, "fell-asleep", person)
            .iter()
            .filter(|(at, _)| *at < head)
            .count()
            > told(&facts, "woke", person)
                .iter()
                .filter(|(at, _)| *at < head)
                .count()
    };
    assert!(
        sleeping("wren") && sleeping("moss"),
        "stopped at {head} in both their shifts, asleep"
    );
    run_to(3, &stopped);
    Tables::read(&stopped).assert_same_history(&tables, "stopped while they slept at work");
}
