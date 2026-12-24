//! Nobody makes an act of a person's own will for them (`docs/DECISIONS.md` `ARC-407`; `pr-own-will-acts.md` §7),
//! through the real binary. A fallback that is asked in every `--cognition` step is in `lockstep_run.rs`.
//!
//! ```text
//! run        Ada on `lm` with no cognition process: her fallback acts, and does not vote; on `rule` she votes
//! no ballot  where no such act is offered, the fallback's history is the model's own
//! fine       a manager on `lm`: her fallback, which has a strict policy, fines nobody; on `rule` or `motivated` she does
//! server     the same for Ada with no process joined; and Bo, on `rule`, does not vote once a player has left him
//! old save   a save made before `ARC-407` opens and runs on; its composition is the one written today
//! ```
//!
//! Its data, each folder by name, so that a change in one selects this file and not every test
//! (`scripts/ci_impact.py`, `data_users`): `worlds/ballot-room/configure`, `worlds/ballot-room/people`,
//! `worlds/ballot-room/places`; `fixtures/before-own-will/saved`, `fixtures/before-own-will/ballot-hall/configure`,
//! `fixtures/before-own-will/ballot-hall/people`, `fixtures/before-own-will/ballot-hall/places`.

mod headless;
mod social;
mod support;

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

use headless::{Tables, fresh, mineworld, stderr, stdout};
use mineworld_contracts::{Causation, EntityKey, WorldTime};
use mineworld_persistence::{Durability, Manifest, PersistenceBackend, SqliteBackend};
use mineworld_worldpack::WorldPack;
use serde_json::{Value, json};
use support::{Client, SaveDir, Server};

const ROOM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/ballot-room");
const BOTH_RULE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/worlds/ballot-room/decisions-rule.yaml"
);
const ADA_LM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/worlds/ballot-room/decisions-ada-lm.yaml"
);
const COMMUTE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/commute-town");
const STRICT_BOSS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/decisions/rule-at-boundary-strict-boss.yaml"
);
const STRICT_BOSS_LM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/decisions/strict-boss-ana-lm.yaml"
);
const MOTIVATED_BOSS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/decisions/strict-boss-ana-motivated.yaml"
);
const MOTIVATED_BOSS_LM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/decisions/strict-boss-ana-lm-motivated.yaml"
);
const BEFORE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/before-own-will"
);

/// The ballot opens at 08:00, an hour after the room begins; by 10:00 every seat has been asked many times.
const TEN: i64 = 10 * 3_600;

fn run(world: &str, decisions: &str, days: u32, save: &Path) -> String {
    let output = mineworld(&[
        "run",
        world,
        "--headless",
        "--seed",
        "1",
        "--days",
        &days.to_string(),
        "--save",
        save.to_str().expect("a printable path"),
        "--decisions",
        decisions,
    ]);
    assert!(output.status.success(), "run: {}", stderr(&output));
    stdout(&output)
}

/// The entity id of the person `key` of `world`.
fn id_of(world: &str, key: &str) -> u64 {
    let loaded = WorldPack::read(world)
        .expect("reads")
        .load(WorldTime::EPOCH)
        .expect("loads");
    loaded.ids()[&EntityKey::new(key).expect("a key")].raw()
}

/// Who voted, by key.
fn voters(save: &Path) -> BTreeSet<&'static str> {
    let ids = ["ada", "bo"].map(|key| (id_of(ROOM, key), key));
    social::facts_of(&Tables::read(save))
        .iter()
        .filter(|fact| fact.event_type().as_str() == "voted")
        .map(|fact| {
            let payload: Value =
                serde_json::from_slice(fact.payload().payload()).expect("a JSON payload");
            let voter = &payload["voter"];
            let id = voter.get("entity").unwrap_or(voter);
            let id = id
                .as_u64()
                .or_else(|| id.as_str()?.parse().ok())
                .expect("a voter");
            ids.iter()
                .find(|(known, _)| *known == id)
                .expect("a seat")
                .1
        })
        .collect()
}

/// How many requests `key` made in the save.
fn requests(save: &Path, key: &str) -> usize {
    let actor = id_of(ROOM, key).to_string();
    Tables::read(save)
        .journal
        .iter()
        .map(|(_, bytes)| serde_json::from_slice::<Value>(bytes).expect("a JSON journal entry"))
        .filter(|entry| entry["input"]["dispatch"]["intent"]["actor"] == actor.as_str())
        .count()
}

#[test]
fn a_fallback_acts_for_the_person_and_does_not_vote_for_them() {
    let save = fresh("own-will-lm");
    let printed = run(ROOM, ADA_LM, 1, &save);
    assert_eq!(voters(&save), BTreeSet::from(["bo"]), "{printed}");
    assert!(requests(&save, "ada") > 0, "her fallback acts: {printed}");
    assert!(
        printed.contains("its fallback leaves own-will acts alone"),
        "{printed}"
    );

    let rule = fresh("own-will-rule");
    let printed = run(ROOM, BOTH_RULE, 1, &rule);
    assert_eq!(voters(&rule), BTreeSet::from(["ada", "bo"]), "{printed}");
}

