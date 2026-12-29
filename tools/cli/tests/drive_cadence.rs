//! `drive` through the real binary on `cognition/drive/tests/worlds/pair-town` (`pr-mt2-drive-occasions.md` T-1,
//! T-2, T-12, T-20; AC-MT2-1, AC-MT2-2). Stops at other instants, and what a seat sees and asks, are
//! `tools/cli/src/run/drive_tests.rs`.
//!
//! ```text
//! cadence   three days, seeds 1 and 2, lattice off and every 60, 300 and 900 s: the stored facts are byte for
//!           byte the same (I-MT2-4). The journal of requests is not compared: it is not claimed equal
//! swells    the same where hunger comes back at a person's own meal times and falls between them (`ARC-401`, T-7)
//! refused   no request a `drive` seat makes is refused (I-MT2-5)
//! lives     each of the three eats at the café while it is open, never enters it closed, and sleeps at home
//! resume    a run stopped at each midnight and resumed states the facts of the run that was not
//! fallback  `drive` in the place of an out-of-process model that is not there: the same facts, the same occasions
//! report    each seat's line names its model and lattice and counts its occasions by kind; no instant. The `walks`
//!           line is printed only where a seat is asked at every change
//! ```

mod headless;
mod social;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use headless::{Tables, fresh, mineworld, stderr, stdout};
use mineworld_contracts::EventEnvelope;
use serde_json::Value;

const PAIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../cognition/drive/tests/worlds/pair-town"
);
const ENTITIES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../entities");
const HOUR: i64 = 3_600;
const DAY: i64 = 24 * HOUR;

/// `run` to day `days`, with `extra` flags; what it printed.
fn run(seed: &str, days: &str, save: &Path, extra: &[&str]) -> String {
    run_in(PAIR, seed, days, save, extra)
}

fn run_in(world: &str, seed: &str, days: &str, save: &Path, extra: &[&str]) -> String {
    let save = save.to_str().expect("a printable path");
    let mut arguments = vec![
        "run",
        world,
        "--packs",
        ENTITIES,
        "--headless",
        "--seed",
        seed,
        "--days",
        days,
        "--save",
        save,
    ];
    arguments.extend(extra);
    let output = mineworld(&arguments);
    assert!(output.status.success(), "{extra:?}: {}", stderr(&output));
    stdout(&output)
}

fn payload(fact: &EventEnvelope) -> Value {
    serde_json::from_slice(fact.payload().payload()).unwrap_or(Value::Null)
}

/// The first difference between two histories, by name and instant.
fn same_facts(what: &str, one: &Tables, other: &Tables) {
    let (left, right) = (social::facts_of(one), social::facts_of(other));
    for (a, b) in left.iter().zip(&right) {
        assert_eq!(
            (a.at().seconds(), a.event_type().as_str(), payload(a)),
            (b.at().seconds(), b.event_type().as_str(), payload(b)),
            "{what}: the first difference"
        );
    }
    assert_eq!(left.len(), right.len(), "{what}: how many facts");
    assert_eq!(one.facts, other.facts, "{what}: the stored bytes");
}

fn refusals(printed: &str) -> Vec<&str> {
    printed
        .lines()
        .filter(|line| line.starts_with("requests") && line.contains("rejected"))
        .collect()
}

#[test]
fn how_often_a_drive_seat_is_asked_changes_no_fact() {
    for seed in ["1", "2"] {
        let off = fresh(&format!("drive-off-{seed}"));
        let printed = run(seed, "3", &off, &["--lattice", "off"]);
        assert_eq!(refusals(&printed), Vec::<&str>::new(), "{printed}");
        let reference = Tables::read(&off);
        eprintln!("seed {seed}: {} facts\n{printed}", reference.facts.len());
        for pace in ["60", "300", "900"] {
            let save = fresh(&format!("drive-{pace}-{seed}"));
            let printed = run(seed, "3", &save, &["--lattice", "on", "--pace", pace]);
            assert_eq!(refusals(&printed), Vec::<&str>::new(), "{printed}");
            same_facts(
                &format!("seed {seed}, every {pace} s"),
                &reference,
                &Tables::read(&save),
            );
        }
        lives(&social::facts_of(&reference));
    }
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");
    for entry in std::fs::read_dir(from).expect("reads") {
        let entry = entry.expect("an entry");
        if entry.path().is_dir() {
            copy(&entry.path(), &to.join(entry.file_name()));
        } else {
            std::fs::copy(entry.path(), to.join(entry.file_name())).expect("copied");
        }
    }
}

