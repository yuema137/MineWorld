//! NW-9, reversed by `ARC-391` — **walking speed is a world rule, whatever the time scale**
//! (`pr-research-parity.md` R-1, INV-RP-1; it replaces step-11 §21.8 NW-9's "embodied pace is wall-clock").
//!
//! ```text
//! mineworld server <street-and-shop> --town --time-scale s      s = 1, 6, 12, 24, one after another
//! the walker   driven in-server by the paced rule controller; its day says "the shop", whose door is
//!              28 m along the street from where it stands: it asks walk-to, and the world walks it
//! the watcher  a seat this test joins and never moves; it receives the street's observations at
//!              10 Hz and records the walker's position, the world instant and the wall instant of every
//!              frame
//! ```
//!
//! World speed = straight-line displacement between consecutive changed positions ÷ the **world** seconds
//! between the frames that showed them; the median over the walk. PASS iff every scale's median is
//! 1 340 mm per world second ± 10 % (one stride of at most 1 340 mm a world second), the walk's world
//! duration is the same at every scale (± 2 + s / 5 s, the 10 Hz frames' sampling at scale s), and at 1× and 6× the walker covers
//! 1 340 × s mm per **wall** second ± 20 % over the walk — the scale speeds the picture up, by
//! arithmetic (`ARC-391` §Consequences). Mutation M-N7's successor (a host that paces the walk in wall
//! seconds again) makes the world speed fall with the scale, and this test fails naming the scales.
//!
//! The world is written by the test: a street and a shop, with presence, movement and schedule —
//! the smallest world in which a paced person walks 20 m or more toward their day (`N-D23`).

mod headless;
mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use mineworld_contracts::{ActionResult, Component, EntityId, EventEnvelope};
use mineworld_movement::Walking;
use mineworld_server::WireObservation;
use serde_json::json;
use support::{Client, Server};

/// How long one scale may take, in wall time: the walk is 21 strides, 21 wall seconds at 1×.
const BOUND: Duration = Duration::from_secs(180);
/// The walking speed, millimetres per **world** second: movement's default (`ARC-391`, Weidmann 1993).
const EXPECTED_MM_PER_S: f64 = 1_340.0;

/// Where the scale-by-scale walker starts: 28 m east of the shop's street door, a walk of 21 strides.
const START_X: i64 = 40_000;

/// Writes the street-and-shop world into `directory`, with the walker starting at `(start_x, 3 000)`,
/// and returns the pack's path.
fn world(directory: &Path, start_x: i64) -> std::path::PathBuf {
    let pack = directory.join("pace-street");
    for sub in ["places", "people"] {
        std::fs::create_dir_all(pack.join(sub)).expect("a directory");
    }
    std::fs::write(
        pack.join("world.yaml"),
        "world:\n  id: pace-street\n  name: Pace Street\n  version: 0.1.0\n  license: MIT\n\
         mineworld: \"^0.1\"\nsystems:\n  - presence\n  - movement\n  - schedule\nplaces:\n  \
         - shop\n  - street\npopulation:\n  - walker\n  - watcher\nseats:\n  - walker\n  \
         - watcher\n",
    )
    .expect("world.yaml");
    std::fs::write(pack.join("places/street.yaml"), "tags:\n  - street\n").expect("street");
    std::fs::write(
        pack.join("places/shop.yaml"),
        "tags:\n  - shop\npassages:\n  - to: street\n    here: { x: 1500, y: 200 }\n    \
         there: { x: 12000, y: 3000 }\n",
    )
    .expect("shop");
    // The walker's whole day is the shop; it starts `start_x` mm along the street from x = 0. The work part is
    // punctual and begins a minute after genesis, so the commute rung (a condition, no draw) sets out at the first
    // consult at every scale; since RP-b1 a non-punctual part's walk is a rate's draw (`ARC-392`).
    std::fs::write(
        pack.join("people/walker.yaml"),
        format!(
            "routine:\n  - {{ from: \"00:01\", place: shop, label: work, punctual: true }}\n  \
             - {{ from: \"12:00\", place: shop, label: stock }}\ntags:\n  - walker\n\
             location:\n  place: street\n  position:\n    x: {start_x}\n    y: 3000\n"
        ),
    )
    .expect("walker");
    // The watcher stands on the street, out of the way, for the whole day.
    std::fs::write(
        pack.join("people/watcher.yaml"),
        "routine:\n  - { from: \"00:00\", place: street, label: watch }\n  \
         - { from: \"12:00\", place: street, label: wait }\ntags:\n  - watcher\n\
         location:\n  place: street\n  position:\n    x: 26000\n    y: 9000\n",
    )
    .expect("watcher");
    pack
}

