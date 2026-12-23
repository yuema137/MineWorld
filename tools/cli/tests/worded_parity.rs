//! One Observation on every path (I-FR-3, PR FR-1 B1(b); the history rule D-14 of `ARC-396`).
//!
//! One world (Market Town), one seed (7), one seat (Alice), three paths:
//!
//! ```text
//! L1  mineworld run --cognition -- stub --log    a fresh lockstep run, day 1, writes the save S
//! P   mineworld perceived --json                 S read back offline: history
//! J   mineworld server --save S' (a copy of S)   a joined client, since: null — the backfill (history), then
//!                                                live facts and observations from day 2
//! L2  mineworld run --cognition on S'' (a copy)  a resumed lockstep run to day 2 — its catch-up (history),
//!                                                then live facts and observations
//! ```
//!
//! Compared as canonical JSON (each value parsed and written back with sorted keys), so equal means byte-equal:
//!
//! ```text
//! history    P, J's backfill and L2's catch-up are the same facts, byte for byte, and none carries a wording
//! live       every live fact on L1, J and L2 is, without its wording, the fact P exports for that save; L1's
//!            fresh genesis is live (D-14) and carries its wordings
//! across     a fact J and L2 each delivered live with the same envelope but its id (Alice's day-2 shift, from
//!            the same save, at the same instant, by the same process) carries the same wording on both; an
//!            offer J and L2 both showed with the same fields carries the same wording on both
//! ```
//!
//! Mutants this must catch (ledger §15.11): M6 (the server's live delivery leaves facts unworded while lockstep
//! words them) and M13 (the lockstep `Hearing` records facts without the wording registry).
//!
//! The child is `tests/lockstep/stub_child.py` (`--mode quiet`: Alice never acts), so the test needs the
//! workspace's interpreter and is ignored with a reason, as `lockstep_run.rs`'s are.

mod headless;
mod support;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use headless::{BINARY, fresh, stderr, stdout};
use mineworld_server::ServerFrame;
use serde_json::{Value, json};
use support::{Client, Server};

const MARKET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");
const ALICE_LM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../packaging/decisions/market-town-alice-lm.yaml"
);

/// `run` Market Town to the end of `days`, Alice hosted by the quiet stub child, every frame logged to `log`.
fn lockstep(save: &Path, days: &str, log: &Path) {
    let python = support::cognition::interpreter();
    let stub = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lockstep/stub_child.py");
    let output = std::process::Command::new(BINARY)
        .args([
            "run",
            MARKET,
            "--headless",
            "--seed",
            "7",
            "--days",
            days,
            "--save",
            save.to_str().expect("UTF-8"),
            "--decisions",
            ALICE_LM,
            "--cognition",
            "--",
            python.to_str().expect("UTF-8"),
            "-I",
            stub.to_str().expect("UTF-8"),
            "--mode",
            "quiet",
            "--log",
            log.to_str().expect("UTF-8"),
        ])
        .output()
        .expect("the binary runs");
    assert!(
        output.status.success(),
        "run failed: {}\n{}",
        stderr(&output),
        stdout(&output)
    );
}

/// The step and answer frames a child was sent, in order.
fn frames(log: &Path) -> Vec<Value> {
    std::fs::read_to_string(log)
        .expect("the child's log")
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a frame"))
        .filter(|frame| frame["t"] == "step" || frame["t"] == "answer")
        .collect()
}

/// Every fact those frames carried, in order.
fn shown(frames: &[Value]) -> Vec<Value> {
    frames
        .iter()
        .flat_map(|frame| frame["perceived"].as_array().cloned().unwrap_or_default())
        .collect()
}

/// `mineworld perceived --json` of `save` for Alice.
fn exported(save: &Path) -> Vec<Value> {
    support::cognition::perceived(MARKET, save.to_str().expect("UTF-8"), "alice")
}

fn canonical(value: &Value) -> String {
    serde_json::to_string(value).expect("serializes")
}

fn id(fact: &Value) -> u64 {
    support::cognition::id_of(&fact["id"])
}

fn worded(value: &Value) -> bool {
    value.get("wording").is_some()
}

