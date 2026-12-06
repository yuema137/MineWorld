//! A command whose reader has gone ends quietly (`mineworld … | head`), as conventional tools do.
//!
//! The pipe's read end is closed before the command starts, so its very first line meets a closed pipe on
//! every platform, with no race against the reader.

use std::io::{BufRead, BufReader};
use std::process::{Command, Output, Stdio};

const PACK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/social-cafe");
const TOWN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");

fn mineworld(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mineworld"))
        .args(arguments)
        .output()
        .expect("the mineworld binary runs")
}

/// The `history` line of a run's report: its fact count and fingerprint.
fn history(output: &Output) -> String {
    let report = String::from_utf8_lossy(&output.stdout);
    report
        .lines()
        .find(|line| line.starts_with("history "))
        .unwrap_or_else(|| panic!("a history line: {report}"))
        .to_owned()
}

#[test]
fn a_closed_reader_ends_the_command_quietly() {
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);

    let output = Command::new(env!("CARGO_BIN_EXE_mineworld"))
        .args(["validate", PACK])
        .stdout(Stdio::from(writer))
        .stderr(Stdio::piped())
        .output()
        .expect("the mineworld binary runs");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(141),
        "a closed reader ends the command with 128 + SIGPIPE; stderr: {stderr}"
    );
    assert!(stderr.is_empty(), "nothing is printed: {stderr}");
}

/// The control: with a reader, the same command succeeds, so the status above is the closed pipe's.
#[test]
fn the_same_command_with_a_reader_succeeds() {
    let output = mineworld(&["validate", PACK]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!output.stdout.is_empty());
}

/// `run --save … | head -1`: the reader goes after the header, while the run is still advancing the world.
/// The early exit runs no destructor, so the save must already be whole: every revision is committed in its
/// own SQLite transaction before the run prints again (`persistence/src/world.rs` `commit`), and a WAL save
/// survives the process ending (`Durability::ProcessCrash`). The interrupted save replays byte for byte, and
/// re-running the command finishes the same world as an uninterrupted run.
#[test]
fn a_run_cut_short_by_its_reader_leaves_a_save_that_replays_and_resumes() {
    let scratch = mineworld_test_support::scratch!(empty "closed-stdout-run");
    let save = scratch.path().join("save");
    let save = save.to_str().expect("a UTF-8 path");
    let run = [
        "run",
        TOWN,
        "--headless",
        "--seed",
        "7",
        "--days",
        "2",
        "--save",
        save,
    ];

    let mut child = Command::new(env!("CARGO_BIN_EXE_mineworld"))
        .args(run)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the mineworld binary runs");
    let mut header = String::new();
    BufReader::new(child.stdout.take().expect("stdout"))
        .read_line(&mut header)
        .expect("the header");
    // The reader is dropped here, before the first simulated day ends.
    assert!(header.starts_with("[mineworld] run "), "{header}");
    let cut = child.wait_with_output().expect("the run ends");
    let stderr = String::from_utf8_lossy(&cut.stderr);
    assert_eq!(cut.status.code(), Some(141), "stderr: {stderr}");
    assert!(stderr.is_empty(), "nothing is printed: {stderr}");

    let replay = mineworld(&["replay", TOWN, "--save", save]);
    assert!(
        replay.status.success()
            && String::from_utf8_lossy(&replay.stdout).contains("reproduced byte for byte"),
        "the interrupted save replays: {} {}",
        String::from_utf8_lossy(&replay.stdout),
        String::from_utf8_lossy(&replay.stderr)
    );

    let resumed = mineworld(&run);
    assert!(
        resumed.status.success(),
        "{}",
        String::from_utf8_lossy(&resumed.stderr)
    );
    assert!(
        String::from_utf8_lossy(&resumed.stdout).contains("resumed "),
        "the second run resumes the save"
    );
    let whole = mineworld(&["run", TOWN, "--headless", "--seed", "7", "--days", "2"]);
    assert_eq!(
        history(&resumed),
        history(&whole),
        "cut short and resumed is the same world as one uninterrupted run"
    );
}
