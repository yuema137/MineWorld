//! 3D-UP T-4, the coverage audit (`.structured-coding/plans/mvp0/pr-3d-undrawn-seat-place.md` §5, C3): every
//! place a seat can stand in is drawn by the 3D client's layout, whether the seat starts there (R-2) or walks
//! in from a neighbour (R-1, doorway coincidence).
//!
//! ```text
//! record    MINEWORLD_WRITE_FIXTURES=1: for every world of worlds/ and the CLI's commute-town, the real
//!           `mineworld server` is hosted, its first seat joins, and it walks into every place by the
//!           world's own route (`walk-to`, which the world walks, `ARC-391`); the observation in which it arrives is kept,
//!           exactly as the server sent it, in tests/fixtures/observations/layout/<world>.json
//! complete  without the variable: every place of every such world has a recorded observation (the
//!           fixtures are read; no server starts)
//! audit     #[ignore]d, needs Godot: the 3D client's `--slice-layout-audit` feeds each world's recorded
//!           observations to `SliceLayout`, offline, in the scene its depiction builds, and prints one AUDIT
//!           row per place; every place must be drawn both ways
//! ```
//!
//! ```text
//! MINEWORLD_WRITE_FIXTURES=1 cargo test -p mineworld-cli --test layout_coverage -- --test-threads=1
//! cargo test -p mineworld-cli --test layout_coverage -- --ignored --test-threads=1
//! ```

mod godot2d;
mod godot3d;
mod headless;
mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use mineworld_contracts::{ActionResult, EntityId, EntityType, WorldTime};
use mineworld_worldpack::{PackRoots, WorldPack};
use serde_json::Value;
use support::{Client, Server, walk_to};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const ARRIVAL: Duration = Duration::from_secs(5);

/// Every world the 3D client can open by key: each directory of worlds/ with a world.yaml, and two of the CLI's
/// test worlds (`tools/cli/tests/worlds/`): commute-town, and ropewalk-homes, whose homes stand round a yard.
fn worlds() -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(Path::new(ROOT).join("worlds"))
        .expect("worlds/ lists")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.join("world.yaml").is_file())
        .collect();
    found.sort();
    for world in ["commute-town", "ropewalk-homes"] {
        found.push(Path::new(ROOT).join("tools/cli/tests/worlds").join(world));
    }
    found
}

fn name_of(world: &Path) -> String {
    world
        .file_name()
        .expect("a directory name")
        .to_string_lossy()
        .into_owned()
}

fn roots() -> PackRoots {
    PackRoots::new(
        vec![
            Path::new(ROOT).join("entities"),
            Path::new(ROOT).join("presentation/mineworld-default"),
        ],
        None,
    )
    .expect("the repository's pack roots")
}

fn fixtures() -> PathBuf {
    Path::new(ROOT).join("tests/fixtures/observations/layout")
}

/// The world's first seat and every place, by entity id.
fn seat_and_places(world: &Path) -> (String, Vec<EntityId>) {
    let read = WorldPack::read_with(world, &roots()).expect("the World Pack reads");
    let seat = read.seats().first().expect("a seat").as_str().to_owned();
    let loaded = read.load(WorldTime::EPOCH).expect("it loads");
    let view = loaded.world().read();
    let mut places: Vec<EntityId> = loaded
        .ids()
        .values()
        .copied()
        .filter(|id| {
            view.entity(*id)
                .is_some_and(|e| e.entity_type() == EntityType::Place)
        })
        .collect();
    places.sort();
    (seat, places)
}

fn place_of(observation: &Value) -> Option<String> {
    observation["self_location"]["place"]["entity"]
        .as_str()
        .map(str::to_owned)
}

async fn walk_into(client: &mut Client, actor: EntityId, place: EntityId) -> Option<Value> {
    match client.submit(walk_to(actor, place, None)).await {
        (_, ActionResult::Accepted { .. }) => {}
        _ => return None,
    }
    // The world strides the walk, one a world second (`ARC-391`); the seat waits for it to end.
    client.walk_ended(actor).await;
    let deadline = Instant::now() + ARRIVAL;
    let wanted = place.to_string();
    while Instant::now() < deadline {
        let observation =
            serde_json::to_value(client.observation().await).expect("an observation encodes");
        if place_of(&observation).as_deref() == Some(wanted.as_str()) {
            return Some(observation);
        }
    }
    None
}

