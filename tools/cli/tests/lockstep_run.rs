//! `mineworld run --cognition -- CMD` — the run's external seats hosted in lockstep (MA-3b C-b2, C-b3; `ARC-383`).
//!
//! ```text
//! refusals     --cognition without --save, or with no external seat, before the world loads; a command
//!              that does not start
//! supervision  a clean exit; a child that dies mid-step, hangs at hello, writes garbage, submits six times
//!              or reports fatal: the run stops naming it, and the save resumes without the child
//! loop         two saved runs with one scripted child are identical; the same child slowed (a model's latency,
//!              a stall before reading a step) leaves an identical history (A-3); two submits at one instant
//!              both dispatch (A-4b); a handback runs the fallback at the same instant; the child is shown
//!              exactly the facts `mineworld perceived` exports for its seat (§4.3); what is on record reads as it
//!              does for `rule` and for a client (`records/mod.rs`)
//! ```
//!
//! The child is `tests/lockstep/stub_child.py`, standard library only, run with `-I` by the workspace's
//! interpreter: no model and no cognition package. The tests that start it need that interpreter, which the `core`
//! job does not install, so they are ignored with a reason and run by the `python` layer
//! (`scripts/ci_layer.py`), as Milestone D's are. The refusals start no child and run everywhere. The real
//! cognition process in lockstep is `cognition/lm-controller/tests/test_lockstep_run.py` (C-b5).
//!
//! The Ballot Room's folders, named so that a change in one selects this file too (`scripts/ci_impact.py`):
//! `worlds/ballot-room/configure`, `worlds/ballot-room/people`, `worlds/ballot-room/places`.

mod headless;
mod records;
mod support;

use std::path::{Path, PathBuf};
use std::process::Output;

use headless::{Tables, fresh, mineworld, stderr, stdout};
use serde_json::Value;

const MARKET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");
const CAFE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/social-cafe");
/// Alice on `lm`, falling back to `rule` (the bundle's decision list).
const ALICE_LM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../packaging/decisions/market-town-alice-lm.yaml"
);
/// A small room with one ballot, and Ada on `lm` there, falling back to a `rule` in favour of it.
const BALLOT_ROOM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/ballot-room");
const ADA_LM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/worlds/ballot-room/decisions-ada-lm.yaml"
);
/// Alice's entity id in Market Town, as facts write it.
const ALICE: &str = "10";
const NEEDS_PYTHON: &str =
    "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py";

fn stub() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lockstep/stub_child.py")
}

/// `run` Market Town with Alice on `lm`, saved in `save`, hosted by the stub child with `child` arguments.
fn hosted(save: &Path, days: &str, child: &[&str]) -> Output {
    hosted_in((MARKET, ALICE_LM), save, days, child)
}

/// As [`hosted`], in another world with its own decision list.
fn hosted_in((world, decisions): (&str, &str), save: &Path, days: &str, child: &[&str]) -> Output {
    let python = support::cognition::interpreter();
    let save = save.to_str().expect("UTF-8");
    let mut arguments = vec![
        "run",
        world,
        "--headless",
        "--seed",
        "7",
        "--days",
        days,
        "--save",
        save,
        "--decisions",
        decisions,
        "--cognition",
        "--",
        python.to_str().expect("UTF-8"),
        "-I",
    ];
    let script = stub();
    arguments.push(script.to_str().expect("UTF-8"));
    arguments.extend(child);
    mineworld(&arguments)
}

fn succeeded(output: &Output) -> String {
    assert!(
        output.status.success(),
        "run failed: {}\n{}",
        stderr(output),
        stdout(output)
    );
    stdout(output)
}

fn failed(output: &Output) -> String {
    assert!(
        !output.status.success(),
        "run succeeded: {}",
        stdout(output)
    );
    stderr(output)
}

