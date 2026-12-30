//! S34-f C5 (AC-34f-2, AC-34f-3): **the player sits and stands in the 3D client, by the keys, through the server**
//! (`pr-s34f-3d-sit-stand.md` §5.5, §9).
//!
//! ```text
//! mineworld server worlds/<world> --save DIR                       the world, persisted
//! godot clients/2d … --drive=steps --seat=visitor                   another person, sitting on the taken seat
//! godot clients/3d-spike … --slice-sit-play --seat=ivan            the real 3D client: E on the taken seat, E on a
//!     --sit-taken=… --sit-near=… --sit-far=…                        near one then a movement key, E on a far one then E
//! ```
//!
//! The server's save is the oracle: one `sat-down` for the other person; for the 3D player exactly two `sat-down`
//! (the near and the far seat, each the point named) and two `stood-up`, and none on the taken seat. The 3D client's
//! lines say the rest: the refusal it showed, that it was drawn seated only once the world disclosed it (X-34f-3),
//! the first-person eye at the head bone, and that a movement key moved nothing before the world stood it up.
//!
//! `both_clients_ask_for_the_same_seat` is AC-S34-8: the 2D client's click and the 3D client's E on `window-stools.1`,
//! each on a fresh Social Café, send `sit` frames with one `semantic_core`; it records the frames that
//! `ac13_semantic_parity.rs` reads (`S34F_RECORD_EVIDENCE`).
//!
//! It needs Godot 4.7 for both clients, so it is `#[ignore]`d:
//!
//! ```text
//! cargo test -p mineworld-cli --test client_3d_sit_player -- --ignored --test-threads=1
//! ```

mod godot2d;
mod godot3d;
mod headless;
mod support;

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use godot2d::worlds::{facts, id, start};
use godot2d::{SLICE_3D_CI, World, passed};
use mineworld_contracts::ActionRequest;
use mineworld_server::{RequestField, WirePayload, differing_fields, semantic_core};
use serde_json::json;
use support::{INVITE, SaveDir};

/// One world's run: the seats and the three points (the street benches every town world draws).
struct Scene {
    world: &'static str,
    player_seat: &'static str,
    sitter_seat: &'static str,
    taken: &'static str,
    near: &'static str,
    far: &'static str,
    /// The seat first sat on and left again while the body is still measured on it.
    early: &'static str,
    /// Whether the near case waits until the player's look is measured by its hidden copy.
    late: bool,
    /// The most frames the client draws in a second; 0: as many as it can.
    fps: u32,
}

#[tokio::test]
#[ignore = "requires Godot 4.7: cargo test -p mineworld-cli --test client_3d_sit_player -- --ignored"]
async fn the_player_sits_and_stands_in_social_cafe() {
    plays(&Scene {
        world: "social-cafe",
        player_seat: "ivan",
        sitter_seat: "visitor",
        taken: "street-bench-north.2",
        near: "street-bench-north.3",
        far: "street-bench-south.1",
        early: "",
        late: false,
        fps: 0,
    })
    .await;
}

#[tokio::test]
#[ignore = "requires Godot 4.7: cargo test -p mineworld-cli --test client_3d_sit_player -- --ignored"]
async fn the_player_sits_and_stands_in_market_town() {
    plays(&Scene {
        world: "market-town",
        player_seat: "ivan",
        sitter_seat: "visitor",
        taken: "street-bench-north.2",
        near: "street-bench-north.3",
        far: "street-bench-south.1",
        early: "",
        late: false,
        fps: 0,
    })
    .await;
}

/// #903: **the first time a look sits, the player's view goes from standing to seated and nowhere else**, at 60 and at
/// 30 frames a second. The body is measured in hidden poses meanwhile, which the eye once followed: down by up to
/// 55 cm and up again. On a bench the recorded clip plays; the window stool and the café chair are taken in one frame.
/// Each run is a new client, so each sit is a first one.
#[tokio::test]
#[ignore = "requires Godot 4.7: cargo test -p mineworld-cli --test client_3d_sit_player -- --ignored"]
async fn the_view_goes_from_standing_to_seated_and_nowhere_else() {
    for (player_seat, near) in [
        ("ivan", "street-bench-north.3"),
        ("visitor", "window-stools.1"),
        ("visitor", "table-1.1"),
    ] {
        for fps in [60, 30] {
            let served = Served::start("social-cafe", &format!("s903-{player_seat}-{fps}")).await;
            let scene = Scene {
                world: "social-cafe",
                player_seat,
                sitter_seat: "",
                taken: "",
                near,
                far: "",
                early: "",
                late: false,
                fps,
            };
            let printed = run_player(served.world.address, &scene).await;
            drop(served);
            assert!(
                printed
                    .iter()
                    .any(|l| l.starts_with(&format!("EYE-PATH near {near}:")))
                    && printed.iter().any(|l| l == "sit play: PASS"),
                "at {fps} frames a second on {near}:\n{}",
                printed.join("\n")
            );
        }
    }
}

