//! The 2D reference client at a full door (`DECISIONS.md` `ARC-394`; design `pr-lt-a-occupancy.md` §3.6,
//! review #835 N1): a player's key-walk into the doorway of a place that holds its limit is refused
//! `place-full` by the server, the client says why from the shared catalog, and **the body holds at the
//! door**: at no sampled frame is it drawn in the far place, and it never comes closer than two radii and
//! the clearance to another drawn person. The held keys do not ask again at every answer (#858) but
//! every few seconds, at any time scale; at once when they are pressed anew, or have taken the body away from the
//! door and back; and when somebody leaves, the key that is still held brings the body in.
//!
//! World: `tests/worlds/occupancy-town`, hosted. Two protocol clients walk sam and sid into the shop
//! (limit 2) through the server's own walk; then the scripted 2D player on sue holds the keys toward the
//! shop's doorway for 20 s (she starts 2.5 m from its street side; the body walks at 1.6 m/s).
//!
//! It starts Godot, so it is `#[ignore]`d and runs at the milestone or by hand:
//!
//! ```text
//! cargo test -p mineworld-cli --test client_2d_occupancy -- --ignored --test-threads=1
//! ```

mod godot2d;
mod headless;
mod support;

use std::time::Duration;

use godot2d::worlds::start;
use godot2d::{Drive, MARKET_TOWN, World, evidence, passed, tagged};
use mineworld_contracts::ActionResult;
use serde_json::{Value, json};
use support::{Client, SaveDir, Server};

const TOWN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/occupancy-town");
const PLAYER: &str = "sue";
/// The shared catalog's English wording of `reason.place-full` (clients/shared/settings/locale/en.po).
const PLACE_FULL_EN: &str = "it is full in there";
/// How long a held key waits before it asks again (`clients/shared/doors/refused_doors.gd`, AGAIN_MS).
const REPEAT_S: u64 = 5;
/// Two radii less the tolerance (`CLEARANCE`, 495 mm), in metres: no two drawn people closer.
const CLEARANCE_M: f64 = 0.495;

/// `seat` walks into the shop.
async fn walk_into_the_shop(address: std::net::SocketAddr, seat: &str, shop: &str) {
    walk_to(address, seat, shop, (3_000, 2_500)).await;
}

/// `seat` walks to `at` in `place` through the server's own route, which the world walks (`ARC-391`), until the walk
/// is over.
async fn walk_to(address: std::net::SocketAddr, seat: &str, place: &str, at: (i32, i32)) {
    let mut client = Client::connect(address).await;
    let (me, _) = client.join(seat).await;
    let request = |action: &str, payload: Value| {
        json!({ "actor": me, "action_type": action, "target": null,
            "payload": { "action_type": action, "payload": payload }, "actor_location": null })
    };
    let to = json!({ "place": { "entity": place, "entity_type": "place" },
        "local": { "x": at.0, "y": at.1, "z": 0 }, "facing": null });
    let (_, walked) = client
        .submit(request("walk-to", json!({ "to": { "place": to } })))
        .await;
    assert!(
        matches!(walked, ActionResult::Accepted { .. }),
        "{seat} sets out: {walked:?}"
    );
    client.walk_ended(me).await;
    // Left, not dropped: the seat can be taken again at once.
    client.leave().await;
}

