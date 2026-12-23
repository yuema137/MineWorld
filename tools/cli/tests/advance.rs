//! The single-player advance through the binary (`ARC-374`, pr-nightlife N2-C2): the sleep pack's stop adapter
//! reaches the server by the composition every host uses — `tools/cli` names no pack — and an advance's
//! identity is durable across a kill and a restart.
//!
//! Market Town without `--town`, so every seat is free and Carol stays in the apartments, where she may sleep.
//! Without hosted seats the night is the sleep's own Process: the advance runs to the alarm and ends `woke`.

mod support;

use mineworld_contracts::EntityId;
use serde_json::{Value, json};
use support::{Client, HttpAnswer, MARKET_PACK, SaveDir, Server, admin};

const TOKEN: &str = "advance-admin-token-7e21";
const OPERATION: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f0";

fn sleep_for(actor: EntityId, minutes: u32) -> Value {
    json!({
        "actor": actor,
        "action_type": "sleep",
        "target": null,
        "payload": { "action_type": "sleep", "payload": { "for": minutes } },
        "actor_location": null,
    })
}

/// Polls the advance's status until it has ended, reading the sleeper's frames meanwhile as a client does.
/// A client that stops reading holds the night back rather than being released (N2-I13), so this one reads.
async fn until_ended(server: &Server, sleeper: &mut Client) -> Value {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        while tokio::time::timeout(std::time::Duration::from_millis(20), sleeper.text())
            .await
            .is_ok()
        {}
        let status = admin(
            server.address,
            "GET",
            &format!("/admin/advance/{OPERATION}"),
            Some(TOKEN),
            "",
        )
        .await;
        assert_eq!(status.status, 200, "{:?}", status.body);
        if status.body["state"] == json!("ended") {
            return status.body;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "still running: {:?}",
            status.body
        );
    }
}

/// The sleeper's own `asleep` record's `since` and `alarm`, in world seconds, from the first observation that
/// discloses it (the alarm is disclosed to the sleeper alone).
async fn asleep_instants(sleeper: &mut Client, me: EntityId) -> (i64, i64) {
    let seen = sleeper
        .observation_where("the sleeper's asleep record", |seen| {
            seen.entity(me).is_some_and(|entity| {
                entity
                    .components()
                    .iter()
                    .any(|record| record.component_type().as_str() == "asleep")
            })
        })
        .await;
    let seen = serde_json::to_value(&seen).expect("json");
    let record = seen["entities"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|entity| entity["components"].as_array().into_iter().flatten())
        .find(|record| record["component_type"] == json!("asleep"))
        .expect("the asleep record");
    let instant = |key: &str| {
        record["payload"][key]
            .as_i64()
            .unwrap_or_else(|| panic!("asleep.{key} is world seconds: {record}"))
    };
    (instant("since"), instant("alarm"))
}