/// #927's review: once the player's look is measured by its hidden copy, **a sit measures nothing and starts within a
/// second and a half**, on one seat and on a second. And **a player who sits down and at once thinks better of it
/// stands and walks**: the body may still be measured on the seat then, and the player once stayed held for good,
/// waiting for a getting-up clip that nobody played. Sitting down again after that, whenever it comes, ends in a
/// seated body that is drawn and animated, and in a player who can leave (#929's review).
#[tokio::test]
#[ignore = "requires Godot 4.7: cargo test -p mineworld-cli --test client_3d_sit_player -- --ignored"]
async fn an_early_stand_lets_the_player_go_and_a_late_sit_measures_nothing() {
    let served = Served::start("social-cafe", "s927-early").await;
    let scene = Scene {
        world: "social-cafe",
        player_seat: "ivan",
        sitter_seat: "",
        taken: "",
        near: "street-bench-north.3,street-bench-south.1",
        far: "",
        early: "street-bench-north.3",
        late: true,
        fps: 60,
    };
    let printed = run_player(served.world.address, &scene).await;
    drop(served);
    for line in [
        "PASS early street-bench-north.3, at once",
        "PASS early street-bench-north.3, in the hidden clips",
        "PASS look round street-bench-north.3",
        "PASS cancel street-bench-north.3",
        "PASS again street-bench-north.3, 0.1 s",
        "PASS again street-bench-north.3, 0.3 s",
        "PASS again street-bench-north.3, 1.5 s",
        "PASS again street-bench-north.3, 4.0 s",
        "PASS near street-bench-north.3",
        "PASS near street-bench-south.1",
        "sit play: PASS",
    ] {
        assert!(
            printed.iter().any(|l| l == line),
            "no line {line:?}:\n{}",
            printed.join("\n")
        );
    }
}

