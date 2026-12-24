//! A 3D launch reaches its first view whatever place its seat is in (3D-UP, `I-5`;
//! `.structured-coding/plans/mvp0/pr-3d-undrawn-seat-place.md` §5).
//!
//! ```text
//! T-1  a save in which `visitor` stands in The Flats (`fixtures/visitor-in-flats/<world>`, its SOURCE.md),
//!      for Market Town and Social Café: the 3D join check (`--slice-join-check`) as `visitor` is
//!      placed where the world says, in The Flats drawn as a shell, never "(not drawn by this slice)"
//! M-5  a copy of Market Town whose Flats disclose no place-shape, `visitor` starting there: the player's
//!      launch (no probe) leaves its loading layer for the worded undrawn state within the limit, rather
//!      than waiting for a placement that cannot come
//! ```
//!
//! T-1 and M-5 start Godot and a server, so they are `#[ignore]`d: `cargo test` reports them as ignored, never as
//! passed. T-1's saves are also opened without Godot, by an ordinary test: a change of a system's version or
//! composition that refuses them fails in its own pull request, not in the next night's run (#913).
//!
//! ```text
//! cargo test -p mineworld-cli --test client_3d_undrawn -- --ignored --test-threads=1
//! ```

mod godot2d;
mod godot3d;
mod headless;
mod support;

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use godot2d::World;
use godot2d::worlds::copy_dir;
use support::{Client, INVITE, SaveDir};

const WORLDS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds");
const FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/visitor-in-flats"
);
/// The player launch's limit: the slice builds its scene and bakes its light before the loading layer
/// can finish (the connected launches of this suite take 30 to 90 s on a developer machine).
const LAUNCH_LIMIT: Duration = Duration::from_secs(300);

/// Runs the 3D slice headless against `server` as `visitor` with `extra`, until it exits or `until` holds
/// for a printed line (then it is killed), or LAUNCH_LIMIT passes (then it is killed and the test fails).
/// Returns every line, standard error included.
fn slice(
    server: std::net::SocketAddr,
    key: &str,
    extra: &[&str],
    until: fn(&str) -> bool,
) -> Vec<String> {
    let binary = godot3d::imported();
    let mut child = Command::new(binary)
        .args([
            "--headless",
            "--path",
            godot3d::PROJECT,
            "res://scenes/slice.tscn",
            "--",
        ])
        .arg(format!("--server={server}"))
        .arg("--seat=visitor")
        .arg(format!("--world-key={key}"))
        .arg(format!("--invite={INVITE}"))
        .arg("--settings=none")
        .args(extra)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("godot runs");
    let lines = Arc::new(Mutex::new(Vec::new()));
    let readers: Vec<_> = [
        Box::new(child.stdout.take().expect("piped")) as Box<dyn std::io::Read + Send>,
        Box::new(child.stderr.take().expect("piped")) as Box<dyn std::io::Read + Send>,
    ]
    .into_iter()
    .map(|stream| {
        let sink = Arc::clone(&lines);
        std::thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                eprintln!("[3d] {line}");
                sink.lock().expect("lines").push(line);
            }
        })
    })
    .collect();
    let began = Instant::now();
    loop {
        if child.try_wait().expect("waitable").is_some() {
            break;
        }
        if lines.lock().expect("lines").iter().any(|l| until(l)) {
            let _ = child.kill();
            let _ = child.wait();
            break;
        }
        assert!(
            began.elapsed() < LAUNCH_LIMIT,
            "the 3D launch did not finish in {LAUNCH_LIMIT:?}; it printed:\n{}",
            lines.lock().expect("lines").join("\n")
        );
        std::thread::sleep(Duration::from_millis(200));
    }
    let _ = child.kill();
    let _ = child.wait();
    for reader in readers {
        reader.join().expect("a reader ends");
    }
    lines.lock().expect("lines").clone()
}

/// A server on a copy of `world`'s save fixture; the copy lives as long as the returned directory.
async fn serve_fixture(name: &str, world: &str) -> (SaveDir, World) {
    let save = SaveDir::new(&format!("{name}-{world}"));
    std::fs::create_dir_all(save.path()).expect("the save's directory");
    std::fs::copy(
        Path::new(FIXTURES).join(world).join("world.sqlite"),
        Path::new(save.path()).join("world.sqlite"),
    )
    .expect("the fixture copies");
    let pack = format!("{WORLDS}/{world}");
    let server = World::start(&["server", &pack, "--save", save.path()], None).await;
    (save, server)
}

