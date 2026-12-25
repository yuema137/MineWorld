//! S34-f C4 (AC-34f-1): **another person sits and stands, and the 3D client draws it as the server records it**
//! (`pr-s34f-3d-sit-stand.md` §5.4, §9).
//!
//! ```text
//! mineworld server worlds/social-cafe --save DIR                          the world, persisted
//! godot clients/3d-spike … --slice-observe [--observe-here] --seat=wanderer the real 3D client, on the street (or
//!                                                                         in its own place), logging its figures
//! godot clients/2d … --drive=steps --seat=visitor                         the real 2D client: click a seat,
//!                                                                         walk, sit; stand from its own menu
//! ```
//!
//! The sitter is a person driven through the normal server path (the 2D client's own seat clicks: the shared
//! walk-then-sit chain, `sit {point}`, `stand {}`); nothing in the 3D client is told anything. The server's
//! save is the oracle: its `sat-down` and `stood-up` facts for the sitter, against the 3D client's
//! `[figures]` lines for that person — `SIT_DOWN` then `SAT` (the recorded clip played to its end) after the
//! fact `sat-down`, `STAND_UP` then `STOOD` after `stood-up`, in that order, and no `CUT` for them. The
//! point is one the 3D client animates (its pelvis behind its point; §5.4); the test names it, the probe
//! resolves it from disclosure.
//!
//! It needs Godot 4.7 for both clients, so it is `#[ignore]`d:
//!
//! ```text
//! cargo test -p mineworld-cli --test client_3d_sit_observer -- --ignored --test-threads=1
//! ```

mod godot2d;
mod godot3d;
mod headless;
mod support;

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use godot2d::worlds::{facts, id, start};
use godot2d::{SLICE_3D_CI, World, passed};
use serde_json::json;
use support::{INVITE, SaveDir};

/// The 3D observer: its printed lines, gathered as they come.
struct Observer {
    child: Child,
    lines: Arc<Mutex<Vec<String>>>,
}

impl Observer {
    fn spawn(server: std::net::SocketAddr, scene: &Scene, until: &std::path::Path) -> Self {
        let mut child = Command::new(godot3d::imported())
            .args([
                "--headless",
                "--path",
                godot3d::PROJECT,
                "res://scenes/slice.tscn",
                "--",
            ])
            .arg("--slice-observe")
            .args(scene.observe_here.then_some("--observe-here"))
            .arg(format!("--server={server}"))
            .arg(format!("--seat={}", scene.observer_seat))
            .arg(format!("--world-key={}", scene.world))
            .arg(format!("--invite={INVITE}"))
            .arg("--nickname=observer-3d")
            .arg("--settings=none")
            .arg(format!(
                "--observe-until={}",
                until.to_str().expect("UTF-8")
            ))
            .arg("--watch=600")
            .args(SLICE_3D_CI)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("godot runs");
        let lines = Arc::new(Mutex::new(Vec::new()));
        for (stream, tag) in [
            (
                Box::new(child.stdout.take().expect("piped")) as Box<dyn std::io::Read + Send>,
                "",
            ),
            (
                Box::new(child.stderr.take().expect("piped")) as Box<dyn std::io::Read + Send>,
                "[stderr] ",
            ),
        ] {
            let sink = Arc::clone(&lines);
            std::thread::spawn(move || {
                for line in BufReader::new(stream).lines().map_while(Result::ok) {
                    eprintln!("[3d] {tag}{line}");
                    sink.lock().expect("lines").push(format!("{tag}{line}"));
                }
            });
        }
        Self { child, lines }
    }

    fn lines(&self) -> Vec<String> {
        self.lines.lock().expect("lines").clone()
    }

