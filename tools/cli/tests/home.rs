//! HOME-a a2 — the `home` System Pack through the real binary (`pr-home-pack.md` §13 a2, AC-H1 … AC-H3).
//!
//! A scratch copy of `worlds/social-cafe`, with the homes the bundled world has had since HOME-b removed
//! first (`without_bundled_homes`), appends `home` to `systems:` and gives three people a home:
//!
//! ```text
//! alice → apartments    home: { place: apartments }   (starts in the café)
//! bob   → apartments    home: { place: apartments }   (starts in the café: Alice's housemate, beside her)
//! carol → apartments    home: { place: apartments }
//! dev   — no section, no home
//! ```
//!
//! ```text
//! genesis_refusals_by_validate              `mineworld validate` refuses, naming each: a `home:` in a
//!                                           place's file, a person's key or an undeclared key as the
//!                                           place, and a `home:` in a world that does not enable `home`
//! own_home_through_the_server               a protocol client on alice sees her own `home`, with the id
//!                                           the loader resolved `apartments` to; bob, beside her, sees
//!                                           none about her; dev sees none about himself
//! kill_and_resume                           SIGKILL, the same command again: alice's `home` is the same;
//!                                           `mineworld replay` verifies the save
//! housed_is_in_nobodys_export               `mineworld perceived --json` lists no `housed` for anyone;
//!                                           the save's log holds exactly three, all caused by genesis
//! removal_is_refused_until_the_sections_go  `home` gone from `systems:` with its sections kept is
//!                                           refused naming `home`; with them gone it validates and runs
//! ```
//!
//! Every oracle is independent of `home` itself: the place id comes from the loader's key table, the
//! audience from the observation and presence's export, the facts from the save's own rows. This file
//! does not depend on `mineworld-home`. Byte identity of the worlds that do not enable `home` is proven
//! against the base build, outside `cargo test` (§10, a2 "base-build parity").

mod headless;
mod support;

use std::path::{Path, PathBuf};

use headless::{Scratch, fresh, mineworld, stderr, stdout};
use mineworld_contracts::{Causation, EntityId, EntityKey, EventEnvelope, PlaceId, WorldTime};
use mineworld_server::WireObservation;
use serde_json::Value;
use support::{Client, SaveDir, Server, run_command};

/// The people the fixture houses, all at The Flats.
const HOUSED: [&str; 3] = ["alice", "bob", "carol"];
const SECTION: &str = "home: { place: apartments }\n";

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

/// `text` with `old` replaced by `new`, where `old` occurs exactly once.
fn replaced_once(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "exactly one {old:?}");
    text.replacen(old, new, 1)
}

/// The copied social-cafe as it was before HOME-b gave it homes: `home` out of `systems:` and every
/// person file's `home:` line removed, so each test starts from no section at all and states its own.
fn without_bundled_homes(world: &Path) {
    let manifest = world.join("world.yaml");
    let original = std::fs::read_to_string(&manifest).expect("reads");
    std::fs::write(&manifest, replaced_once(&original, "  - home\n", "")).expect("writes");
    for entry in std::fs::read_dir(world.join("people")).expect("readable") {
        let file = entry.expect("an entry").path();
        let original = std::fs::read_to_string(&file).expect("reads");
        let kept: String = original
            .split_inclusive('\n')
            .filter(|line| !line.starts_with("home:"))
            .collect();
        std::fs::write(&file, kept).expect("writes");
    }
}

/// A scratch social-cafe, with or without `home` in `systems:`, and `sections` (a file relative to the
/// pack, text appended to it).
struct Town {
    scratch: Scratch,
}

impl Town {
    /// The fixture: `home` enabled, alice, bob and carol housed at The Flats, dev not.
    fn new(name: &str) -> Self {
        let sections: Vec<(String, &str)> = HOUSED
            .iter()
            .map(|person| (format!("people/{person}.yaml"), SECTION))
            .collect();
        Self::with(name, true, &sections)
    }

    fn with(name: &str, enabled: bool, sections: &[(String, &str)]) -> Self {
        let scratch = fresh(name);
        let world = scratch.join("social-cafe");
        copy_dir(Path::new(headless::PACK), &world);
        without_bundled_homes(&world);
        if enabled {
            let manifest = world.join("world.yaml");
            let original = std::fs::read_to_string(&manifest).expect("reads");
            let text = replaced_once(&original, "  - posture\n", "  - posture\n  - home\n");
            std::fs::write(&manifest, text).expect("writes");
        }
        for (file, text) in sections {
            let file = world.join(file);
            let original = std::fs::read_to_string(&file).expect("reads");
            std::fs::write(&file, format!("{original}{text}")).expect("writes");
        }
        Self { scratch }
    }

