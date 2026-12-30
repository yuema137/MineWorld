//! RI-a: two people who already knew each other, through the real binary (`pr-relationships-initial.md` T-11;
//! `ARC-400`).
//!
//! A scratch copy of `worlds/social-cafe` in which the author wrote one line in each of two person files:
//!
//! ```text
//! alice   knows: [{ person: bob, level: close }]
//! bob     knows: [{ person: alice, level: friend }]     (both begin in the café, within earshot)
//! ```
//!
//! ```text
//! a_biography_says_with_whom_an_earlier_tie_was   a world of its own: the entry names the other person, each
//!                                           biography holds only that person's side, and a damaged payload is
//!                                           refused by name
//! a_tie_from_before_the_world_lives_in_it   validate → create → each sees only their own side → they talk, and
//!                                           nobody "became acquainted" → SIGKILL → the same command: the same
//!                                           records → replay → Alice's biography begins with the tie
//! a_forbidden_pair_is_refused_and_named     a world whose list forbids the pair is refused naming alice, and no
//!                                           save is made
//! ```
//!
//! The oracles are the authored lines, the wire observation and the save's own rows, not the pack's codec. That a
//! world without the section is unchanged is measured against the base build, outside `cargo test` (T-9).

mod headless;
mod support;

use std::path::Path;

use headless::{PACK, Scratch, Tables, fresh, mineworld, stderr, stdout};
use mineworld_contracts::{EntityId, EventEnvelope};
use mineworld_server::WireObservation;
use serde_json::Value;
use support::{Client, SaveDir, Server, run_command, talk};

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("writable");
    for entry in std::fs::read_dir(from).expect("readable") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a type").is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copied");
        }
    }
}

fn append(file: &Path, text: &str) {
    let original = std::fs::read_to_string(file).expect("reads");
    std::fs::write(file, format!("{original}\n{text}\n")).expect("writes");
}

/// The fixture, and its path as an argument.
fn town(name: &str) -> (Scratch, String) {
    let scratch = fresh(name);
    let world = scratch.join("social-cafe");
    copy_dir(Path::new(PACK), &world);
    append(
        &world.join("people/alice.yaml"),
        "knows: [{ person: bob, level: close }]",
    );
    append(
        &world.join("people/bob.yaml"),
        "knows: [{ person: alice, level: friend }]",
    );
    let path = world.to_str().expect("a UTF-8 path").to_owned();
    (scratch, path)
}

/// `subject`'s `acquaintances` record, as this observation discloses it.
fn acquaintances(observation: &WireObservation, subject: EntityId) -> Option<Value> {
    observation
        .entity(subject)
        .expect("in view")
        .components()
        .iter()
        .find(|record| record.component_type().as_str() == "acquaintances")
        .map(|record| record.payload().clone())
}

/// The one entry of a record: its words' text, its familiarity and regard, and when they first met.
fn only_entry(record: &Value) -> (String, i64, i64, Value) {
    let known = record["known"].as_array().expect("a list");
    assert_eq!(known.len(), 1, "{record}");
    let (values, words) = (&known[0]["values"], &known[0]["words"]);
    (
        words["text"].as_str().expect("worded").to_owned(),
        values["familiarity"].as_i64().expect("a number"),
        values["regard"].as_i64().expect("a number"),
        values["first_met"].clone(),
    )
}

/// The types of the facts `person` perceived.
fn perceived(world: &str, save: &str, person: &str) -> Vec<String> {
    let (status, printed) = run_command(&[
        "perceived",
        world,
        "--save",
        save,
        "--person",
        person,
        "--json",
    ]);
    assert!(status.success(), "{printed}");
    printed
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|fact| fact["event_type"].as_str().map(str::to_owned))
        .collect()
}