/// The save resumes, and runs on, with no cognition process: its fallback drives Alice (QS24-12 stands).
fn resumes_without_the_child(save: &Path) {
    let output = mineworld(&[
        "run",
        MARKET,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--save",
        save.to_str().expect("UTF-8"),
        "--decisions",
        ALICE_LM,
    ]);
    let printed = succeeded(&output);
    assert!(printed.contains("resumed"), "{printed}");
    assert!(
        printed.contains("alice: lm → rule (run hosts no out-of-process model; its fallback leaves own-will acts \
             alone)"),
        "{printed}"
    );
}

fn history_line(printed: &str) -> &str {
    printed
        .lines()
        .find(|line| line.starts_with("history "))
        .expect("a history line")
}

#[test]
fn cognition_without_a_save_is_refused_before_the_world_loads() {
    let output = mineworld(&[
        "run",
        MARKET,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--decisions",
        ALICE_LM,
        "--cognition",
        "--",
        "no-such-program",
    ]);
    let said = failed(&output);
    assert!(said.contains("--cognition requires --save"), "{said}");
    assert!(
        stdout(&output).is_empty(),
        "no header: the world never loaded"
    );
}

#[test]
fn cognition_with_no_external_seat_is_refused_before_the_world_loads() {
    let save = fresh("lockstep-no-lm");
    let output = mineworld(&[
        "run",
        CAFE,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--save",
        save.to_str().expect("UTF-8"),
        "--cognition",
        "--",
        "no-such-program",
    ]);
    let said = failed(&output);
    assert!(
        said.contains("is assigned an out-of-process model"),
        "{said}"
    );
    assert!(!save.exists(), "nothing was created");
}

#[test]
fn a_command_that_does_not_start_is_named_and_the_save_resumes() {
    let save = fresh("lockstep-no-program");
    let output = mineworld(&[
        "run",
        MARKET,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--save",
        save.to_str().expect("UTF-8"),
        "--decisions",
        ALICE_LM,
        "--cognition",
        "--",
        "mineworld-no-such-cognition-program",
    ]);
    let said = failed(&output);
    assert!(
        said.contains("the cognition process `mineworld-no-such-cognition-program` did not start"),
        "{said}"
    );
    resumes_without_the_child(&save);
}

/// The instants of the steps the child was sent, from its log.
fn step_instants(frames: &Path) -> Vec<i64> {
    std::fs::read_to_string(frames)
        .expect("the child's log")
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a frame"))
        .filter(|frame| frame["t"] == "step")
        .map(|frame| frame["at"].as_i64().expect("an instant"))
        .collect()
}

/// The steps are in order, no instant twice; exactly `strides` of them are the 30 s stride instants with none left
/// out, and at least one more falls between two of those.
fn every_stride_instant_and_some_changes(stepped: &[i64], strides: usize) {
    assert!(stepped.windows(2).all(|pair| pair[0] < pair[1]), "in order");
    let first = stepped[0];
    let on: Vec<i64> = stepped
        .iter()
        .copied()
        .filter(|at| (at - first) % 30 == 0)
        .collect();
    assert_eq!(on.len(), strides, "the stride instants");
    assert!(on.windows(2).all(|pair| pair[1] - pair[0] == 30), "no gap");
    assert!(stepped.len() > strides, "no step where her state changed");
}

