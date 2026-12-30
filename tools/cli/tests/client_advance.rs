//! N2-C4 (pr-nightlife §6, Gate2): the 2D reference client sleeps until morning by the world's own
//! `sleep-until` offer and asks the host to run the night through the shared host module
//! (`clients/shared/HOST.md` §3.7) — against the real binary, a `--solo` Market Town with every other Person
//! hosted. The oracle is the server's own admin status and clock, never the client's report alone.
//!
//! The admin token reaches the client process only (`Drive::start_env`), as a launcher hands it (§6).
//!
//! ```text
//! cargo test -p mineworld-cli --test client_advance -- --ignored --test-threads=1   (needs Godot 4.7)
//! ```

mod godot2d;
mod godot3d;
mod headless;
mod support;

use std::path::Path;
use std::time::Instant;

use godot2d::worlds::{copy_dir, steps_file};
use godot2d::{Drive, MARKET_TOWN, World, passed, tagged};
use mineworld_contracts::EntityId;
use serde_json::{Value, json};
use support::{Client, SaveDir, admin};

const TOKEN: &str = "client-advance-token-3c9a";
/// 23:00 on day 0, and 07:00 the next morning.
const ELEVEN_PM: i64 = 23 * 3_600;
const NEXT_SEVEN: i64 = 31 * 3_600;
/// 17:00 on day 0: the earliest bedtime whose next 07:00 is within the default `longest_minutes` (840, 14 h,
/// inclusive), so the longest night `sleep-until` can be offered for (`configure/sleep.yaml`).
const FIVE_PM: i64 = 17 * 3_600;

/// A `--solo` Market Town with every other Person hosted, at 23:00 and the ordinary 12×.
async fn night_town(save: &SaveDir) -> World {
    night_town_from(save, ELEVEN_PM).await
}

/// [`night_town`], at `bedtime` instead. The town is a copy of Market Town that begins at that hour: these tests
/// are about the night, so no day is run to reach it and nothing here waits for the clock. (Until 2026-12-24 the
/// day ran at 3600×; a town's people cannot be consulted that seldom since `ARC-392`, INV-RP-6.)
async fn night_town_from(save: &SaveDir, bedtime: i64) -> World {
    let town = Path::new(save.path()).join("pack/market-town");
    copy_dir(Path::new(MARKET_TOWN), &town);
    let manifest = town.join("world.yaml");
    let authored = std::fs::read_to_string(&manifest).expect("world.yaml reads");
    let morning = "\nbegins: \"07:00\"\n";
    assert_eq!(authored.matches(morning).count(), 1, "one begins: line");
    let hour = format!("\nbegins: \"{:02}:00\"\n", bedtime / 3_600);
    std::fs::write(&manifest, authored.replacen(morning, &hour, 1)).expect("written");
    let world = World::start(
        &[
            "server",
            town.to_str().expect("a UTF-8 path"),
            "--town",
            "--solo",
            "--save",
            save.path(),
            "--admin-token",
            TOKEN,
            "--time-scale",
            "6",
        ],
        None,
    )
    .await;
    let at = world.status().await["at"].as_i64().expect("at");
    assert!(
        (bedtime..bedtime + 3_600).contains(&at),
        "the town begins at bedtime: {at}"
    );
    // 12 is set on the running world, as an operator does: a night that ended at the scale the server started
    // with, and not at the one in force before it, would then be seen.
    let scaled = admin(
        world.address,
        "POST",
        "/admin/clock",
        Some(TOKEN),
        r#"{"time_scale": 12}"#,
    )
    .await;
    assert_eq!(scaled.status, 200, "{:?}", scaled.body);
    carol_home(&world).await;
    world
}