#[tokio::test]
async fn a_tie_from_before_the_world_lives_in_it() {
    let (_scratch, world) = town("knows-lives");
    let save = SaveDir::new("knows-lives-save");
    let validated = mineworld(&["validate", &world]);
    assert!(validated.status.success(), "{}", stderr(&validated));
    let command = ["server", world.as_str(), "--save", save.path()];
    let mut first = Server::start(&command).await;

    let mut window = Client::connect(first.address).await;
    let (bob, _) = window.join("bob").await;
    let seen = window.observation().await;
    let bobs = acquaintances(&seen, bob).expect("his own record");
    let (text, familiarity, regard, first_met) = only_entry(&bobs);
    assert_eq!(
        text,
        "I already knew {0} when day 1 began. I think of {0} as a friend."
    );
    assert_eq!((familiarity, regard, first_met), (600, 300, Value::Null));
    drop(window);

    let mut window = Client::connect(first.address).await;
    let (alice, _) = window.join("alice").await;
    let seen = window.observation().await;
    let (text, familiarity, regard, first_met) =
        only_entry(&acquaintances(&seen, alice).expect("her own record"));
    assert_eq!(
        text,
        "I already knew {0} when day 1 began. I feel close to {0}."
    );
    assert_eq!((familiarity, regard, first_met), (900, 600, Value::Null));
    assert_eq!(
        acquaintances(&seen, bob),
        None,
        "his side is not hers to see"
    );

    window
        .talk_accepted(talk(alice, bob, "Morning."), bob)
        .await;
    let talked = |observation: &WireObservation| {
        acquaintances(observation, alice)
            .is_some_and(|record| record["known"][0]["values"]["exchanges"] == 1)
    };
    let seen = window
        .observation_where("the talk counted in her record", talked)
        .await;
    let before = acquaintances(&seen, alice).expect("her own record");
    let (_, familiarity, _, first_met) = only_entry(&before);
    assert_eq!((familiarity, first_met), (910, Value::Null));
    assert!(first.kill().killed(), "SIGKILL");
    drop(window);

    let second = Server::start(&command).await;
    let mut window = Client::connect(second.address).await;
    window.join("alice").await;
    let after = window.observation().await;
    assert_eq!(acquaintances(&after, alice), Some(before), "survived");
    drop(window);
    drop(second);

    let (status, printed) = run_command(&["replay", &world, "--save", save.path()]);
    assert!(status.success(), "replays: {printed}");

    let facts: Vec<EventEnvelope> = Tables::read(Path::new(save.path()))
        .facts
        .iter()
        .map(|(_, bytes)| serde_json::from_slice(bytes).expect("a fact decodes"))
        .collect();
    let of = |kind: &str| {
        facts
            .iter()
            .filter(|fact| fact.event_type().as_str() == kind)
            .count()
    };
    assert_eq!((of("acquaintance-authored"), of("spoke")), (2, 1));
    assert_eq!(of("became-acquainted"), 0, "nobody met");
    assert_eq!(of("relationship-changed"), 0);
    for (person, expected) in [("alice", 1), ("bob", 1), ("carol", 0)] {
        let told = perceived(&world, save.path(), person)
            .iter()
            .filter(|kind| *kind == "acquaintance-authored")
            .count();
        assert_eq!(told, expected, "{person}: only one's own tie");
    }

    let output = mineworld(&[
        "biography",
        &world,
        "--save",
        save.path(),
        "--person",
        "alice",
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let life = stdout(&output);
    let opening: Value =
        serde_json::from_str(life.lines().next().expect("an entry")).expect("a JSON entry");
    assert_eq!(opening["event_type"], "acquaintance-authored", "{opening}");
    assert_eq!(opening["counterparts"], serde_json::json!(["bob"]));
}

/// A world of the test's own: a quay, two people who know each other a little, and no town.
fn quay(name: &str) -> (Scratch, String, String) {
    let scratch = fresh(name);
    let world = scratch.join("two-on-the-quay");
    for (file, text) in [
        (
            "world.yaml",
            "world: { id: two-on-the-quay, name: Two on the Quay, version: 0.1.0, license: MIT }\n\
             mineworld: \"^0.1\"\nsettlement: { kind: none }\n\
             systems: [presence, naming, conversation, relationships]\n\
             places: [quay]\npopulation: [ines, tomas]\nseats: [ines]\n",
        ),
        ("places/quay.yaml", "tags: [quay, public]\n"),
        (
            "people/ines.yaml",
            "name: Ines Duarte\nlocation: { place: quay, position: { x: 2000, y: 2000 } }\n\
             knows: [{ person: tomas, level: acquaintance }]\n",
        ),
        (
            "people/tomas.yaml",
            "name: Tomas Lind\nlocation: { place: quay, position: { x: 2600, y: 2200 } }\n\
             knows: [{ person: ines, familiarity: 250, regard: -40 }]\n",
        ),
    ] {
        let path = world.join(file);
        std::fs::create_dir_all(path.parent().expect("a directory")).expect("writable");
        std::fs::write(path, text).expect("writes");
    }
    let save = scratch.join("save");
    let (world, save) = (
        world.to_str().expect("a UTF-8 path").to_owned(),
        save.to_str().expect("a UTF-8 path").to_owned(),
    );
    let output = mineworld(&[
        "run",
        &world,
        "--headless",
        "--seed",
        "3",
        "--days",
        "1",
        "--save",
        &save,
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    (scratch, world, save)
}

/// Item 26 (`ARC-29`): the owner of the fact says whom it is about; selection does not ask it.
#[test]
fn a_biography_says_with_whom_an_earlier_tie_was() {
    let (_scratch, world, save) = quay("knows-with-whom");
    let of = |person: &str, form: &[&str]| {
        let mut asked = vec!["biography", &world, "--save", &save, "--person", person];
        asked.extend(form);
        mineworld(&asked)
    };
    for (person, key, name) in [
        ("ines", "tomas", "Tomas Lind"),
        ("tomas", "ines", "Ines Duarte"),
    ] {
        let printed = stdout(&of(person, &[]));
        assert!(
            printed.contains(&format!("with {key} \"{name}\"")),
            "{printed}"
        );
        let life: Vec<Value> = stdout(&of(person, &["--json"]))
            .lines()
            .map(|line| serde_json::from_str(line).expect("a JSON entry"))
            .collect();
        let ties: Vec<&Value> = life
            .iter()
            .filter(|entry| entry["event_type"] == "acquaintance-authored")
            .collect();
        let [tie] = ties.as_slice() else {
            panic!("only {person}'s own side: {ties:?}");
        };
        assert_eq!(tie["counterparts"], serde_json::json!([key]));
        assert_eq!(tie["counterpart_names"], serde_json::json!([name]));
    }

    // A payload its owner cannot read is refused by name, not printed as "with nobody".
    let connection =
        rusqlite::Connection::open(Path::new(&save).join("world.sqlite")).expect("the save opens");
    let (id, fact): (i64, Vec<u8>) = connection
        .query_row(
            "SELECT event_id, fact FROM facts WHERE CAST(fact AS TEXT) LIKE '%acquaintance-authored%' \
             ORDER BY event_id LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("the tie");
    let mut fact: Value = serde_json::from_slice(&fact).expect("JSON");
    fact["payload"]["payload"] = serde_json::json!([0]);
    connection
        .execute(
            "UPDATE facts SET fact = ?1 WHERE event_id = ?2",
            rusqlite::params![serde_json::to_vec(&fact).expect("JSON"), id],
        )
        .expect("damaged");
    drop(connection);
    let refused = of("ines", &[]);
    assert!(!refused.status.success(), "{}", stdout(&refused));
    let said = stderr(&refused);
    assert!(
        said.contains(&format!("fact #{id} (acquaintance-authored)")),
        "{said}"
    );
}

#[test]
fn a_forbidden_pair_is_refused_and_named() {
    let (scratch, world) = town("knows-forbidden");
    let pack = scratch.join("social-cafe");
    std::fs::write(
        pack.join("configure/relationships.yaml"),
        "rules:\n  - { action: acquaint, actor: staff, effect: forbid }\n",
    )
    .expect("writes");
    std::fs::write(
        pack.join("configure/classes.yaml"),
        "- { class: staff, of: person, tag: staff }\n",
    )
    .expect("writes");
    let manifest = pack.join("world.yaml");
    let text = std::fs::read_to_string(&manifest).expect("reads");
    let configured = "configure:\n  - calendar\n";
    assert_eq!(text.matches(configured).count(), 1);
    std::fs::write(
        &manifest,
        text.replacen(
            configured,
            "configure:\n  - calendar\n  - classes\n  - relationships\n",
            1,
        ),
    )
    .expect("writes");
    let save = scratch.join("save");
    let output = mineworld(&[
        "run",
        &world,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--save",
        save.to_str().expect("a UTF-8 path"),
    ]);
    assert!(!output.status.success(), "refused");
    let printed = stderr(&output);
    assert!(
        printed.contains("alice") && printed.contains("forbid them to know 'bob'"),
        "names the holder and the counterpart: {printed}"
    );
    assert!(!save.exists(), "no save is made");
}