/// Whether keys held for `seconds` at a refused doorway asked again, and at most every REPEAT_S.
fn repeats(hold: &Value, seconds: u64) -> bool {
    hold["crossings_asked"]
        .as_u64()
        .is_some_and(|asked| (2..=1 + seconds / REPEAT_S).contains(&asked))
}

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d_occupancy -- --ignored"]
async fn a_key_walk_into_a_full_shop_holds_at_the_door() {
    let world = World::start(&["server", TOWN], None).await;
    let shop = godot2d::worlds::ids(TOWN)["shop"].clone();
    walk_into_the_shop(world.address, "sam", &shop).await;
    walk_into_the_shop(world.address, "sid", &shop).await;

    let steps = json!([
        { "hold_into_doorway": { "tag": "shop", "seconds": 17 } },
        { "hold_into_doorway": { "tag": "shop", "seconds": 1, "away_and_back": 1.6 } },
        { "self": true },
    ]);
    let (drive, _dir) = start(world.address, PLAYER, "2d-occupancy", &steps, &[]);
    let (status, lines) = drive.finish().await;
    assert!(
        status.success() && passed(&lines),
        "the drive passes:\n{}",
        lines.join("\n")
    );
    let mut holds = evidence(&lines, "door_hold").into_iter();
    let hold = holds.next().expect("a door-hold report");
    let again = holds.next().expect("a second door-hold report");
    assert!(
        hold["frames"].as_u64().unwrap_or(0) > 300,
        "the hold was sampled for its 17 s: {hold}"
    );
    assert_eq!(
        hold["frames_elsewhere"].as_u64(),
        Some(0),
        "the body never crosses into the shop: {hold}"
    );
    // `frames_in_far_footprint` is reported, not asserted: on 2026-12-13 it counted every sampled frame,
    // the first included (before the body could have walked 2.5 m), while the walker never crossed — so it
    // does not yet measure what it names (design §11.1 C4, INCONCLUSIVE). The claim it was meant to hold is
    // the walker's: `frames_elsewhere` above.
    assert_eq!(
        hold["observed_place"], hold["place"],
        "the world keeps sue outside: {hold}"
    );
    let toasts: Vec<&str> = hold["toasts"]
        .as_array()
        .map(|said| said.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    assert!(
        toasts.iter().all(|said| said.contains(PLACE_FULL_EN)),
        "every refusal is said in the shared catalog's words: {toasts:?}"
    );
    assert_eq!(
        hold["crossings_asked"].as_u64(),
        Some(toasts.len() as u64),
        "every answer is shown: {hold}"
    );
    assert!(repeats(&hold, 17), "asked every few seconds: {hold}");
    for held in [&hold, &again] {
        let beyond = held["beyond_door_m"].as_f64().expect("a distance");
        assert!(beyond <= 0.0, "drawn {beyond} m past the doorway: {held}");
    }
    // A new press asks at once, and so does walking away and back without letting go; neither gets in.
    assert_eq!(again["crossings_asked"].as_u64(), Some(2), "{again}");
    assert_eq!(again["frames_elsewhere"].as_u64(), Some(0), "{again}");
    assert_eq!(again["observed_place"], again["place"], "{again}");
    let closest = hold["closest_other_m"].as_f64().unwrap_or(-1.0);
    assert!(
        !(0.0..CLEARANCE_M).contains(&closest),
        "never interpenetrating another drawn person: {closest} m"
    );
}

/// At eight times the world's speed a stride is longer, and the refusal puts the body farther back from the door
/// than one may go before it counts as having left it.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d_occupancy -- --ignored"]
async fn held_keys_do_not_flood_a_full_shop_in_a_fast_world() {
    let world = World::start(&["server", TOWN, "--time-scale", "8"], None).await;
    let shop = godot2d::worlds::ids(TOWN)["shop"].clone();
    walk_into_the_shop(world.address, "sam", &shop).await;
    walk_into_the_shop(world.address, "sid", &shop).await;
    let steps = json!([{ "hold_into_doorway": { "tag": "shop", "seconds": 12 } }]);
    let (drive, _dir) = start(world.address, PLAYER, "2d-occupancy-fast", &steps, &[]);
    let (status, lines) = drive.finish().await;
    assert!(status.success() && passed(&lines), "{}", lines.join("\n"));
    let hold = evidence(&lines, "door_hold").pop().expect("a report");
    assert!(repeats(&hold, 12), "asked every few seconds: {hold}");
    assert_eq!(hold["frames_elsewhere"].as_u64(), Some(0), "{hold}");
}

/// A shop with room lets a held key in at the first request.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d_occupancy -- --ignored"]
async fn a_held_key_goes_into_a_shop_with_room_at_once() {
    let world = World::start(&["server", TOWN], None).await;
    let steps = json!([{ "hold_into_doorway": { "tag": "shop", "seconds": 4 } }]);
    let (drive, _dir) = start(world.address, PLAYER, "2d-occupancy-open", &steps, &[]);
    let (status, lines) = drive.finish().await;
    assert!(status.success() && passed(&lines), "{}", lines.join("\n"));
    let hold = evidence(&lines, "door_hold").pop().expect("a report");
    assert_eq!(hold["asked_to_get_in"].as_u64(), Some(1), "{hold}");
    assert_eq!(hold["toasts"], json!([]), "{hold}");
}

/// Somebody leaves the full shop while the player holds the key: the player walks in without letting go.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d_occupancy -- --ignored"]
async fn a_held_key_goes_in_when_somebody_leaves() {
    let world = World::start(&["server", TOWN], None).await;
    let places = godot2d::worlds::ids(TOWN);
    walk_into_the_shop(world.address, "sam", &places["shop"]).await;
    walk_into_the_shop(world.address, "sid", &places["shop"]).await;
    let steps = json!([{ "hold_into_doorway": { "tag": "shop", "seconds": 20 } }]);
    let (drive, _dir) = start(world.address, PLAYER, "2d-occupancy-room", &steps, &[]);
    // Somebody on the street sees sue walk to the door; seconds later, when she was refused, sam leaves.
    let mut watcher = Client::connect(world.address).await;
    watcher.join("gus").await;
    let began = where_is(&mut watcher, &places["sue"]).await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(90);
    while where_is(&mut watcher, &places["sue"]).await == began {
        assert!(tokio::time::Instant::now() < deadline, "sue never set out");
    }
    tokio::time::sleep(Duration::from_secs(7)).await;
    walk_to(world.address, "sam", &places["street"], (12_000, 3_000)).await;
    let (status, lines) = drive.finish().await;
    assert!(status.success() && passed(&lines), "{}", lines.join("\n"));
    let hold = evidence(&lines, "door_hold").pop().expect("a report");
    // Counted up to the way in: the key stays down, and in this town, whose shop is drawn over the street before its
    // door, going on the same way leads out again.
    let refusals = hold["toasts"].as_array().expect("the toasts");
    assert!(
        (1..=4).contains(&refusals.len())
            && refusals.iter().all(|said| said
                .as_str()
                .is_some_and(|said| said.contains(PLACE_FULL_EN))),
        "refused because it was full, and for nothing else: {hold}"
    );
    assert_eq!(
        hold["asked_to_get_in"].as_u64(),
        Some(refusals.len() as u64 + 1),
        "the first request with room brings the body in: {hold}"
    );
}

/// Where the next observation shows the person `id` in its place, millimetres.
async fn where_is(watcher: &mut Client, id: &str) -> Option<(i64, i64)> {
    let seen = watcher.observation().await;
    let person = seen
        .entities()
        .iter()
        .find(|entity| entity.id().raw().to_string() == id)?;
    let local = person.location()?.local()?;
    Some((local.x().value().into(), local.y().value().into()))
}

/// #1050: held keys walk on at every speed a hosted world offers, and no report of theirs is refused. The street ends
/// about seven metres on: a held key goes on asking there, and has to keep to the server's request budget.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d_occupancy -- --ignored"]
async fn held_keys_walk_on_at_every_time_scale() {
    for scale in ["1", "8", "11", "12", "24"] {
        let save = SaveDir::new("held-keys-2d");
        // the sustained rate of the default budget, with half its burst: too many a second is refused within seconds
        let server = Server::start(&[
            "server",
            MARKET_TOWN,
            "--save",
            save.path(),
            "--time-scale",
            scale,
            "--request-budget",
            "10/10",
        ])
        .await;
        let drive = Drive::start(server.address, "visitor", &["--drive=keys", "--hold=4"]);
        let (status, lines) = drive.finish().await;
        assert!(status.success(), "{scale}x: the client ran to its end");
        let speed = evidence(&lines, "keys")[0]["drawn_speed"]
            .as_f64()
            .expect("a speed");
        let walked = &evidence(&lines, "keys_walked")[0];
        let [m, s] = ["m", "s"].map(|key| walked[key].as_f64().expect("a number"));
        println!("MEASURED keys at {scale}x: {m:.2} m in {s:.2} s at {speed:.2} m/s");
        let limited: Vec<Value> = tagged(&lines, "RESULT ")
            .into_iter()
            .filter(|answer| answer["refused"] == "rate_limited")
            .collect();
        assert!(limited.is_empty(), "{scale}x: {limited:?}");
        assert!(
            m >= (0.5 * speed * s).min(6.0),
            "{scale}x: {m:.2} m in {s:.2} s at {speed:.2} m/s"
        );
    }
}

/// #1158: a budget too small for the keys' reports holds them back, and nothing else: the body goes on, is never put
/// back, and no message says that anything was refused.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d_occupancy -- --ignored"]
async fn held_keys_are_only_held_back_by_a_small_budget() {
    let save = SaveDir::new("held-back-2d");
    // about 5 m in the second: the street ends about seven metres on, and there the world stops the body
    let server = Server::start(&[
        "server",
        MARKET_TOWN,
        "--save",
        save.path(),
        "--time-scale",
        "4",
        "--request-budget",
        "3/3",
    ])
    .await;
    let drive = Drive::start(server.address, "visitor", &["--drive=keys", "--hold=1"]);
    let (status, lines) = drive.finish().await;
    assert!(status.success(), "the client ran to its end");
    let refused: Vec<Value> = tagged(&lines, "RESULT ")
        .into_iter()
        .filter_map(|answer| answer.get("refused").cloned())
        .collect();
    let walked = &evidence(&lines, "keys_walked")[0];
    let seen = &evidence(&lines, "keys_seen")[0];
    println!("MEASURED keys at 3/3: {walked}, {seen}, refused {refused:?}");
    assert!(
        !refused.is_empty() && refused.iter().all(|code| code == "rate_limited"),
        "the budget, and only the budget, refused: {refused:?}"
    );
    assert!(walked["m"].as_f64().expect("a number") >= 4.0, "{walked}");
    assert_eq!(*seen, json!({ "put_back": 0, "messages": 0 }));
}