/// Carol at home in the apartments, where she may sleep: at 23:00 her controller may have her elsewhere (a
/// first run found her in the street). A test connection walks her home and leaves, so the seat is hosted
/// again — and free for the client — with Carol where the sleep pack's place rule admits sleep.
async fn carol_home(world: &World) {
    let mut carol = Client::connect(world.address).await;
    let (me, _) = carol.join("carol").await;
    let _ = carol.submit(act(me, "wake", json!({}))).await;
    let seen = carol.observation().await;
    if let Some(home) = residential_passage(&serde_json::to_value(&seen).expect("json"))
        && seen
            .self_location()
            .map(|location| location.place().entity_id())
            != Some(home)
    {
        carol.walk_there(me, home, None).await;
    }
    // Wherever she started, she must end in a residential place, or the test's precondition is named here
    // rather than surfacing later as a refused `sleep-until` (red-team #582 re-review N6).
    // The precondition itself, from the world: the sleep pack offers `sleep-until` available where she stands
    // (its place rule admits sleep only in a residential place). `observation_where` names it on a timeout.
    carol
        .observation_where(
            "Carol home, where sleep-until is offered available",
            |seen| {
                seen.affordances().iter().any(|offer| {
                    offer.action_type().as_str() == "sleep-until" && offer.is_available()
                })
            },
        )
        .await;
    // Before the shops close (an early bedtime) her hosted controller may walk her out for food between this
    // connection leaving and the client joining; asleep, she stays (the client's `to_bed` wakes her first).
    if world.status().await["at"].as_i64().expect("at") < ELEVEN_PM {
        let (_, slept) = carol.submit(act(me, "sleep", json!({ "for": 60 }))).await;
        assert!(
            matches!(slept, mineworld_contracts::ActionResult::Accepted { .. }),
            "{slept:?}"
        );
    }
    // Wait for `closing(left)`: the 2D or 3D client joins `carol` next, and a leave read as a drop would hold her
    // seat (#754).
    carol.leave().await;
}

fn residential_passage(observation: &Value) -> Option<EntityId> {
    observation["entities"]
        .as_array()?
        .iter()
        .flat_map(|entity| entity["components"].as_array().into_iter().flatten())
        .filter(|component| component["component_type"] == json!("passages"))
        .flat_map(|component| {
            component["payload"]["leads_to"]
                .as_array()
                .into_iter()
                .flatten()
        })
        .find(|passage| {
            passage["to_tags"]
                .as_array()
                .is_some_and(|tags| tags.contains(&json!("residential")))
        })
        .and_then(|passage| serde_json::from_value(passage["to"]["entity"].clone()).ok())
}

fn act(actor: EntityId, action: &str, payload: Value) -> Value {
    json!({
        "actor": actor,
        "action_type": action,
        "target": null,
        "payload": { "action_type": action, "payload": payload },
        "actor_location": null,
    })
}

/// The steps to bed: awake first if Carol's controller had put her to sleep, then the offer, as a player.
fn to_bed() -> Vec<Value> {
    vec![
        json!({ "open": "self" }),
        json!({ "choose": { "action_type": "wake" }, "optional": true }),
        json!({ "await": { "offered": { "action_type": "sleep-until" } } }),
        json!({ "open": "self" }),
        json!({ "choose": { "action_type": "sleep-until" } }),
    ]
}

async fn run(world: &World, name: &str, steps: Vec<Value>) -> Vec<String> {
    let steps_name = format!("{name}-steps");
    let dir = mineworld_test_support::scratch!(empty & steps_name);
    let path = steps_file(&dir, &Value::Array(steps));
    let arguments = ["--drive=steps".to_owned(), format!("--steps={path}")];
    let borrowed: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let drive = Drive::start_env(
        world.address,
        "carol",
        &borrowed,
        &[("MINEWORLD_ADMIN_TOKEN", TOKEN)],
    );
    let (status, lines) = drive.finish().await;
    assert!(status.success() && passed(&lines), "the drive passes");
    lines
}

/// The server's status of the operation the client started.
async fn server_status(world: &World, advance: &Value) -> Value {
    let operation = advance["operation"].as_str().expect("an operation id");
    let answer = admin(
        world.address,
        "GET",
        &format!("/admin/advance/{operation}"),
        Some(TOKEN),
        "",
    )
    .await;
    assert_eq!(answer.status, 200, "{:?}", answer.body);
    answer.body
}

async fn clock(world: &World) -> Value {
    admin(world.address, "GET", "/admin/clock", Some(TOKEN), "")
        .await
        .body
}