/// One frame as the watcher saw it: when (wall), the world instant, and the walker's position.
struct Seen {
    wall: Instant,
    world: i64,
    at: (i64, i64),
}

fn walker_at(observation: &WireObservation, walker: EntityId) -> Option<(i64, i64)> {
    let local = observation.entity(walker)?.location()?.local()?;
    Some((i64::from(local.x().value()), i64::from(local.y().value())))
}

/// Where the walker's walk goes, as movement discloses it to anybody in the place: the `destination` of
/// its `Walking` record, or `None` while it is not walking.
fn walker_walk(observation: &WireObservation, walker: EntityId) -> Option<serde_json::Value> {
    let record = observation
        .entity(walker)?
        .components()
        .iter()
        .find(|record| *record.component_type() == Walking::COMPONENT_TYPE)?;
    record
        .payload_for::<Walking>()
        .ok()?
        .get("destination")
        .cloned()
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

/// One scale's walk as the watcher saw it: the median speed in mm per world second, the walk's world
/// duration (first to last position), its wall speed over the whole walk (mm per wall second), the ground
/// covered between those two positions in mm, and how many positions were seen.
struct Walked {
    world_speed: f64,
    world_duration: i64,
    wall_speed: f64,
    travelled: f64,
    positions: usize,
}

async fn walk_at(pack: &Path, scale: u32) -> Walked {
    let scale_text = scale.to_string();
    let server = Server::start(&[
        "server",
        pack.to_str().expect("a printable path"),
        "--town",
        "--time-scale",
        &scale_text,
    ])
    .await;
    let mut watcher = Client::connect(server.address).await;
    watcher.join("watcher").await;
    let first = watcher.observation().await;
    let walker = support::tagged(&first, "walker").expect("the walker is on the street");
    let started = Instant::now();
    let mut seen: Vec<Seen> = Vec::new();
    loop {
        assert!(
            started.elapsed() < BOUND,
            "scale {scale}: the walk did not end within {BOUND:?} ({} positions seen)",
            seen.len()
        );
        let observation = watcher.observation().await;
        let Some(at) = walker_at(&observation, walker) else {
            // Gone from the street: the walker has entered the shop.
            break;
        };
        if seen.last().is_none_or(|last| last.at != at) {
            seen.push(Seen {
                wall: Instant::now(),
                world: observation.at().seconds(),
                at,
            });
        }
    }
    drop(server);
    let mut speeds = Vec::new();
    let mut travelled_total = 0.0;
    for pair in seen.windows(2) {
        let (dx, dy) = (pair[1].at.0 - pair[0].at.0, pair[1].at.1 - pair[0].at.1);
        #[allow(clippy::cast_precision_loss)]
        let travelled = ((dx * dx + dy * dy) as f64).sqrt();
        travelled_total += travelled;
        let gap = pair[1].world - pair[0].world;
        if gap > 0 {
            #[allow(clippy::cast_precision_loss)]
            speeds.push(travelled / gap as f64);
        }
    }
    assert!(
        speeds.len() >= 3,
        "scale {scale}: too few positions of a 28 m walk to judge, {}",
        speeds.len()
    );
    let (first, last) = (seen.first().expect("seen"), seen.last().expect("seen"));
    let wall = last.wall.duration_since(first.wall).as_secs_f64();
    Walked {
        world_speed: median(speeds),
        world_duration: last.world - first.world,
        wall_speed: travelled_total / wall,
        travelled: travelled_total,
        positions: seen.len(),
    }
}

#[tokio::test]
async fn a_hosted_walker_walks_at_the_world_s_speed_at_every_time_scale() {
    let directory = mineworld_test_support::scratch!("walking-pace");
    std::fs::create_dir_all(&*directory).expect("the scratch directory");
    let pack = world(&directory, START_X);
    let mut walks = Vec::new();
    for scale in [1_u32, 6, 12, 24] {
        let walked = walk_at(&pack, scale).await;
        println!(
            "NW-9 (ARC-391) scale {scale}: median {:.0} mm per world second, {} world s from first to last \
             position, {:.0} mm per wall second, {} positions",
            walked.world_speed, walked.world_duration, walked.wall_speed, walked.positions
        );
        walks.push((scale, walked));
    }
    let summary: Vec<(u32, f64, i64)> = walks
        .iter()
        .map(|(scale, walked)| (*scale, walked.world_speed, walked.world_duration))
        .collect();
    for (scale, walked) in &walks {
        assert!(
            (walked.world_speed - EXPECTED_MM_PER_S).abs() <= EXPECTED_MM_PER_S * 0.10,
            "scale {scale}: median {:.0} mm per world second, not 1 340 ± 10 % — every scale: {summary:?}",
            walked.world_speed
        );
        // The whole walk, not only its median stride: a pause of 3 seconds shows. Measured from the first position
        // seen to the last, ground over world time, so a watcher whose first frame comes late (a slow runner at
        // 24×: 7 world seconds) shortens both and changes nothing.
        #[allow(clippy::cast_precision_loss)]
        let whole = walked.travelled / walked.world_duration as f64;
        assert!(
            (whole - EXPECTED_MM_PER_S).abs() <= EXPECTED_MM_PER_S * 0.10,
            "scale {scale}: {whole:.0} mm per world second over the whole walk, not 1 340 ± 10 %: {summary:?}"
        );
        if *scale <= 6 {
            let expected = EXPECTED_MM_PER_S * f64::from(*scale);
            assert!(
                (walked.wall_speed - expected).abs() <= expected * 0.20,
                "scale {scale}: {:.0} mm per wall second, not {expected:.0} ± 20 %",
                walked.wall_speed
            );
        }
    }
}

/// The bearer token the live variant's admin surface opens with (never the invite).
const LIVE_TOKEN: &str = "walking-pace-live-admin-7d2a";
/// Where the live walker starts: 100 m east of the shop's street door, a walk of 75 strides, so that each of the
/// three segments holds enough positions: 10 at 6× (about 10 strides), 10 at 24× (about 24), the rest at 12×.
const LIVE_START_X: i64 = 112_000;
/// The positions after which the live walker is rescaled, and the scale it is rescaled to.
const LIVE_RESCALES: [(usize, u32); 2] = [(10, 24), (20, 12)];

/// AC-TWc-7 (TW-c), as `ARC-391` restates it: the world's walking speed across a live rescale. One `--solo` server
/// at 6×; the walker is rescaled to 24× after its tenth position and to 12× after its twentieth. Each segment's
/// median speed is 1 340 mm per **world** second ± 15 %, the three medians are within 10 % of each other, and the
/// host clock runs at the scale in force.
///
/// Measured on the server's clock, not on the test's: a stride's speed is its length over the world seconds between
/// the frames that showed it (`HostClock`; the clock's own arithmetic is tested in `runtime/world.rs`). Frames arrive at 10 Hz, so a frame's
/// arrival is up to 100 ms after its stride; on a one-second stride that is the whole 10 % this test allows between
/// segments, and the test's own wall clock made it flaky (24× at 1 218 mm/s once). Only strides of one walk count: a
/// pair whose two frames both show the walker walking to the same destination. The paced rule controller sometimes
/// turns aside at a lattice consult — a wander, a greeting — and which lattice instants a segment holds depends on
/// the wall instant of the rescale, so a detour, the pause before the next walk and a walk's short last stride are
/// not pace and are measured in no segment. Neither is a pair that spans a change.
#[tokio::test]
async fn a_walker_keeps_its_pace_across_live_rescales() {
    let directory = mineworld_test_support::scratch!("walking-pace-live");
    std::fs::create_dir_all(&*directory).expect("the scratch directory");
    let pack = world(&directory, LIVE_START_X);
    let server = Server::start(&[
        "server",
        pack.to_str().expect("a printable path"),
        "--town",
        "--time-scale",
        "6",
        "--solo",
        "--admin-token",
        LIVE_TOKEN,
    ])
    .await;
    let mut watcher = Client::connect(server.address).await;
    watcher.join("watcher").await;
    let first = watcher.observation().await;
    let walker = support::tagged(&first, "walker").expect("the walker is on the street");

    let started = Instant::now();
    // Each recorded position, the walk it was part of, and the scale in force when it was seen.
    let mut seen: Vec<(Seen, Option<serde_json::Value>, u32)> = Vec::new();
    let mut scale_now = 6_u32;
    // The indices of the pairs that span a change.
    let mut spanning: Vec<usize> = Vec::new();
    loop {
        assert!(
            started.elapsed() < BOUND,
            "the live walk did not end within {BOUND:?} ({} positions seen)",
            seen.len()
        );
        let observation = watcher.observation().await;
        let Some(at) = walker_at(&observation, walker) else {
            break;
        };
        if seen.last().is_none_or(|(last, ..)| last.at != at) {
            let frame = Seen {
                wall: Instant::now(),
                world: observation.at().seconds(),
                at,
            };
            seen.push((frame, walker_walk(&observation, walker), scale_now));
            let next = LIVE_RESCALES
                .iter()
                .find(|(after, _)| *after == seen.len())
                .map(|(_, to)| *to);
            if let Some(to) = next {
                let answer = support::admin(
                    server.address,
                    "POST",
                    "/admin/clock",
                    Some(LIVE_TOKEN),
                    &format!("{{\"time_scale\": {to}}}"),
                )
                .await;
                assert_eq!(
                    answer.status, 200,
                    "the live rescale to {to}×: {:?}",
                    answer.body
                );
                // The pair that starts at the last position before the change is measured across it.
                spanning.push(seen.len() - 1);
                scale_now = to;
            }
        }
    }
    drop(server);

    // Segment of a pair: the scale in force at its later position.
    let mut segments: std::collections::BTreeMap<u32, (Vec<f64>, Vec<f64>)> = Default::default();
    for (index, pair) in seen.windows(2).enumerate() {
        let ((before, walk_before, _), (after, walk_after, scale)) = (&pair[0], &pair[1]);
        let one_walk = walk_before.is_some() && walk_before == walk_after;
        if spanning.contains(&index) || !one_walk {
            continue;
        }
        let (dx, dy) = (after.at.0 - before.at.0, after.at.1 - before.at.1);
        #[allow(clippy::cast_precision_loss)]
        let travelled = ((dx * dx + dy * dy) as f64).sqrt();
        #[allow(clippy::cast_precision_loss)]
        let gap = (after.world - before.world) as f64;
        if gap <= 0.0 {
            continue;
        }
        let entry = segments.entry(*scale).or_default();
        entry.0.push(travelled / gap);
        entry.1.push(gap);
    }
    let medians: Vec<(u32, f64, f64)> = segments
        .iter()
        .map(|(scale, (speeds, gaps))| {
            assert!(
                speeds.len() >= 3,
                "{scale}×: too few strides of one walk in its segment to judge ({})",
                speeds.len()
            );
            (*scale, median(speeds.clone()), median(gaps.clone()))
        })
        .collect();
    println!("AC-TWc-7 live: {medians:?}");
    assert_eq!(
        medians.len(),
        3,
        "three segments: 6×, 24×, 12×: {medians:?}"
    );
    for (scale, speed, _) in &medians {
        assert!(
            (speed - EXPECTED_MM_PER_S).abs() <= EXPECTED_MM_PER_S * 0.15,
            "{scale}×: median {speed:.0} mm per world second, not 1 340 ± 15 %: {medians:?}"
        );
    }
    let speeds: Vec<f64> = medians.iter().map(|(_, speed, _)| *speed).collect();
    let (slowest, fastest) = (
        speeds.iter().copied().fold(f64::INFINITY, f64::min),
        speeds.iter().copied().fold(0.0, f64::max),
    );
    assert!(
        fastest <= slowest * 1.10,
        "the three segments' medians are not within 10 % of each other: {medians:?}"
    );
    // The host clock really runs at the scale in force: over a whole segment, nine wall seconds or so, the world
    // seconds the frames show per wall second the test measured is the scale ± 10 %. One frame's 100 ms is about
    // 1 % of that, so this holds the server's clock to the wall without the per-stride jitter.
    for scale in segments.keys() {
        let frames: Vec<&Seen> = seen
            .iter()
            .filter(|(_, _, at_scale)| at_scale == scale)
            .map(|(frame, ..)| frame)
            .collect();
        let (Some(first), Some(last)) = (frames.first(), frames.last()) else {
            continue;
        };
        let wall = last.wall.duration_since(first.wall).as_secs_f64();
        #[allow(clippy::cast_precision_loss)]
        let rate = (last.world - first.world) as f64 / wall;
        let expected = f64::from(*scale);
        assert!(
            (rate - expected).abs() <= expected * 0.10,
            "{scale}×: the host clock ran {rate:.2} world seconds per wall second over the segment"
        );
    }
}

/// "Stay where you are" at 12×, where the walker is a stride further every 83 ms: `walk-to` the street without a point,
/// asked once in the middle of a walk of 100 m, ends that walk. The save holds no stride after it.
#[tokio::test]
async fn a_walk_is_ended_by_one_request_at_twelve_times() {
    let directory = mineworld_test_support::scratch!("walking-stay");
    std::fs::create_dir_all(&*directory).expect("the scratch directory");
    let pack = world(&directory, LIVE_START_X);
    let save = support::SaveDir::new("walking-stay-save");
    let server = Server::start(&[
        "server",
        pack.to_str().expect("a printable path"),
        "--save",
        save.path(),
        "--time-scale",
        "12",
    ])
    .await;
    let mut client = Client::connect(server.address).await;
    let (me, _) = client.join("walker").await;
    let street = client
        .observation()
        .await
        .entity(me)
        .and_then(|seen| seen.location())
        .expect("the walker is on the street")
        .place();
    let to = |local: serde_json::Value| {
        json!({ "actor": me, "action_type": "walk-to", "target": null, "actor_location": null,
            "payload": { "action_type": "walk-to", "payload": { "to": { "place": {
                "place": { "entity": street.entity_id().to_string(), "entity_type": "place" },
                "local": local, "facing": null } } } } })
    };
    let (_, set_out) = client
        .submit(to(json!({ "x": 12_000, "y": 3_000, "z": 0 })))
        .await;
    assert!(
        matches!(set_out, ActionResult::Accepted { .. }),
        "{set_out:?}"
    );
    let begun = (LIVE_START_X, 3_000);
    while walker_at(&client.observation().await, me) == Some(begun) {}
    let (_, stay) = client.submit(to(serde_json::Value::Null)).await;
    assert!(matches!(stay, ActionResult::Accepted { .. }), "{stay:?}");
    let answered = client.observation().await.at().seconds();
    while client.observation().await.at().seconds() < answered + 5 {}
    drop(server);

    let tables = headless::Tables::read(Path::new(save.path()));
    let walk: Vec<String> = tables
        .facts
        .iter()
        .filter_map(|(_, bytes)| {
            let fact: EventEnvelope =
                mineworld_persistence::format::decode(bytes, "fact").expect("a fact");
            let record = fact.payload();
            let payload: serde_json::Value =
                serde_json::from_slice(record.payload()).expect("JSON");
            let kind = record.event_type().as_str();
            (payload["person"]["entity"] == json!(me)
                && ["arrived", "walk-started", "walk-ended"].contains(&kind))
            .then(|| match payload["outcome"].as_str() {
                Some(outcome) => format!("{kind} {outcome}"),
                None => kind.to_owned(),
            })
        })
        .collect();
    println!("{walk:?}");
    let replaced = walk
        .iter()
        .position(|fact| fact == "walk-ended replaced")
        .expect("the walk under way was ended");
    assert!(
        walk[..replaced].ends_with(&["arrived".to_owned()]),
        "it was walking: {walk:?}"
    );
    assert_eq!(
        walk[replaced + 1..],
        ["walk-started", "walk-ended arrived"],
        "and not a stride more"
    );
}