    async fn until(&self, what: &str, done: impl Fn(&[String]) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(240);
        while !done(&self.lines()) {
            assert!(
                Instant::now() < deadline,
                "the 3D observer never {what}:\n{}",
                self.lines().join("\n")
            );
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }

    async fn finish(mut self) -> Vec<String> {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            if self.child.try_wait().expect("waitable").is_some() {
                break;
            }
            if Instant::now() > deadline {
                let _ = self.child.kill();
                let _ = self.child.wait();
                panic!("the 3D observer hung:\n{}", self.lines().join("\n"));
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        self.lines()
    }
}

/// The position of the first line after `from` that is exactly `[figures] <what> <person>`.
fn figure_line(lines: &[String], from: usize, what: &str, person: &str) -> Option<usize> {
    let wanted = format!("[figures] {what} {person}");
    lines
        .iter()
        .skip(from)
        .position(|l| l == &wanted)
        .map(|i| i + from)
}

/// AC-34f-1 on the observer's lines: SIT_DOWN, SAT, STAND_UP, STOOD for `person`, in that order, and no CUT.
fn drawn_in_order(lines: &[String], person: &str) -> Result<(), String> {
    if let Some(cut) = lines
        .iter()
        .find(|l| l.starts_with(&format!("[figures] CUT {person}")))
    {
        return Err(format!("the sitter's seat was cut: {cut}"));
    }
    let mut at = 0;
    for what in ["SIT_DOWN", "SAT", "STAND_UP", "STOOD"] {
        at = figure_line(lines, at, what, person)
            .ok_or_else(|| format!("no {what} {person} after line {at}"))?;
    }
    Ok(())
}

/// AC-34f-1 in Social Café: the observer stands on the street where its seat starts, the sitter walks out
/// through the café's door and sits on the street bench. (The café's chairs are `cut` until S34-f2: their pelvis is
/// in front of or to the side of their point, `SliceSeating.slide_of`, D-s6-2.)
#[tokio::test]
#[ignore = "requires Godot 4.7: cargo test -p mineworld-cli --test client_3d_sit_observer -- --ignored"]
async fn a_3d_client_draws_another_person_sit_down_and_stand_up() {
    seen_sitting(&Scene {
        world: "social-cafe",
        // ivan starts on the street; the probe's straight walk out of the café is stopped by the window stools
        observer_seat: "ivan",
        observe_here: true,
        sitter_seat: "visitor",
        point: "street-bench-north.2",
        walk_into: Some("street"),
    })
    .await;
}

/// AC-34f-1 in Lakeside: the observer stands on the pier (nils starts there); the sitter walks in from the
/// cottages through the lane (the 2D harness's `walk_into`) and sits on the pier bench.
#[tokio::test]
#[ignore = "requires Godot 4.7: cargo test -p mineworld-cli --test client_3d_sit_observer -- --ignored"]
async fn a_3d_client_draws_another_person_sit_down_and_stand_up_on_the_pier() {
    seen_sitting(&Scene {
        world: "lakeside",
        observer_seat: "nils",
        observe_here: true,
        sitter_seat: "alba",
        point: "pier-bench.2",
        walk_into: Some("pier"),
    })
    .await;
}

/// One world's run: who watches, who sits where, and the place the sitter first walks into (if any).
struct Scene {
    world: &'static str,
    observer_seat: &'static str,
    /// the observer stays in its own place (`--observe-here`) instead of walking out onto the street
    observe_here: bool,
    sitter_seat: &'static str,
    /// a point the 3D client animates: its pelvis lies behind the point on its facing line (§5.4, D-s6-2)
    point: &'static str,
    walk_into: Option<&'static str>,
}

async fn seen_sitting(scene: &Scene) {
    let pack = format!(
        "{}/../../worlds/{}",
        env!("CARGO_MANIFEST_DIR"),
        scene.world
    );
    // every scratch this run writes is named after its world, so the two scenes' tests never share one (the red
    // team, re-check of 0479b908: with one name they collided unless run with `--test-threads=1`)
    let tag = format!("s34f-sit-observer-{}", scene.world);
    let save = SaveDir::new(&tag);
    // the repository's pack roots, as an operator gives them: Lakeside requires packs outside the build (ARC-54)
    let roots: Vec<String> = ["entities", "presentation/mineworld-default"]
        .iter()
        .map(|root| format!("{}/../../{root}", env!("CARGO_MANIFEST_DIR")))
        .collect();
    let mut served = vec!["server", pack.as_str(), "--save", save.path()];
    for root in &roots {
        served.extend(["--packs", root.as_str()]);
    }
    let world = World::start(&served, None).await;

    let scratch = mineworld_test_support::scratch!(empty format!("{tag}-done"));
    let done = scratch.join("done");
    let observer = Observer::spawn(world.address, scene, &done);
    observer
        .until("stood ready", |l| {
            l.iter().any(|x| x.starts_with("OBSERVE READY "))
        })
        .await;

    let mut steps: Vec<serde_json::Value> = scene
        .walk_into
        .map(|tag| json!({"walk_into": tag}))
        .into_iter()
        .collect();
    steps.extend(
        json!([
            {"click_sit": scene.point},
            {"await": {"component": "posture-state"}},
            {"report_posture": true},
            // stands only once the observer has drawn the sitting-down clip to its end (the test writes the mark)
            {"after": "drawn-seated"},
            {"open": "self"},
            {"choose": {"action_type": "stand"}},
            {"await": {"component": "posture-state", "present": false}},
            {"report_posture": true}
        ])
        .as_array()
        .cloned()
        .expect("an array"),
    );
    let world_key = format!("--world-key={}", scene.world);
    let sync = format!("--sync={}", scratch.to_str().expect("UTF-8"));
    let (drive, _steps) = start(
        world.address,
        scene.sitter_seat,
        &format!("{tag}-steps"),
        &serde_json::Value::Array(steps),
        &["--presentation=none", "--settings=none", &world_key, &sync],
    );
    observer
        .until("drew a person seated", |l| {
            l.iter().any(|x| x.starts_with("[figures] SAT "))
        })
        .await;
    std::fs::write(scratch.join("drawn-seated"), b"seated").expect("the mark is written");
    let (status, said) = drive.finish().await;
    assert!(
        status.success() && passed(&said),
        "the sitter's steps pass:\n{said:#?}"
    );

    // the standing clip plays to its end on the observer before it is let go
    tokio::time::sleep(Duration::from_secs(8)).await;
    std::fs::write(&done, b"done").expect("the stop file is written");
    let printed = observer.finish().await;
    assert!(
        printed.iter().any(|l| l == "OBSERVE DONE"),
        "the observer ends cleanly"
    );
    assert!(
        !printed.iter().any(|l| l.contains("SCRIPT ERROR")),
        "no script error in the 3D client"
    );
    drop(world);

    let recorded = facts(&save);
    let sat: Vec<_> = recorded.iter().filter(|(t, _)| t == "sat-down").collect();
    let stood: Vec<_> = recorded.iter().filter(|(t, _)| t == "stood-up").collect();
    assert_eq!(sat.len(), 1, "one sat-down recorded: {recorded:?}");
    assert_eq!(stood.len(), 1, "one stood-up recorded: {recorded:?}");
    let person = id(&sat[0].1["person"]);
    assert_eq!(
        person,
        id(&stood[0].1["person"]),
        "the same person sat and stood"
    );
    assert_eq!(sat[0].1["point"], scene.point, "the point the test named");
    eprintln!("AC-34f-1 sitter {person}");
    if let Err(step) = drawn_in_order(&printed, &person) {
        panic!("AC-34f-1: {step}");
    }
}

// ── The comparison, without Godot ─────────────────────────────────────────────────────────────

fn lines(text: &[&str]) -> Vec<String> {
    text.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn the_four_lines_in_order_pass() {
    let log = lines(&[
        "[figures] SIT_DOWN 7",
        "[figures] SAT 7",
        "[figures] STAND_UP 7",
        "[figures] STOOD 7",
    ]);
    assert_eq!(drawn_in_order(&log, "7"), Ok(()));
}

#[test]
fn a_cut_seat_fails_naming_it() {
    let log = lines(&[
        "[figures] CUT 7: seated at once (the pelvis is not behind the point)",
        "[figures] STOOD 7",
    ]);
    assert!(drawn_in_order(&log, "7").unwrap_err().contains("cut"));
}

#[test]
fn a_missing_stand_up_fails_naming_it() {
    let log = lines(&[
        "[figures] SIT_DOWN 7",
        "[figures] SAT 7",
        "[figures] STOOD 7",
    ]);
    assert!(drawn_in_order(&log, "7").unwrap_err().contains("STAND_UP"));
}
