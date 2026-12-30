//! The 3D reference client at a full door (`DECISIONS.md` `ARC-394`; design `pr-lt-a-occupancy.md` §3.6; #857),
//! the 3D twin of `client_2d_occupancy.rs`: a player who holds "walk" into the doorway of a place that holds its
//! limit is refused `place-full`, and **at no drawn frame is the body past the doorway**, in a wall or in a
//! person. Held keys ask again every few seconds, and bring the body in when somebody leaves. At a doorway the world lets them through, the body goes in, and
//! until the world has said so it is not drawn past that doorway either.
//!
//! World: `tests/worlds/occupancy-town`, hosted, drawn plainly (it has no depiction). Two protocol clients walk
//! sam and sid into the shop (limit 2); then the 3D slice's probe on sue holds the key into the shop's doorway,
//! and into the hall's, which has no limit.
//!
//! It starts Godot, so it is `#[ignore]`d and runs at the milestone or by hand:
//!
//! ```text
//! cargo test -p mineworld-cli --test client_3d_occupancy -- --ignored --test-threads=1
//! ```

mod godot2d;
mod godot3d;
mod headless;
mod support;

use std::net::SocketAddr;
use std::time::Duration;

use godot2d::World;
use godot2d::evidence;
use godot3d::{passed, play_in};
use mineworld_contracts::ActionResult;
use mineworld_server::WireObservation;
use serde_json::{Value, json};
use support::Client;

const TOWN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/occupancy-town");
/// This test town declares no far field, and the slice draws no world without one: it is shown in the plain
/// countryside made for the other test yard.
const FAR_FIELD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../presentation/mineworld-default/3D/far_field/bodies-yard.yaml"
);
/// Two radii less the tolerance (`CLEARANCE`, 495 mm), in metres: no two drawn people closer.
const CLEARANCE_M: f64 = 0.495;

/// How long a held key waits before it asks again (`clients/shared/doors/refused_doors.gd`, AGAIN_MS).
const REPEAT_S: u64 = 5;

/// `seat` walks into the shop.
async fn walk_into_the_shop(address: SocketAddr, seat: &str, shop: &str) {
    walk_to(address, seat, shop, (3_000, 2_500)).await;
}

/// `seat` walks to `at` in `place` through the server's own route, until the walk is over.
async fn walk_to(address: SocketAddr, seat: &str, place: &str, at: (i32, i32)) {
    let mut client = Client::connect(address).await;
    let (me, _) = client.join(seat).await;
    let to = json!({ "place": { "entity": place, "entity_type": "place" },
        "local": { "x": at.0, "y": at.1, "z": 0 }, "facing": null });
    let (_, walked) = client
        .submit(
            json!({ "actor": me, "action_type": "walk-to", "target": null,
            "payload": { "action_type": "walk-to", "payload": { "to": { "place": to } } },
            "actor_location": null }),
        )
        .await;
    assert!(
        matches!(walked, ActionResult::Accepted { .. }),
        "{seat} sets out: {walked:?}"
    );
    client.walk_ended(me).await;
    // Left, not dropped: the seat can be taken again at once.
    client.leave().await;
}

/// The slice's probe on sue plays `steps`; its door-hold reports and every line it printed.
async fn holds(address: SocketAddr, name: &'static str, steps: Value) -> (Vec<Value>, Vec<String>) {
    let (status, lines) = tokio::task::spawn_blocking(move || {
        let far = format!("--slice-far-field-file={FAR_FIELD}");
        play_in("occupancy-town", address, "sue", name, &steps, &[&far])
    })
    .await
    .expect("the probe runs");
    assert!(
        status.success() && passed(&lines),
        "the probe passes:\n{}",
        lines.join("\n")
    );
    (evidence(&lines, "door_hold"), lines)
}

/// Until the world let the body across, no frame drew it past the doorway, and it came up to it.
fn assert_waited_at_the_door(hold: &Value) {
    assert!(hold["frames_waiting"].as_u64() > Some(20), "{hold}");
    let past = hold["past_edge_waiting_m"].as_f64().expect("a distance");
    assert!(past <= 0.002, "{past} m past the doorway: {hold}");
    assert!(past > -0.5, "{past} m short of the doorway: {hold}");
}

/// Whether keys held for `seconds` at a refused doorway asked again, and at most every REPEAT_S.
fn repeats(hold: &Value, seconds: u64) -> bool {
    hold["crossings_asked"]
        .as_u64()
        .is_some_and(|asked| (2..=1 + seconds / REPEAT_S).contains(&asked))
}