/// T-1's saves open under this binary, and `visitor` stands in The Flats in each.
#[tokio::test]
async fn the_saves_of_t1_open_with_the_visitor_in_the_flats() {
    for world in ["market-town", "social-cafe"] {
        let (_save, server) = serve_fixture("undrawn-opens", world).await;
        let mut client = Client::connect(server.address).await;
        client.join("visitor").await;
        let seen = serde_json::to_value(client.observation().await).expect("serializes");
        let here = &seen["self_location"]["place"]["entity"];
        assert!(
            here.is_string() || here.is_u64(),
            "{world}: no place: {seen}"
        );
        let place = seen["entities"]
            .as_array()
            .expect("entities")
            .iter()
            .find(|entity| entity["id"] == *here)
            .unwrap_or_else(|| panic!("{world}: the visitor does not perceive its place: {seen}"));
        assert!(
            place.to_string().contains("The Flats"),
            "{world}: the visitor is not in The Flats but in {place}"
        );
    }
}

/// T-1 on one world's save fixture.
async fn visitor_in_the_flats_is_drawn(world: &str) {
    let (_save, server) = serve_fixture("undrawn-t1", world).await;
    let lines = slice(
        server.address,
        world,
        &["--slice-join-check", "--join-wait=60"],
        |_| false,
    );
    let has = |want: &str| lines.iter().any(|l| l.contains(want));
    assert!(
        has("[link] in the The Flats"),
        "{world}: the seat is not in The Flats:\n{}",
        lines.join("\n")
    );
    assert!(
        !has("(not drawn by this slice)"),
        "{world}: The Flats is not drawn:\n{}",
        lines.join("\n")
    );
    assert!(
        has("placed where the world says you are"),
        "{world}: never placed:\n{}",
        lines.join("\n")
    );
    assert!(
        has("\"drawn\":\"shell\""),
        "{world}: The Flats is not drawn as a shell:\n{}",
        lines.join("\n")
    );
    assert!(
        lines.iter().any(|l| l == "all join checks pass"),
        "{world}: the join check failed:\n{}",
        lines.join("\n")
    );
    drop(server);
}

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_3d_undrawn -- --ignored"]
async fn t1_market_town_visitor_in_the_flats_is_drawn_and_placed() {
    visitor_in_the_flats_is_drawn("market-town").await;
}

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_3d_undrawn -- --ignored"]
async fn t1_social_cafe_visitor_in_the_flats_is_drawn_and_placed() {
    visitor_in_the_flats_is_drawn("social-cafe").await;
}

/// A copy of Market Town whose apartments' `body:` (its last section) is removed and whose `visitor` starts
/// there: a place a seat stands in that discloses no shape. The edits are checked, never guessed.
fn unshaped_market_town(into: &Path) -> String {
    let pack = into.join("market-town");
    copy_dir(&Path::new(WORLDS).join("market-town"), &pack);
    let flats = pack.join("places/apartments.yaml");
    let text = std::fs::read_to_string(&flats).expect("apartments.yaml");
    let cut = text
        .find("\nbody:")
        .expect("apartments has a body: section");
    assert!(
        !text[cut + 1..]
            .lines()
            .skip(1)
            .any(|l| l.chars().next().is_some_and(|c| c.is_ascii_lowercase())),
        "apartments.yaml has a section after body:"
    );
    std::fs::write(&flats, &text[..=cut]).expect("apartments.yaml written");
    let person = pack.join("people/visitor.yaml");
    let p = std::fs::read_to_string(&person).expect("visitor.yaml");
    let start = "  place: cafe\n  position:\n    x: 1610\n    y: 600\n";
    assert_eq!(
        p.matches(start).count(),
        1,
        "visitor's start is not the expected text"
    );
    std::fs::write(
        &person,
        p.replace(
            start,
            "  place: apartments\n  position:\n    x: 4000\n    y: 3000\n",
        ),
    )
    .expect("visitor.yaml written");
    pack.to_str().expect("a UTF-8 path").to_owned()
}

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_3d_undrawn -- --ignored"]
async fn m5_a_place_with_no_shape_ends_loading_on_the_worded_state() {
    let dir = mineworld_test_support::scratch!(empty "undrawn-m5");
    let pack = unshaped_market_town(&dir);
    let server = World::start(&["server", &pack], None).await;
    // the player's launch: no probe, so the loading layer waits as it does for a player
    let lines = slice(server.address, "market-town", &[], |l| {
        l.starts_with("[startup]") && l.contains("in an undrawn place, worded")
    });
    let has = |want: &str| lines.iter().any(|l| l.contains(want));
    assert!(
        has("[link] in the The Flats (not drawn by this slice)"),
        "the seat's undrawn place is not said:\n{}",
        lines.join("\n")
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("[startup]") && l.contains("client scene")),
        "the loading layer never finished on the worded state:\n{}",
        lines.join("\n")
    );
    // red team N2 on #854: the worded state is a real view -- the far field drawn (I-4), input (and so the
    // settings menu's Quit) no longer held
    assert!(
        has("in an undrawn place, worded; far field drawn: true; input held: false"),
        "the worded state is not a live view with the far field drawn:\n{}",
        lines.join("\n")
    );
    assert!(
        !has("placed where the world says you are"),
        "a place with no shape was placed:\n{}",
        lines.join("\n")
    );
    drop(server);
    drop(dir);
}
