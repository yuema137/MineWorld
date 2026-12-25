//! Overcome by sleep through the real binary (`pr-ps1-sleep-pressure.md` §1.2, T-8; AC-PS1-3).
//!
//! `tests/worlds/overcome-town` (its `world.yaml`): `needs` with `tiredness_model: three-process` and
//! `overcome_from_kss_tenths: 95`; Ann, no seat, stands in the park from 07:00 on day 0 and never asks to
//! sleep.
//!
//! ```text
//! control     mineworld run overcome-town --days 3 --save A        uninterrupted
//! again       the same command, --save B                          A and B byte for byte (two runs)
//! continued   --days 2 --save C (stops while Ann is overcome-asleep), then --days 3 --save C
//! killed      --days 3 --save K, SIGKILL once day 2 is printed, then the same command again
//! ```
//!
//! In A: exactly one `overcome-by-sleep` for Ann, at FIPS's minute ± 3 (02:18 on the second night,
//! `crossings-after-day-8-wake.csv`), to her alone; the `fell-asleep` it causes is `how: overcome` in
//! the park; her `woke` is the alarm, at the `alarm-set` instant. C and K equal A byte for byte.
//!
//! T-8b (an own act wakes the sleeper; overcome again after the refractory) is pinned in-process by
//! `systems/consumption/tests/needs_overcome.rs`: no hosted controller of `run` acts while asleep (the rule
//! controller takes no stride asleep, `ARC-286`), so the binary cannot produce that path (§6 F-PS1-11).

mod headless;

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

use headless::{BINARY, Tables, fresh, mineworld, stderr};
use mineworld_contracts::{EventEnvelope, WorldTime};
use mineworld_persistence::format;
use mineworld_test_support::process;
use serde_json::Value;

const WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/overcome-town");
const SEED: &str = "7";
/// The world begins at 07:00 on day 0.
const GENESIS: i64 = 7 * 3_600;

fn run_to(days: u64, save: &Path) {
    let output = mineworld(&[
        "run",
        WORLD,
        "--headless",
        "--seed",
        SEED,
        "--days",
        &days.to_string(),
        "--save",
        save.to_str().expect("a printable path"),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
}

/// Every fact of a save, decoded.
fn facts(tables: &Tables) -> Vec<EventEnvelope> {
    tables
        .facts
        .iter()
        .map(|(_, bytes)| format::decode(bytes, "fact").expect("a fact"))
        .collect()
}

fn payload(fact: &EventEnvelope) -> Value {
    serde_json::from_slice(fact.payload().payload()).expect("JSON")
}

fn of<'a>(facts: &'a [EventEnvelope], kind: &str) -> Vec<&'a EventEnvelope> {
    facts
        .iter()
        .filter(|fact| fact.event_type().as_str() == kind)
        .collect()
}

/// A person's entity, as the loader numbers them.
fn person_id(name: &str) -> mineworld_contracts::EntityId {
    let loaded = mineworld_worldpack::WorldPack::read(WORLD)
        .expect("the world reads")
        .load(WorldTime::EPOCH)
        .expect("it loads");
    loaded
        .ids()
        .iter()
        .find(|(key, _)| key.as_str() == name)
        .map(|(_, id)| *id)
        .expect("a person of the world")
}

fn fips_minute() -> i64 {
    include_str!("../../../systems/needs/tests/fixtures/tpm-fips/crossings-after-day-8-wake.csv")
        .lines()
        .find_map(|line| line.strip_prefix("95,"))
        .expect("the 95 row")
        .parse()
        .expect("a minute")
}

