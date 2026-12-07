//! F-1 (pr-ca13 §6.4, I-CA13-1): the backfill's frames, byte for byte, against a golden file captured
//! on the base before the backfill was streamed.

use std::ops::ControlFlow;
use std::sync::atomic::{AtomicBool, Ordering};

use mineworld_contracts::{EntityId, EntityType, EventEnvelope, EventId, WorldTime};
use mineworld_kernel::World;
use mineworld_server::{
    HistoryUnavailable, HostError, HostedWorld, PerceivedHistory, PerceivesNothing, ReadEnd,
    ServerFrame, WorldHost, app,
};

use crate::Client;
use crate::support::{self, ALICE, BOB, CAROL, DAVE, key};

/// How many facts the golden world records at genesis: its head, and the history its backfills read.
const GOLDEN_FACTS: usize = 800;

/// The committed frames, captured on the base before the backfill was streamed (pr-ca13 §11 C1).
const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/backfill_frames.golden");

/// Set to rewrite [`GOLDEN`] from the frames the server sends now, instead of comparing with it. The
/// documented writer: run once on the base, review the diff, commit it.
const WRITE_GOLDEN: &str = "MINEWORLD_WRITE_BACKFILL_GOLDEN";

/// A fixed history: the golden world's genesis facts, of which each observer learned the first `n`.
/// Independent of `Visibility` — the table decides — so that each seat is one chunking case.
struct GoldenHistory {
    facts: Vec<EventEnvelope>,
    learned: Vec<(EntityId, usize)>,
}

impl PerceivedHistory for GoldenHistory {
    fn perceived(
        &self,
        observer: EntityId,
        since: Option<EventId>,
        through: EventId,
        stop: &AtomicBool,
        each: &mut dyn FnMut(EventEnvelope) -> ControlFlow<()>,
    ) -> Result<ReadEnd, HistoryUnavailable> {
        let n = self
            .learned
            .iter()
            .find(|(who, _)| *who == observer)
            .map_or(0, |(_, n)| *n);
        let facts = self
            .facts
            .iter()
            .take(n)
            .filter(|fact| since.is_none_or(|since| fact.id() > since) && fact.id() <= through);
        for fact in facts {
            if stop.load(Ordering::Relaxed) || each(fact.clone()).is_break() {
                return Ok(ReadEnd::Stopped);
            }
        }
        Ok(ReadEnd::Completed)
    }

    fn verify(&self, _at: Option<EventId>) -> Result<(), HistoryUnavailable> {
        Ok(())
    }
}

/// How many of the genesis facts each seat learned: 0, 256, 768 (256 × 3) and 257 (256 + 1).
const LEARNED: [(&str, usize); 4] = [(ALICE, 0), (BOB, 256), (CAROL, 768), (DAVE, 257)];

/// `support`'s two packs, four seated people, and [`GOLDEN_FACTS`] genesis facts — deterministic
/// bytes, since every one is stated at the epoch by genesis — with the golden history over them.
fn golden_world() -> Result<HostedWorld, HostError> {
    let mut world = World::new();
    world.install(support::Placement)?;
    world.install(support::Chatter)?;
    let mut people = Vec::new();
    for (seat, _) in LEARNED {
        people.push(world.create_entity(key(seat), EntityType::Person)?);
    }
    let facts = (0..GOLDEN_FACTS)
        .map(|n| support::placed(people[n % people.len()], support::CAFE))
        .collect();
    let recorded = world.genesis(WorldTime::EPOCH, facts)?;
    let learned = people
        .iter()
        .zip(LEARNED)
        .map(|(person, (_, n))| (*person, n))
        .collect();
    Ok(HostedWorld::new(world)
        .seating(mineworld_server::SeatRoster::new(
            LEARNED.map(|(seat, _)| key(seat)),
        ))
        .perceiving(PerceivesNothing)
        .with_history(GoldenHistory {
            facts: recorded,
            learned,
        }))
}

/// F-1: every chunking case's `perceived` frames are byte-equal to [`GOLDEN`] — an empty history (one
/// empty frame, `through` the head), exactly 256 and 256 × 3 facts, 256 + 1, a cursor in the middle of a
/// frame and a mid-history cursor beside `since: null`, and a cursor past the last learned fact.
#[tokio::test]
async fn the_backfill_frames_are_the_golden_frames() {
    let host = WorldHost::spawn(support::brisk(), golden_world)
        .await
        .expect("the world starts");
    let (listener, address) = app::bind("127.0.0.1:0".parse().expect("an address"))
        .await
        .expect("a port");
    tokio::spawn(async move {
        let _ = app::serve(listener, host, support::admission()).await;
    });
    // Genesis facts are numbered from 1, so the n-th learned fact of every seat is fact n.
    let cases: [(&str, &str, Option<u64>); 7] = [
        ("nothing learned", ALICE, None),
        ("256 learned", BOB, None),
        ("768 learned", CAROL, None),
        ("257 learned", DAVE, None),
        ("768 learned, since the middle of frame 2", CAROL, Some(300)),
        ("256 learned, since fact 100", BOB, Some(100)),
        ("768 learned, since the last of them", CAROL, Some(768)),
    ];
    let mut written = String::new();
    for (name, seat, since) in cases {
        let mut client = Client::connect(address).await;
        let welcome = client.join_since(seat, since, None).await;
        assert!(
            matches!(welcome, ServerFrame::Welcome { .. }),
            "{name}: {welcome:?}"
        );
        written.push_str(&format!("# {name}\n"));
        // The backfill is every `perceived` frame before the first observation (§5.8 Order).
        loop {
            match client.frame_and_text().await {
                (ServerFrame::Perceived { .. }, text) => {
                    written.push_str(&text);
                    written.push('\n');
                }
                (ServerFrame::Observation { .. }, _) => break,
                (other, _) => panic!("{name}: the backfill ended in {other:?}"),
            }
        }
        client.leave().await;
    }
    if std::env::var_os(WRITE_GOLDEN).is_some() {
        std::fs::write(GOLDEN, &written).expect("the golden file is written");
        return;
    }
    let golden = std::fs::read_to_string(GOLDEN).expect("the golden file is committed");
    if written != golden {
        let at = written
            .lines()
            .zip(golden.lines())
            .position(|(now, then)| now != then);
        panic!(
            "the backfill frames differ from {GOLDEN} (first differing line: {at:?}; {} lines now, {} in \
             the golden file)",
            written.lines().count(),
            golden.lines().count()
        );
    }
}