/// One observation per place the first seat reached: its own first one, then each arrival.
async fn record(world: &Path) -> Vec<Value> {
    let (seat, places) = seat_and_places(world);
    let entities = format!("{ROOT}/entities");
    let presentation = format!("{ROOT}/presentation/mineworld-default");
    let path = world.to_str().expect("a printable path");
    let server = Server::start(&[
        "server",
        path,
        "--packs",
        &entities,
        "--packs",
        &presentation,
        // Real time is every world's default (`ARC-391`, Q-RP-1 B); the recorder fast-forwards, which changes
        // only how long the walks take on the wall clock, never where they arrive.
        "--time-scale",
        "24",
    ])
    .await;
    let mut client = Client::connect(server.address).await;
    let (actor, _) = client.join(&seat).await;
    let first = serde_json::to_value(client.observation().await).expect("an observation encodes");
    let mut kept = BTreeSet::new();
    kept.extend(place_of(&first));
    let mut out = vec![first];
    for place in places {
        if kept.contains(&place.to_string()) {
            continue;
        }
        if let Some(observation) = walk_into(&mut client, actor, place).await {
            kept.extend(place_of(&observation));
            out.push(observation);
        }
    }
    client.disconnect().await;
    drop(server);
    out
}

fn recorded(name: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(fixtures().join(format!("{name}.json")))
        .unwrap_or_else(|e| panic!("{name}: no recorded layout observations ({e}); record them"));
    serde_json::from_str(&text).expect("a fixture parses")
}

#[tokio::test(flavor = "multi_thread")]
async fn every_place_has_a_recorded_observation() {
    let write = std::env::var_os("MINEWORLD_WRITE_FIXTURES").is_some();
    let mut missing = Vec::new();
    for world in worlds() {
        let name = name_of(&world);
        let observations = if write {
            let seen = record(&world).await;
            std::fs::create_dir_all(fixtures()).expect("the fixture directory");
            let text = serde_json::to_string(&seen).expect("observations encode");
            std::fs::write(fixtures().join(format!("{name}.json")), text + "\n")
                .expect("the fixture writes");
            seen
        } else {
            recorded(&name)
        };
        let had: BTreeSet<String> = observations.iter().filter_map(place_of).collect();
        let (_, places) = seat_and_places(&world);
        for place in places {
            if !had.contains(&place.to_string()) {
                missing.push(format!(
                    "{name}: place {place} has no recorded observation (no route reached it)"
                ));
            }
        }
        println!("{name}: {} places recorded", had.len());
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test layout_coverage -- --ignored"]
fn every_recorded_place_is_drawn_by_the_3d_layout_both_ways() {
    let godot = godot3d::imported();
    let mut failures = Vec::new();
    for world in worlds() {
        let name = name_of(&world);
        // the 3D client opens a world only with its far field (`always far field`; FAR_FIELD_MISSING otherwise):
        // a world without one in the default 3D pack is not one 3D can open, and is said, never passed
        let far_field = Path::new(ROOT).join(format!(
            "presentation/mineworld-default/3D/far_field/{name}.yaml"
        ));
        if !far_field.is_file() {
            eprintln!(
                "SKIPPED: {name}: the 3D client cannot open it (no {})",
                far_field.display()
            );
            continue;
        }
        let file = fixtures().join(format!("{name}.json"));
        let output = Command::new(&godot)
            .args([
                "--headless",
                "--path",
                godot3d::PROJECT,
                "res://scenes/slice.tscn",
                "--",
            ])
            .arg("--slice-layout-audit")
            .arg(format!("--world-key={name}"))
            .arg(format!("--layout-audit-file={}", file.display()))
            .arg("--settings=none")
            .output()
            .expect("Godot runs");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let rows: Vec<&str> = stdout.lines().filter(|l| l.starts_with("AUDIT ")).collect();
        for line in &rows {
            println!("{line}");
        }
        if rows.is_empty() || !stdout.lines().any(|l| l == "all layout-audit checks pass") {
            failures.push(format!(
                "{name}: the audit did not pass:\n{}",
                stdout
                    .lines()
                    .filter(|l| l.contains("FAIL"))
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}