#[test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
fn a_clean_lockstep_run_says_so_and_two_runs_are_identical() {
    let _ = NEEDS_PYTHON;
    let (first, second) = (fresh("lockstep-twice-a"), fresh("lockstep-twice-b"));
    let child = ["--mode", "talk", "--every", "13"];
    let log = fresh("lockstep-twice-log");
    std::fs::create_dir_all(&log).expect("a log directory");
    let frames = log.join("frames.jsonl");
    let mut logged = child.to_vec();
    logged.extend(["--log", frames.to_str().expect("UTF-8")]);
    let one = succeeded(&hosted(&first, "2", &logged));
    let two = succeeded(&hosted(&second, "2", &child));
    assert!(
        one.contains("; alice: lm (lockstep cognition)"),
        "the header names the hosting: {one}"
    );
    assert!(!one.contains("run hosts no out-of-process model"), "{one}");
    let steps = one
        .lines()
        .find(|line| line.starts_with("lockstep "))
        .expect("a lockstep line");
    // Two days of a 30 s stride: Alice is stepped at every stride instant, and also where her own state changes
    // with time alone (`ARC-398`).
    let stepped = step_instants(&frames);
    assert!(
        steps.starts_with(&format!("lockstep   {} steps", stepped.len())),
        "{steps}"
    );
    every_stride_instant_and_some_changes(&stepped, 5_760);
    assert!(
        submits(&one) > 0,
        "the child's talk was dispatched: {steps}"
    );
    assert_eq!(history_line(&one), history_line(&two));
    Tables::read(&first).assert_same_history(&Tables::read(&second), "two lockstep runs");
}

#[test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
fn a_slow_child_leaves_the_same_history_as_a_fast_one() {
    let (fast, slow) = (fresh("lockstep-fast"), fresh("lockstep-slow"));
    let fast_out = succeeded(&hosted(&fast, "1", &["--mode", "talk", "--every", "61"]));
    let slow_out = succeeded(&hosted(
        &slow,
        "1",
        &[
            "--mode",
            "talk",
            "--every",
            "61",
            "--latency",
            "1",
            "--stall",
            "2",
        ],
    ));
    assert!(submits(&fast_out) > 0, "{fast_out}");
    assert_eq!(history_line(&fast_out), history_line(&slow_out));
    Tables::read(&fast)
        .assert_same_history(&Tables::read(&slow), "latency 0 s vs 1 s, stall 0 s vs 2 s");
}

#[test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
fn two_submits_at_one_instant_both_dispatch() {
    let save = fresh("lockstep-twice-one-instant");
    let printed = succeeded(&hosted(&save, "1", &["--mode", "twice", "--every", "7"]));
    assert!(printed.contains("faults     0"), "{printed}");
    // The step's line and the invitation submitted after it are both facts at the step's instant, in submit order.
    // (Two lines cannot be: the first holds the floor until it ends, `ARC-393`.)
    let hers: Vec<(i64, &str)> = Tables::read(&save)
        .facts
        .iter()
        .map(|(_, bytes)| serde_json::from_slice::<Value>(bytes).expect("a JSON fact"))
        .filter_map(|fact| {
            let at = fact["at"].as_i64().expect("an instant");
            let said = payload(&fact);
            match fact["event_type"].as_str()? {
                "spoke" => said["utterance"]
                    .as_str()?
                    .starts_with("stub line")
                    .then_some((at, "spoke")),
                "invited" => (said["inviter"]["entity"] == ALICE).then_some((at, "invited")),
                _ => None,
            }
        })
        .collect();
    let invitations: Vec<usize> = (0..hers.len())
        .filter(|&i| hers[i].1 == "invited")
        .collect();
    assert!(
        !invitations.is_empty(),
        "two facts at one instant: {hers:?}"
    );
    for i in invitations {
        assert!(
            i > 0 && hers[i - 1] == (hers[i].0, "spoke"),
            "the line first, then the invitation, at one instant: {hers:?}"
        );
    }
}

