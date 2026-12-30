//! The decision list through the real binary (`pr-dl-a-decision-list.md` C5; AC-DLa-1, -3, -5, -7, -11):
//!
//! ```text
//! no list           run's header and summary equal the base's, captured before DL-a changed any code
//! --seat-model      the header carries the decisions clause; lists that resolve alike print alike
//! refusals          --decisions, --seat-model, a pack's bad decisions.yaml — by file, line, column
//! server            --decisions without --town refused; with --town the town: statement carries it
//! decisions --json  the cognition process's document: models, memory per seat, key order (golden)
//! ```

mod support;

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use support::{INVITE, PACK, Server};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/decisions");

/// `mineworld <arguments>`: exit status, stdout, stderr.
fn mineworld(arguments: &[&str]) -> (bool, String, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new(env!("CARGO_BIN_EXE_mineworld"))
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .expect("the mineworld binary runs");
    (
        status.success(),
        String::from_utf8(stdout).expect("UTF-8"),
        String::from_utf8(stderr).expect("UTF-8"),
    )
}

/// Everything `run` printed before its `wall` line: a function of the pack, the seed, the age, the list
/// and the code.
fn without_wall(stdout: &str) -> String {
    stdout
        .lines()
        .filter(|line| !line.starts_with("wall "))
        .map(|line| format!("{line}\n"))
        .collect()
}

/// The header's decisions clause: `; decisions <digest> (…)…`, or `None`.
fn clause(stdout: &str) -> Option<String> {
    let header = stdout.lines().next()?;
    header
        .find("; decisions ")
        .map(|at| header[at..].to_owned())
}

fn digest_of(clause: &str) -> String {
    clause
        .trim_start_matches("; decisions ")
        .split(' ')
        .next()
        .expect("a digest")
        .to_owned()
}

/// A copy of Social Café in scratch (its directory named as the pack), with `world.yaml` extended and
/// extra files written; removed when dropped.
struct Cafe {
    root: PathBuf,
    _scratch: mineworld_test_support::Scratch,
}

impl Cafe {
    fn new(name: &str, world_yaml: &str, files: &[(&str, &str)]) -> Self {
        let scratch = mineworld_test_support::scratch!(empty name).within("social-cafe");
        let root = scratch.path().to_path_buf();
        copy_dir(Path::new(PACK), &root);
        let manifest = root.join("world.yaml");
        let text = std::fs::read_to_string(&manifest).expect("world.yaml reads");
        // `configure:` lines join the pack's own list (ARC-269: social-cafe configures calendar).
        std::fs::write(
            &manifest,
            mineworld_test_support::manifest::extended(&text, world_yaml),
        )
        .expect("world.yaml writes");
        for (relative, contents) in files {
            let path = root.join(relative);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
            std::fs::write(path, contents).expect("writes");
        }
        Self {
            root,
            _scratch: scratch,
        }
    }

    fn path(&self) -> &str {
        self.root.to_str().expect("UTF-8")
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");
    for entry in std::fs::read_dir(from).expect("the pack lists") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a type").is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("a copy");
        }
    }
}

/// A decision list written to scratch, for `--decisions`.
fn list_file(name: &str, contents: &str) -> (mineworld_test_support::Scratch, String) {
    let scratch = mineworld_test_support::scratch!(empty name);
    let path = scratch.path().join("decisions.yaml");
    std::fs::write(&path, contents).expect("writes");
    let text = path.to_str().expect("UTF-8").to_owned();
    (scratch, text)
}