#[test]
fn ann_is_overcome_on_the_second_night_and_the_world_resumes_byte_for_byte() {
    let saves = fresh("overcome-town");
    std::fs::create_dir_all(&saves).expect("writable");
    let control = saves.join("a");
    run_to(3, &control);
    let a = Tables::read(&control);
    let all = facts(&a);
    let ann = person_id("ann");
    let named = |fact: &&EventEnvelope| fact.subjects().contains(&ann);

    let overcome: Vec<_> = of(&all, "overcome-by-sleep")
        .into_iter()
        .filter(named)
        .collect();
    assert_eq!(overcome.len(), 1, "one overcome for Ann in three days");
    let at = overcome[0].at().seconds();
    let expected = GENESIS + fips_minute() * 60;
    assert!(
        (at - expected).abs() <= 3 * 60,
        "overcome at {at}, FIPS {expected} (± 3 min)"
    );
    assert!(
        matches!(overcome[0].visibility(), mineworld_contracts::Visibility::Entities(who) if who.len() == 1 && who.contains(&ann)),
        "to Ann alone"
    );
    assert!(payload(overcome[0])["kss_tenths"].as_i64().expect("tenths") >= 95);

    let fell: Vec<_> = of(&all, "fell-asleep").into_iter().filter(named).collect();
    assert_eq!(fell.len(), 1, "Ann never chose to sleep");
    assert_eq!(fell[0].at().seconds(), at);
    let fell_payload = payload(fell[0]);
    assert_eq!(fell_payload["how"], "overcome", "{fell_payload}");
    let alarm = of(&all, "alarm-set")
        .into_iter()
        .find(|fact| named(fact))
        .map(|fact| payload(fact)["alarm"].as_i64().expect("an instant"))
        .expect("the alarm");
    let woke: Vec<_> = of(&all, "woke").into_iter().filter(named).collect();
    assert_eq!(woke.len(), 1, "the alarm wakes her, nothing else");
    assert_eq!(payload(woke[0])["reason"], "alarm");
    assert_eq!(woke[0].at().seconds(), alarm);

    // Carol's routine leaves home at 06:00: the waking her genesis tiredness implies is 06:00 on day 0,
    // not genesis (`systems/needs/src/waking.rs`); Ann has no routine, so hers is genesis.
    assert_eq!(payload(overcome[0])["awake_since"], GENESIS, "Ann");
    let carol = person_id("carol");
    let carols: Vec<_> = of(&all, "overcome-by-sleep")
        .into_iter()
        .filter(|fact| fact.subjects().contains(&carol))
        .collect();
    assert_eq!(carols.len(), 1, "Carol, no seat, is overcome too");
    assert_eq!(
        payload(carols[0])["awake_since"],
        6 * 3_600,
        "Carol's routine waking"
    );

    // Two runs of the same command: the same world.
    let again = saves.join("b");
    run_to(3, &again);
    Tables::read(&again).assert_same_history(&a, "a second run");

    // Continued: the first run stops on day 2 while Ann is still asleep in the park.
    let continued = saves.join("c");
    run_to(2, &continued);
    let stopped = Tables::read(&continued);
    let head = stopped.head_instant();
    assert!(
        at < head && head < alarm,
        "stopped mid-sleep: {at} < {head} < {alarm}"
    );
    run_to(3, &continued);
    Tables::read(&continued).assert_same_history(&a, "continued mid-sleep");

    // Killed: SIGKILL once day 2 is printed, then the same command again.
    let killed = saves.join("k");
    let mut child = Command::new(BINARY)
        .args([
            "run",
            WORLD,
            "--headless",
            "--seed",
            SEED,
            "--days",
            "3",
            "--save",
            killed.to_str().expect("a printable path"),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the binary starts");
    let reader = BufReader::new(child.stdout.take().expect("piped"));
    for line in reader.lines() {
        if line.expect("utf-8").starts_with("day 2 ") {
            break;
        }
    }
    let outcome = process::kill(&mut child);
    if outcome.killed() {
        run_to(3, &killed);
        Tables::read(&killed).assert_same_history(&a, "killed and resumed");
    } else {
        eprintln!("the run finished before the kill landed: {outcome:?}");
        Tables::read(&killed).assert_same_history(&a, "uninterrupted");
    }
}