/// `ARC-401` T-7: with `hunger_feeling: meal-swells` a food urge falls as well as rises with time alone, and still how
/// often a seat is asked changes no fact. The largest ebb the words allow, and habits quick to form. The feeling
/// does change the lives: these are not the facts of the town that feels its level.
#[test]
fn how_often_a_drive_seat_is_asked_changes_no_fact_when_hunger_comes_and_goes() {
    let scratch = fresh("drive-swells");
    let town = scratch.join("pair-town");
    copy(Path::new(PAIR), &town);
    let needs = town.join("configure/needs.yaml");
    let text = std::fs::read_to_string(&needs).expect("reads");
    let daily = "    energy_kcal_per_day: 2000\n";
    assert_eq!(text.matches(daily).count(), 1);
    let swells = "    hunger_feeling: meal-swells\n    hunger_ebb_permille: 400\n    meal_learning_permille: 500\n";
    std::fs::write(&needs, text.replace(daily, &format!("{daily}{swells}"))).expect("writes");
    let town = town.to_str().expect("a printable path");
    let off = fresh("drive-swells-off");
    let printed = run_in(town, "1", "3", &off, &["--lattice", "off"]);
    assert_eq!(refusals(&printed), Vec::<&str>::new(), "{printed}");
    let reference = Tables::read(&off);
    for pace in ["60", "300", "900"] {
        let save = fresh(&format!("drive-swells-{pace}"));
        run_in(town, "1", "3", &save, &["--lattice", "on", "--pace", pace]);
        same_facts(
            &format!("swells, every {pace} s"),
            &reference,
            &Tables::read(&save),
        );
    }
    lives(&social::facts_of(&reference));
    let level = fresh("drive-swells-level");
    run("1", "3", &level, &["--lattice", "off"]);
    let sold = |tables: &Tables| -> Vec<i64> {
        social::facts_of(tables)
            .iter()
            .filter(|fact| fact.event_type().as_str() == "sold")
            .map(|fact| fact.at().seconds())
            .collect()
    };
    assert_ne!(sold(&reference), sold(&Tables::read(&level)));
}

/// Eating, sleeping and gathering happen, where and when they should.
fn lives(facts: &[EventEnvelope]) {
    let of = |kind: &'static str| {
        facts
            .iter()
            .filter(move |fact| fact.event_type().as_str() == kind)
    };
    let who = |fact: &EventEnvelope, field: &str| payload(fact)[field].to_string();
    let people = |kind: &'static str, field: &'static str| -> BTreeSet<String> {
        of(kind).map(|fact| who(fact, field)).collect()
    };
    assert_eq!(people("fell-asleep", "person").len(), 3, "everybody sleeps");
    assert_eq!(people("sold", "buyer").len(), 3, "everybody buys food");
    assert!(
        of("group-activity-started").next().is_some(),
        "people gather"
    );
    let open = |at: i64| (7 * HOUR..20 * HOUR).contains(&at.rem_euclid(DAY));
    let cafe = of("shop-opened").map(|fact| who(fact, "place")).next();
    let closed_entries: Vec<i64> = of("person-entered-place")
        .filter(|fact| Some(who(fact, "place")) == cafe && !open(fact.at().seconds()))
        .map(|fact| fact.at().seconds())
        .collect();
    assert_eq!(
        closed_entries,
        Vec::<i64>::new(),
        "nobody enters the closed café"
    );
    let slept_in: BTreeMap<String, String> = of("fell-asleep")
        .map(|fact| (who(fact, "person"), who(fact, "place")))
        .collect();
    assert_eq!(
        slept_in.values().collect::<BTreeSet<_>>().len(),
        3,
        "each at their own home: {slept_in:?}"
    );
}

#[test]
fn a_run_stopped_and_resumed_states_the_same_facts() {
    let whole = fresh("drive-whole");
    run("1", "3", &whole, &["--lattice", "off"]);
    let whole = Tables::read(&whole);
    let parts = fresh("drive-parts");
    for day in ["1", "2", "3"] {
        run("1", day, &parts, &["--lattice", "off"]);
    }
    same_facts("stopped each midnight", &whole, &Tables::read(&parts));
}