/// AC-DLa-1 (= AC-DL-1): with no decisions: key and no flag, everything `run` prints before `wall` is
/// what the base binary printed — header line included, byte for byte. The golden was captured from
/// `origin/main @ 6306977` before any DL-a code existed (test rules §25). Re-captured by S26-a
/// (appearance's genesis facts); the diff is recorded in pr-s26a-appearance.md §15. Re-captured by
/// fix-activity-double-draw (ARC-151, the offered band no longer redraws leave and join); the diff is
/// recorded in pr-fix-activity-double-draw.md §10. Re-captured at the milestone F run from CI's own output
/// of this test (run 39404483002, head 58fb4d48), after S29's places, LE, S35, ARC-269 and S34-c1's
/// posture moved the café. Re-captured at the milestone fd-1026 run (40403074977, head 30021293; its
/// Windows output of this test matches the local capture byte for byte): the merges since milestone F
/// (among them S29's station places, LE, S35 N-f/N-g's doorways and give-way) moved the café; the
/// golden already differed at b13b8ade, before S35 N-f merged. Re-captured by PR world-begins (ARC-371,
/// 2026-11-27): Social Café now begins at 07:00, so every day's count moves; captured from this build's
/// own `run` on the merge with main 8745f572. Re-captured by PR PDN (ARC-363): Social Café names its
/// nine places, so genesis gains nine `place-named` facts and every day's count is exactly 9 higher, with
/// a `facts place-named 9` line; nothing else moved (pr-pdn §7). Re-captured for #576 (bodies v9: walkers
/// route round seated people, `systems/bodies/src/system.rs` VERSION 9), which PDN's capture predated:
/// days 1–4 are unchanged and the counts move from day 5; taken from CI's own output of this test on Linux
/// (milestone run 46355920823, head 8dc2c877, #613). Re-captured by S34-d1 #551 (the rest band: residents
/// sit) and again by fix/rest-band-group-activity (D-d1-4: the band never acts for a group-activity member),
/// from this build's own `run`. Re-captured by AD-a (action-duration D-AD-1, 2026-12-05): every
/// conversation now ends with a `conversation-ended` fact, so each day's count moves by the conversations
/// ended that day and a `facts conversation-ended 5514` line appears (here as many as `conversation-started`;
/// not a rule: a run may end with a conversation open); every
/// consult, request and activity line is unchanged; from this build's own `run`. Re-captured by #733 (F-Ni-4,
/// bodies v12: R2 makes room for an idle person hemmed in by idle people): days 1–11 are unchanged; the first
/// chained give-way of this run is on day 12 at 09:46:30 (in the café, a person in a walker's corridor and a
/// neighbour who stood outside it moving at one instant), and the counts move from day 12 on (`gave-way`
/// 6574 → 6335, `stopped-short` 1685 → 1662, and the consults and activities that follow); from this
/// build's own `run`. Re-captured by HOME-b (`ARC-388`, pr-home-pack.md §12): Social Café enables `home`
/// and eleven people have a `home:` section, so genesis gains 11 system-internal `housed` facts, every
/// day's count is exactly 11 higher, a `facts housed 11` line appears and the `history` line moves;
/// nothing else moved (the normalized fact comparison of pr-home-pack.md §18); from this build's own
/// `run` on main 672c2003.
/// Re-captured by CC-a #815 (`pr-conversation-closings.md`, `ARC-390`, conversation v7) on main 3066650a:
/// `conversation-ended` gains its `how`, so only the history fingerprint moves (bf821ce783ed582a →
/// a8571c7716f760ff, 125 180 facts both); every day, facts, consult, request and activity line is unchanged
/// (V4); from this build's own `run`.
/// Re-captured by RP-b1 (`pr-research-parity.md` §14.2, `ARC-392`) on `impl/rp-b1-cadence` a3012f456. Rule's
/// initiatives are world-time rates on one joint roll (operator ruling A, whose 900 s outcome distribution matches the
/// base's: `evidence/research-parity/distribution-20261213.txt`), and an addressed seat answers one second after the
/// line. Consults go from 85 343 to 102 943, the reply consults. Conversations are fewer and longer: 5 597 → 3 503
/// started, 8 541 → 13 581 lines. Walks rise from 11 337 to 13 489. From this build's own `run`.
/// Re-captured by CC-d (`pr-cc-d-speaking-time.md` c6, `ARC-393`): a line takes speaking time, its speaker holds
/// the floor, silence counts from its end, and an addressed seat's reply consult falls at the line's end. Lines
/// 13 581 → 12 255, conversations 3 503 → 3 552 started, consults 102 943 → 102 440, walks 13 489 → 13 441; no
/// `talk` is refused `Busy` (in-process seats reply at `until`). From this build's own `run`.
/// Re-captured 2026-12-22 by CC-d after merging main bf0ec80c5 (LT-a #851, `ARC-394`: movement v4, `walk-ended`
/// schema 2, whose version is part of every such fact's stored bytes): only the history fingerprint moves
/// (0d6f3dba682dadf9 → db70f94ef580656c, 137 680 facts both); every day, facts, consult, request and activity line
/// is unchanged. From this build's own `run`.
/// Re-captured 2026-12-22 by RP-a (`pr-research-parity.md` §4.10, `ARC-391`) on its merge with CC-d (`efd1b15a7`): a walk
/// is movement's world-time Process at 1.34 m/s and `walk-step` is gone. Consults 102 440 → 45 247 (the 58 571
/// `walk-step` requests leave), walks 13 441 → 13 634, lines 12 255 → 12 562, `stopped-short` 1 833 → 917; no `kick` or
/// `throw` is drawn in these 30 days (3 and 2 before). From this build's own `run`.
/// Re-captured 2026-12-23 by RP-a after merging main 3402ec52d and #877 (#873's fix): a line is answerable from the
/// instant it ends, so `rule` answers lines it used to miss. Lines 12 562 → 13 319, consults 45 247 → 46 041, walks
/// 13 634 → 13 642. From this build's own `run`.
/// Re-captured 2026-12-24 by MT-2 (`pr-mt2-drive-occasions.md` T-20, `ARC-398`) on its merge with main dc0273b48: the
/// report gains one `occasions` line for each of the eleven seats. No other line moves, the history fingerprint among
/// them. From this build's own `run`.
/// Re-captured 2026-12-29 by #1105 (`ARC-75` amendment 3; bodies v14): a route goes round a person as a round body and
/// no longer round a square. Consults 46 041 → 45 995, walks 13 642 → 13 500, conversations 3 526 → 3 589 started,
/// `stopped-short` 1 050 → 1 174, facts 138 074 → 138 383. From this build's own `run`.
/// Re-captured 2026-12-29 by #1187 with #1204 (#1169; world data only): the café's stools face its ledge, which is
/// 250 mm deep and no longer 340. Consults 45 995 → 45 778, walks 13 500 → 13 682, conversations 3 589 → 3 554 started, `stopped-short`
/// 1 174 → 976, facts 138 383 → 138 058. From this build's own `run`.
#[test]
fn with_no_decision_list_run_prints_what_the_base_printed() {
    let (ok, stdout, stderr) =
        mineworld(&["run", PACK, "--headless", "--seed", "7", "--days", "30"]);
    assert!(ok, "{stderr}");
    let golden =
        std::fs::read_to_string(Path::new(FIXTURES).join("social-cafe-seed-7-30-days.txt"))
            .expect("the golden reads");
    assert_eq!(without_wall(&stdout), golden);
    assert_eq!(clause(&stdout), None, "no list in effect, no clause");
}