/// Sleep → advance → morning: the client shows the run (the asleep panel's row and "Stop fast-forward"),
/// the server ends it `woke` no later than the alarm, and the day length is the one before the night.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_advance -- --ignored"]
async fn the_2d_client_sleeps_until_morning_and_the_night_runs_fast() {
    let save = SaveDir::new("client-advance-morning");
    let world = night_town(&save).await;
    let started = Instant::now();
    let mut steps = to_bed();
    steps.extend([
        json!({ "advance": "running" }),
        json!({ "advance": "ended" }),
    ]);
    let lines = run(&world, "client-advance-morning", steps).await;
    let advances = tagged(&lines, "ADVANCE ");
    assert!(
        advances[0]["ran"] == json!(true) && advances[0]["stop_shown"] == json!(true),
        "running, with its panel row and stop button: {advances:?}"
    );
    let ended = advances.last().expect("an end");
    assert_eq!(ended["outcome"], json!("woke"), "{ended}");
    let status = server_status(&world, ended).await;
    assert_eq!(status["outcome"], json!("woke"), "{status}");
    let after = clock(&world).await;
    let at = after["at"].as_i64().expect("at");
    assert!(
        at > 24 * 3_600 && at <= NEXT_SEVEN + 120,
        "the morning (or an earlier wake), never past the alarm: {at}"
    );
    assert_eq!(after["time_scale"], json!(12), "day length unchanged");
    assert_eq!(after["paused"], json!(false));
    eprintln!(
        "night to {at} in {:?} wall, client included",
        started.elapsed()
    );
}

/// "Stop fast-forward": the server ends it `cancelled` and submits nothing — the player is still asleep — and
/// the player then gets up through their own `wake` offer.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_advance -- --ignored"]
async fn the_2d_client_stops_the_fast_forward_and_stays_asleep() {
    let save = SaveDir::new("client-advance-cancel");
    let world = night_town(&save).await;
    // Pressed the moment it runs: a whole night takes about a wall second.
    let mut steps = vec![json!({ "advance": "arm_stop" })];
    steps.extend(to_bed());
    steps.extend([
        json!({ "advance": "ended" }),
        json!({ "await": { "component": "asleep", "of": "self", "present": true } }),
        json!({ "open": "self" }),
        json!({ "choose": { "action_type": "wake" } }),
        json!({ "await": { "component": "asleep", "of": "self", "present": false } }),
    ]);
    let lines = run(&world, "client-advance-cancel", steps).await;
    let advances = tagged(&lines, "ADVANCE ");
    let ended = advances.last().expect("an end");
    // The alarm may beat the stop on a fast machine; only a cancelled end is this test's evidence.
    assert_eq!(ended["outcome"], json!("cancelled"), "{advances:?}");
    let status = server_status(&world, ended).await;
    assert_eq!(status["outcome"], json!("cancelled"), "{status}");
    assert_eq!(clock(&world).await["time_scale"], json!(12));
}

/// Q-L4 A: another connected controller — a second client on Bob — and the advance is refused by name; the
/// player sleeps at the ordinary pace and nothing is recorded.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_advance -- --ignored"]
async fn a_second_client_makes_the_fast_forward_unavailable_by_name() {
    let save = SaveDir::new("client-advance-second");
    let world = night_town(&save).await;
    let mut bob = Client::connect(world.address).await;
    let _ = bob.join("bob").await;
    let mut steps = to_bed();
    steps.extend([
        json!({ "await": { "component": "asleep", "of": "self", "present": true } }),
        json!({ "advance": "ended" }),
    ]);
    let lines = run(&world, "client-advance-second", steps).await;
    let ended = tagged(&lines, "ADVANCE ").pop().expect("an answer");
    assert_eq!(ended["state"], json!("unavailable"), "{ended}");
    assert_eq!(
        ended["message"],
        json!("ui.night.unavailable.other_controller_connected")
    );
    let unknown = admin(
        world.address,
        "GET",
        &format!(
            "/admin/advance/{}",
            ended["operation"].as_str().expect("an id")
        ),
        Some(TOKEN),
        "",
    )
    .await;
    assert_eq!(unknown.status, 404, "a refused start records nothing");
    drop(bob);
}

