//! The 3D client draws other people walking at the world's speed × the time scale
//! (`pr-research-parity.md` §4.6, D-RP-7, M-a6; `ARC-391`). The check
//! (`clients/3d-spike/scripts/slice/drawn_speed_check.gd`) walks one real `SliceFigures` figure by a
//! scripted world at scales 1 and 12 and measures, against the wall clock, the drawn speed and the speed
//! its gait plays at, that the clip is the walk at both scales, and that the feet stay on the floor. It prints `PASS <case>` / `FAIL <case>`.
//!
//! The test starts Godot, so it is `#[ignore]`d: `cargo test` reports it as ignored, never as passed.
//!
//! ```text
//! cargo test -p mineworld-cli --test drawn_speed_3d -- --ignored
//! ```

mod godot2d;
mod godot3d;
mod headless;
mod support;

use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test drawn_speed_3d -- --ignored"]
fn other_people_are_drawn_at_the_worlds_speed_times_the_scale() {
    let godot = godot3d::imported();
    let client = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../clients/3d-spike");
    let output = Command::new(&godot)
        .args(["--headless", "--path"])
        .arg(&client)
        .args(["--script", "res://scripts/slice/drawn_speed_check.gd"])
        .output()
        .expect("Godot 4.7 runs (on PATH, or GODOT=...)");
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines().filter(|line| line.starts_with("EVIDENCE ")) {
        println!("MEASURED {line}");
    }
    let passed = stdout
        .lines()
        .filter(|line| line.starts_with("PASS "))
        .count();
    let failed: Vec<&str> = stdout
        .lines()
        .filter(|line| line.starts_with("FAIL "))
        .collect();
    assert!(
        output.status.success() && failed.is_empty(),
        "the drawn-speed check failed: {failed:?}\n{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        passed, 8,
        "every case ran (drawn speed, gait rate, walk clip and foot contact at 1x and 12x):\n{stdout}"
    );
}