async fn advance(server: &Server, operation: &str, until: &str) -> HttpAnswer {
    let body = format!(r#"{{"operation":"{operation}","seat":"carol","until":"{until}"}}"#);
    admin(server.address, "POST", "/admin/advance", Some(TOKEN), &body).await
}

fn arguments(save: &SaveDir, solo: bool) -> Vec<&str> {
    let mut arguments = vec![
        "server",
        MARKET_PACK,
        "--save",
        save.path(),
        "--admin-token",
        TOKEN,
    ];
    if solo {
        arguments.push("--solo");
    }
    arguments
}

/// The real adapter is found by name (`not_asleep`, not `unknown_adapter`, before Carol sleeps); a name the
/// build lacks is `unknown_adapter`; asleep, the advance runs the hour to the alarm in moments, `woke`;
/// a repeat answers the record, another payload under the same id is refused; and after a kill the status by
/// id is the same.
#[tokio::test]
async fn an_advance_finds_the_sleep_adapter_and_its_record_survives_a_kill() {
    let save = SaveDir::new("advance-solo");
    let mut server = Server::start(&arguments(&save, true)).await;
    let mut carol = Client::connect(server.address).await;
    let (me, _) = carol.join("carol").await;

    let unknown = advance(&server, OPERATION, "nap").await;
    assert_eq!(
        (unknown.status, unknown.body["error"].clone()),
        (409, json!("unknown_adapter"))
    );
    let awake = advance(&server, OPERATION, "sleep").await;
    assert_eq!(
        (awake.status, awake.body["error"].clone()),
        (409, json!("not_asleep")),
        "the sleep pack's adapter answered: {:?}",
        awake.body
    );

    carol.submit_accepted(sleep_for(me, 60)).await;
    // The hour is measured from the sleep's own instants, as disclosed to the sleeper (`asleep`: `since`,
    // `alarm`), never from a status read after the accept: at 12× the world moves on while that read is in
    // flight, so "an hour from the status" fell a second short on a slower runner (3 599 s, Linux CI).
    let (since, alarm) = asleep_instants(&mut carol, me).await;
    assert_eq!(
        alarm - since,
        3_600,
        "sleep for 60 minutes sets the alarm an hour on"
    );
    let started = std::time::Instant::now();
    let admitted = advance(&server, OPERATION, "sleep").await;
    assert_eq!(admitted.status, 200, "{:?}", admitted.body);
    let expected = json!({
        "operation": OPERATION,
        "seat": "carol",
        "until": "sleep",
        "state": "ended",
        "outcome": "woke",
    });
    assert_eq!(until_ended(&server, &mut carol).await, expected);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(10),
        "an hour at 12x is five wall minutes; the advance took {:?}",
        started.elapsed()
    );
    let after = server.status().await["at"].as_i64().expect("at");
    let past_alarm = after - alarm;
    assert!(
        (0..60).contains(&past_alarm),
        "the clock runs on from the alarm (an hour after falling asleep at {since}): {past_alarm} s past {alarm}"
    );

    let repeated = advance(&server, OPERATION, "sleep").await;
    assert_eq!((repeated.status, repeated.body), (200, expected.clone()));
    let conflict = advance(&server, OPERATION, "nap").await;
    assert_eq!(conflict.body["error"], json!("operation_conflict"));

    server.kill();
    drop(carol);
    drop(server);
    let restarted = Server::start(&arguments(&save, true)).await;
    let status = admin(
        restarted.address,
        "GET",
        &format!("/admin/advance/{OPERATION}"),
        Some(TOKEN),
        "",
    )
    .await;
    assert_eq!((status.status, status.body), (200, expected));
}

/// A shared world never advances: the same sleeper on a host started without `--solo` is refused `not_solo`
/// and nothing is recorded.
#[tokio::test]
async fn a_shared_world_never_advances() {
    let save = SaveDir::new("advance-shared");
    let server = Server::start(&arguments(&save, false)).await;
    let mut carol = Client::connect(server.address).await;
    let (me, _) = carol.join("carol").await;
    carol.submit_accepted(sleep_for(me, 60)).await;
    let refused = advance(&server, OPERATION, "sleep").await;
    assert_eq!(
        (refused.status, refused.body["error"].clone()),
        (409, json!("not_solo"))
    );
    let status = admin(
        server.address,
        "GET",
        &format!("/admin/advance/{OPERATION}"),
        Some(TOKEN),
        "",
    )
    .await;
    assert_eq!(status.status, 404, "nothing was recorded");
}

/// Seconds of world time at 23:00 on the first day of a world that begins at midnight's instant 0.
const ELEVEN_PM: i64 = 23 * 3_600;
/// 18:00 on the same day.
const SIX_PM: i64 = 18 * 3_600;
/// 07:00 the next morning.
const NEXT_SEVEN: i64 = 24 * 3_600 + 7 * 3_600;