/// The 3D client, the same steps (13b's format, `slice_probe_market.gd`): B opens my menu, the shared module
/// asks for the advance, the needs HUD's asleep line says how to wake or stop (`ui.night.hint`).
fn run_3d(world: &World, name: &str, steps: Vec<Value>) -> Vec<String> {
    let (status, lines) = godot3d::play_env(
        "market-town",
        world.address,
        "carol",
        name,
        &Value::Array(steps),
        &[],
        &[("MINEWORLD_ADMIN_TOKEN", TOKEN)],
    );
    assert!(
        status.success() && godot3d::passed(&lines),
        "the 3D run passes"
    );
    lines
}

/// Sleep → advance → morning in 3D, with the asleep line's hint shown while it runs.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_advance -- --ignored"]
async fn the_3d_client_sleeps_until_morning_and_the_night_runs_fast() {
    let save = SaveDir::new("client-advance-3d-morning");
    let world = night_town(&save).await;
    let mut steps = to_bed();
    steps.extend([
        json!({ "advance": "running" }),
        json!({ "advance": "ended" }),
    ]);
    let lines = run_3d(&world, "client-advance-3d-morning-steps", steps);
    let advances = tagged(&lines, "ADVANCE ");
    assert!(
        advances[0]["ran"] == json!(true) && advances[0]["stop_shown"] == json!(true),
        "running, with the asleep line's hint: {advances:?}"
    );
    let ended = advances.last().expect("an end");
    assert_eq!(ended["outcome"], json!("woke"), "{ended}");
    assert_eq!(server_status(&world, ended).await["outcome"], json!("woke"));
    let after = clock(&world).await;
    let at = after["at"].as_i64().expect("at");
    assert!(at > 24 * 3_600 && at <= NEXT_SEVEN + 120, "{at}");
    assert_eq!(after["time_scale"], json!(12), "day length unchanged");
}

/// "Stop fast-forward" in 3D (the World tab's call): `cancelled`, still asleep, then up by the `wake` offer.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_advance -- --ignored"]
async fn the_3d_client_stops_the_fast_forward_and_stays_asleep() {
    let save = SaveDir::new("client-advance-3d-cancel");
    let world = night_town(&save).await;
    let mut steps = vec![json!({ "advance": "arm_stop" })];
    steps.extend(to_bed());
    steps.extend([
        json!({ "advance": "ended" }),
        json!({ "await": { "component": "asleep", "of": "self", "present": true } }),
        json!({ "open": "self" }),
        json!({ "choose": { "action_type": "wake" } }),
        json!({ "await": { "component": "asleep", "of": "self", "present": false } }),
    ]);
    let lines = run_3d(&world, "client-advance-3d-cancel-steps", steps);
    let ended = tagged(&lines, "ADVANCE ").pop().expect("an end");
    assert_eq!(ended["outcome"], json!("cancelled"), "{ended}");
    assert_eq!(
        server_status(&world, &ended).await["outcome"],
        json!("cancelled")
    );
}

/// N2-C4 item 4: the host is killed while the client's advance runs. On restart the operation is recorded
/// `interrupted`, nothing resumes, and the client — reconnected — reads that by the same id and never asks
/// again; the night is not finished in the background.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_advance -- --ignored"]
async fn a_host_killed_during_the_advance_reopens_it_interrupted() {
    let save = SaveDir::new("client-advance-kill");
    // The longest night `sleep-until` can be offered for (17:00 → 07:00, 14 h): the kill must land while the
    // night runs, and an 8 h night from 23:00 lasts about two wall seconds, which load can outrun (red-team
    // #582 re-review). The assertion below is unchanged.
    let mut world = night_town_from(&save, FIVE_PM).await;
    let mut steps = to_bed();
    steps.extend([
        json!({ "advance": "running" }),
        json!({ "advance": "ended" }),
    ]);
    let steps_dir = mineworld_test_support::scratch!(empty "client-advance-kill-steps");
    let path = steps_file(&steps_dir, &Value::Array(steps));
    let arguments = ["--drive=steps".to_owned(), format!("--steps={path}")];
    let borrowed: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let drive = Drive::start_env(
        world.address,
        "carol",
        &borrowed,
        &[("MINEWORLD_ADMIN_TOKEN", TOKEN)],
    );
    drive
        .until("the advance running", |lines| {
            tagged(lines, "ADVANCE ")
                .first()
                .is_some_and(|advance| advance["state"] == json!("running"))
        })
        .await;
    let killed = world.kill();
    let started = tagged(&drive.lines(), "ADVANCE ")[0].clone();
    eprintln!("killed during the advance: {killed}");
    world.restart().await;
    let (status, lines) = drive.finish().await;
    assert!(status.success() && passed(&lines), "the drive passes");
    let ended = tagged(&lines, "ADVANCE ").pop().expect("an end");
    assert_eq!(
        ended["operation"], started["operation"],
        "the same operation, read by its id"
    );
    let recorded = server_status(&world, &started).await;
    // The kill races the night's end (the 14 h night above widens that window): only an interrupted end is
    // this test's evidence.
    assert_eq!(recorded["outcome"], json!("interrupted"), "{recorded}");
    assert_eq!(ended["outcome"], json!("interrupted"), "{ended}");
    assert_eq!(ended["message"], json!("ui.night.ended.interrupted"));
}