/// AC-DLa-3, -5, -7: a list in effect prints its digest; three lists that resolve every seat to `rule` —
/// a flag, an operator file, the pack's own file — print the same digest and run the same world as no
/// list; removing the pack's key runs AC-DLa-1's world.
#[test]
fn lists_that_resolve_alike_print_alike_and_run_the_same_world() {
    let days = ["--headless", "--seed", "7", "--days", "3"];
    let run = |pack: &str, extra: &[&str]| {
        let mut arguments = vec!["run", pack];
        arguments.extend_from_slice(&days);
        arguments.extend_from_slice(extra);
        let (ok, stdout, stderr) = mineworld(&arguments);
        assert!(ok, "{arguments:?}: {stderr}");
        stdout
    };
    let plain = run(PACK, &[]);
    let flagged = run(PACK, &["--seat-model", "alice=rule"]);
    let (_file, file) = list_file("decisions-operator", "default: rule\n");
    let operated = run(PACK, &["--decisions", &file]);
    let cafe = Cafe::new(
        "decisions-pack",
        "decisions: decisions.yaml\n",
        &[(
            "decisions.yaml",
            "models:\n  rule: {}\nassign:\n  - { seat: alice, model: rule }\n",
        )],
    );
    let packed = run(cafe.path(), &[]);

    let flag_clause = clause(&flagged).expect("a flag puts a list in effect");
    assert!(flag_clause.ends_with(" (11 rule)"), "{flag_clause}");
    let digest = digest_of(&flag_clause);
    assert_eq!(digest.len(), 16, "{flag_clause}");
    for (what, stdout) in [
        ("--decisions", &operated),
        ("the pack's decisions.yaml", &packed),
    ] {
        assert_eq!(
            clause(stdout).map(|clause| digest_of(&clause)),
            Some(digest.clone()),
            "{what}"
        );
    }
    // Everything after the header is the same world: every seat is still `rule`.
    let body = |stdout: &str| {
        without_wall(stdout)
            .lines()
            .skip(1)
            .collect::<Vec<_>>()
            .join("\n")
    };
    for stdout in [&flagged, &operated, &packed] {
        assert_eq!(body(stdout), body(&plain));
    }
    // A memory: section enters the digest; a changed memory parameter changes it.
    let digest_with = |memory: &str| {
        let (_scratch, file) = list_file("decisions-memory", memory);
        let (ok, stdout, stderr) = mineworld(&["decisions", PACK, "--decisions", &file, "--json"]);
        assert!(ok, "{stderr}");
        let document: serde_json::Value = serde_json::from_str(&stdout).expect("JSON");
        document["digest"].as_str().expect("a digest").to_owned()
    };
    let three = digest_with("memory:\n  default: { policy: decay, parameters: { days: 3 } }\n");
    assert_ne!(three, digest);
    assert_ne!(
        three,
        digest_with("memory:\n  default: { policy: decay, parameters: { days: 4 } }\n")
    );
}

