//! T-4 and T-13 (`pr-mt1-traits-social.md` §4; I-MT1-3, I-MT1-5, I-MT1-6; M-1, M-6, M-8, M-A, C1).
//!
//! ```text
//! T-4   the pair world under the same scripted intents, observed every 60, 300 and 900 s: the fact logs are
//!       byte-identical and every disclosed value at every common instant is identical
//! T-13  the `motives` record reaches only its holder (a co-present perceiver gets none), and no serialised
//!       Observation carries the band-change instant: no field named for it, no value equal to it
//! ```

mod support;

use serde_json::Value;
use support::{Cafe, HOUR, Scratch, Setup, t};

/// One line every four minutes from 13:00 to 14:30, then silence until 17:00.
const TALK_FROM: i64 = 6 * HOUR;
const TALK_UNTIL: i64 = 7 * HOUR + 1_800;
const END: i64 = 10 * HOUR;

/// The facts as recorded: instant, type and payload bytes.
type Log = Vec<(i64, String, Vec<u8>)>;

/// Each observation instant with Ivy's and Ed's own records.
type Seen = Vec<(i64, Option<Value>, Option<Value>)>;

/// The run observed every `step` seconds: each observation instant's records of Ivy and Ed (by
/// themselves), and the log.
fn run(step: i64) -> (Seen, Log) {
    let scratch = Scratch::new(format!("motivation-t4-{step}"));
    let mut cafe = Cafe::begin(&scratch, Setup::pair());
    let mut lines: Vec<i64> = (0..)
        .map(|n| TALK_FROM + 240 * n)
        .take_while(|at| *at <= TALK_UNTIL)
        .collect();
    lines.reverse();
    let mut seen = Vec::new();
    let mut speaker = ("ed", "ivy");
    let mut now = 0;
    while now <= END {
        while lines.last().is_some_and(|line| *line <= now) {
            let line = lines.pop().expect("a line");
            cafe.talk(speaker.0, speaker.1, t(line));
            speaker = (speaker.1, speaker.0);
        }
        cafe.advance(t(now));
        seen.push((now, cafe.motives("ivy", "ivy"), cafe.motives("ed", "ed")));
        now += step;
    }
    let log = cafe
        .log
        .iter()
        .map(|event| {
            (
                event.at().seconds(),
                event.event_type().as_str().to_owned(),
                event.payload().payload().to_vec(),
            )
        })
        .collect();
    (seen, log)
}

#[test]
fn observing_at_any_cadence_changes_no_fact_and_no_value() {
    let (every_minute, log_60) = run(60);
    let (every_five, log_300) = run(300);
    let (every_fifteen, log_900) = run(900);
    assert_eq!(
        log_60, log_300,
        "the fact log does not depend on how often anyone looks"
    );
    assert_eq!(log_60, log_900);
    assert!(
        log_60
            .iter()
            .all(|(_, kind, _)| !kind.starts_with("motivation")
                || kind == "motivation-interactions-configured"),
        "motivation states only its configured fact (M-8)"
    );
    for (at, ivy, ed) in &every_fifteen {
        let find = |seen: &Seen| {
            seen.iter()
                .find(|(other, _, _)| other == at)
                .map(|(_, ivy, ed)| (ivy.clone(), ed.clone()))
                .expect("a common instant")
        };
        assert_eq!(find(&every_minute), (ivy.clone(), ed.clone()), "at {at}");
        assert_eq!(find(&every_five), (ivy.clone(), ed.clone()), "at {at}");
    }
}

/// Every number in `value`, recursively.
fn numbers(value: &Value, out: &mut Vec<i64>) {
    match value {
        Value::Number(number) => out.extend(number.as_i64()),
        Value::Array(items) => items.iter().for_each(|item| numbers(item, out)),
        Value::Object(map) => map.values().for_each(|item| numbers(item, out)),
        _ => {}
    }
}

#[test]
fn the_record_is_the_holders_alone_and_carries_no_future_instant() {
    let scratch = Scratch::new("motivation-t13");
    let mut cafe = Cafe::begin(&scratch, Setup::pair());
    let mut checked = 0;
    for minutes in (0..=10 * 60).step_by(37) {
        let now = minutes * 60;
        if now == TALK_FROM {
            cafe.talk("ed", "ivy", t(now));
        }
        cafe.advance(t(now));
        for observer in ["ivy", "ed", "bo"] {
            for subject in ["ivy", "ed", "bo"] {
                let record = cafe.motives(observer, subject);
                assert_eq!(
                    record.is_some(),
                    observer == subject,
                    "{observer} of {subject}"
                );
            }
            let observation = cafe.observation(observer);
            let text = observation.to_string();
            assert!(!text.contains("next_band_change") && !text.contains("next_change"));
            let Some(instant) = cafe.next_change(observer) else {
                continue;
            };
            let record = cafe.motives(observer, observer).expect("a record");
            let mut values = Vec::new();
            numbers(&record, &mut values);
            assert!(
                !values.contains(&instant.seconds())
                    && !values.contains(&(instant.seconds() - t(0).seconds())),
                "{observer}'s record carries the band-change instant: {record}"
            );
            checked += 1;
        }
    }
    assert!(checked > 30);
}
