//! Going to bed by the sleepiness a body discloses, through the real binary, in a world that is none of the bundled
//! ones (`pr-ready-for-bed.md` AC-RB-5, AC-RB-6, AC-RB-10; `ARC-425`). `tests/worlds/lantern-quay` says who is who.
//!
//! ```text
//! default     every seat `rule`, then every seat `motivated`: bed in the first evening; Rune sleeps after his shift
//! other       a level of 5.0 and a usual sleep of 420 minutes: the two with free days go to bed earlier, for 420 minutes
//! said        a setting this world does not read is named once at start, and nothing is said otherwise
//! ```

mod headless;

use std::collections::BTreeMap;
use std::path::Path;

use headless::{Tables, fresh, mineworld, stderr, stdout};
use mineworld_contracts::EventEnvelope;
use mineworld_persistence::format;
use mineworld_test_support::Scratch;
use serde_json::Value;

const WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/lantern-quay");
const DAY: i64 = 86_400;
const HOUR: i64 = 3_600;
/// `run`'s default pace: a person can be later than their body by one consult.
const PACE: i64 = 900;

/// One sleep: when it began, and the minutes to its alarm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Slept {
    at: i64,
    minutes: i64,
}

fn decisions(scratch: &Scratch, name: &str, text: &str) -> String {
    std::fs::create_dir_all(&**scratch).expect("writable");
    let file = scratch.join(name);
    std::fs::write(&file, text).expect("writable");
    file.to_str().expect("a printable path").to_owned()
}

/// What `run` prints for `days` days under `decisions`.
fn run(days: u64, decisions: &str, save: &Path) -> String {
    let output = mineworld(&[
        "run",
        WORLD,
        "--headless",
        "--seed",
        "11",
        "--days",
        &days.to_string(),
        "--decisions",
        decisions,
        "--save",
        save.to_str().expect("a printable path"),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    stdout(&output)
}

/// Every sleep of the save, by person.
fn sleeps(save: &Path) -> BTreeMap<String, Vec<Slept>> {
    let loaded = mineworld_worldpack::WorldPack::read(WORLD)
        .expect("the world reads")
        .load(mineworld_contracts::WorldTime::EPOCH)
        .expect("it loads");
    let mut all: BTreeMap<String, Vec<Slept>> = BTreeMap::new();
    for (_, bytes) in &Tables::read(save).facts {
        let fact: EventEnvelope = format::decode(bytes, "fact").expect("a fact");
        if fact.event_type().as_str() != "alarm-set" {
            continue;
        }
        let payload: Value = serde_json::from_slice(fact.payload().payload()).expect("JSON");
        let name = loaded
            .ids()
            .iter()
            .find(|(_, id)| fact.subjects().contains(id) || fact.participants().contains(id))
            .map(|(key, _)| key.as_str().to_owned())
            .expect("a person of the world");
        let at = fact.at().seconds();
        let alarm = payload["alarm"].as_i64().expect("an instant");
        all.entry(name).or_default().push(Slept {
            at,
            minutes: (alarm - at) / 60,
        });
    }
    all
}

/// `name`'s first sleep.
fn first(all: &BTreeMap<String, Vec<Slept>>, name: &str) -> Slept {
    *all.get(name)
        .and_then(|slept| slept.first())
        .unwrap_or_else(|| panic!("{name} never slept: {all:?}"))
}

#[test]
fn a_town_of_its_own_goes_to_bed_by_its_bodies_and_by_the_values_its_list_states() {
    let scratch = fresh("lantern-quay");
    for model in ["rule", "motivated"] {
        // `rule` ends a sleep with the night unless it is told otherwise; here the usual length decides for both.
        let block = |more: &str| {
            let body = match model {
                "rule" => format!("needs: {{ sleep_until: rested, {more} }}"),
                _ => more.to_owned(),
            };
            format!("default: {model}\nmodels:\n  {model}: {{ parameters: {{ {body} }} }}\n")
        };
        let plain = decisions(&scratch, &format!("{model}.yaml"), &block(""));
        let other = decisions(
            &scratch,
            &format!("{model}-other.yaml"),
            &block("usual_sleep_minutes: 420, ready_for_bed: { from_kss_tenths: 50 }"),
        );
        let (a, b) = (scratch.join(model), scratch.join(format!("{model}-b")));
        let said = run(6, &plain, &a);
        assert!(!said.contains("not read"), "{model}: {said}");
        let said = run(1, &other, &b);
        assert!(!said.contains("not read"), "{model}: {said}");
        let (by_default, by_list) = (sleeps(&a), sleeps(&b));
        for name in ["ilse", "pavel"] {
            let (usual, early) = (first(&by_default, name), first(&by_list, name));
            assert!(
                (22 * HOUR..24 * HOUR).contains(&usual.at),
                "{model} {name}: bed in the first evening, {usual:?}"
            );
            assert_eq!(usual.minutes, 480, "{model} {name}");
            // The settled KSS of somebody up since the morning takes about 55 minutes from 5.0 to 5.6.
            let earlier = usual.at - early.at;
            assert!(
                (55 * 60 - 2 * PACE..=55 * 60 + 2 * PACE).contains(&earlier),
                "{model} {name}: {earlier} s earlier, {usual:?} against {early:?}"
            );
            assert_eq!(
                early.minutes, 420,
                "{model} {name}: the length its list states"
            );
        }
        // AC-RB-5: in bed before 08:00 after every night at work, for a usual sleep and no longer.
        let mornings: Vec<Slept> = by_default["rune"]
            .iter()
            .copied()
            .filter(|slept| slept.at > DAY)
            .collect();
        // The world begins at 07:00, so its six days hold the mornings after six nights.
        let days: Vec<i64> = mornings.iter().map(|slept| slept.at / DAY).collect();
        assert_eq!(
            days,
            [1, 2, 3, 4, 5, 6],
            "{model}: one sleep a day, {mornings:?}"
        );
        for slept in mornings {
            assert!(
                (6 * HOUR..8 * HOUR).contains(&(slept.at % DAY)) && slept.minutes <= 480,
                "{model}: {slept:?}"
            );
        }
    }
}

#[test]
fn a_setting_this_world_does_not_read_is_named_once_at_start() {
    let scratch = fresh("lantern-quay-unread");
    let unread = |text: &str, name: &str| -> Vec<String> {
        let list = decisions(&scratch, &format!("{name}.yaml"), text);
        run(1, &list, &scratch.join(name))
            .lines()
            .filter(|line| line.contains("not read in this world"))
            .map(str::to_owned)
            .collect()
    };
    let said = unread(
        "models:\n  rule: { parameters: { needs: { tired_from: 435, exhausted_from: 900 } } }\n",
        "rule",
    );
    assert_eq!(said.len(), 1, "one line for three seats: {said:?}");
    assert!(
        said[0].contains("rule: tired_from, exhausted_from") && said[0].contains("'three-process'"),
        "{said:?}"
    );
    let said = unread(
        "default: motivated\nmodels:\n  motivated: { parameters: { curve: { sleep_from: [[0, 500], [1439, 500]] } } }\n",
        "motivated",
    );
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("motivated: curve sleep_from"), "{said:?}");
}
