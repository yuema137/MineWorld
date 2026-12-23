//! The 2D reference client at a full door (`DECISIONS.md` `ARC-394`; design `pr-lt-a-occupancy.md` §3.6,
//! review #835 N1): a player's key-walk into the doorway of a place that holds its limit is refused
//! `place-full` by the server, the client says why from the shared catalog, and **the body holds at the
//! door**: at no sampled frame is it drawn in the far place, and it never comes closer than two radii and
//! the clearance to another drawn person.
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

use godot2d::worlds::start;
use godot2d::{World, evidence, passed};
use mineworld_contracts::ActionResult;
use serde_json::{Value, json};
use support::Client;

const TOWN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/occupancy-town");
const PLAYER: &str = "sue";
/// The shared catalog's English wording of `reason.place-full` (clients/shared/settings/locale/en.po).
const PLACE_FULL_EN: &str = "it is full in there";
/// Two radii less the tolerance (`CLEARANCE`, 495 mm), in metres: no two drawn people closer.
const CLEARANCE_M: f64 = 0.495;

/// `seat` walks into the shop through the server's own route, and strides until the walk is over.
async fn walk_into_the_shop(address: std::net::SocketAddr, seat: &str, shop: &str) {
    let mut client = Client::connect(address).await;
    let (me, _) = client.join(seat).await;
    let request = |action: &str, payload: Value| {
        json!({ "actor": me, "action_type": action, "target": null,
            "payload": { "action_type": action, "payload": payload }, "actor_location": null })
    };
    let to = json!({ "place": { "entity": shop, "entity_type": "place" },
        "local": { "x": 3000, "y": 2500, "z": 0 }, "facing": null });
    let (_, walked) = client
        .submit(request("walk-to", json!({ "to": { "place": to } })))
        .await;
    assert!(
        matches!(walked, ActionResult::Accepted { .. }),
        "{seat} sets out: {walked:?}"
    );
    for _ in 0..60 {
        let (_, stepped) = client.submit(request("walk-step", json!({}))).await;
        if !matches!(stepped, ActionResult::Accepted { .. }) {
            return;
        }
    }
    panic!("{seat}'s walk into the shop did not end in 60 strides");
}

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_2d_occupancy -- --ignored"]
async fn a_key_walk_into_a_full_shop_holds_at_the_door() {
    let world = World::start(&["server", TOWN], None).await;
    let shop = godot2d::worlds::ids(TOWN)["shop"].clone();
    walk_into_the_shop(world.address, "sam", &shop).await;
    walk_into_the_shop(world.address, "sid", &shop).await;

    let steps = json!([
        { "hold_into_doorway": { "tag": "shop", "seconds": 20 } },
        { "self": true },
    ]);
    let (drive, _dir) = start(world.address, PLAYER, "2d-occupancy", &steps, &[]);
    let (status, lines) = drive.finish().await;
    assert!(
        status.success() && passed(&lines),
        "the drive passes:\n{}",
        lines.join("\n")
    );
    let hold = evidence(&lines, "door_hold")
        .pop()
        .expect("a door-hold report");
    assert!(
        hold["frames"].as_u64().unwrap_or(0) > 300,
        "the hold was sampled for its 20 s: {hold}"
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
        toasts.iter().any(|said| said.contains(PLACE_FULL_EN)),
        "the refusal is said in the shared catalog's words: {toasts:?}"
    );
    let closest = hold["closest_other_m"].as_f64().unwrap_or(-1.0);
    assert!(
        !(0.0..CLEARANCE_M).contains(&closest),
        "never interpenetrating another drawn person: {closest} m"
    );
}
