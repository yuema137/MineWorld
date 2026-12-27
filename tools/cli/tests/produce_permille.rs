//! G20-A2 acceptance (`pr-g20-a2-produce-permille.md` §3; `ARC-386`): `employment`'s `produce_permille` leaves every
//! world that does not set it as it was — section bytes, earlier saves — and halves output while a Provision is in
//! force, replayably.

mod headless;
mod social;
mod variants;

use std::path::Path;

use mineworld_contracts::{EventEnvelope, WorldTime};

use headless::{Tables, fresh, mineworld};

const COMMUTE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/commute-town");

const GOVERNANCE: &str = "provisions:
  lateness-fines:
    title: Fines for lateness
    electorate: { tag: resident }
    quorum: 3
    pass_permille: 501
    voting_minutes: 900
ballots:
  - { provision: lateness-fines, change: enact, day: 0, at: \"18:00\" }
";

const EMPLOYMENT: &str = "parameters:
  - { deduction_enabled: false }
  - { while: lateness-fines, deduction_enabled: true, per_late_minute: 5, cap_per_shift: 300 }
";

/// The `employment-interactions-configured` payload among `facts`.
fn configured(facts: &[EventEnvelope]) -> Vec<u8> {
    facts
        .iter()
        .find(|fact| fact.event_type().as_str() == "employment-interactions-configured")
        .map(|fact| fact.payload().payload().to_vec())
        .expect("employment is configured")
}

/// What this build seeds at genesis for the World Pack at `path`.
fn seeded(path: &Path) -> Vec<u8> {
    let loaded = mineworld_worldpack::WorldPack::read(path)
        .expect("reads")
        .load(WorldTime::from_seconds(7 * 3_600))
        .expect("loads");
    configured(loaded.genesis())
}

/// The payload the last build without `produce_permille` seeded, as it wrote it (`fixtures/pre-a2-employment/SOURCE.md`).
fn earlier(world: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/pre-a2-employment")
        .join(format!("{world}.json"));
    std::fs::read(path).expect("committed")
}

/// §3.1: the configured payload of Commute Town and of the `governed()` variant is byte-identical to the base
/// build's, with no `produce_permille` in it.
#[test]
fn a_world_that_does_not_set_it_seeds_the_base_builds_bytes() {
    let commute = seeded(Path::new(COMMUTE));
    assert_eq!(commute, earlier("commute-town"));
    let governed = variants::governed(GOVERNANCE, EMPLOYMENT, ["governance", "employment"]);
    let variant = seeded(&governed.path);
    assert_eq!(variant, earlier("governed"));
    for payload in [&commute, &variant] {
        assert!(!String::from_utf8_lossy(payload).contains("produce_permille"));
    }
}

/// §3.1: a save that holds the base build's configured bytes resumes and replays under this build. The world has only
/// what `employment` needs. The save is written by this build and its bytes are compared, so a new version of another
/// pack cannot make it stale.
#[test]
fn a_save_that_holds_the_earlier_bytes_resumes_and_replays() {
    let world = variants::working_day();
    let save = fresh("a2-earlier-bytes");
    let path = save.to_str().expect("a path");
    // `--days` counts from the world's beginning, not from where the save stands.
    let lived = |what: &str, days: &str| {
        let ran = mineworld(&[
            "run",
            world.path(),
            "--headless",
            "--seed",
            "1",
            "--days",
            days,
            "--save",
            path,
        ]);
        assert!(ran.status.success(), "{what}: {}", headless::stderr(&ran));
        social::facts_of(&Tables::read(&save))
    };
    let first = lived("begins", "1");
    assert_eq!(configured(&first), earlier("commute-town"));
    let second = lived("resumes", "2");
    assert!(second.len() > first.len(), "the second day is lived");
    let replayed = mineworld(&["replay", world.path(), "--save", path]);
    assert!(
        replayed.status.success(),
        "replays: {}",
        headless::stderr(&replayed)
    );
}

/// One arm of §3.3: the governed Market Town with `{ while: lateness-fines, produce_permille: 500 }`, the
/// provision enacted by the schedule at day 1, 07:00 or never; three days, replayed. Returns each `items-produced`
/// as (instant, count) and the instant the employer applied the provision, if it did.
fn arm(name: &str, scheduled: &str) -> (Vec<(i64, u64)>, Option<i64>) {
    let governance = GOVERNANCE.replace(
        "ballots:\n  - { provision: lateness-fines, change: enact, day: 0, at: \"18:00\" }\n",
        scheduled,
    );
    let employment = "parameters:\n  - { while: lateness-fines, produce_permille: 500 }\n";
    let world = variants::governed(&governance, employment, ["governance", "employment"]);
    let save = fresh(name);
    let path = save.to_str().expect("a path").to_owned();
    let ran = mineworld(&[
        "run",
        world.path(),
        "--headless",
        "--seed",
        "1",
        "--days",
        "3",
        "--save",
        &path,
    ]);
    assert!(ran.status.success(), "{}", headless::stderr(&ran));
    let replayed = mineworld(&["replay", world.path(), "--save", &path]);
    assert!(
        replayed.status.success(),
        "replays: {}",
        headless::stderr(&replayed)
    );
    let facts = social::facts_of(&Tables::read(&save));
    let applied = facts
        .iter()
        .find(|fact| fact.event_type().as_str() == "provision-applied")
        .map(|fact| fact.at().seconds());
    let produced = facts
        .iter()
        .filter(|fact| fact.event_type().as_str() == "items-produced")
        .map(|fact| {
            let value: serde_json::Value =
                serde_json::from_slice(fact.payload().payload()).expect("JSON");
            (
                fact.at().seconds(),
                value["count"].as_u64().expect("a count"),
            )
        })
        .collect();
    (produced, applied)
}

/// §3.3 and §3.5: enacted at day 1, 07:00 by the schedule, every shift ending after it yields half (rounded down;
/// a line scaled to nothing is not stated) of what the same shift yields in the arm that never enacts it, and
/// every shift before it yields the same. Both saves replay.
#[test]
fn output_halves_from_the_enactment_on_and_the_saves_replay() {
    let (on, applied) = arm(
        "a2-on",
        "scheduled:\n  - { provision: lateness-fines, change: enact, day: 1, at: \"07:00\" }\n",
    );
    let (off, never) = arm("a2-off", "");
    let applied = applied.expect("applied at the scheduled instant");
    assert_eq!((applied, never), (86_400 + 7 * 3_600, None));
    let split = |lines: &[(i64, u64)], after: bool| -> Vec<(i64, u64)> {
        lines
            .iter()
            .copied()
            .filter(|(at, _)| (*at > applied) == after)
            .collect()
    };
    assert_eq!(split(&on, false), split(&off, false), "unchanged before");
    let halved: Vec<(i64, u64)> = split(&off, true)
        .into_iter()
        .map(|(at, count)| (at, count / 2))
        .filter(|(_, count)| *count > 0)
        .collect();
    assert!(!halved.is_empty(), "production goes on");
    assert_eq!(
        split(&on, true),
        halved,
        "halved, rounded down, from the enactment on"
    );
}