/// `value` without its wording: the fact or offer as history (or a wordless path) carries it.
fn unworded(value: &Value) -> Value {
    let mut value = value.clone();
    value.as_object_mut().expect("an object").remove("wording");
    value
}

/// A fact's envelope without its id: what two runs from one save agree on for a fact both recorded.
fn identity_but_id(fact: &Value) -> String {
    let mut fact = unworded(fact);
    fact.as_object_mut().expect("an object").remove("id");
    canonical(&fact)
}

/// Asserts `live`, wordings removed, are exactly the facts `history` holds under the same ids.
fn live_is_history_worded(path: &str, live: &[Value], history: &[Value]) {
    let by_id: BTreeMap<u64, String> = history
        .iter()
        .map(|fact| (id(fact), canonical(fact)))
        .collect();
    for fact in live {
        assert_eq!(
            Some(&canonical(&unworded(fact))),
            by_id.get(&id(fact)),
            "{path}: a live fact without its wording is the fact history holds"
        );
    }
}

/// The offers of one observation, keyed by everything but their wording.
fn offers(observation: &Value) -> BTreeMap<String, Value> {
    observation["affordances"]
        .as_array()
        .expect("affordances")
        .iter()
        .map(|offer| (canonical(&unworded(offer)), offer.clone()))
        .collect()
}

/// What the joined client was sent: the facts, in order, and every observation.
struct Joined {
    facts: Vec<Value>,
    observations: Vec<Value>,
}

/// Joins Alice on `server` with `since: null`, reads until a live fact of `until` arrives (or `limit`), leaves.
async fn joined(server: &Server, until: &str, after: u64, limit: Duration) -> Joined {
    let mut client = Client::connect(server.address).await;
    let welcome = client
        .join_as(
            json!({ "t": "join", "protocol": 2, "invite": support::INVITE,
                         "nickname": "parity", "seat": "alice", "perceived": { "since": null } }),
        )
        .await;
    assert!(
        matches!(welcome, ServerFrame::Welcome { .. }),
        "joined: {welcome:?}"
    );
    let (mut facts, mut observations) = (Vec::new(), Vec::new());
    let deadline = Instant::now() + limit;
    let mut seen = false;
    while !seen && Instant::now() < deadline {
        match client.frame().await {
            ServerFrame::Perceived { events, .. } => {
                for event in events {
                    let fact = serde_json::to_value(&event).expect("serializes");
                    seen |= fact["event_type"] == until && id(&fact) > after;
                    facts.push(fact);
                }
            }
            ServerFrame::Observation { observation, .. } => {
                observations.push(serde_json::to_value(&observation).expect("serializes"));
            }
            _ => {}
        }
    }
    assert!(
        seen,
        "a live `{until}` reached the joined client in {limit:?}"
    );
    client.send(json!({ "t": "leave" })).await;
    Joined {
        facts,
        observations,
    }
}

fn copy_save(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("writable");
    std::fs::copy(from.join("world.sqlite"), to.join("world.sqlite")).expect("copied");
}

fn log_in(directory: &Path) -> PathBuf {
    std::fs::create_dir_all(directory).expect("a log directory");
    directory.join("frames.jsonl")
}

