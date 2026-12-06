//! F-Ni-4 (`ARC-330` F-Ni-4 note) through the real binary: Market Town with every seat on `motivated`,
//! seed 7, where on day 16 at 05:00 Alice's way out of the apartments is blocked by a sleeper hemmed
//! in by sleepers. R2's make-room step lets the sleeper give way, so Alice's walk out reaches the café
//! before her 05:30 shift; and the world is the same after a SIGKILL and a restart while walks are in
//! progress.
//!
//! ```text
//! control    run … --days 16 --save A                 Alice enters the café between 05:00 and 05:30 on
//!                                                     day 16, and that morning two people give way at
//!                                                     one instant, the sleeper and a neighbour making
//!                                                     room (before the fix every stride of hers was
//!                                                     stopped short, and she entered at 06:26)
//! killed     run … --days 16 --save K   SIGKILL once the save's head reaches the control's revision of
//!                                       day 16 05:00, when Alice sets out (walks are in progress there)
//!            run … --days 16 --save K   a new process: resumed at the head on disk, its history = A's
//! ```
//!
//! What would make this pass without proving anything (`ARC-23`): the victim was never killed (its
//! status is a signal, it printed no summary, its head is short of the control's); nothing was in
//! progress (walks started and not ended are counted at the kill head, and the kill is retried at a
//! later revision of the same morning until it lands mid-walk); the event was never in the run (the
//! control holds a give-way of two people at one instant that morning, and Alice's arrival in time). Nothing here reads a
//! lateness count, so the test does not depend on the controllers' tuning.

mod headless;

use std::path::Path;
use std::process::{Command, Stdio};

use headless::{BINARY, Tables, fresh, mineworld, stderr, stdout};
use mineworld_contracts::EventEnvelope;
use mineworld_persistence::format;
use mineworld_test_support::process;

const TOWN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");
const MOTIVATED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../cognition/motivated/examples/social-cafe-all-motivated.yaml"
);
const SEED: &str = "7";
/// Day 16, 05:00 and 05:30, in world seconds (day 1 begins at 00:00 = second 0).
const DAY_16_0500: i64 = 15 * 86_400 + 5 * 3_600;
const DAY_16_0530: i64 = DAY_16_0500 + 30 * 60;
const DAYS: &str = "16";

fn arguments(save: &Path) -> Vec<String> {
    [
        "run",
        TOWN,
        "--headless",
        "--seed",
        SEED,
        "--days",
        DAYS,
        "--decisions",
        MOTIVATED,
        "--save",
        save.to_str().expect("a path"),
    ]
    .map(str::to_owned)
    .to_vec()
}