/// The residential place a passage from where the observer stands leads to, read from what it perceives.
fn residential_passage(observation: &Value) -> Option<EntityId> {
    let entities = observation["entities"].as_array()?;
    entities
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

/// Sets the world's pace (`POST /admin/clock`).
async fn rescale(server: &Server, scale: u32) {
    let body = json!({ "time_scale": scale }).to_string();
    let answer = admin(server.address, "POST", "/admin/clock", Some(TOKEN), &body).await;
    assert_eq!(answer.status, 200, "{:?}", answer.body);
}

/// Waits until the world's clock reads `at`.
async fn until_at(server: &Server, at: i64) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while server.status().await["at"].as_i64().expect("at") < at {
        assert!(std::time::Instant::now() < deadline, "the day did not pass");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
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

/// N2-C3's acceptance (F14): in a `--solo` Market Town with every other Person hosted, Carol sleeps from about
/// 23:00 until 07:00 by the sleep pack's own offer, and the host runs the night — every resident's consult and
/// stride, every Process — in at most 60 wall seconds (forty wall minutes at 12×), ending `woke` no later than
/// the alarm, with the scale unchanged after. The visited-instant count is the server's own line.
#[tokio::test]
async fn a_market_town_night_runs_to_morning_within_a_minute() {
    let save = SaveDir::new("advance-night");
    let (server, captured) = Server::start_captured(
        &[
            "server",
            MARKET_PACK,
            "--town",
            "--solo",
            "--save",
            save.path(),
            "--admin-token",
            TOKEN,
            "--invite",
            support::INVITE,
            "--time-scale",
            "12",
        ],
        None,
    )
    .await;
    // Fast-forward the day (a solo world may), then the ordinary 12x for the night. The town cannot start at
    // 3 600x: `--cadence 5` there is an 18 000 s consult period, which `run`'s bound refuses (ARC-392, INV-RP-6);
    // a live rescale is not refused and saturates each initiative chance at one (RP-b1 D-b-9), which a day passed
    // over on the way to the night may do. The evening runs at a quarter of that: at 3 600x a loaded machine is
    // near what it can simulate, so the rescale to 12x is answered seconds late, and eight late seconds were the
    // whole night (run 51272752675 slowed down at 07:23, past the alarm).
    rescale(&server, 3_600).await;
    until_at(&server, SIX_PM).await;
    rescale(&server, 900).await;
    until_at(&server, ELEVEN_PM).await;
    rescale(&server, 12).await;
    let bedtime = server.status().await["at"].as_i64().expect("at");
    assert!(
        bedtime < ELEVEN_PM + 2 * 3_600,
        "the day was to stop at about 23:00 and stopped at {bedtime} s: this machine cannot keep up with 900x"
    );

    let mut carol = Client::connect(server.address).await;
    let (me, _) = carol.join("carol").await;
    // Awake, whatever her controller decided before she was taken over, then to bed by the offer.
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
    let observation = serde_json::to_value(
        carol
            .observation_where("carol at home", |seen| {
                seen.affordances().iter().any(|offer| {
                    offer.action_type().as_str() == "sleep-until" && offer.is_available()
                })
            })
            .await,
    )
    .expect("json");
    let offer = observation["affordances"]
        .as_array()
        .and_then(|offers| {
            offers
                .iter()
                .find(|offer| offer["action_type"] == json!("sleep-until"))
        })
        .cloned()
        .expect("sleep-until is offered");
    let at = offer["payload"]["at"]
        .as_i64()
        .unwrap_or_else(|| panic!("carol is home and the offer is complete: {offer}"));
    assert_eq!(at, NEXT_SEVEN, "the world's morning");
    carol
        .submit_accepted(act(me, "sleep-until", json!({ "at": at })))
        .await;

    let before = server.status().await;
    let started = std::time::Instant::now();
    let admitted = advance(&server, OPERATION, "sleep").await;
    assert_eq!(admitted.status, 200, "{:?}", admitted.body);
    let ended = until_ended(&server, &mut carol).await;
    let took = started.elapsed();
    let after = server.status().await;
    let line = captured.line_starting("[world] advance").await;
    eprintln!(
        "night {} → {} in {took:?} wall: {line}",
        before["at"], after["at"]
    );
    assert_eq!(ended["outcome"], json!("woke"), "{ended}");
    let reached = after["at"].as_i64().expect("at");
    assert!(
        reached <= NEXT_SEVEN + 60,
        "never past the alarm: {reached}"
    );
    assert!(
        took <= std::time::Duration::from_secs(60),
        "a night at 12x is forty wall minutes; the advance must take at most one: {took:?} ({line})"
    );
    assert_eq!(after["time_scale"], json!(12), "no rescale");
    assert_eq!(after["paused"], json!(false));
    // Red-team #582 F3, F5: the residents' night was really run — their strides, consults and processes were
    // committed to the save as revisions — and no instant came from the one-second nudge, which the oracle
    // does not have.
    let revisions = |summary: &Value| summary["revision"].as_u64().expect("a persisted head");
    assert!(
        revisions(&after) >= revisions(&before) + 100,
        "the residents' night is in the save: revision {} → {} ({line})",
        revisions(&before),
        revisions(&after)
    );
    assert!(line.contains(", 0 nudged"), "no nudged instant: {line}");
    drop(carol);
}