#[test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
fn a_handback_runs_the_fallback_at_the_same_instant() {
    let handed = fresh("lockstep-handback");
    let log = fresh("lockstep-handback-log");
    std::fs::create_dir_all(&log).expect("a log directory");
    let frames = log.join("frames.jsonl");
    let printed = succeeded(&hosted(
        &handed,
        "1",
        &[
            "--mode",
            "handback",
            "--every",
            "30",
            "--log",
            frames.to_str().expect("UTF-8"),
        ],
    ));
    let line = printed
        .lines()
        .find(|line| line.starts_with("lockstep "))
        .expect("a lockstep line");
    // Steps 1, 31, 61, … are handed back, counted over the stride instants and the instants at which her own state
    // changes with time alone (`ARC-398`).
    let stepped = step_instants(&frames);
    every_stride_instant_and_some_changes(&stepped, 2_880);
    let handbacks = stepped.len().div_ceil(30);
    assert!(
        line.ends_with(&format!(" {handbacks} handbacks (this invocation)")),
        "{line}"
    );
    let steps: Vec<Value> = std::fs::read_to_string(&frames)
        .expect("the child's log")
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a frame"))
        .filter(|frame| frame["t"] == "step")
        .collect();
    let alice = steps[0]["observation"]["observer"].clone();
    let handed_back: std::collections::BTreeSet<i64> = steps
        .iter()
        .step_by(30)
        .map(|step| step["at"].as_i64().expect("an instant"))
        .collect();
    // The stub submits nothing, so every request of Alice's is her fallback's, made at a handed-back instant.
    let requests: Vec<i64> = Tables::read(&handed)
        .journal
        .iter()
        .map(|(_, bytes)| serde_json::from_slice::<Value>(bytes).expect("a JSON journal entry"))
        .filter(|entry| entry["input"]["dispatch"]["intent"]["actor"] == alice)
        .map(|entry| {
            entry["input"]["dispatch"]["at"]
                .as_i64()
                .expect("the request's instant")
        })
        .collect();
    assert!(!requests.is_empty(), "the fallback acted for Alice");
    for at in &requests {
        assert!(
            handed_back.contains(at),
            "Alice's request at {at} is not at a handed-back step"
        );
    }
    // MC-0: each of those requests has exactly one `fallback` row in the host journal, by request id, at its instant,
    // with the cause and consult the stub's handback named; no row names any other request.
    journal_agrees_with_the_save(&handed, &alice);
    // A resumed run keeps them in agreement: no duplicate row, no row for a request the save does not hold.
    succeeded(&hosted(
        &handed,
        "2",
        &["--mode", "handback", "--every", "30"],
    ));
    journal_agrees_with_the_save(&handed, &alice);
}

/// `ARC-407`, in the Ballot Room: Ada's fallback, asked at every handback and in favour of the ballot, acts and never
/// votes. Handed back for a while and then answering, her model casts the one vote that is hers.
#[test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
fn a_handed_back_seat_votes_only_by_its_own_model() {
    let ballot = |mode: &str| {
        let save = fresh(&format!("lockstep-ballot-{mode}"));
        succeeded(&hosted_in(
            (BALLOT_ROOM, ADA_LM),
            &save,
            "1",
            &["--mode", mode, "--every", "1"],
        ));
        let intents: Vec<Value> = Tables::read(&save)
            .journal
            .iter()
            .map(|(_, bytes)| serde_json::from_slice::<Value>(bytes).expect("a JSON journal entry"))
            .map(|entry| entry["input"]["dispatch"]["intent"].clone())
            .collect();
        // Ada and Bo are the room's second and third entities.
        let votes = |actor: &str| -> Vec<u64> {
            intents
                .iter()
                .filter(|intent| {
                    intent["actor"] == actor && intent["payload"]["action_type"] == "vote"
                })
                .map(|intent| id_of(intent, "action_id"))
                .collect()
        };
        assert_eq!(votes("3").len(), 1, "{mode}: Bo, on `rule`, votes");
        let hers = votes("2");
        let by_fallback: Vec<u64> = journal_rows(&save)
            .iter()
            .filter(|row| row["kind"] == "fallback")
            .map(|row| id_of(row, "action"))
            .collect();
        assert!(!by_fallback.is_empty(), "{mode}: her fallback acts");
        assert!(
            hers.iter().all(|id| !by_fallback.contains(id)),
            "{mode}: her fallback cast none of {hers:?}"
        );
        hers.len()
    };
    assert_eq!(ballot("handback"), 0);
    assert_eq!(ballot("vote-late"), 1);
}

