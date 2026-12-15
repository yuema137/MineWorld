//! `motivation` through the real binary (`pr-mt1-traits-social.md` §1.2, AC-MT1-1; I-MT1-1, I-MT1-2, I-MT1-8).
//!
//! `tests/worlds/motivation-pair`: Ivy and Ed (rule seats) in the café, Bo alone in the park, `motivation` with its
//! default catalog.
//!
//! ```text
//! control     mineworld run motivation-pair --days 2 --save A
//! continued   --days 1 --save C, then --days 2 --save C        C equals A byte for byte (restart)
//! removed     the same world without `motivation` (a copy)     its facts are A's minus the configured fact
//! ```
//!
//! In A, `motivation` states exactly one fact, its configured section at genesis; every Person's `motives`
//! component is in the save's snapshot. The values, the binding, the band-change instant and the LM's felt line
//! are pinned in-process (`systems/motivation/tests`, `cognition/lm-controller/tests/test_felt.py`).

mod headless;

use std::path::Path;

use headless::{Tables, fresh, mineworld, stderr};
use mineworld_contracts::EventEnvelope;
use mineworld_persistence::{WorldRevision, format};

const WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/motivation-pair");
const SEED: &str = "11";

fn run_to(world: &Path, days: u64, save: &Path) {
    let output = mineworld(&[
        "run",
        world.to_str().expect("a printable path"),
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

fn facts(tables: &Tables) -> Vec<EventEnvelope> {
    tables
        .facts
        .iter()
        .map(|(_, bytes)| format::decode(bytes, "fact").expect("a fact"))
        .collect()
}

/// `(instant, type, payload)` of every fact but motivation's configured one.
fn others(facts: &[EventEnvelope]) -> Vec<(i64, String, Vec<u8>)> {
    facts
        .iter()
        .filter(|fact| fact.event_type().as_str() != "motivation-interactions-configured")
        .map(|fact| {
            (
                fact.at().seconds(),
                fact.event_type().as_str().to_owned(),
                fact.payload().payload().to_vec(),
            )
        })
        .collect()
}

/// A copy of the world without `motivation` (and its configuration).
fn without_motivation(into: &Path) {
    for dir in ["places", "people"] {
        std::fs::create_dir_all(into.join(dir)).expect("writable");
        for entry in std::fs::read_dir(Path::new(WORLD).join(dir)).expect("listed") {
            let path = entry.expect("an entry").path();
            std::fs::copy(
                &path,
                into.join(dir).join(path.file_name().expect("a name")),
            )
            .expect("copied");
        }
    }
    let world = std::fs::read_to_string(Path::new(WORLD).join("world.yaml")).expect("readable");
    let world = world
        .replace("  - motivation\n\nconfigure:\n  - motivation\n", "\n")
        .replace("id: motivation-pair", "id: motivation-pair-without");
    assert!(!world.contains("- motivation"), "{world}");
    std::fs::write(into.join("world.yaml"), world).expect("written");
}

#[test]
fn the_pack_states_only_its_configuration_resumes_byte_for_byte_and_removes_cleanly() {
    let saves = fresh("motivation-pair");
    std::fs::create_dir_all(&saves).expect("writable");
    let world = Path::new(WORLD);

    let control = saves.join("a");
    run_to(world, 2, &control);
    let a = Tables::read(&control);
    let all = facts(&a);
    let own: Vec<&str> = all
        .iter()
        .map(|fact| fact.event_type().as_str())
        .filter(|kind| kind.starts_with("motivation"))
        .collect();
    assert_eq!(own, ["motivation-interactions-configured"], "I-MT1-2");
    let (revision, stored) = a.snapshots.last().expect("a snapshot");
    let snapshot =
        format::snapshot_json(stored, WorldRevision::from_raw(*revision)).expect("decompresses");
    let text = String::from_utf8_lossy(&snapshot);
    assert!(
        text.contains("\"motives\""),
        "every Person's balance is stored"
    );

    let continued = saves.join("c");
    run_to(world, 1, &continued);
    run_to(world, 2, &continued);
    let c = Tables::read(&continued);
    assert_eq!(
        c.facts, a.facts,
        "the continued run is the uninterrupted one"
    );
    assert_eq!(c.journal, a.journal);

    let bare = saves.join("motivation-pair-without");
    without_motivation(&bare);
    let removed = saves.join("r");
    run_to(&bare, 2, &removed);
    assert_eq!(
        others(&facts(&Tables::read(&removed))),
        others(&all),
        "I-MT1-1"
    );
}
