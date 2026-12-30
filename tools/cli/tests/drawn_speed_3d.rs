//! The 3D client draws other people walking at the world's speed × the time scale
//! (`pr-research-parity.md` §4.6, D-RP-7, M-a6; `ARC-391`). The check
//! (`clients/3d-spike/scripts/slice/drawn_speed_check.gd`) walks one real `SliceFigures` figure by a
//! scripted world at scales 1 and 12 and measures, against the wall clock, the drawn speed and the speed
//! its gait plays at, that the clip is the walk at both scales, and that the feet stay on the floor. It prints `PASS <case>` / `FAIL <case>`.
//!
//! The other test hosts a street 80 m long and lets the player run along it: what the keys report has to be let on by
//! the server at a fast scale too (#1050).
//!
//! The tests start Godot, so they are `#[ignore]`d: `cargo test` reports them as ignored, never as passed.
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

use godot2d::{World, tagged};
use serde_json::{Value, json};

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

/// `occupancy-town` with its street 80 m long, gus at the far end of it, and ben in the player's way or beside it.
/// `pace` is what the town states in `configure/movement.yaml`, if anything.
fn long_street(
    name: &str,
    ben_in_the_way: bool,
    pace: Option<&str>,
) -> (headless::Scratch, String) {
    let scratch = mineworld_test_support::scratch!(empty format!("{name}-town"));
    let town = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/worlds/occupancy-town");
    let copy = scratch.join("occupancy-town");
    for directory in ["people", "places"] {
        std::fs::create_dir_all(copy.join(directory)).expect("a directory");
        for file in std::fs::read_dir(town.join(directory)).expect("it reads") {
            let file = file.expect("a file");
            std::fs::copy(file.path(), copy.join(directory).join(file.file_name()))
                .expect("copied");
        }
    }
    std::fs::copy(town.join("world.yaml"), copy.join("world.yaml")).expect("copied");
    let change = |file: &str, from: &str, to: &str| {
        let text = std::fs::read_to_string(copy.join(file)).expect("it reads");
        assert_eq!(text.matches(from).count(), 1, "{file} has one {from}");
        std::fs::write(copy.join(file), text.replace(from, to)).expect("written");
    };
    change("places/street.yaml", "max: { x: 20000", "max: { x: 80000");
    change("people/gus.yaml", "x: 15000", "x: 72000");
    if !ben_in_the_way {
        change("people/ben.yaml", "y: 4500", "y: 3500");
    }
    if let Some(pace) = pace {
        change(
            "world.yaml",
            "\nplaces:\n",
            "\nconfigure:\n  - movement\n\nplaces:\n",
        );
        std::fs::create_dir_all(copy.join("configure")).expect("a directory");
        std::fs::write(copy.join("configure/movement.yaml"), pace).expect("written");
    }
    let path = copy.to_str().expect("a UTF-8 path").to_owned();
    (scratch, path)
}

/// #1050: at x12 a report could lie more than the server's stride from the one before it, and the body was put back
/// two metres; and keys held against a person, or with the run key, reported more often than the server's request budget
/// allows. In a town whose people may go only 1.5 times their walk, the run key goes no faster than that (`ARC-431`): at its own
/// 2.14 times the reach would be used up after ten seconds of the 72 m.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test drawn_speed_3d -- --ignored"]
async fn the_keys_reports_are_let_on_in_a_fast_world() {
    let slower = Some("fastest_to_walking_permille: 1500\nreach_seconds: 2\n");
    for (name, scale, ben_in_the_way, jog, pace) in [
        ("3d-long-street", "12", false, false, None),
        ("3d-long-street-ben", "12", true, false, None),
        ("3d-long-street-ben-8", "8", true, false, None),
        ("3d-long-street-jog", "8", false, true, None),
        ("3d-long-street-ben-jog", "8", true, true, None),
        ("3d-slower-town-jog", "1", false, true, slower),
        ("3d-slower-town-jog-4", "4", false, true, slower),
        ("3d-slower-town-jog-12", "12", false, true, slower),
    ] {
        let (_scratch, town) = long_street(name, ben_in_the_way, pace);
        // the sustained rate of the default budget, with half its burst: too many a second is refused within seconds
        let hosting = [
            "server",
            &town,
            "--time-scale",
            scale,
            "--request-budget",
            "10/10",
        ];
        let world = World::start(&hosting, None).await;
        let address = world.address;
        let steps = json!([{ "walk_near": godot2d::worlds::ids(&town)["gus"], "jog": jog }]);
        let (status, lines) = tokio::task::spawn_blocking(move || {
            let far = concat!(
                "--slice-far-field-file=",
                env!("CARGO_MANIFEST_DIR"),
                "/../../presentation/mineworld-default/3D/far_field/bodies-yard.yaml"
            );
            godot3d::play_in("occupancy-town", address, "sue", name, &steps, &[far])
        })
        .await
        .expect("the probe runs");
        assert!(status.success(), "{}", lines.join("\n"));
        let answers = tagged(&lines, "RESULT ");
        let refused: Vec<&Value> = answers
            .iter()
            .filter(|answer| answer["result"].get("accepted").is_none())
            .collect();
        println!(
            "MEASURED {name}: {} answers, {} refused",
            answers.len(),
            refused.len()
        );
        assert!(answers.len() > 20, "{name}: the player walked: {answers:?}");
        assert!(refused.is_empty(), "{name}: {refused:?}");
    }
}