/// `T-21` (`pr-kb1-archive.md` §8, `ARC-410`): a scripted seat looks something up where it is kept and is given what
/// `rule` and a client on the wire are given, which `look_up.rs` holds to the same facts.
#[test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
fn a_scripted_seat_reads_what_is_on_record() {
    let room = records::Room::new("lockstep-look-up");
    let save = fresh("lockstep-look-up-save");
    let (world, decisions) = (room.world(), room.decisions("decisions-ada-lm.yaml"));
    succeeded(&hosted_in(
        (&world, &decisions),
        &save,
        "1",
        &["--mode", "take", "look-up", "--every", "40"],
    ));
    let hers = records::look_ups(&save, records::ADA);
    assert!(!hers.is_empty(), "she looked nothing up");
    records::each_is_that_look_up(&hers, "a scripted seat");
}

/// The stub's handback causes, cycled per handback (`stub_child.py` `CAUSES`).
const CAUSES: [&str; 4] = ["budget", "content", "disconnected", "stale"];

/// Every request of the save: (request id, actor, instant), in journal order.
fn dispatches(save: &Path) -> Vec<(u64, Value, i64)> {
    Tables::read(save)
        .journal
        .iter()
        .map(|(_, bytes)| serde_json::from_slice::<Value>(bytes).expect("a JSON journal entry"))
        .filter(|entry| !entry["input"]["dispatch"].is_null())
        .map(|entry| {
            let dispatch = &entry["input"]["dispatch"];
            let id = dispatch["intent"]["action_id"]
                .as_str()
                .expect("a request id")
                .parse()
                .expect("a number");
            let at = dispatch["at"].as_i64().expect("the request's instant");
            (id, dispatch["intent"]["actor"].clone(), at)
        })
        .collect()
}

fn journal_rows(save: &Path) -> Vec<Value> {
    std::fs::read_to_string(save.join("drivers.jsonl"))
        .expect("the host journal")
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a journal row"))
        .collect()
}

fn id_of(row: &Value, key: &str) -> u64 {
    row[key].as_str().expect("an id").parse().expect("a number")
}

/// Every request of Alice's in the save made by an invocation that hosted her (all her fallback's: the stub submits
/// nothing) is one `fallback` row of `<save>/drivers.jsonl` with the same id and instant, and every row is one of
/// them (MC-0 I-MC0-2). The hosted invocations are the `opened` rows that name seats, each up to the next `opened`.
fn journal_agrees_with_the_save(save: &Path, alice: &Value) {
    let rows = journal_rows(save);
    let mut opened: Vec<(u64, bool)> = rows
        .iter()
        .filter(|row| row["kind"] == "opened")
        .map(|row| {
            let seats = row["seats"].as_array().expect("seats");
            (id_of(row, "next_action"), !seats.is_empty())
        })
        .collect();
    opened.sort_unstable();
    let hosted = |id: u64| {
        opened
            .iter()
            .rev()
            .find(|(from, _)| *from <= id)
            .is_some_and(|(_, hosts)| *hosts)
    };
    let requests: std::collections::BTreeMap<u64, i64> = dispatches(save)
        .into_iter()
        .filter(|(id, actor, _)| actor == alice && hosted(*id))
        .map(|(id, _, at)| (id, at))
        .collect();
    let fallbacks: Vec<&Value> = rows
        .iter()
        .filter(|row| row["kind"] == "fallback")
        .collect();
    let journaled: std::collections::BTreeMap<u64, i64> = fallbacks
        .iter()
        .map(|row| {
            (
                id_of(row, "action"),
                row["at"].as_i64().expect("an instant"),
            )
        })
        .collect();
    assert_eq!(
        journaled.len(),
        fallbacks.len(),
        "a request journaled twice"
    );
    assert_eq!(journaled, requests, "the journal and the save disagree");
    for row in &fallbacks {
        assert_eq!(
            (&row["seat"], &row["entity"], &row["driver"], &row["model"]),
            (
                &Value::from("alice"),
                alice,
                &Value::from("fallback"),
                &Value::from("rule")
            ),
            "{row}"
        );
        let consult = row["consult"].as_u64().expect("a consult number");
        let cause = CAUSES[usize::try_from((consult - 1) / 30 % 4).expect("small")];
        assert_eq!(row["cause"], cause, "{row}");
    }
}