/// AC-DLa-2/-5 through the binary: each refusal names the file, line and column, or the flag.
#[test]
fn refusals_name_the_file_line_and_column_or_the_flag() {
    let (_file, file) = list_file("decisions-bad", "models:\n  mystery: {}\n");
    let (ok, _, stderr) = mineworld(&[
        "run",
        PACK,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--decisions",
        &file,
    ]);
    assert!(!ok);
    assert!(
        stderr.contains(&format!(
            "[mineworld] --decisions: {file}:2:3: models: 'mystery' is not a model this build \
             installs; it installs: rule"
        )),
        "{stderr}"
    );
    let (ok, _, stderr) = mineworld(&[
        "run",
        PACK,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--seat-model",
        "otto=rule",
    ]);
    assert!(!ok);
    assert!(
        stderr.contains("[mineworld] --seat-model otto=rule: this world offers no such seat"),
        "{stderr}"
    );
    let (ok, _, stderr) = mineworld(&[
        "run",
        PACK,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--seat-model",
        "alice=mystery",
    ]);
    assert!(!ok);
    assert!(
        stderr
            .contains("'mystery' is not a model this build installs; it installs: rule, motivated"),
        "{stderr}"
    );
    let cafe = Cafe::new(
        "decisions-pack-bad",
        "decisions: decisions.yaml\n",
        &[(
            "decisions.yaml",
            "assign:\n  - { seat: otto, model: rule }\n",
        )],
    );
    for command in ["validate", "decisions"] {
        let (ok, _, stderr) = mineworld(&[command, cafe.path()]);
        assert!(!ok, "{command}");
        assert!(
            stderr.contains(":2:13: assign entry 1: 'otto' is a person but not a seat"),
            "{command}: {stderr}"
        );
    }
    let missing = Cafe::new("decisions-pack-missing", "decisions: decisions.yaml\n", &[]);
    let (ok, _, stderr) = mineworld(&["validate", missing.path()]);
    assert!(!ok);
    assert!(
        stderr.contains("decisions: names decisions.yaml, which does not exist"),
        "{stderr}"
    );
}

/// `validate` reports a pack's decision list in one line, and nothing new for a pack without one.
#[test]
fn validate_reports_the_list_only_when_the_pack_names_one() {
    let (ok, stdout, stderr) = mineworld(&["validate", PACK]);
    assert!(ok, "{stderr}");
    assert!(!stdout.contains("decisions"), "{stdout}");
    let cafe = Cafe::new(
        "decisions-validate",
        "decisions: decisions.yaml\n",
        &[(
            "decisions.yaml",
            "assign:\n  - { seat: alice, model: rule }\n  - { seat: bob, model: rule }\n",
        )],
    );
    let (ok, stdout, stderr) = mineworld(&["validate", cafe.path()]);
    assert!(ok, "{stderr}");
    assert!(
        stdout.contains("\n  decisions  2 assignment(s), default rule\n"),
        "{stdout}"
    );
}

