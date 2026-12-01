//! A player's close of the 3D client always closes (#609, #657 review). The close drains background
//! pipeline compilation before it quits (`SliceQuit.when_drained_closing`), so it must not depend on anything
//! that can fail first, and a second close after the closing cap quits at once (`SliceQuit.now`).
//!
//! The check (`clients/3d-spike/scripts/slice/close_check.gd`) runs headless in two modes. A window that cannot
//! close never exits, so each run has a time limit: a run still alive at the limit is killed and fails the test.
//! The test starts Godot, so it is `#[ignore]`d: `cargo test` reports it as ignored, never as passed.
//!
//! ```text
//! cargo test -p mineworld-cli --test client_3d_close -- --ignored --test-threads=1
//! ```

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Far beyond a headless close (well under a second) and the closing cap (3 s): only a close that hangs reaches it.
const LIMIT: Duration = Duration::from_secs(60);

/// Godot on PATH, or `GODOT`; the test refuses to pass without it.
fn godot() -> String {
    let binary = std::env::var("GODOT").unwrap_or_else(|_| "godot".to_owned());
    let found = Command::new(&binary)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    assert!(
        found,
        "Godot 4.7 is needed on PATH (or GODOT=...) to run the close check"
    );
    binary
}

/// Runs the check in `mode`; returns its exit code (`None` when it had to be killed at `LIMIT`) and its output.
fn close_check(mode: &str) -> (Option<i32>, String) {
    let client = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../clients/3d-spike");
    let mut child = Command::new(godot())
        .args(["--headless", "--path"])
        .arg(&client)
        .args(["--script", "res://scripts/slice/close_check.gd", "--"])
        .arg(format!("--mode={mode}"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Godot starts");
    // Read both streams while it runs, so a full pipe never holds the check back.
    let readers: Vec<_> = [
        child
            .stdout
            .take()
            .map(|s| Box::new(s) as Box<dyn Read + Send>),
        child
            .stderr
            .take()
            .map(|s| Box::new(s) as Box<dyn Read + Send>),
    ]
    .into_iter()
    .flatten()
    .map(|mut stream| {
        std::thread::spawn(move || {
            let mut text = String::new();
            stream.read_to_string(&mut text).map(|_| text)
        })
    })
    .collect();
    let began = Instant::now();
    let code = loop {
        if let Some(status) = child.try_wait().expect("the check's status") {
            break status.code();
        }
        if began.elapsed() > LIMIT {
            child.kill().expect("the hung check is killed");
            child.wait().expect("the killed check is reaped");
            break None;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let output = readers
        .into_iter()
        .map(|reader| {
            reader
                .join()
                .expect("a reader thread")
                .expect("the check's output")
        })
        .collect::<Vec<_>>()
        .join("\n");
    (code, output)
}

#[test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_3d_close -- --ignored"]
fn a_close_whose_overlay_fails_still_closes() {
    let (code, output) = close_check("overlay-fails");
    assert!(
        output.contains("close_check: the overlay runs and fails"),
        "the overlay never ran, so the check proves nothing:\n{output}"
    );
    assert_eq!(code, Some(0), "the close did not quit:\n{output}");
}

#[test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_3d_close -- --ignored"]
fn a_second_close_after_the_cap_quits_at_once() {
    let (code, output) = close_check("second-close");
    assert!(
        output.contains("[quit] a second close after the closing cap: quitting at once"),
        "the second close did not take the escape hatch:\n{output}"
    );
    assert_eq!(code, Some(0), "the second close did not quit:\n{output}");
}