#[tokio::test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
async fn one_world_gives_one_observation_on_every_path() {
    let scratch = fresh("worded-parity");
    let (save, served, resumed) = (
        scratch.join("s"),
        scratch.join("served"),
        scratch.join("resumed"),
    );

    // L1: a fresh lockstep run. Its genesis is live (D-14), so it is worded.
    let l1_log = log_in(&scratch.join("l1"));
    lockstep(&save, "1", &l1_log);
    let l1 = shown(&frames(&l1_log));
    let history = exported(&save);
    let end = id(history.last().expect("Alice perceived something"));
    assert!(
        history.iter().all(|fact| !worded(fact)),
        "P: history is unworded"
    );
    // L1 shows the facts up to its last step: P's first facts, in P's order.
    assert!(!l1.is_empty() && l1.len() <= history.len());
    let ids = |facts: &[Value]| facts.iter().map(id).collect::<Vec<_>>();
    assert_eq!(ids(&l1), ids(&history[..l1.len()]), "L1 is P's beginning");
    live_is_history_worded("L1", &l1, &history);
    for kind in ["hired", "shift-started"] {
        assert!(
            l1.iter()
                .any(|fact| fact["event_type"] == kind && worded(fact)),
            "L1: Alice's `{kind}` is worded"
        );
    }

    // J: the save served, Alice joined from genesis; nobody else is driven, so day 2 is the processes' own.
    copy_save(&save, &served);
    copy_save(&save, &resumed);
    let mut server = Server::start(&[
        "server",
        MARKET,
        "--save",
        served.to_str().expect("UTF-8"),
        "--solo",
        "--time-scale",
        "3600",
        "--seed",
        "7",
    ])
    .await;
    let joined = joined(&server, "shift-started", end, Duration::from_secs(90)).await;
    let stopped = server.interrupt();
    assert!(
        stopped.success(),
        "the server stopped gracefully: {stopped}"
    );
    let (backfill, j_live): (Vec<Value>, Vec<Value>) =
        joined.facts.into_iter().partition(|fact| id(fact) <= end);

    // L2: the same save resumed in lockstep to the end of day 2.
    let l2_log = log_in(&scratch.join("l2"));
    lockstep(&resumed, "2", &l2_log);
    let l2_frames = frames(&l2_log);
    let (catch_up, l2_live): (Vec<Value>, Vec<Value>) = shown(&l2_frames)
        .into_iter()
        .partition(|fact| id(fact) <= end);

    // History: P, J's backfill and L2's catch-up, byte for byte, none worded.
    let canonical_all = |facts: &[Value]| facts.iter().map(canonical).collect::<Vec<_>>();
    assert_eq!(
        canonical_all(&backfill),
        canonical_all(&history),
        "J's backfill is P"
    );
    assert_eq!(
        canonical_all(&catch_up),
        canonical_all(&history),
        "L2's catch-up is P"
    );

    // Live: each live fact is its save's history with a wording added (never another fact).
    live_is_history_worded("J", &j_live, &exported(&served));
    live_is_history_worded("L2", &l2_live, &exported(&resumed));

    // Across: a fact both live paths delivered carries one wording, byte for byte; so does an offer.
    let l2_by_identity: BTreeMap<String, &Value> = l2_live
        .iter()
        .map(|fact| (identity_but_id(fact), fact))
        .collect();
    let mut matched = 0;
    for fact in &j_live {
        if let Some(other) = l2_by_identity.get(&identity_but_id(fact)) {
            assert_eq!(
                fact.get("wording").map(canonical),
                other.get("wording").map(canonical),
                "J and L2 word one fact alike: {}",
                identity_but_id(fact)
            );
            matched += usize::from(worded(fact));
        }
    }
    assert!(
        j_live
            .iter()
            .any(|fact| fact["event_type"] == "shift-started" && worded(fact)),
        "J: Alice's day-2 shift is worded"
    );
    assert!(matched > 0, "a worded fact both live paths delivered");

    let l2_offers: BTreeMap<String, Value> = l2_frames
        .iter()
        .filter(|frame| frame["t"] == "step")
        .flat_map(|frame| offers(&frame["observation"]))
        .collect();
    let mut offered = 0;
    for observation in &joined.observations {
        for (key, offer) in offers(observation) {
            if let Some(other) = l2_offers.get(&key) {
                assert_eq!(
                    offer.get("wording").map(canonical),
                    other.get("wording").map(canonical),
                    "J and L2 word one offer alike: {key}"
                );
                offered += usize::from(worded(&offer));
            }
        }
    }
    eprintln!(
        "history {} facts; L1 {} shown ({} worded); J backfill {}, live {} ({} worded); L2 catch-up {}, live {} \
         ({} worded); worded facts matched across J and L2 {matched}; worded offers matched {offered}",
        history.len(),
        l1.len(),
        l1.iter().filter(|fact| worded(fact)).count(),
        backfill.len(),
        j_live.len(),
        j_live.iter().filter(|fact| worded(fact)).count(),
        catch_up.len(),
        l2_live.len(),
        l2_live.iter().filter(|fact| worded(fact)).count(),
    );
    assert!(offered > 0, "a worded offer both live paths showed");
}