#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_3d_occupancy -- --ignored"]
async fn the_body_holds_at_a_doorway_until_it_is_let_across() {
    let world = World::start(&["server", TOWN], None).await;
    let places = godot2d::worlds::ids(TOWN);
    walk_into_the_shop(world.address, "sam", &places["shop"]).await;
    walk_into_the_shop(world.address, "sid", &places["shop"]).await;

    let steps = json!([
        { "hold_into_doorway": { "tag": "shop", "seconds": 8 } },
        { "hold_into_doorway": { "tag": "hall", "seconds": 4 } },
    ]);
    let (holds, lines) = holds(world.address, "3d-occupancy", steps).await;
    let [shop, hall] = holds.as_slice() else {
        panic!("two door-hold reports: {holds:?}")
    };
    for hold in [shop, hall] {
        assert_waited_at_the_door(hold);
        assert_eq!(
            hold["in_solids"], 0,
            "never in a wall, a solid or a person: {hold}"
        );
        let closest = hold["closest_other_m"].as_f64().expect("a distance");
        assert!(!(0.0..CLEARANCE_M).contains(&closest), "{hold}");
    }
    assert!(repeats(shop, 8), "asked every few seconds: {shop}");
    assert_eq!(hall["crossings_asked"], 1, "{hall}");
    assert_eq!(shop["crossings_accepted"], 0, "{shop}");
    assert_eq!(shop["observed_place"], shop["place"], "{shop}");
    assert_eq!(hall["crossings_accepted"], 1, "{hall}");
    assert_eq!(
        hall["observed_place"].as_str(),
        Some(places["hall"].as_str()),
        "let across, the body goes in: {hall}"
    );
    assert!(
        hall["past_edge_on_accept_m"].as_f64() > Some(0.0),
        "the answer itself lets the body across: {hall}"
    );
    let full: Vec<Value> = godot2d::tagged(&lines, "RESULT ")
        .into_iter()
        .filter(|answer| answer.to_string().contains("place-full"))
        .collect();
    assert_eq!(
        Some(full.len() as u64),
        shop["crossings_asked"].as_u64(),
        "every refusal is the server's: {full:?}"
    );
}

/// In a world eight times as fast somebody leaves the full shop while the player holds the key: until then the body
/// waits and asks every few seconds, and then it goes in.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test client_3d_occupancy -- --ignored"]
async fn a_held_key_goes_in_when_somebody_leaves_a_fast_world() {
    let world = World::start(&["server", TOWN, "--time-scale", "8"], None).await;
    let address = world.address;
    let places = godot2d::worlds::ids(TOWN);
    let (sue, street) = (places["sue"].clone(), places["street"].clone());
    walk_into_the_shop(address, "sam", &places["shop"]).await;
    walk_into_the_shop(address, "sid", &places["shop"]).await;

    let steps = json!([{ "hold_into_doorway": { "tag": "shop", "seconds": 20 } }]);
    let leaves = async {
        let mut watcher = Client::connect(address).await;
        watcher.join("gus").await;
        let deadline = tokio::time::Instant::now() + godot3d::RUN_LIMIT;
        while !at_the_door(&watcher.observation().await, &sue) {
            assert!(
                tokio::time::Instant::now() < deadline,
                "sue never came to the door"
            );
        }
        tokio::time::sleep(Duration::from_secs(7)).await;
        walk_to(address, "sam", &street, (12_000, 3_000)).await;
    };
    let ((holds, _), ()) = tokio::join!(holds(address, "3d-occupancy-room", steps), leaves);
    let [hold] = holds.as_slice() else {
        panic!("one door-hold report: {holds:?}")
    };
    assert_waited_at_the_door(hold);
    assert!(
        repeats(hold, 20),
        "refused every few seconds, then let in: {hold}"
    );
    assert_eq!(hold["crossings_accepted"], 1, "{hold}");
    assert_eq!(
        hold["observed_place"].as_str(),
        Some(places["shop"].as_str()),
        "the held key brings the body in: {hold}"
    );
}

/// Whether the person `id` stands within 1.2 m of the street's south side, where the doors are.
fn at_the_door(seen: &WireObservation, id: &str) -> bool {
    seen.entities()
        .iter()
        .find(|entity| entity.id().raw().to_string() == id)
        .and_then(|entity| entity.location()?.local())
        .is_some_and(|local| local.y().value() <= 1_200)
}
