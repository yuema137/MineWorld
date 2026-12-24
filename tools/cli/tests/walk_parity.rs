//! RP-a §7.1 — **walk parity: the same walk takes the same world time in every host** (`DECISIONS.md`
//! `ARC-391`; `pr-research-parity.md` INV-RP-1).
//!
//! ```text
//! (a) mineworld run   <street-and-shop> --seed S --days 1 --save A     headless, the lattice at 900 s
//! (b) mineworld server <street-and-shop> --town --time-scale 1  --save B   hosted, real time
//! (c) mineworld server <street-and-shop> --town --time-scale 12 --save C   hosted, 12× fast-forward
//! ```
//!
//! The walker is seat 0, so every host consults it first at the genesis instant itself (`run`: `genesis + k`;
//! hosted: `genesis + k·scale`) on the same observation and seed: each host asks the same `walk-to` (the shop)
//! at the same instant. What happens next is the world's alone. PASS iff in all three saves the walker's
//! first walk has the same `walk-started` instant, the same `arrived` positions at the same world-second
//! offsets, and the same outcome; and its open leg along the street takes `ceil(L / 1 340)` world seconds.
//!
//! Before RP-a the three disagreed by construction: `run` stepped a walk every 30 world seconds, the hosted
//! seat every wall second (12 world seconds at 12×). A host that paced a walk again, or any rule that read
//! the time scale, would make (b) and (c) differ from (a) and fail here. (d) — `run --cognition` with a
//! recorded cassette — is the lockstep runner's, in `cognition/lm-controller` (RP-a a4).

mod headless;
mod support;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use headless::{Tables, mineworld, stderr, stdout};
use mineworld_contracts::{EntityId, EventEnvelope};
use mineworld_persistence::format;
use serde_json::Value;
use support::{SaveDir, Server};

/// The seed every host is given.
const SEED: &str = "3";
/// Where the walker starts on the street: 28 m east of the shop's street door at (12 000, 3 000).
const START: (i64, i64) = (40_000, 3_000);

/// Writes the street-and-shop world: one walker whose whole day is the shop, starting at [`START`]. The work part
/// is punctual and begins a minute after genesis, so the rule's commute rung — a condition, no draw (`ARC-392`
/// §5.1) — is due at every host's first consult whatever its lattice period: each host asks the same `walk-to` at
/// genesis. (Since RP-b1 the agenda roll is a rate, so a non-punctual part's walk falls at a host-dependent
/// lattice instant: the requests would differ, and INV-RP-1 holds only for the same requests.)
fn world(directory: &Path) -> PathBuf {
    let pack = directory.join("parity-street");
    for sub in ["places", "people"] {
        std::fs::create_dir_all(pack.join(sub)).expect("a directory");
    }
    std::fs::write(
        pack.join("world.yaml"),
        "world:\n  id: parity-street\n  name: Parity Street\n  version: 0.1.0\n  license: MIT\n\
         mineworld: \"^0.1\"\nsystems:\n  - presence\n  - movement\n  - schedule\nplaces:\n  \
         - shop\n  - street\npopulation:\n  - walker\nseats:\n  - walker\n",
    )
    .expect("world.yaml");
    std::fs::write(pack.join("places/street.yaml"), "tags:\n  - street\n").expect("street");
    std::fs::write(
        pack.join("places/shop.yaml"),
        "tags:\n  - shop\npassages:\n  - to: street\n    here: { x: 1500, y: 200 }\n    \
         there: { x: 12000, y: 3000 }\n",
    )
    .expect("shop");
    std::fs::write(
        pack.join("people/walker.yaml"),
        format!(
            "routine:\n  - {{ from: \"00:01\", place: shop, label: work, punctual: true }}\n  \
             - {{ from: \"12:00\", place: shop, label: stock }}\ntags:\n  - walker\n\
             location:\n  place: street\n  position:\n    x: {}\n    y: {}\n",
            START.0, START.1
        ),
    )
    .expect("walker");
    pack
}

/// The walker's first walk as one save recorded it: its `walk-started` instant, then each `arrived`
/// (world-second offset from the start, place, position), then the outcome and the offset it ended at.
/// One stride: its world-second offset from the walk's start, the place, and the position there.
type Stride = (i64, EntityId, Option<(i64, i64)>);

#[derive(Debug, PartialEq, Eq)]
struct Walk {
    started: i64,
    strides: Vec<Stride>,
    ended: Option<(i64, String)>,
}

fn entity(value: &Value) -> EntityId {
    serde_json::from_value(value["entity"].clone()).expect("an entity reference")
}