/// AC-S34-8 (S34-f §5.8): **the same seat asked for by both real clients.** The 2D client clicks `window-stools.1`;
/// the 3D client walks up to it, looks at it and presses E; each on a fresh Social Café served the same way, as seat
/// `visitor`. The `sit` each sent must have the same `semantic_core`, the only permitted difference being the reported
/// position. With `S34F_RECORD_EVIDENCE=<dir>` the frames and both clients' transcripts are written there as
/// `request-{2d,3d}-sit.json` and `transcript-{2d,3d}-sit.log` (`clients/protocol/evidence/`, read by
/// `ac13_semantic_parity.rs`): the evidence comes from these real runs, never from an editor.
#[tokio::test]
#[ignore = "requires Godot 4.7: cargo test -p mineworld-cli --test client_3d_sit_player -- --ignored"]
async fn both_clients_ask_for_the_same_seat() {
    const POINT: &str = "window-stools.1";
    const WORLD: &str = "social-cafe";

    // 2D: a click on the seat (the shared chain walks first if the server says it is too far)
    let served = Served::start(WORLD, "s34f-ac13-sit-2d").await;
    let steps = json!([
        {"click_sit": POINT},
        {"await": {"component": "posture-state"}},
        {"report_posture": true}
    ]);
    let world_key = format!("--world-key={WORLD}");
    let (drive, _steps) = start(
        served.world.address,
        "visitor",
        "s34f-ac13-sit-2d-steps",
        &steps,
        &["--presentation=none", "--settings=none", &world_key],
    );
    let (status, lines_2d) = drive.finish().await;
    assert!(
        status.success() && passed(&lines_2d),
        "the 2D client sat:\n{lines_2d:#?}"
    );
    let frames_2d: Vec<serde_json::Value> = godot2d::tagged(&lines_2d, "REQUEST ")
        .into_iter()
        .map(|r| json!({"flavour": "2d", "token": r["token"], "request": godot3d::whole(&r["request"])}))
        .collect();
    drop(served);

    // 3D: walk up to the seat, look at it, press E
    let served = Served::start(WORLD, "s34f-ac13-sit-3d").await;
    let scene = Scene {
        world: WORLD,
        player_seat: "visitor",
        sitter_seat: "",
        taken: "",
        near: POINT,
        far: "",
        early: "",
        late: false,
        fps: 0,
    };
    let printed = run_player(served.world.address, &scene).await;
    drop(served);
    assert!(
        printed.contains(&format!("PASS near {POINT}"))
            && printed.iter().any(|l| l == "sit play: PASS"),
        "the 3D client sat:\n{}",
        printed.join("\n")
    );
    let frames_3d: Vec<serde_json::Value> = printed
        .iter()
        .filter_map(|l| l.strip_prefix("SIT-RECORD "))
        .map(|j| serde_json::from_str::<serde_json::Value>(j).expect("a SIT-RECORD is JSON"))
        .map(|r| json!({"flavour": "3d", "token": r["token"], "request": godot3d::whole(&r["request"])}))
        .collect();

    let sit_of = |frames: &[serde_json::Value], flavour: &str| -> ActionRequest<WirePayload> {
        let sits: Vec<_> = frames
            .iter()
            .filter(|f| f["request"]["action_type"] == "sit")
            .collect();
        assert_eq!(sits.len(), 1, "{flavour}: one sit sent: {frames:?}");
        assert_eq!(sits[0]["request"]["payload"]["payload"]["point"], POINT);
        serde_json::from_value(sits[0]["request"].clone()).expect("a legal ActionRequest")
    };
    let clicked = sit_of(&frames_2d, "2d");
    let pressed = sit_of(&frames_3d, "3d");
    assert_eq!(semantic_core(&clicked), semantic_core(&pressed));
    assert!(
        differing_fields(&clicked, &pressed)
            .iter()
            .all(|f| *f == RequestField::ActorLocation),
        "only the reported position may differ: {:?}",
        differing_fields(&clicked, &pressed)
    );

    if let Ok(directory) = std::env::var("S34F_RECORD_EVIDENCE") {
        let dir = std::path::Path::new(&directory);
        // the checkout's own path is this machine's, not the run's: written as `<repo>`
        let repo = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
            .canonicalize()
            .expect("the repository root");
        let repo = repo.to_str().expect("a UTF-8 path");
        for (flavour, frames, lines) in
            [("2d", &frames_2d, &lines_2d), ("3d", &frames_3d, &printed)]
        {
            std::fs::write(
                dir.join(format!("request-{flavour}-sit.json")),
                serde_json::to_string_pretty(frames).expect("JSON") + "\n",
            )
            .expect("the frames are written");
            std::fs::write(
                dir.join(format!("transcript-{flavour}-sit.log")),
                lines.join("\n").replace(repo, "<repo>") + "\n",
            )
            .expect("the transcript is written");
        }
    }
}

/// A fresh world served as the sitting tests serve it (the world pack plus the shared entity and presentation roots).
struct Served {
    world: World,
    _save: SaveDir,
}

impl Served {
    async fn start(world: &str, save: &str) -> Self {
        let pack = format!("{}/../../worlds/{world}", env!("CARGO_MANIFEST_DIR"));
        let save = SaveDir::new(save);
        let mut served = vec!["server", pack.as_str(), "--save", save.path()];
        let roots: Vec<String> = ["entities", "presentation/mineworld-default"]
            .iter()
            .map(|root| format!("{}/../../{root}", env!("CARGO_MANIFEST_DIR")))
            .collect();
        for root in &roots {
            served.extend(["--packs", root.as_str()]);
        }
        let world = World::start(&served, None).await;
        Self { world, _save: save }
    }
}