    fn world(&self) -> PathBuf {
        self.scratch.join("social-cafe")
    }

    fn world_str(&self) -> String {
        self.world().to_str().expect("a UTF-8 path").to_owned()
    }

    /// `mineworld validate` on the copy: success, and what it printed on either stream.
    fn validate(&self) -> (bool, String) {
        let output = mineworld(&["validate", &self.world_str()]);
        (
            output.status.success(),
            format!("{}{}", stdout(&output), stderr(&output)),
        )
    }

    /// The entity the World Pack loader resolves `key` to: the pack's key table, not `home`.
    fn id(&self, key: &str) -> EntityId {
        let loaded = mineworld_worldpack::WorldPack::read(self.world())
            .expect("reads")
            .load(WorldTime::EPOCH)
            .expect("loads");
        loaded.ids()[&EntityKey::new(key).expect("a key")]
    }

    /// One headless day, seed 7, into `save`.
    fn run_day(&self, save: &Path) {
        let output = mineworld(&[
            "run",
            &self.world_str(),
            "--headless",
            "--seed",
            "7",
            "--days",
            "1",
            "--save",
            save.to_str().expect("a UTF-8 path"),
        ]);
        assert!(output.status.success(), "run: {}", stderr(&output));
    }
}

/// The place of the `home` record an observation discloses about `subject`, decoded as the contracts'
/// own `PlaceId`; `None` when there is no such record.
fn home_about(observation: &WireObservation, subject: EntityId) -> Option<PlaceId> {
    let record = observation
        .entity(subject)?
        .components()
        .iter()
        .find(|record| record.component_type().as_str() == "home")?;
    let payload = record.payload();
    assert!(payload.is_object(), "a JSON object: {payload}");
    Some(serde_json::from_value(payload["place"].clone()).expect("a place id"))
}

#[test]
fn genesis_refusals_by_validate() {
    let (ok, printed) = Town::new("home-valid").validate();
    assert!(ok, "the fixture copy validates: {printed}");

    let in_a_place = Town::with(
        "home-in-a-place",
        true,
        &[("places/cafe.yaml".to_owned(), SECTION)],
    );
    let (ok, printed) = in_a_place.validate();
    assert!(!ok, "a home: in a place's file is refused");
    assert!(
        printed.contains("cafe.yaml")
            && printed.contains("'home' section, which only person files may carry"),
        "SectionNotCarriedHere: {printed}"
    );

    let a_person = Town::with(
        "home-a-person",
        true,
        &[("people/dev.yaml".to_owned(), "home: { place: alice }\n")],
    );
    let (ok, printed) = a_person.validate();
    assert!(!ok, "a person's key as a home is refused");
    assert!(
        printed.contains("dev.yaml")
            && printed.contains("'home' section naming 'alice', which is not a place"),
        "SectionNamesUnknownEntity: {printed}"
    );

    let nowhere = Town::with(
        "home-nowhere",
        true,
        &[("people/dev.yaml".to_owned(), "home: { place: nowhere }\n")],
    );
    let (ok, printed) = nowhere.validate();
    assert!(!ok, "an undeclared key as a home is refused");
    assert!(
        printed.contains("dev.yaml")
            && printed.contains("'home' section naming 'nowhere', which is not a place"),
        "SectionNamesUnknownEntity: {printed}"
    );

    let not_enabled = Town::with(
        "home-not-enabled",
        false,
        &[("people/dev.yaml".to_owned(), SECTION)],
    );
    let (ok, printed) = not_enabled.validate();
    assert!(!ok, "a home: in a world without the pack is refused");
    assert!(
        printed.contains("dev.yaml")
            && printed.contains("which the 'home' system owns, but world.yaml does not enable it"),
        "ContentNeedsASystem naming home: {printed}"
    );
}

#[tokio::test]
async fn own_home_through_the_server() {
    let town = Town::new("home-server");
    let save = SaveDir::new("home-server-save");
    let world = town.world_str();
    let flats: EntityId = town.id("apartments");
    let server = Server::start(&["server", &world, "--save", save.path()]).await;

    let mut window = Client::connect(server.address).await;
    let (alice, _) = window.join("alice").await;
    let seen = window.observation().await;
    assert_eq!(
        home_about(&seen, alice).map(PlaceId::entity_id),
        Some(flats),
        "Alice's own observation has her home, the place the loader resolved `apartments` to"
    );
    drop(window);

    let mut window = Client::connect(server.address).await;
    let (bob, _) = window.join("bob").await;
    let seen = window.observation().await;
    assert!(
        seen.entity(alice).is_some(),
        "Bob perceives Alice: both begin in the café"
    );
    assert_eq!(
        home_about(&seen, alice),
        None,
        "her housemate, beside her, is not told her home"
    );
    assert_eq!(home_about(&seen, bob).map(PlaceId::entity_id), Some(flats));
    drop(window);

    let mut window = Client::connect(server.address).await;
    let (dev, _) = window.join("dev").await;
    let seen = window.observation().await;
    assert!(seen.entity(dev).is_some(), "Dev sees himself");
    assert_eq!(
        home_about(&seen, dev),
        None,
        "Dev has no section, so no home"
    );
    drop(window);
    drop(server);
}