/// Red team C1 on #855: a row journaled before a kill (its request never reached the save), and a row whose id the
/// save gave another seat's request, are both dropped when the save is next run, with or without `--cognition`. The
/// sequence is a hosted run, the two forged rows, a resume **without** cognition (the journal is reconciled and an
/// `opened` row with no seats appended), then a resume with cognition: the journal and the save agree (M7).
#[test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
fn the_journal_is_reconciled_across_a_kill_and_a_resume_without_cognition() {
    let save = fresh("lockstep-reconcile");
    let handback = ["--mode", "handback", "--every", "30"];
    succeeded(&hosted(&save, "1", &handback));
    let rows = journal_rows(&save);
    let alice = rows
        .iter()
        .find(|row| row["kind"] == "fallback")
        .map(|row| row["entity"].clone())
        .expect("a fallback row");
    let requests = dispatches(&save);
    let next = requests
        .iter()
        .map(|(id, ..)| id + 1)
        .max()
        .expect("requests");
    let (other, ..) = requests
        .iter()
        .find(|(_, actor, _)| *actor != alice)
        .expect("another seat's request")
        .clone();
    let forged = |action: u64| {
        serde_json::json!({"kind": "fallback", "action": action.to_string(), "seat": "alice", "entity": alice,
            "at": 0, "driver": "fallback", "model": "rule", "cause": "budget", "consult": 1})
        .to_string()
    };
    let mut text = std::fs::read_to_string(save.join("drivers.jsonl")).expect("the journal");
    text.push_str(&format!("{}\n{}\n", forged(other), forged(next)));
    std::fs::write(save.join("drivers.jsonl"), text).expect("forged");

    let printed = succeeded(&mineworld(&[
        "run",
        MARKET,
        "--headless",
        "--seed",
        "7",
        "--days",
        "2",
        "--save",
        save.to_str().expect("UTF-8"),
        "--decisions",
        ALICE_LM,
    ]));
    assert!(printed.contains("resumed"), "{printed}");
    let after: Vec<Value> = journal_rows(&save);
    let named: Vec<u64> = after
        .iter()
        .filter(|row| row["kind"] == "fallback")
        .map(|row| id_of(row, "action"))
        .collect();
    assert!(
        !named.contains(&other),
        "a row naming another seat's request survived"
    );
    assert!(
        !named.contains(&next),
        "a row whose request never reached the save survived"
    );
    let last = after.last().expect("rows");
    assert_eq!(
        (&last["kind"], &last["seats"], id_of(last, "next_action")),
        (&Value::from("opened"), &serde_json::json!([]), next),
        "an invocation that hosts no seat says so"
    );

    succeeded(&hosted(&save, "3", &handback));
    journal_agrees_with_the_save(&save, &alice);
}

