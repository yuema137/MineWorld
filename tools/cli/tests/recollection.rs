//! `recollection` through the real binary (`person-memory.md` §5.1, T-3 and T-8), and `mineworld recollection`.
//!
//! `tests/worlds/motivation-pair` with a ballot nobody votes on: it opens at 09:00 and closes at 10:00 of
//! day 1, and everybody hears how it ended.
//!
//! ```text
//! control     mineworld run --days 2 --save A
//! continued   --days 1 --save C, then --days 2 --save C        C equals A byte for byte (restart)
//! without     the same world without `recollection`            its facts are A's minus the configured fact
//! asked       mineworld recollection A --at …                  before 10:00 nothing, after it the result
//! ```
//!
//! Who perceives, forgetting and the bounds are pinned in-process (`systems/recollection/tests`).

mod headless;

use std::path::{Path, PathBuf};

use headless::{Tables, fresh, mineworld, stderr};
use mineworld_contracts::EventEnvelope;
use mineworld_persistence::format;
use serde_json::Value;

const PAIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/motivation-pair");
const CLOSED: i64 = 10 * 3_600;

fn text(path: &Path) -> &str {
    path.to_str().expect("a printable path")
}

/// The pair's town with a ballot, and with `recollection` when `remembering`.
fn town(into: PathBuf, remembering: bool) -> PathBuf {
    for directory in ["places", "people", "configure"] {
        std::fs::create_dir_all(into.join(directory)).expect("writable");
    }
    for directory in ["places", "people"] {
        for entry in std::fs::read_dir(Path::new(PAIR).join(directory)).expect("listed") {
            let path = entry.expect("an entry").path();
            let name = path.file_name().expect("a name");
            std::fs::copy(&path, into.join(directory).join(name)).expect("copied");
        }
    }
    let world = std::fs::read_to_string(Path::new(PAIR).join("world.yaml")).expect("readable");
    let own = if remembering {
        "  - recollection\n"
    } else {
        ""
    };
    let changed = world.replace(
        "  - motivation\n\nconfigure:\n  - motivation\n",
        &format!("  - motivation\n  - governance\n{own}\nconfigure:\n  - governance\n"),
    );
    assert_ne!(
        changed, world,
        "the pair's file has the lines this replaces"
    );
    std::fs::write(into.join("world.yaml"), changed).expect("written");
    std::fs::write(
        into.join("configure/governance.yaml"),
        "provisions:\n  quiet:\n    title: Quiet after ten\n    quorum: 2\n    pass_permille: 501\n    \
         voting_minutes: 60\nballots:\n  - { provision: quiet, change: enact, day: 0, at: \"09:00\" }\n",
    )
    .expect("written");
    into
}

fn run_to(world: &Path, days: &str, save: &Path) {
    let output = mineworld(&[
        "run",
        text(world),
        "--headless",
        "--seed",
        "11",
        "--days",
        days,
        "--save",
        text(save),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
}

/// `(instant, type, payload)` of every fact but recollection's configured one.
fn others(tables: &Tables) -> Vec<(i64, String, Vec<u8>)> {
    tables
        .facts
        .iter()
        .map(|(_, bytes)| format::decode::<EventEnvelope>(bytes, "fact").expect("a fact"))
        .filter(|fact| fact.event_type().as_str() != "recollection-interactions-configured")
        .map(|fact| {
            (
                fact.at().seconds(),
                fact.event_type().as_str().to_owned(),
                fact.payload().payload().to_vec(),
            )
        })
        .collect()
}

fn asked(world: &Path, save: &Path, at: i64, more: &[&str]) -> String {
    let at = at.to_string();
    let mut arguments = vec![
        "recollection",
        text(world),
        "--save",
        text(save),
        "--at",
        &at,
    ];
    arguments.extend(more);
    let output = mineworld(&arguments);
    assert!(output.status.success(), "{}", stderr(&output));
    String::from_utf8(output.stdout).expect("text")
}

#[test]
fn what_people_heard_is_kept_resumed_and_printed_and_changes_nothing_else() {
    let saves = fresh("recollection-pair");
    std::fs::create_dir_all(&saves).expect("writable");
    let world = town(saves.join("with/motivation-pair"), true);

    let control = saves.join("a");
    run_to(&world, "2", &control);
    let a = Tables::read(&control);
    let continued = saves.join("c");
    run_to(&world, "1", &continued);
    run_to(&world, "2", &continued);
    let c = Tables::read(&continued);
    assert_eq!(
        c.facts, a.facts,
        "the continued run is the uninterrupted one"
    );
    assert_eq!(c.journal, a.journal);

    let bare = town(saves.join("without/motivation-pair"), false);
    let removed = saves.join("r");
    run_to(&bare, "2", &removed);
    assert_eq!(others(&Tables::read(&removed)), others(&a));

    // Before the ballot closed nobody had heard how it ended; after it, both have.
    let both = ["--person", "ivy", "--person", "bo"];
    let before = asked(&world, &control, CLOSED - 1, &both);
    assert_eq!(before.matches("0 row(s) held").count(), 2, "{before}");
    let after = asked(&world, &control, CLOSED, &both);
    assert_eq!(
        after.matches("governance.ballot-result").count(),
        2,
        "{after}"
    );
    let gone = asked(
        &world,
        &control,
        CLOSED,
        &["--person", "ivy", "--forgotten"],
    );
    assert!(gone.contains("0 row(s) forgotten"), "{gone}");

    // For a tool: the row, and the sentence the person is shown of it.
    let line = asked(&world, &control, CLOSED, &["--person", "ivy", "--json"]);
    let answer: Value = serde_json::from_str(&line).expect("one object");
    assert_eq!(answer["person"], "ivy");
    assert_eq!(answer["rows"][0]["slot"], "governance.ballot-result");
    let observed = &answer["observation"]["entities"]
        .as_array()
        .expect("entities")
        .iter()
        .flat_map(|entity| entity["components"].as_array().expect("components"))
        .find(|component| component["component_type"] == "recollection")
        .expect("her own rows")["payload"]["rows"][0];
    assert!(
        observed["wording"]["text"]
            .as_str()
            .expect("worded")
            .starts_with("Ballot 1 to enact the provision \"Quiet after ten\""),
        "{observed}"
    );
    assert_eq!(
        Tables::read(&control).facts,
        a.facts,
        "asking writes nothing"
    );
}

#[test]
fn an_instant_outside_the_save_or_a_stranger_is_refused_by_name() {
    let saves = fresh("recollection-refused");
    std::fs::create_dir_all(&saves).expect("writable");
    let world = town(saves.join("with/motivation-pair"), true);
    let save = saves.join("a");
    run_to(&world, "1", &save);
    for (person, at, says) in [
        ("nobody", "60", "'nobody' is not a person"),
        ("ivy", "-60", "had not begun at second -60"),
        // A save of one day, asked on day 3.
        ("ivy", "216000", "the save ends at second"),
    ] {
        let output = mineworld(&[
            "recollection",
            text(&world),
            "--save",
            text(&save),
            "--person",
            person,
            "--at",
            at,
        ]);
        assert!(!output.status.success());
        assert!(stderr(&output).contains(says), "{}", stderr(&output));
    }
}
