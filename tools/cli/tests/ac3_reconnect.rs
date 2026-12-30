//! `AC-3` — a player whose connection drops gets the same Person back (step-12 SB-3, SB-9; CP-B2).
//!
//! ```text
//! mineworld server worlds/market-town --town --save DIR --hold 20 --time-scale 24
//! a client plays `visitor`, and its socket dies without `leave`     the seat is held, undriven
//! another resident walks to where the visitor stands                she is moved aside (`ARC-330`), as anybody is
//! the town goes on living: the persisted revision advances           nobody drives the visitor
//! the client comes back with its resume, inside the hold            took_over "held", same Person
//! a second drop, and the hold runs out                              the town's controller has it
//! ```
//!
//! "Nobody drives the visitor" is read from the save: while she was held she did nothing herself, and each of her
//! moves is an arrival caused by somebody else's walk, with its `gave-way`. Where she stands says neither: she can be
//! moved without being driven (#959).
//!
//! The resume secret is a credential: it is in the holder's own welcome and nowhere else — not on
//! stdout, not on stderr, not in any byte of the save (I-5).

mod headless;
mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use headless::Tables;
use mineworld_bodies::GaveWay;
use mineworld_contracts::{Causation, EntityId, Event, EventEnvelope, WorldTime};
use mineworld_persistence::{JournalEntry, WorldInput, format};
use mineworld_presence::Arrived;
use mineworld_server::{RefusalCode, ServerFrame, TookOver};
use serde_json::json;
use support::{Client, INVITE, MARKET_PACK, SaveDir, Server, file_containing, join_frame, walk_to};

/// The server's hold in this test, in wall seconds.
/// The town's initiatives are a rate per world hour at every cadence (ARC-392), so "the town lives during the
/// hold" needs world time: 17 wall seconds at 24x (the fastest a shared world runs) are 408 world seconds, where
/// 10 s at the pack's real time are 10, in which Market Town may record nothing.
const HOLD: u64 = 20;

/// World seconds per wall second: the fastest a world that is not `--solo` may run.
const SCALE: &str = "24";

/// What a welcome said about control, and the secret it carried.
fn welcomed(frame: &ServerFrame) -> (EntityId, TookOver, String) {
    match frame {
        ServerFrame::Welcome {
            observer,
            took_over,
            resume,
            ..
        } => (
            *observer,
            *took_over,
            resume
                .as_ref()
                .expect("a resume secret")
                .reveal()
                .to_owned(),
        ),
        other => panic!("a welcome was expected, and the server said {other:?}"),
    }
}

fn resuming(seat: &str, secret: &str) -> serde_json::Value {
    let mut join = join_frame(seat);
    join["resume"] = json!(secret);
    join
}

/// A fact's payload as its owner's type, if it is of that type.
fn payload<T: Event + serde::de::DeserializeOwned>(fact: &EventEnvelope) -> Option<T> {
    (*fact.event_type() == T::EVENT_TYPE).then(|| {
        let bytes = fact.payload().payload_for::<T>().expect("the owner's fact");
        serde_json::from_slice(bytes).expect("it decodes")
    })
}

/// How often `person` was moved aside after `from` and up to `to`, read from the save. Fails when they asked for
/// anything themselves then, or moved in any way but making room for somebody else's walk.
fn moved_aside_only(save: &Path, person: EntityId, from: WorldTime, to: WorldTime) -> usize {
    let tables = Tables::read(save);
    for (revision, bytes) in &tables.journal {
        let entry: JournalEntry = format::decode(bytes, "journal entry").expect("an entry");
        if let WorldInput::Dispatch { intent, at } = &entry.input {
            assert!(
                intent.actor() != person || *at <= from || *at > to,
                "nobody drove the visitor while it was held, and revision {revision} is its own `{}`",
                intent.action_type()
            );
        }
    }
    let facts: Vec<EventEnvelope> = tables
        .facts
        .iter()
        .map(|(_, bytes)| format::decode(bytes, "fact").expect("a fact"))
        .collect();
    let moves: Vec<&EventEnvelope> = facts
        .iter()
        .filter(|fact| fact.at() > from && fact.at() <= to)
        .filter(|fact| {
            payload::<Arrived>(fact).is_some_and(|arrived| arrived.person().entity_id() == person)
        })
        .collect();
    for arrived in &moves {
        let made_room = facts.iter().any(|fact| {
            *fact.caused_by() == Causation::Event(arrived.id())
                && payload::<GaveWay>(fact).is_some_and(|gave_way| {
                    let walker = gave_way.walker().entity_id();
                    gave_way.person().entity_id() == person
                        && walker != person
                        && arrived.participants().contains(&walker)
                })
        });
        assert!(
            made_room,
            "the held visitor moved, and not to make room for somebody: {arrived:?}"
        );
    }
    moves.len()
}