/// In the room without its ballot no declared act is ever offered, so leaving them alone changes nothing: the same
/// requests at the same instants, reply consults included.
#[test]
fn where_no_such_act_is_offered_the_fallback_is_the_model_itself() {
    let scratch = fresh("own-will-no-ballot");
    let room = scratch.join("ballot-room");
    for directory in ["configure", "people", "places"] {
        std::fs::create_dir_all(room.join(directory)).expect("writable");
        for file in std::fs::read_dir(Path::new(ROOM).join(directory)).expect("readable") {
            let file = file.expect("an entry");
            std::fs::copy(file.path(), room.join(directory).join(file.file_name()))
                .expect("copied");
        }
    }
    std::fs::copy(Path::new(ROOM).join("world.yaml"), room.join("world.yaml")).expect("copied");
    let configured = room.join("configure/governance.yaml");
    let text = std::fs::read_to_string(&configured).expect("readable");
    let (without, _) = text.split_once("ballots:").expect("the room has a ballot");
    std::fs::write(&configured, without).expect("writable");

    let room = room.to_str().expect("a printable path");
    let (lm, rule) = (fresh("own-will-none-lm"), fresh("own-will-none-rule"));
    run(room, ADA_LM, 1, &lm);
    let printed = run(room, BOTH_RULE, 1, &rule);
    assert!(
        printed.contains("requests   talk accepted"),
        "somebody talked, so reply consults ran: {printed}"
    );
    Tables::read(&lm).assert_same_history(&Tables::read(&rule), "the fallback vs `rule`");
}

#[test]
fn a_fallback_fines_nobody_in_a_managers_name() {
    let fined = |decisions: &str, name: &str| {
        let save = fresh(&format!("own-will-{name}"));
        run(COMMUTE, decisions, 7, &save);
        let facts = social::facts_of(&Tables::read(&save));
        let late = facts
            .iter()
            .filter(|fact| fact.event_type().as_str() == "late-for-shift")
            .count();
        assert!(late > 0, "{name}: somebody was late");
        // A fine a manager decided is caused by her request; the mill's, which has no manager, by the lateness.
        facts
            .iter()
            .filter(|fact| fact.event_type().as_str() == "wage-deduction-due")
            .filter(|fact| matches!(fact.caused_by(), Causation::Action(_)))
            .count()
    };
    assert!(fined(STRICT_BOSS, "boss-rule") > 0, "on `rule` she fines");
    assert_eq!(fined(STRICT_BOSS_LM, "boss-lm"), 0);
    assert!(
        fined(MOTIVATED_BOSS, "boss-motivated") > 0,
        "on `motivated` she fines"
    );
    assert_eq!(fined(MOTIVATED_BOSS_LM, "boss-lm-motivated"), 0);
}

/// Serves the room until 10:00 with `decisions`; `leaving`, if any, is joined by a player who leaves at once.
async fn served(decisions: &str, leaving: Option<&str>) -> BTreeSet<&'static str> {
    let save = SaveDir::new("own-will-served");
    let mut server = Server::start(&[
        "server",
        ROOM,
        "--town",
        "--solo",
        "--time-scale",
        "300",
        "--cadence",
        "1",
        "--decisions",
        decisions,
        "--save",
        save.path(),
    ])
    .await;
    if let Some(seat) = leaving {
        let mut player = Client::connect(server.address).await;
        player.join(seat).await;
        player.send(json!({ "t": "leave" })).await;
        let at = server.status().await["at"].as_i64().expect("the clock");
        assert!(at < 8 * 3_600, "the player left before the ballot: {at}");
    }
    let started = Instant::now();
    while server.status().await["at"].as_i64().expect("the clock") < TEN {
        assert!(
            started.elapsed() < Duration::from_secs(180),
            "the world reaches 10:00"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    assert!(server.interrupt().success(), "a clean stop");
    voters(Path::new(save.path()))
}

#[tokio::test]
async fn the_server_votes_for_nobody_on_lm_and_for_nobody_a_player_has_left() {
    assert_eq!(
        served(ADA_LM, None).await,
        BTreeSet::from(["bo"]),
        "Ada is on `lm`"
    );
    assert_eq!(
        served(BOTH_RULE, Some("bo")).await,
        BTreeSet::from(["ada"]),
        "a player drove Bo and left; nobody ever joined Ada"
    );
}

/// The save beside `ballot-hall` was made before `ARC-407`. The declaration is in no save, so the old one opens, and
/// one made today says the same of its systems, byte for byte. If a later change makes `presence` or `governance`
/// outdated on purpose, or changes the save format, this test goes with the old save; the kernel's
/// `an_act_of_own_will_is_told_to_the_host_and_kept_out_of_the_composition` stays.
#[test]
fn a_save_made_before_the_declaration_opens_and_runs_on() {
    let world = format!("{BEFORE}/ballot-hall");
    let old = fresh("own-will-before");
    std::fs::create_dir_all(&old).expect("writable");
    std::fs::copy(
        format!("{BEFORE}/saved/world.sqlite"),
        old.join("world.sqlite"),
    )
    .expect("copied");
    let composition = |save: &Path| {
        let backend = SqliteBackend::open(save, Durability::ProcessCrash).expect("opens");
        let manifest: Manifest =
            serde_json::from_slice(&backend.manifest().expect("a manifest").body).expect("decodes");
        serde_json::to_string(&manifest.composition).expect("encodes")
    };
    let before = composition(&old);
    assert!(before.contains("\"governance\""), "{before}");

    let new = fresh("own-will-after");
    run(&world, BOTH_RULE, 1, &new);
    assert_eq!(composition(&new), before);

    let printed = run(&world, BOTH_RULE, 2, &old);
    assert!(printed.contains("resumed"), "{printed}");
}