/// AC-DLa-11 (QFGb-1): the document the cognition process reads, for a pack whose list assigns by class
/// and by seat and has a memory: section — every seat's model and memory choice, seat > class >
/// default, an unknown policy id passed through, each source the winning entry's position — against a
/// golden written by hand from the fixture's text. The digest, which no hand computes, is the one `run`
/// prints for the same list.
#[test]
fn the_decisions_document_is_the_golden() {
    let classes = "- { class: residents, of: person, tag: resident }\n";
    let memory = std::fs::read_to_string(Path::new(FIXTURES).join("memory.yaml")).expect("reads");
    let cafe = Cafe::new(
        "decisions-json",
        "configure:\n  - classes\ndecisions: decisions.yaml\n",
        &[
            ("configure/classes.yaml", classes),
            ("decisions.yaml", &memory),
        ],
    );
    let (ok, stdout, stderr) = mineworld(&["decisions", cafe.path(), "--json"]);
    assert!(ok, "{stderr}");
    let document: mineworld_decision::ResolvedDecisionsJson =
        serde_json::from_str(&stdout).expect("the typed document reads back");
    let (ok, run, stderr) = mineworld(&[
        "run",
        cafe.path(),
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
    ]);
    assert!(ok, "{stderr}");
    assert_eq!(
        clause(&run).map(|clause| digest_of(&clause)),
        Some(document.digest.clone())
    );
    let golden = std::fs::read_to_string(Path::new(FIXTURES).join("memory.json"))
        .expect("the golden reads")
        .replace("<digest>", &document.digest);
    assert_eq!(stdout, golden);

    let (ok, stdout, stderr) = mineworld(&["decisions", PACK, "--json"]);
    assert!(ok, "{stderr}");
    let plain: mineworld_decision::ResolvedDecisionsJson =
        serde_json::from_str(&stdout).expect("reads");
    assert_eq!(plain.seats.len(), 11);
    assert!(
        plain
            .seats
            .iter()
            .all(|seat| seat.memory.is_none() && seat.model.id.as_deref() == Some("rule")),
        "no list: every seat rule, every memory null"
    );
}

/// QDLa-1: `server` refuses --decisions and --seat-model without --town, and a seat named by both
/// --agent and --seat-model, before it binds.
#[test]
fn server_refuses_decision_flags_it_could_not_use() {
    let (_file, file) = list_file("decisions-server", "default: rule\n");
    for (arguments, said) in [
        (
            vec![
                "server",
                PACK,
                "--invite",
                INVITE,
                "--decisions",
                file.as_str(),
            ],
            "[mineworld] --decisions: decisions choose how in-server seats decide; add --town",
        ),
        (
            vec![
                "server",
                PACK,
                "--invite",
                INVITE,
                "--seat-model",
                "alice=rule",
            ],
            "[mineworld] --seat-model: decisions choose how in-server seats decide; add --town",
        ),
        (
            vec![
                "server",
                PACK,
                "--invite",
                INVITE,
                "--town",
                "--agent",
                "alice",
                "--seat-model",
                "alice=rule",
            ],
            "seat 'alice' is also an --agent",
        ),
    ] {
        let (ok, stdout, stderr) = mineworld(&arguments);
        assert!(!ok, "{arguments:?}");
        assert!(stderr.contains(said), "{arguments:?}: {stderr}");
        assert!(
            !stdout.contains("listening"),
            "refused before binding: {stdout}"
        );
    }
}

/// SD-DLa-13/-14: `server --town --decisions` starts, drives its seats, and its town: statement ends
/// with the same clause `run` prints for that list.
#[tokio::test]
async fn a_hosted_town_with_a_decision_list_states_its_digest() {
    let (_file, file) = list_file("decisions-town", "default: rule\n");
    let (_ok, run, stderr) = mineworld(&[
        "run",
        PACK,
        "--headless",
        "--seed",
        "0",
        "--days",
        "1",
        "--decisions",
        &file,
    ]);
    let expected = clause(&run).unwrap_or_else(|| panic!("run prints the clause: {stderr}"));
    let (server, output) = Server::start_captured(
        &[
            "server",
            PACK,
            "--town",
            "--invite",
            INVITE,
            "--decisions",
            &file,
        ],
        None,
    )
    .await;
    let deadline = Instant::now() + Duration::from_secs(30);
    let town = loop {
        if let Some(line) = output
            .stdout()
            .into_iter()
            .find(|line| line.contains("driven in-server"))
        {
            break line;
        }
        assert!(
            Instant::now() < deadline,
            "no town line: {:?}",
            output.stdout()
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert!(
        // TW-c D-TWc-3: `--pace` is `--cadence` (QTW-13); the digest clause is unchanged.
        town.ends_with(&format!("(town: seed 0, cadence 5 wall s{expected})")),
        "{town}"
    );
    assert!(town.contains("11 seat(s) driven in-server"), "{town}");
    drop(server);
}