#[tokio::test]
async fn a_dropped_player_resumes_the_same_person_inside_the_hold_and_not_after() {
    let save = SaveDir::new("ac3-reconnect");
    let hold = HOLD.to_string();
    let (mut server, output) = Server::start_captured(
        &[
            "server",
            MARKET_PACK,
            "--town",
            "--hold",
            &hold,
            "--time-scale",
            SCALE,
            "--invite",
            INVITE,
            "--save",
            save.path(),
        ],
        None,
    )
    .await;
    let mut secrets = Vec::new();

    // ── Playing the visitor. ─────────────────────────────────────────────────────────────────
    let mut player = Client::connect(server.address).await;
    let (visitor, took_over, secret) = welcomed(&player.join_as(join_frame("visitor")).await);
    assert_eq!(
        took_over,
        TookOver::Hosted,
        "the town was driving the visitor"
    );
    secrets.push(secret.clone());
    assert_eq!(
        server.status().await["clients"],
        json!(1),
        "one connection; the town's controllers are not clients (SB-9)"
    );
    // The town may have set the visitor walking just before the player came. A walk is the world's and goes on
    // whoever drives (`ARC-391`), so the hold begins once they have stopped (#959).
    let before = player
        .observation_where("the visitor standing still", |observation| {
            observation.entity(visitor).is_some_and(|person| {
                !person
                    .components()
                    .iter()
                    .any(|record| record.component_type().as_str() == "walking")
            })
        })
        .await;
    let standing = *before
        .self_location()
        .expect("the visitor knows where it is");

    // ── The drop: no `leave`, the socket just ends. ──────────────────────────────────────────
    player.disconnect().await;
    let deadline = Instant::now() + Duration::from_secs(HOLD - 3);
    // Bob, who stands in the same café, walks to the very spot: the visitor makes room, every time and within
    // seconds, whatever the town's own people do.
    let mut walker = Client::connect(server.address).await;
    let (bob, ..) = welcomed(&walker.join_as(join_frame("bob")).await);
    let spot = standing.local().expect("the visitor stands at a point");
    let way = walk_to(
        bob,
        standing.place().entity_id(),
        Some((spot.x().value(), spot.y().value())),
    );
    walker.submit_accepted(way).await;
    walker
        .observation_where("the visitor moved aside", |observation| {
            observation
                .entity(visitor)
                .and_then(|person| person.location())
                .is_some_and(|location| location.local() != standing.local())
        })
        .await;
    walker.leave().await;
    // The town lives while nobody plays the visitor.
    let dropped_at = server.status().await["revision"]
        .as_u64()
        .expect("persisted");
    let mut during = dropped_at;
    while Instant::now() < deadline && during == dropped_at {
        tokio::time::sleep(Duration::from_millis(200)).await;
        during = server.status().await["revision"]
            .as_u64()
            .expect("persisted");
    }
    assert!(
        during > dropped_at,
        "the town acted during the hold: revision {dropped_at} → {during}"
    );

    // ── Back inside the hold, with the resume. ───────────────────────────────────────────────
    let mut player = Client::connect(server.address).await;
    let (again, took_over, secret) = welcomed(&player.join_as(resuming("visitor", &secret)).await);
    secrets.push(secret.clone());
    assert_eq!(
        took_over,
        TookOver::Held,
        "the seat was held for this player"
    );
    assert_eq!(again, visitor, "the same Person");
    let after = player.observation().await;
    assert!(
        after.at() > before.at(),
        "the world went on: {} then {}",
        before.at(),
        after.at()
    );

    // ── A second drop, and the hold runs out. ────────────────────────────────────────────────
    player.disconnect().await;
    tokio::time::sleep(Duration::from_secs(HOLD + 1)).await;
    let mut late = Client::connect(server.address).await;
    late.send(resuming("visitor", &secret)).await;
    assert!(
        matches!(
            late.answer().await,
            ServerFrame::Refused {
                code: RefusalCode::InvalidResume,
                ..
            }
        ),
        "a resume presented after the hold matches nothing"
    );
    let (_, took_over, secret) = welcomed(&late.join_as(join_frame("visitor")).await);
    secrets.push(secret);
    assert_eq!(
        took_over,
        TookOver::Hosted,
        "the hold ended and the seat went back to the town's controller"
    );

    server.kill();
    tokio::time::sleep(Duration::from_millis(200)).await;

    // ── Nobody drove the visitor while it was held — not even the town. ───────────────────────
    let aside = moved_aside_only(Path::new(save.path()), visitor, before.at(), after.at());
    assert!(aside > 0, "the visitor was moved aside while it was held");

    // ── SB-9: the secrets are nowhere but in their own welcomes. ─────────────────────────────
    for secret in &secrets {
        for line in output.stdout().iter().chain(&output.stderr()) {
            assert!(
                !line.contains(secret.as_str()),
                "a resume secret was printed: {line}"
            );
        }
        assert_eq!(
            file_containing(std::path::Path::new(save.path()), secret.as_bytes()),
            None,
            "a resume secret is in the save"
        );
    }
}