#[test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
fn the_child_is_shown_exactly_what_its_seat_perceived() {
    let save = fresh("lockstep-perceived");
    let log = fresh("lockstep-perceived-log");
    std::fs::create_dir_all(&log).expect("a log directory");
    let frames = log.join("frames.jsonl");
    succeeded(&hosted(
        &save,
        "1",
        &[
            "--mode",
            "talk",
            "--every",
            "200",
            "--log",
            frames.to_str().expect("UTF-8"),
        ],
    ));
    let shown: Vec<Value> = std::fs::read_to_string(&frames)
        .expect("the child's log")
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a frame"))
        .filter(|frame| frame["t"] == "step" || frame["t"] == "answer")
        .flat_map(|frame| frame["perceived"].as_array().cloned().unwrap_or_default())
        .collect();
    let exported = support::cognition::perceived(MARKET, save.to_str().expect("UTF-8"), "alice");
    // Every fact the seat perceived up to its last step, in log order, and nothing else. The child learns them
    // live and the export reads history, so the child's carry their owners' wordings and the export's none
    // (`ARC-396` choice 3); `worded_parity.rs` owns the comparison across paths.
    assert!(!shown.is_empty());
    assert!(exported.iter().all(|fact| fact.get("wording").is_none()));
    let unworded: Vec<Value> = shown
        .iter()
        .map(|fact| {
            let mut fact = fact.clone();
            fact.as_object_mut().expect("a fact").remove("wording");
            fact
        })
        .collect();
    assert_eq!(unworded.as_slice(), &exported[..shown.len()]);
    let last = support::cognition::id_of(&shown.last().expect("a fact")["id"]);
    assert!(
        exported[shown.len()..]
            .iter()
            .all(|fact| support::cognition::id_of(&fact["id"]) > last),
        "only facts after the last step were not yet shown"
    );
}

/// C-b2: each way a child can break the exchange stops the run with a named error, and the save resumes.
#[test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
fn a_broken_child_stops_the_run_by_name_and_the_save_resumes() {
    let cases: [(&str, &[&str], &str); 5] = [
        (
            "dies",
            &["--mode", "die-at", "--at", "40"],
            // The status reads `exit status: 3` on Unix and `exit code: 3` on Windows.
            "ended while `submit` or `done` for seat alice was awaited: exit",
        ),
        (
            "garbage",
            &["--mode", "garbage"],
            "broke the lockstep exchange: not a lockstep frame",
        ),
        (
            "six",
            &["--mode", "six"],
            "seat alice submitted more than 5 requests in one step",
        ),
        (
            "fatal",
            &["--mode", "fatal-at", "--at", "40"],
            "the cognition process stopped the run (seat alice): the stub's model is unavailable",
        ),
        (
            "hangs",
            &["--mode", "hang-hello"],
            "did not answer `hello` within 3 s",
        ),
    ];
    for (name, child, named) in cases {
        let save = fresh(&format!("lockstep-broken-{name}"));
        let python = support::cognition::interpreter();
        let script = stub();
        let mut arguments = vec![
            "run",
            MARKET,
            "--headless",
            "--seed",
            "7",
            "--days",
            "1",
            "--save",
            save.to_str().expect("UTF-8"),
            "--decisions",
            ALICE_LM,
            "--cognition",
            "--",
            python.to_str().expect("UTF-8"),
            "-I",
            script.to_str().expect("UTF-8"),
        ];
        arguments.extend(child);
        let output = std::process::Command::new(headless::BINARY)
            .args(&arguments)
            .env("MINEWORLD_COGNITION_HELLO_S", "3")
            .output()
            .expect("the binary runs");
        let said = failed(&output);
        assert!(said.contains(named), "{name}: {said}");
        if name == "dies" {
            // The planted exit code: `exit status: 3` on Unix, `exit code: 3` on Windows.
            assert!(
                said.lines()
                    .any(|line| line.contains(named) && line.trim_end().ends_with(": 3")),
                "{name}: the child's exit code 3 is named: {said}"
            );
        }
        resumes_without_the_child(&save);
    }
}

/// The submits of the `lockstep` line: the child's requests dispatched in this invocation.
fn submits(printed: &str) -> u64 {
    let line = printed
        .lines()
        .find(|line| line.starts_with("lockstep "))
        .expect("a lockstep line");
    line.split(", ")
        .nth(1)
        .and_then(|part| part.split(' ').next())
        .and_then(|count| count.parse().ok())
        .expect("a submit count")
}