/// `ARC-407` with `ARC-398`: a fallback is wrapped, so that it leaves the person's own will alone. The wrapper is asked
/// when the model itself would be, so in a town with nothing to vote on the two lives are one.
#[test]
fn drive_as_a_fallback_is_asked_when_drive_itself_would_be() {
    let own = fresh("drive-own");
    let direct = run("1", "2", &own, &[]);
    let lists = fresh("drive-fallback-list");
    std::fs::create_dir_all(&lists).expect("made");
    let list = lists.join("decisions.yaml");
    std::fs::write(
        &list,
        "models:\n  drive: {}\n  lm: { fallback: drive }\ndefault: lm\n",
    )
    .expect("writes");
    let fallback = fresh("drive-fallback");
    let list = list.to_str().expect("a printable path");
    let replaced = run("1", "2", &fallback, &["--decisions", list]);
    same_facts(
        "as a fallback",
        &Tables::read(&own),
        &Tables::read(&fallback),
    );
    let asked = |printed: &str| -> Vec<String> {
        let lines = headless::lines(printed, "occasions");
        lines.iter().map(|line| (*line).to_owned()).collect()
    };
    assert_eq!(asked(&direct).len(), 3, "{direct}");
    assert!(asked(&direct)[0].contains("lattice off"), "{direct}");
    assert_eq!(asked(&direct), asked(&replaced));
}

/// The `walks` line is for seats that are asked at every change (#962). A run on the rule controller alone prints none, so
/// its summary, which the parity baselines hold, is what it was.
#[test]
fn a_run_on_the_rule_controller_alone_reports_no_walks() {
    let lists = fresh("drive-rule-list");
    std::fs::create_dir_all(&lists).expect("made");
    let list = lists.join("decisions.yaml");
    std::fs::write(&list, "default: rule\n").expect("writes");
    let list = list.to_str().expect("a printable path");
    let printed = run("1", "1", &fresh("drive-rule"), &["--decisions", list]);
    let lines = headless::lines(&printed, "occasions");
    assert_eq!(lines.len(), 3, "{printed}");
    for line in lines {
        assert!(line.contains(": rule lattice every "), "{line}");
    }
    assert!(
        printed.contains("requests   walk-to accepted "),
        "{printed}"
    );
    let walks = headless::lines(&printed, "walks");
    assert!(walks.is_empty(), "{walks:?}");
}

/// T-20: what the report says of each seat is its model, its lattice and counts, in fixed words, so there is no
/// place in it for an instant the channel named.
#[test]
fn the_report_names_what_drives_each_seat_and_counts_its_occasions() {
    let kinds = [
        "lattice", "told", "changed", "first", "act-due", "deferred", "refused",
    ];
    for (flags, lattice) in [
        (vec!["--lattice", "off"], "off"),
        (vec!["--lattice", "on", "--pace", "300"], "every 300 s"),
    ] {
        let printed = run("1", "1", &fresh("drive-report"), &flags);
        let lines = headless::lines(&printed, "occasions");
        assert_eq!(lines.len(), 3, "{printed}");
        let walks = headless::lines(&printed, "walks");
        let [walks] = walks.as_slice() else {
            panic!("{printed}")
        };
        let rates: Vec<f64> = walks
            .strip_prefix("walks      a day, the most first: ")
            .unwrap_or_else(|| panic!("{walks}"))
            .split(", ")
            .map(|each| {
                each.split(' ')
                    .nth(1)
                    .expect("a rate")
                    .parse()
                    .expect("a number")
            })
            .collect();
        assert_eq!(rates.len(), 3, "{walks}");
        assert!(rates.is_sorted_by(|a, b| a >= b), "{walks}");
        // The run is one day long, so the rates add up to the requests.
        let made: f64 = headless::lines(&printed, "requests")
            .iter()
            .filter_map(|line| line.strip_prefix("requests   walk-to accepted "))
            .map(|count| count.parse::<f64>().expect("a count"))
            .sum();
        assert!(
            made > 0.0 && (rates.iter().sum::<f64>() - made).abs() < 0.01,
            "{walks}: {made}"
        );
        for (line, seat) in lines.iter().zip(["bo", "ed", "ivy"]) {
            let counts = line
                .strip_prefix(&format!("occasions  {seat}: drive lattice {lattice}: "))
                .unwrap_or_else(|| panic!("{seat}, {lattice}: {line}"));
            let words: Vec<&str> = counts.split(' ').collect();
            let named: Vec<&str> = words.iter().step_by(2).copied().collect();
            assert_eq!(named, kinds, "{line}");
            let of = |kind: &str| -> u64 {
                let at = named.iter().position(|it| *it == kind).expect("named");
                words[2 * at + 1].parse().expect("a count")
            };
            assert_eq!(of("lattice") > 0, lattice != "off", "{line}");
            assert_eq!(of("first"), 1, "{line}");
            assert!(of("told") > 0 && of("changed") > 0, "{line}");
            let day = u64::try_from(DAY).expect("fits");
            assert!(kinds.iter().all(|kind| of(kind) < day), "{line}");
        }
    }
}