/// A Market Town in which people can be overcome by sleep, and Carol is within the first minute.
async fn worn_out_town(save: &SaveDir, solo: bool) -> World {
    let town = Path::new(save.path()).join("pack/market-town");
    copy_dir(Path::new(MARKET_TOWN), &town);
    for (file, from, to) in [
        (
            "configure/needs.yaml",
            "    tiredness_per_hour: 60\n    rest_per_hour: 125\n",
            "    tiredness_model: three-process\n    overcome_from_kss_tenths: 90\n",
        ),
        ("people/carol.yaml", "tiredness: 0 }", "tiredness: 990 }"),
    ] {
        let path = town.join(file);
        let authored = std::fs::read_to_string(&path).expect("the file reads");
        assert_eq!(authored.matches(from).count(), 1, "{file}: {from}");
        std::fs::write(&path, authored.replacen(from, to, 1)).expect("written");
    }
    let mut arguments = vec![
        "server",
        town.to_str().expect("a UTF-8 path"),
        "--town",
        "--save",
        save.path(),
        "--admin-token",
        TOKEN,
        "--time-scale",
        "12",
    ];
    if solo {
        arguments.push("--solo");
    }
    World::start(&arguments, None).await
}

fn skips() -> Vec<Value> {
    vec![
        json!({ "await": { "component": "asleep", "of": "self", "present": true } }),
        json!({ "advance": "skip" }),
        json!({ "advance": "ended" }),
    ]
}

/// AC-AA-17: whoever collapsed never asked to sleep. A walking key moves nothing and says why, and they may skip to when
/// they wake.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_advance -- --ignored"]
async fn a_player_who_collapsed_skips_to_when_they_wake() {
    for three_d in [false, true] {
        let save = SaveDir::new(&format!("client-advance-collapse-{three_d}"));
        let world = worn_out_town(&save, true).await;
        let name = "client-advance-collapse-steps";
        let mut steps = skips();
        steps.insert(1, json!({ "walk_key": 1.0 }));
        let lines = if three_d {
            run_3d(&world, name, steps)
        } else {
            run(&world, name, steps).await
        };
        let walked = tagged(&lines, "WALKED ").pop().expect("a key was pressed");
        assert_eq!(walked["moved_mm"], json!(0), "3D {three_d}: {walked}");
        let told = walked["told"].as_array().expect("a list");
        assert_eq!(told.len(), 1, "said once a press: {walked}");
        assert!(
            told[0].as_str().is_some_and(
                |said| said.contains("you collapsed from exhaustion and cannot get up yet")
            ),
            "{walked}"
        );
        let ended = tagged(&lines, "ADVANCE ").pop().expect("an end");
        assert_eq!(ended["outcome"], json!("woke"), "3D {three_d}: {ended}");
        assert_eq!(
            server_status(&world, &ended).await["outcome"],
            json!("woke")
        );
    }
}

/// AC-AA-17: a world not started `--solo` says why it does not skip.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_advance -- --ignored"]
async fn a_shared_world_says_why_it_does_not_skip() {
    let save = SaveDir::new("client-advance-shared");
    let world = worn_out_town(&save, false).await;
    let lines = run(&world, "client-advance-shared-steps", skips()).await;
    let ended = tagged(&lines, "ADVANCE ").pop().expect("an answer");
    assert_eq!(
        ended["message"],
        json!("ui.night.unavailable.not_solo"),
        "{ended}"
    );
}