/// Runs the 3D player to its end and returns what it printed.
async fn run_player(server: std::net::SocketAddr, scene: &Scene) -> Vec<String> {
    let (mut player, lines) = spawn_player(server, scene);
    let deadline = Instant::now() + Duration::from_secs(420);
    while player.try_wait().expect("waitable").is_none() {
        if Instant::now() > deadline {
            let _ = player.kill();
            let _ = player.wait();
            panic!(
                "the 3D player hung:\n{}",
                lines.lock().expect("lines").join("\n")
            );
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    let printed = lines.lock().expect("lines").clone();
    assert!(
        !printed.iter().any(|l| l.contains("SCRIPT ERROR")),
        "no script error in the 3D client"
    );
    printed
}

/// The 3D player's printed lines, gathered as they come, until it exits.
fn spawn_player(
    server: std::net::SocketAddr,
    scene: &Scene,
) -> (std::process::Child, Arc<Mutex<Vec<String>>>) {
    let mut child = Command::new(godot3d::imported())
        .args([
            "--headless",
            "--path",
            godot3d::PROJECT,
            "res://scenes/slice.tscn",
            "--",
        ])
        .arg("--slice-sit-play")
        .arg(format!("--server={server}"))
        .arg(format!("--seat={}", scene.player_seat))
        .arg(format!("--world-key={}", scene.world))
        .arg(format!("--invite={INVITE}"))
        .arg("--nickname=player-3d")
        .arg("--settings=none")
        .arg(format!("--sit-taken={}", scene.taken))
        .arg(format!("--sit-near={}", scene.near))
        .arg(format!("--sit-far={}", scene.far))
        .arg(format!("--sit-early={}", scene.early))
        .arg(if scene.late {
            "--sit-late=1"
        } else {
            "--sit-late="
        })
        .arg(format!("--sit-fps={}", scene.fps))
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
    (child, lines)
}

async fn plays(scene: &Scene) {
    let Served { world, _save: save } = Served::start(scene.world, "s34f-sit-player").await;

    // the other person sits first, and stands only once the 3D player is done
    let scratch = mineworld_test_support::scratch!(empty "s34f-sit-player-sync");
    let world_key = format!("--world-key={}", scene.world);
    let sync = format!("--sync={}", scratch.to_str().expect("UTF-8"));
    let steps = json!([
        {"walk_into": "street"},
        {"click_sit": scene.taken},
        {"await": {"component": "posture-state"}},
        {"report_posture": true},
        {"after": "player-done"},
        {"open": "self"},
        {"choose": {"action_type": "stand"}},
        {"await": {"component": "posture-state", "present": false}}
    ]);
    let (drive, _steps) = start(
        world.address,
        scene.sitter_seat,
        "s34f-sit-player-steps",
        &steps,
        &["--presentation=none", "--settings=none", &world_key, &sync],
    );
    let deadline = Instant::now() + Duration::from_secs(120);
    while !facts(&save)
        .iter()
        .any(|(t, f)| t == "sat-down" && f["point"] == scene.taken)
    {
        assert!(
            Instant::now() < deadline,
            "the other person never sat on {}",
            scene.taken
        );
        tokio::time::sleep(Duration::from_millis(500)).await;
    }

    let printed = run_player(world.address, scene).await;
    std::fs::write(scratch.join("player-done"), b"done").expect("the mark is written");
    let (status, said) = drive.finish().await;
    assert!(
        status.success() && passed(&said),
        "the other person's steps pass:\n{said:#?}"
    );
    drop(world);

    for case in [
        format!("PASS taken {}", scene.taken),
        format!("PASS near {}", scene.near),
        format!("PASS far {}", scene.far),
    ] {
        assert!(
            printed.contains(&case),
            "the 3D player's `{case}`:\n{}",
            printed.join("\n")
        );
    }
    assert!(
        printed.iter().any(|l| l == "sit play: PASS"),
        "the 3D player passes"
    );

    let recorded = facts(&save);
    let observer = printed
        .iter()
        .find_map(|l| l.strip_prefix("SIT-PLAY "))
        .and_then(|j| serde_json::from_str::<serde_json::Value>(j).ok())
        .and_then(|v| v["observer"].as_str().map(str::to_owned))
        .expect("the 3D player names its observer");
    let mine = |kind: &str| -> Vec<String> {
        recorded
            .iter()
            .filter(|(t, f)| t == kind && id(&f["person"]) == observer)
            .map(|(_, f)| f["point"].as_str().unwrap_or("").to_owned())
            .collect()
    };
    assert_eq!(
        mine("sat-down"),
        vec![scene.near.to_owned(), scene.far.to_owned()],
        "the 3D player sat: {recorded:?}"
    );
    assert_eq!(
        mine("stood-up").len(),
        2,
        "the 3D player stood twice: {recorded:?}"
    );
}