#[tokio::test]
async fn kill_and_resume() {
    let town = Town::new("home-resume");
    let save = SaveDir::new("home-resume-save");
    let world = town.world_str();
    let flats = town.id("apartments");
    let command = ["server", world.as_str(), "--save", save.path()];

    let mut first = Server::start(&command).await;
    let mut window = Client::connect(first.address).await;
    let (alice, _) = window.join("alice").await;
    let before = home_about(&window.observation().await, alice);
    assert_eq!(before.map(PlaceId::entity_id), Some(flats));
    let died = first.kill();
    assert!(died.killed(), "the server died of SIGKILL: {died:?}");
    drop(window);

    let second = Server::start(&command).await;
    let mut window = Client::connect(second.address).await;
    let (again, _) = window.join("alice").await;
    assert_eq!(again, alice, "the seat resolves to the same Person");
    assert_eq!(
        home_about(&window.observation().await, alice),
        before,
        "her home survived the kill"
    );
    drop(window);
    drop(second);

    let (status, printed) = run_command(&["replay", &world, "--save", save.path()]);
    assert!(
        status.success(),
        "mineworld replay verifies the save: {printed}"
    );
}

#[test]
fn housed_is_in_nobodys_export() {
    let town = Town::new("home-export");
    let save = town.scratch.join("export-save");
    town.run_day(&save);
    let world = town.world_str();
    let save_str = save.to_str().expect("a UTF-8 path");
    for person in ["alice", "bob", "carol", "dev"] {
        let (status, printed) = run_command(&[
            "perceived",
            &world,
            "--save",
            save_str,
            "--person",
            person,
            "--json",
        ]);
        assert!(status.success(), "perceived --person {person}: {printed}");
        let types: Vec<String> = printed
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter_map(|event| event["event_type"].as_str().map(str::to_owned))
            .collect();
        assert!(
            !types.is_empty(),
            "{person} perceived something, so the export was read"
        );
        let housed = types.iter().filter(|kind| *kind == "housed").count();
        assert_eq!(
            housed,
            0,
            "{person}'s export lists no `housed` (of {} perceived facts)",
            types.len()
        );
    }

    let tables = headless::Tables::read(&save);
    let housed: Vec<EventEnvelope> = tables
        .facts
        .iter()
        .map(|(_, bytes)| serde_json::from_slice::<EventEnvelope>(bytes).expect("a fact decodes"))
        .filter(|fact| fact.event_type().as_str() == "housed")
        .collect();
    assert_eq!(
        housed.len(),
        3,
        "one `housed` per section, in the save's log"
    );
    assert!(
        housed
            .iter()
            .all(|fact| *fact.caused_by() == Causation::WorldGenesis),
        "every `housed` is a genesis fact"
    );
    let mut subjects: Vec<EntityId> = housed
        .iter()
        .flat_map(|fact| fact.subjects().iter().copied())
        .collect();
    subjects.sort_unstable();
    let mut expected: Vec<EntityId> = HOUSED.iter().map(|person| town.id(person)).collect();
    expected.sort_unstable();
    assert_eq!(subjects, expected, "about alice, bob and carol, not dev");
}

#[test]
fn removal_is_refused_until_the_sections_go() {
    let town = Town::new("home-removal");
    let world = town.world();
    // `home` out of `systems:` (its one line; the bundled pack's own was removed at the copy).
    let manifest = world.join("world.yaml");
    let text = std::fs::read_to_string(&manifest).expect("reads");
    std::fs::write(&manifest, replaced_once(&text, "  - home\n", "")).expect("writes");
    let (ok, printed) = town.validate();
    assert!(!ok, "the sections left behind are refused");
    assert!(
        printed.contains("which the 'home' system owns, but world.yaml does not enable it"),
        "ContentNeedsASystem naming home: {printed}"
    );

    for person in HOUSED {
        let file = world.join(format!("people/{person}.yaml"));
        let text = std::fs::read_to_string(&file).expect("reads");
        std::fs::write(&file, replaced_once(&text, SECTION, "")).expect("writes");
    }
    let (ok, printed) = town.validate();
    assert!(ok, "the world without home validates: {printed}");
    let save = town.scratch.join("removed-save");
    // A sanity check of the removal path only, not the byte-identity proof (red team B1).
    town.run_day(&save);
}
