//! The needs rows of both clients, for the recorded observations, equal the hand-written oracles line for line
//! (S35 N-e2 C4, AC-S35-10 / AC-Ne-7; `pr-s35-ne-presentation.md` §6.2).
//!
//! The 3D probe (`clients/3d-spike/scripts/slice/needs_rows_probe.gd`) prints `ROWS <fixture> <locale> <json>` from the
//! builder the HUD uses, the 2D harness (`clients/2d/scripts/harness/needs_rows.gd`) from its panels. The oracles
//! `rows3d.<locale>.txt` and `rows.<locale>.txt` in `tests/fixtures/observations/needs/` were written by hand from the
//! fixtures. The 3D one holds the rows N-e owns (needs, asleep, the next part of the day); the 2D panels also show
//! the 13b agenda row, which the 3D HUD does not word (see the ledger's parity finding).
//!
//! The tests start Godot, so they are `#[ignore]`d: `cargo test` reports them as ignored, never as passed.
//!
//! ```text
//! cargo test -p mineworld-cli --test needs_rows_parity -- --ignored --test-threads=1
//! ```

use std::fs;
use std::path::Path;
use std::process::Command;

const FIXTURES: [&str; 5] = [
    "market-town-night",
    "commute-late",
    "commute-sleeper",
    "market-town-food-energy",
    "felt-hunger",
];
const LOCALES: [&str; 2] = ["en", "zh_Hans"];

/// Godot on PATH, or `GODOT`; the test refuses to pass without it.
fn godot() -> String {
    let binary = std::env::var("GODOT").unwrap_or_else(|_| "godot".to_owned());
    let found = Command::new(&binary)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    assert!(
        found,
        "Godot 4.7 is needed on PATH (or GODOT=...) to run the clients"
    );
    binary
}

/// Runs `script` of the client in `client` and compares the rows it prints, in each locale, with the oracle
/// `<oracle>.<locale>.txt`.
fn rows_equal_the_oracle(client: &str, script: &str, oracle: &str) {
    let godot = godot();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixtures = root.join("tests/fixtures/observations/needs");
    let output = Command::new(&godot)
        .args(["--headless", "--path"])
        .arg(root.join(client))
        .args(["--script", script, "--"])
        .arg(format!("--fixtures={}", fixtures.display()))
        .arg(format!("--names={}", FIXTURES.join(",")))
        .output()
        .expect("Godot runs");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{client}: the rows script failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    for locale in LOCALES {
        let written = fs::read_to_string(fixtures.join(format!("{oracle}.{locale}.txt")))
            .expect("the oracle is committed");
        let expected: Vec<&str> = written.lines().collect();
        let marker = format!(" {locale} ");
        let got: Vec<&str> = stdout
            .lines()
            .filter(|line| line.starts_with("ROWS ") && line.contains(&marker))
            .collect();
        assert_eq!(
            got.len(),
            FIXTURES.len(),
            "{client}, {locale}: one ROWS line per fixture"
        );
        assert_eq!(
            got, expected,
            "{client}, {locale}: the rows against {oracle}.{locale}.txt"
        );
    }
}

#[test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test needs_rows_parity -- --ignored"]
fn the_3d_needs_rows_equal_the_oracle_for_each_fixture_and_locale() {
    rows_equal_the_oracle(
        "clients/3d-spike",
        "res://scripts/slice/needs_rows_probe.gd",
        "rows3d",
    );
}

#[test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test needs_rows_parity -- --ignored"]
fn the_2d_needs_rows_equal_the_oracle_for_each_fixture_and_locale() {
    rows_equal_the_oracle("clients/2d", "res://scripts/harness/needs_rows.gd", "rows");
}