fn run(save: &Path) -> String {
    let arguments = arguments(save);
    let output = mineworld(&arguments.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(output.status.success(), "run failed: {}", stderr(&output));
    stdout(&output)
}

/// The newest revision in a save being written, live or sealed; 0 before the file exists.
fn head_on_disk(save: &Path) -> u64 {
    let file = mineworld_persistence::SqliteBackend::file(save);
    let Ok(connection) =
        rusqlite::Connection::open_with_flags(&file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
    else {
        return 0;
    };
    connection
        .query_row(
            "SELECT MAX(r) FROM (SELECT MAX(revision) AS r FROM journal \
             UNION ALL SELECT MAX(last_revision) FROM sealed)",
            [],
            |row| row.get::<_, Option<i64>>(0),
        )
        .ok()
        .flatten()
        .map_or(0, i64::unsigned_abs)
}

/// Starts the run and SIGKILLs it once its save's head has reached `revision`.
fn killed_at(save: &Path, revision: u64) {
    let mut child = Command::new(BINARY)
        .args(arguments(save))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the binary starts");
    while head_on_disk(save) < revision {
        assert!(
            child.try_wait().expect("waits").is_none(),
            "the victim finished before revision {revision}"
        );
        std::thread::sleep(std::time::Duration::from_micros(200));
    }
    let killed = process::kill(&mut child);
    assert!(
        killed.killed(),
        "killed by SIGKILL, not finished: {killed:?}"
    );
}

/// The first revision of `tables` whose input is at or after world second `at`.
fn revision_at(tables: &Tables, at: i64) -> u64 {
    tables
        .journal
        .iter()
        .find(|(_, bytes)| {
            let entry: mineworld_persistence::JournalEntry =
                format::decode(bytes, "journal entry").expect("a journal entry");
            entry.input.at().seconds() >= at
        })
        .map(|(revision, _)| *revision)
        .expect("the run reaches that instant")
}

/// Walks started and not yet ended in a save's history.
fn walks_in_progress(tables: &Tables) -> i64 {
    tables
        .facts
        .iter()
        .map(|(_, bytes)| {
            let fact: EventEnvelope = format::decode(bytes, "fact").expect("a fact");
            match fact.event_type().as_str() {
                "walk-started" => 1,
                "walk-ended" => -1,
                _ => 0,
            }
        })
        .sum()
}

#[test]
fn a_hemmed_in_sleeper_gives_way_and_the_world_survives_a_restart_mid_walk() {
    let a = fresh("give-way-restart-a");
    run(&a);
    let control = Tables::read(&a);
    let facts: Vec<EventEnvelope> = control
        .facts
        .iter()
        .map(|(_, bytes)| format::decode(bytes, "fact").expect("a fact"))
        .collect();
    let (alice, cafe) = (10, 2);
    let entered = facts
        .iter()
        .find(|fact| {
            fact.event_type().as_str() == "person-entered-place"
                && fact.subjects().iter().any(|who| who.raw() == alice)
                && fact
                    .place()
                    .is_some_and(|place| place.entity_id().raw() == cafe)
                && (DAY_16_0500..=DAY_16_0530).contains(&fact.at().seconds())
        })
        .map(|fact| fact.at().seconds());
    assert!(
        entered.is_some(),
        "Alice enters the café between 05:00 and 05:30 on day 16 (F-Ni-4)"
    );
    let made_room = facts
        .iter()
        .filter(|fact| {
            fact.event_type().as_str() == "gave-way"
                && (DAY_16_0500..=DAY_16_0530).contains(&fact.at().seconds())
        })
        .fold(
            std::collections::BTreeMap::<i64, usize>::new(),
            |mut at, fact| {
                *at.entry(fact.at().seconds()).or_default() += 1;
                at
            },
        );
    assert!(
        made_room.values().any(|people| *people >= 2),
        "two people gave way at one instant that morning: {made_room:?}"
    );
    println!("Alice entered the café at {entered:?}; gave-way per instant: {made_room:?}");
    let head = control.journal.len();

    // Day 16, 05:00, then every 30 s for ten minutes: the first kill that lands with a walk in
    // progress is the restart.
    let mut tries = (0..20).map(|step| revision_at(&control, DAY_16_0500 + 30 * step));
    let k = loop {
        let target = tries
            .next()
            .expect("a kill landed mid-walk within ten minutes");
        let save = fresh(&format!("give-way-restart-killed-{target}"));
        killed_at(&save, target);
        let at_kill = Tables::read(&save);
        assert!(
            at_kill.journal.len() < head,
            "killed short of the end ({} of {head})",
            at_kill.journal.len()
        );
        let walking = walks_in_progress(&at_kill);
        println!(
            "aimed at revision {target}; killed at {} with {walking} walks in progress",
            at_kill.journal.len()
        );
        if walking > 0 {
            break save;
        }
    };
    let survivor = run(&k);
    assert!(
        survivor
            .lines()
            .next()
            .is_some_and(|header| header.contains("resumed")),
        "a resume: {survivor}"
    );
    Tables::read(&k).assert_same_history(&control, "killed mid-walk and run again");
}