fn first_walk(save: &Path) -> Walk {
    let mut walk: Option<Walk> = None;
    for (_, bytes) in Tables::read(save).facts {
        let fact: EventEnvelope = format::decode(&bytes, "fact").expect("a fact");
        let kind = fact.payload().event_type().as_str().to_owned();
        let payload: Value = serde_json::from_slice(fact.payload().payload()).expect("JSON");
        let at = fact.at().seconds();
        match (kind.as_str(), walk.as_mut()) {
            ("walk-started", None) => {
                walk = Some(Walk {
                    started: at,
                    strides: Vec::new(),
                    ended: None,
                });
            }
            ("arrived", Some(walk)) if walk.ended.is_none() => {
                let local = payload["location"]["local"].as_object().map(|local| {
                    (
                        local["x"].as_i64().expect("x"),
                        local["y"].as_i64().expect("y"),
                    )
                });
                walk.strides.push((
                    at - walk.started,
                    entity(&payload["location"]["place"]),
                    local,
                ));
            }
            ("walk-ended", Some(walk)) if walk.ended.is_none() => {
                let outcome = payload["outcome"].as_str().expect("an outcome").to_owned();
                walk.ended = Some((at - walk.started, outcome));
            }
            _ => {}
        }
    }
    walk.expect("the walker set out")
}

/// (b), (c): the server at `scale`, saving into `save`, stopped once its world is a minute old.
async fn hosted(pack: &Path, save: &SaveDir, scale: u32) {
    let scale_text = scale.to_string();
    let server = Server::start(&[
        "server",
        pack.to_str().expect("a printable path"),
        "--town",
        "--seed",
        SEED,
        "--time-scale",
        &scale_text,
        "--save",
        save.path(),
    ])
    .await;
    let started = Instant::now();
    loop {
        let at = server.status().await["at"]
            .as_i64()
            .expect("the world's instant");
        if at >= 60 {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(180),
            "scale {scale}: the world reached only {at} s"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    drop(server);
}

#[tokio::test]
async fn the_same_walk_takes_the_same_world_time_in_run_and_hosted_at_any_scale() {
    let directory = mineworld_test_support::scratch!("walk-parity");
    std::fs::create_dir_all(&*directory).expect("the scratch directory");
    let pack = world(&directory);

    // (a) run, headless.
    let run_save = directory.join("run-save");
    let output = mineworld(&[
        "run",
        pack.to_str().expect("a printable path"),
        "--headless",
        "--seed",
        SEED,
        "--days",
        "1",
        "--save",
        run_save.to_str().expect("a printable path"),
    ]);
    assert!(
        output.status.success(),
        "run: {}\n{}",
        stderr(&output),
        stdout(&output)
    );
    let a = first_walk(&run_save);

    // (b) and (c), hosted.
    let (one, twelve) = (
        SaveDir::new("walk-parity-1x"),
        SaveDir::new("walk-parity-12x"),
    );
    hosted(&pack, &one, 1).await;
    hosted(&pack, &twelve, 12).await;
    let (b, c) = (
        first_walk(Path::new(one.path())),
        first_walk(Path::new(twelve.path())),
    );
    println!("(a) run: {a:?}\n(b) 1×: {b:?}\n(c) 12×: {c:?}");

    assert_eq!(
        a.ended.as_ref().map(|(_, outcome)| outcome.as_str()),
        Some("arrived")
    );
    assert_eq!(
        a, b,
        "run and the server at 1× walk the same walk in the same world time"
    );
    assert_eq!(
        a, c,
        "and at 12×: the scale changes the wall time, never the walk"
    );

    // The open leg along the street: from (40 000, 3 000) west to the door (12 000, 3 000), 28 000 mm,
    // ceil(28 000 / 1 340) = 21 strides, one a world second from the second after walk-to: the walker
    // reaches the door at offset 21 and is in the shop at offset 22.
    let street = a.strides[0].1;
    let on_street: Vec<i64> = a
        .strides
        .iter()
        .filter(|(_, place, _)| *place == street)
        .map(|(offset, ..)| *offset)
        .collect();
    assert_eq!(
        on_street,
        (1..=21).collect::<Vec<_>>(),
        "a stride each world second"
    );
    assert_eq!(
        a.strides[20].2,
        Some((12_000, 3_000)),
        "the 21st stride reaches the door"
    );
    for pair in a.strides[..21].windows(2) {
        let ((_, _, Some(from)), (_, _, Some(to))) = (pair[0], pair[1]) else {
            panic!("positions on the street");
        };
        assert!(
            (from.0 - to.0).abs() <= 1_340,
            "at most 1 340 mm a stride: {pair:?}"
        );
    }
}
