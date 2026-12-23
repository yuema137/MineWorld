//! Reply consults in a hosted town (`DECISIONS.md` `ARC-392`; `pr-research-parity.md` §5.2, INV-RP-7), through the
//! real server: `server worlds/social-cafe --town --solo --time-scale S --cadence C --save DIR`, every seat the
//! default `rule`, run until the clock passes two world hours, then interrupted and the save read back.
//!
//! ```text
//! line's end   every reply that quotes a line ("I remember you. You said …") comes exactly at the line's end,
//!              max(h + 1, until) (CC-d), although the lattice is C × S world seconds (600 at 60×, 300 at 300×):
//!              the seat's reply consult, held by the server's slot and run inside the tick (D-b-7). The host
//!              never scales the line's duration (M-6 (b): h + d × S would put it minutes late)
//! some         at least one such reply happened (a run that measures nothing fails)
//! ```
//!
//! Scale 1 is not a case: at `--cadence 1` the lattice is one world second, so a lattice consult and a reply
//! consult cannot be told apart there, and a longer cadence at 1× needs wall hours. Scales 60 and 300 (`--solo`
//! fast-forwards) are, in about a wall minute each; the rule never reads the scale (INV-RP-2), so 12× is the
//! same rule at a slower clock.

mod headless;
mod social;
mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use headless::Tables;
use mineworld_contracts::{Event, EventEnvelope};
use mineworld_conversation::Spoke;
use support::{SaveDir, Server};

const CAFE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/social-cafe");

/// How long the recorder waits for the clock, in wall seconds.
const WAIT: Duration = Duration::from_secs(900);

fn spoke(fact: &EventEnvelope) -> Option<Spoke> {
    (*fact.event_type() == Spoke::EVENT_TYPE).then(|| {
        let bytes = fact
            .payload()
            .payload_for::<Spoke>()
            .expect("conversation's fact");
        serde_json::from_slice(bytes).expect("it decodes")
    })
}

/// How the rule quotes a line: at most 80 characters, then an ellipsis (`act.rs` `reply_to`).
fn quoted(said: &str) -> String {
    match said.char_indices().nth(80) {
        None => said.to_owned(),
        Some((boundary, _)) => format!("{}…", &said[..boundary]),
    }
}

/// Every reply that quotes a line, as `(line's instant, line's end, reply's instant)`.
fn replies(facts: &[EventEnvelope]) -> Vec<(i64, i64, i64)> {
    let lines: Vec<(i64, Spoke)> = facts
        .iter()
        .filter_map(|fact| spoke(fact).map(|line| (fact.at().seconds(), line)))
        .collect();
    let mut found = Vec::new();
    for (r, (reply_at, reply)) in lines.iter().enumerate() {
        let Some((line_at, line)) = lines[..r].iter().rev().find(|(at, line)| {
            at < reply_at
                && line.speaker() == reply.listener()
                && line.listener() == reply.speaker()
        }) else {
            continue;
        };
        let opening = format!(
            "I remember you. You said \"{}\"",
            quoted(line.utterance().as_str())
        );
        if reply.utterance().as_str().starts_with(&opening) {
            found.push((*line_at, line.until().seconds(), *reply_at));
        }
    }
    found
}

async fn hosted(scale: &str, cadence: &str, name: &str) {
    let save = SaveDir::new(name);
    let arguments = [
        "server",
        CAFE,
        "--town",
        "--solo",
        "--time-scale",
        scale,
        "--cadence",
        cadence,
        "--save",
        save.path(),
    ];
    let mut server = Server::start(&arguments).await;
    let begun = server.status().await["at"].as_i64().unwrap_or(0);
    let until = begun + 2 * 3_600;
    let deadline = Instant::now() + WAIT;
    while server.status().await["at"].as_i64().unwrap_or(0) < until {
        assert!(Instant::now() < deadline, "the world did not reach {until}");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    server.interrupt();
    drop(server);
    let facts = social::facts_of(&Tables::read(Path::new(save.path())));
    let answered = replies(&facts);
    let late: Vec<&(i64, i64, i64)> = answered
        .iter()
        .filter(|(line, ends, reply)| *reply != (*ends).max(line + 1))
        .collect();
    println!(
        "scale {scale}, cadence {cadence}: {} quoted replies, {} not at their line's end",
        answered.len(),
        late.len()
    );
    assert!(
        !answered.is_empty(),
        "scale {scale}: some line was answered"
    );
    assert!(
        late.is_empty(),
        "scale {scale}: replies not at their line's end: {late:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_hosted_seat_answers_a_line_at_its_end_at_60x() {
    hosted("60", "10", "hosted-replies-60").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_hosted_seat_answers_a_line_at_its_end_at_300x() {
    hosted("300", "1", "hosted-replies-300").await;
}