/// A stored fact's own payload: the bytes of its JSON, as the save keeps them.
fn payload(fact: &Value) -> Value {
    let bytes: Vec<u8> =
        serde_json::from_value(fact["payload"]["payload"].clone()).expect("payload bytes");
    serde_json::from_slice(&bytes).expect("a JSON payload")
}

/// The authority rule holds on this path too: a request naming another person as its actor is refused
/// `actor_not_observer`, and nothing is dispatched for it (`NETWORKING.md` §2, `INV-1`).
#[test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
fn a_request_as_somebody_else_is_refused_and_not_dispatched() {
    let save = fresh("lockstep-impostor");
    let log = fresh("lockstep-impostor-log");
    std::fs::create_dir_all(&log).expect("a log directory");
    let frames = log.join("frames.jsonl");
    let printed = succeeded(&hosted(
        &save,
        "1",
        &[
            "--mode",
            "impostor",
            "--every",
            "13",
            "--log",
            frames.to_str().expect("UTF-8"),
        ],
    ));
    assert!(submits(&printed) > 0, "{printed}");
    let answers: Vec<Value> = std::fs::read_to_string(&frames)
        .expect("the child's log")
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a frame"))
        .filter(|frame| frame["t"] == "answer")
        .collect();
    assert!(!answers.is_empty());
    assert!(
        answers
            .iter()
            .all(|answer| answer["result"]["code"] == "actor_not_observer"),
        "{answers:?}"
    );
    let impostors = Tables::read(&save)
        .journal
        .iter()
        .map(|(_, bytes)| serde_json::from_slice::<Value>(bytes).expect("a JSON journal entry"))
        .filter_map(|entry| {
            let utterance = &entry["input"]["dispatch"]["intent"]["payload"]["payload"];
            let bytes: Vec<u8> = serde_json::from_value(utterance.clone()).ok()?;
            let said: Value = serde_json::from_slice(&bytes).ok()?;
            said["utterance"]
                .as_str()
                .filter(|words| words.starts_with("stub line"))
                .map(str::to_owned)
        })
        .count();
    assert_eq!(impostors, 0, "no stub line was dispatched");
}

/// A memory home that has absorbed facts past the save's newest is of another branch of history: refused by name.
#[test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
fn a_home_ahead_of_the_save_is_refused_by_name() {
    let save = fresh("lockstep-home-ahead");
    let said = failed(&hosted(
        &save,
        "1",
        &["--mode", "quiet", "--cursor", "999999999"],
    ));
    assert!(
        said.contains(
            "seat alice: the memory home has absorbed up to fact 999999999, past the save's newest"
        ),
        "{said}"
    );
}

/// A child that stops after a submit, before its step is done (a model that failed after its `walk-to`): the
/// resumed run steps that seat's instant again, so the cognition process can finish it there (red team 751 Q1).
#[test]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
fn a_step_stopped_after_a_submit_is_stepped_again_on_resume() {
    let save = fresh("lockstep-stopped-after-submit");
    let log = fresh("lockstep-stopped-after-submit-log");
    std::fs::create_dir_all(&log).expect("a log directory");
    let (first, second) = (log.join("first.jsonl"), log.join("second.jsonl"));
    let said = failed(&hosted(
        &save,
        "1",
        &[
            "--mode",
            "talk-then-fatal",
            "--every",
            "13",
            "--log",
            first.to_str().expect("UTF-8"),
        ],
    ));
    assert!(said.contains("failed after a submit"), "{said}");
    let frames = |path: &Path| -> Vec<Value> {
        std::fs::read_to_string(path)
            .expect("the child's log")
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("a frame"))
            .filter(|frame| frame["t"] == "step")
            .collect()
    };
    let stopped_at = frames(&first).last().expect("a step")["at"].clone();
    succeeded(&hosted(
        &save,
        "1",
        &["--mode", "quiet", "--log", second.to_str().expect("UTF-8")],
    ));
    assert_eq!(
        frames(&second).first().expect("a step")["at"],
        stopped_at,
        "the stopped instant is stepped again"
    );
}
