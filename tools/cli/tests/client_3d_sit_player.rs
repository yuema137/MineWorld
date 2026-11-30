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
    })
    .await;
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
    let pack = format!(
        "{}/../../worlds/{}",
        env!("CARGO_MANIFEST_DIR"),
        scene.world
    );
    let save = SaveDir::new("s34f-sit-player");
    let mut served = vec!["server", pack.as_str(), "--save", save.path()];
    let roots: Vec<String> = ["entities", "presentation/mineworld-default"]
        .iter()
        .map(|root| format!("{}/../../{root}", env!("CARGO_MANIFEST_DIR")))
        .collect();
    for root in &roots {
        served.extend(["--packs", root.as_str()]);
    }
    let world = World::start(&served, None).await;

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

    let (mut player, lines) = spawn_player(world.address, scene);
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
    std::fs::write(scratch.join("player-done"), b"done").expect("the mark is written");
    let (status, said) = drive.finish().await;
    assert!(
        status.success() && passed(&said),
        "the other person's steps pass:\n{said:#?}"
    );
    drop(world);

    assert!(
        !printed.iter().any(|l| l.contains("SCRIPT ERROR")),
        "no script error in the 3D client"
    );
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
