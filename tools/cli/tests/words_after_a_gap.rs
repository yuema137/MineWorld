//! A person whose controller was away knows what happened to them meanwhile, in words (#1091; `ARC-396`).
//!
//! The real program serves Market Town. Ivan begins the day on the street and works at the station. His
//! controller joins, takes in what it is sent, and stops. Nobody drives him, so he is late with no connection
//! to tell. His next controller presents the old cursor.
//! Before #1091 the lateness reached it as a bare `late-for-shift`, without its pack's words.

mod support;

use std::time::{Duration, Instant};

use mineworld_server::ServerFrame;
use serde_json::{Value, json};
use support::{Client, SaveDir, Server};

const MARKET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");
const LIMIT: Duration = Duration::from_secs(90);

/// Joins Ivan after `since` and reads his backfill, up to his first observation: its facts and its cursor.
async fn missed(server: &Server, since: Value) -> (Vec<Value>, Value) {
    let mut client = Client::connect(server.address).await;
    let join = json!({ "t": "join", "protocol": 2, "invite": support::INVITE, "nickname": "again",
        "seat": "ivan", "perceived": { "since": since } });
    let welcome = client.join_as(join).await;
    assert!(
        matches!(welcome, ServerFrame::Welcome { .. }),
        "joined: {welcome:?}"
    );
    let (mut facts, mut cursor) = (Vec::new(), since);
    loop {
        match client.frame().await {
            ServerFrame::Perceived { through, events } => {
                cursor = serde_json::to_value(through).expect("serializes");
                let read = events
                    .iter()
                    .map(|event| serde_json::to_value(event).expect("serializes"));
                facts.extend(read);
            }
            ServerFrame::Observation { .. } => break,
            _ => {}
        }
    }
    client.leave().await;
    (facts, cursor)
}

#[tokio::test]
async fn a_late_shift_is_known_in_words_to_a_controller_that_comes_back() {
    let save = SaveDir::new("words-after-a-gap");
    let server = Server::start(&[
        "server",
        MARKET,
        "--save",
        save.path(),
        "--solo",
        "--time-scale",
        "3600",
        "--seed",
        "7",
    ])
    .await;
    let (_, cursor) = missed(&server, Value::Null).await;

    // Each time with the first cursor: a controller that never stored what it was sent since.
    let deadline = Instant::now() + LIMIT;
    let (facts, late) = loop {
        assert!(Instant::now() < deadline, "Ivan was not late");
        tokio::time::sleep(Duration::from_secs(1)).await;
        let (facts, _) = missed(&server, cursor.clone()).await;
        let late = facts
            .iter()
            .find(|fact| fact["event_type"] == "late-for-shift");
        if let Some(late) = late.cloned() {
            break (facts, late);
        }
    };
    let text = late["wording"]["text"].as_str().unwrap_or_default();
    assert!(
        text.starts_with("I ") && text.contains("my shift at"),
        "he knows it in his employer's words: {late}"
    );
    let ids: Vec<u64> = facts
        .iter()
        .map(|fact| {
            fact["id"]
                .as_str()
                .expect("an id")
                .parse()
                .expect("a number")
        })
        .collect();
    assert!(ids.is_sorted_by(|a, b| a < b), "each fact once, in order");
}
