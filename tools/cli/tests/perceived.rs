//! What a Person perceived, from a save: presence's audience rule over a real log, and the offline
//! command that runs it (`DECISIONS.md` `ARC-43`, `MODULE_SPEC.md` §8.1, step-12 §17 C-C3, C-C3b).
//!
//! ```text
//! mineworld run worlds/social-cafe --headless --seed 7 --days 30 --save S
//! mineworld perceived worlds/social-cafe --save S --person KEY [--since ID] [--json]
//! ```
//!
//! The oracles are independent of `audience.rs`: the world the pack authors (its loader's own
//! placement, for genesis), the world the save resumes into (the kernel's reduction, for the fold),
//! and each `arrived` fact's typed payload decoded with presence's published type.

mod headless;
mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};

use headless::{PACK, Tables, fresh, mineworld, run, stderr, stdout};
use mineworld_contracts::{
    Causation, EntityId, EntityKey, Event, EventEnvelope, PerceivedEvent, PlaceId, Visibility,
    WorldTime,
};
use mineworld_persistence::{Durability, PersistentWorld, SqliteBackend, format};
use mineworld_persistence::{PersistenceBackend, WorldRevision};
use mineworld_presence::audience::Whereabouts;
use mineworld_presence::{Arrived, Presence};
use mineworld_server::ServerFrame;
use mineworld_worldpack::WorldPack;
use serde_json::Value;
use serde_json::json;
use support::ticks::TickStats;
use support::{Client, Server};

fn facts_of(save: &std::path::Path) -> Vec<EventEnvelope> {
    Tables::read(save)
        .facts
        .iter()
        .map(|(_, bytes)| format::decode(bytes, "fact").expect("a fact"))
        .collect()
}

/// `mineworld perceived` for `person`: its exit, stdout lines and stderr.
fn perceived(save: &str, person: &str, extra: &[&str]) -> (bool, Vec<String>, String) {
    let mut arguments = vec!["perceived", PACK, "--save", save, "--person", person];
    arguments.extend_from_slice(extra);
    let output = mineworld(&arguments);
    (
        output.status.success(),
        stdout(&output).lines().map(str::to_owned).collect(),
        stderr(&output),
    )
}

/// The event ids of the plain lines, which begin with one.
fn ids(lines: &[String]) -> Vec<u64> {
    lines
        .iter()
        .map(|line| {
            line.split(' ')
                .next()
                .and_then(|id| id.parse().ok())
                .unwrap_or_else(|| panic!("a line beginning with an event id: {line}"))
        })
        .collect()
}

/// The oracle: which facts of `log` `person` learned of, from the contract's `Visibility` read
/// literally and `person`'s place tracked through `arrived` payloads decoded with presence's own
/// type — a second derivation, sharing no code with `audience.rs`. Also returns the place it put
/// `person` in once the genesis facts were read.
fn learned(log: &[EventEnvelope], person: EntityId) -> (Vec<u64>, Option<PlaceId>) {
    let mut here: Option<PlaceId> = None;
    let mut at_genesis_end = None;
    let mut ids = Vec::new();
    for fact in log {
        if *fact.event_type() == <Arrived as Event>::EVENT_TYPE {
            let arrived: Arrived = serde_json::from_slice(
                fact.payload()
                    .payload_for::<Arrived>()
                    .expect("an arrived record"),
            )
            .expect("an arrived payload");
            if arrived.person().entity_id() == person {
                here = Some(arrived.location().place());
            }
        }
        if *fact.caused_by() != Causation::WorldGenesis && at_genesis_end.is_none() {
            at_genesis_end = Some(here);
        }
        let named = fact.subjects().contains(&person) || fact.participants().contains(&person);
        let heard = match fact.visibility() {
            Visibility::Public => true,
            Visibility::Participants => fact.participants().contains(&person),
            Visibility::Entities(set) => set.contains(&person),
            Visibility::Place(place) => named || here == Some(*place),
            Visibility::SystemInternal => false,
        };
        if heard {
            ids.push(fact.id().raw());
        }
    }
    (ids, at_genesis_end.flatten())
}

/// S10's A-1, the premise of a live fold seeded from components agreeing with an offline fold from
/// facts (step-12 §17.9 R-SC1): over a 30-day run, the fold of every fact equals presence's own
/// components in the world the save resumes into. Failing it is a stop, not a test to adjust.
#[test]
fn the_fold_of_a_whole_log_equals_presence_in_the_resumed_world() {
    let save = fresh("perceived-fold-30");
    run(7, 30, Some(&save));
    let facts = facts_of(&save);

    let mut folded = Whereabouts::new();
    for fact in &facts {
        folded.apply(fact);
    }

    let pack = WorldPack::read(PACK).expect("reads");
    let composed = pack.compose().expect("composes");
    let backend = SqliteBackend::open(&save, Durability::ProcessCrash).expect("opens");
    let (world, _) =
        PersistentWorld::resume(Box::new(backend), composed.world).expect("the save resumes");
    let read = world.world().read();
    let seeded = Whereabouts::from_world(&read);
    assert_eq!(
        folded, seeded,
        "the fold from facts and the components disagree"
    );

    // Not vacuous: everybody is somewhere, and people walked after genesis.
    let people = read.components::<Presence>().count();
    assert!(people >= 10, "only {people} people placed");
    let walked = facts
        .iter()
        .filter(|fact| {
            *fact.event_type() == <Arrived as Event>::EVENT_TYPE
                && *fact.caused_by() != Causation::WorldGenesis
        })
        .count();
    assert!(walked > 100, "only {walked} arrivals after genesis");
    eprintln!(
        "{} facts, {people} people placed, {walked} arrivals after genesis",
        facts.len()
    );
}

/// C-C3b: `mineworld perceived` over a 30-day save is exactly the log judged for one person — sound,
/// complete, ordered, resumable by `--since`, refusing an unknown person by name, and in the server's
/// wire form with `--json`.
#[test]
fn the_export_is_the_log_judged_for_one_person() {
    let save = fresh("perceived-export-30");
    run(7, 30, Some(&save));
    let path = save.to_str().expect("a printable path");
    let log = facts_of(&save);
    let wanderer = WorldPack::read(PACK)
        .expect("reads")
        .load(WorldTime::EPOCH)
        .expect("loads");
    let authored = wanderer
        .world()
        .read()
        .component::<Presence>(
            wanderer
                .id(&EntityKey::new("wanderer").expect("a key"))
                .expect("declared"),
        )
        .map(|presence| presence.location().place());
    let person = wanderer
        .id(&EntityKey::new("wanderer").expect("a key"))
        .expect("declared");

    let (ok, lines, err) = perceived(path, "wanderer", &[]);
    assert!(ok, "{err}");
    let exported = ids(&lines);

    // Sound and complete against the independent oracle; every id a fact of the save.
    let (expected, placed_at_genesis) = learned(&log, person);
    assert_eq!(
        placed_at_genesis, authored,
        "the oracle's genesis placement is the pack's authored one"
    );
    let in_save: std::collections::BTreeSet<u64> = log.iter().map(|f| f.id().raw()).collect();
    assert!(exported.iter().all(|id| in_save.contains(id)));
    assert!(
        exported.windows(2).all(|pair| pair[0] < pair[1]),
        "ascending, no duplicate"
    );
    assert_eq!(exported, expected, "the export and the oracle differ");

    // Not vacuous: beyond genesis, the wanderer overheard Place facts that do not name them.
    let by_id: std::collections::BTreeMap<u64, &EventEnvelope> =
        log.iter().map(|f| (f.id().raw(), f)).collect();
    let overheard = exported
        .iter()
        .filter(|id| {
            let fact = by_id[id];
            *fact.caused_by() != Causation::WorldGenesis
                && matches!(fact.visibility(), Visibility::Place(_))
                && !fact.subjects().contains(&person)
                && !fact.participants().contains(&person)
        })
        .count();
    eprintln!(
        "wanderer perceived {} of {} facts, {overheard} overheard",
        exported.len(),
        log.len()
    );
    assert!(overheard > 0, "nothing overheard after genesis");

    // --since X: exactly the suffix after X.
    let cursor = exported[exported.len() / 2];
    let (ok, lines, err) = perceived(path, "wanderer", &["--since", &cursor.to_string()]);
    assert!(ok, "{err}");
    let suffix: Vec<u64> = exported.iter().copied().filter(|id| *id > cursor).collect();
    assert_eq!(ids(&lines), suffix);

    // --json: one PerceivedEvent per line, the same facts.
    let (ok, lines, err) = perceived(path, "wanderer", &["--json"]);
    assert!(ok, "{err}");
    let decoded: Vec<u64> = lines
        .iter()
        .map(|line| {
            serde_json::from_str::<PerceivedEvent<Value>>(line)
                .unwrap_or_else(|error| panic!("{error}: {line}"))
                .envelope()
                .id()
                .raw()
        })
        .collect();
    assert_eq!(decoded, exported);

    // An unknown person is refused by name.
    let (ok, lines, err) = perceived(path, "nobody", &[]);
    assert!(!ok && lines.is_empty(), "an unknown person is refused");
    assert!(err.contains("'nobody' is not a person"), "{err}");
}

/// What one connection was sent, in order: perceived frames (their fact ids and cursor) and
/// observation frames (their revision).
#[derive(Debug)]
enum Seen {
    Facts(Vec<u64>, u64),
    Observation(Option<u64>),
}

/// Reads every frame for `window`, keeping the ones the claims are about.
async fn record(client: &mut Client, window: Duration, into: &mut Vec<Seen>) {
    let deadline = Instant::now() + window;
    while Instant::now() < deadline {
        match client.frame().await {
            ServerFrame::Perceived { through, events } => into.push(Seen::Facts(
                events.iter().map(|e| e.envelope().id().raw()).collect(),
                through.raw(),
            )),
            ServerFrame::Observation { revision, .. } => {
                into.push(Seen::Observation(revision.map(WorldRevision::raw)));
            }
            _ => {}
        }
    }
}

fn joining(seat: &str, resume: Option<&str>, since: Value) -> Value {
    json!({ "t": "join", "protocol": 2, "invite": support::INVITE, "nickname": "memory",
            "seat": seat, "resume": resume, "perceived": { "since": since } })
}

/// CA-2, CA-6 and CA-12's persisted half on one recorded run of the real binary.
///
/// ```text
/// CA-2   live + resumed = offline: the ids a client is sent, across a dropped socket and a resume
///        with its cursor, are exactly `mineworld perceived --json` of the same save, up to the last
///        cursor it was sent — no gap, no duplicate, ascending — and beyond genesis
/// CA-6   every perceived fact recorded at revision ≤ R reached the client before any observation
///        of revision R
/// CA-12  on a persisted world, since: null serves from genesis
/// ```
#[tokio::test]
async fn a_resumed_stream_equals_the_offline_export() {
    let save = fresh("perceived-live-cafe");
    let path = save.to_str().expect("a printable path").to_owned();
    // 12x, the scale this was written at: in 40 wall seconds of real time (`ARC-391`'s default) a wanderer may
    // perceive nothing after genesis, and the claims would hold over an empty stream.
    let mut server = Server::start(&[
        "server",
        PACK,
        "--town",
        "--save",
        &path,
        "--hold",
        "10",
        "--time-scale",
        "12",
    ])
    .await;

    let mut seen = Vec::new();
    let mut first = Client::connect(server.address).await;
    let ServerFrame::Welcome { resume, .. } =
        first.join_as(joining("wanderer", None, Value::Null)).await
    else {
        panic!("welcomed");
    };
    let resume = resume.expect("a resume secret").reveal().to_owned();
    record(&mut first, Duration::from_secs(20), &mut seen).await;
    first.disconnect().await;
    let cursor = seen
        .iter()
        .rev()
        .find_map(|item| match item {
            Seen::Facts(_, through) => Some(*through),
            Seen::Observation(_) => None,
        })
        .expect("a cursor");

    let mut second = Client::connect(server.address).await;
    let welcome = second
        .join_as(joining(
            "wanderer",
            Some(&resume),
            json!(cursor.to_string()),
        ))
        .await;
    assert!(
        matches!(welcome, ServerFrame::Welcome { .. }),
        "resumed inside the hold: {welcome:?}"
    );
    record(&mut second, Duration::from_secs(20), &mut seen).await;
    second.send(json!({ "t": "leave" })).await;
    server.kill();

    let received: Vec<u64> = seen
        .iter()
        .filter_map(|item| match item {
            Seen::Facts(ids, _) => Some(ids.clone()),
            Seen::Observation(_) => None,
        })
        .flatten()
        .collect();
    let last = seen
        .iter()
        .rev()
        .find_map(|item| match item {
            Seen::Facts(_, through) => Some(*through),
            Seen::Observation(_) => None,
        })
        .expect("a cursor");

    let (ok, lines, err) = perceived(&path, "wanderer", &["--json"]);
    assert!(ok, "{err}");
    let exported: Vec<u64> = lines
        .iter()
        .map(|line| {
            serde_json::from_str::<PerceivedEvent<Value>>(line)
                .expect("a PerceivedEvent")
                .envelope()
                .id()
                .raw()
        })
        .filter(|id| *id <= last)
        .collect();
    let log = facts_of(&save);
    let genesis = |id: u64| {
        log.iter()
            .any(|fact| fact.id().raw() == id && *fact.caused_by() == Causation::WorldGenesis)
    };
    eprintln!(
        "received {} facts, export {} up to cursor {last}, {} after genesis",
        received.len(),
        exported.len(),
        exported.iter().filter(|id| !genesis(**id)).count()
    );

    // CA-2.
    assert!(
        received.windows(2).all(|pair| pair[0] < pair[1]),
        "ascending, no duplicate"
    );
    assert_eq!(received, exported, "live + resumed = offline");
    let later: Vec<&EventEnvelope> = log
        .iter()
        .filter(|fact| exported.contains(&fact.id().raw()) && !genesis(fact.id().raw()))
        .filter(|fact| ["spoke", "arrived"].contains(&fact.event_type().as_str()))
        .collect();
    assert!(!later.is_empty(), "beyond genesis: a line or an arrival");

    // CA-12, persisted: since null serves from genesis.
    assert_eq!(
        received.first(),
        exported.first(),
        "the first perceived fact is the first one the wanderer learned of"
    );
    assert!(genesis(received[0]), "and it is a genesis fact");

    // CA-6.
    let backend = SqliteBackend::open(&save, Durability::ProcessCrash).expect("opens");
    let mut revision_of: BTreeMap<u64, u64> = BTreeMap::new();
    for stored in backend
        .revisions_after(WorldRevision::from_raw(0))
        .expect("a cursor")
    {
        let stored = stored.expect("readable");
        for row in stored.facts {
            revision_of.insert(row.id, stored.revision.raw());
        }
    }
    drop(backend);
    let mut arrived: BTreeSet<u64> = BTreeSet::new();
    let mut late = Vec::new();
    for item in &seen {
        match item {
            Seen::Facts(ids, _) => arrived.extend(ids),
            Seen::Observation(Some(revision)) => {
                late.extend(
                    exported
                        .iter()
                        .filter(|id| revision_of.get(id).is_some_and(|at| at <= revision))
                        .filter(|id| !arrived.contains(id))
                        .map(|id| (*id, *revision)),
                );
            }
            Seen::Observation(None) => panic!("a persisted world names its revision"),
        }
    }
    late.dedup();
    assert!(
        late.is_empty(),
        "facts after an observation of their revision: {late:?}"
    );
}

/// The server's resident memory, sampled every 100 ms from outside until [`PeakRss::stop`]: the peak, in
/// KiB. Read with `ps` where there is one (macOS, Linux); `None` elsewhere, and recorded as not measured —
/// CA-13 records the peak, it does not assert it (pr-ca13 §9: RSS is platform-noisy).
struct PeakRss {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    sampler: std::thread::JoinHandle<Option<u64>>,
}

impl PeakRss {
    fn watch(pid: u32) -> Self {
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stopped = std::sync::Arc::clone(&stop);
        let sampler = std::thread::spawn(move || {
            let mut peak = None;
            while !stopped.load(std::sync::atomic::Ordering::Relaxed) {
                let sample = std::process::Command::new("ps")
                    .args(["-o", "rss=", "-p", &pid.to_string()])
                    .output()
                    .ok()
                    .and_then(|output| String::from_utf8(output.stdout).ok())
                    .and_then(|text| text.trim().parse::<u64>().ok());
                if let Some(kib) = sample {
                    peak = Some(peak.unwrap_or(0).max(kib));
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            peak
        });
        Self { stop, sampler }
    }

    fn stop(self) -> Option<u64> {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        self.sampler.join().ok().flatten()
    }
}

/// The bound CA-13 asserts on the welcome, on the wait from the `clock` to the first backfill frame, and on
/// every gap between backfill frames (pr-ca13 §6.1, operator ruling Q3′; §14's Windows cold open: 9.6 ms).
const CA13_BOUND: Duration = Duration::from_secs(2);

/// CA-13: a resume of a long save does not stall the world, and neither does it stall the client. A 300-day
/// seed-7 market-town save (`MINEWORLD_CA13_SAVE` names one already made, or it is made here — minutes),
/// hosted with `--town`; a client joins with `perceived { since: null }`.
///
/// ```text
/// the welcome and the clock arrive within 2 s of the join
/// at most 2 s pass from the clock to the first backfill frame, and between consecutive backfill frames
/// the backfill completes without lagged
/// the connection's pending live facts never exceed half of perceived_backlog (the shutdown line's peak)
/// the world thread's tick on the graceful stop is within CP-B4's bound (CPU p99 and wall p50,
///   support/ticks.rs, F-tick-1)
/// ```
///
/// Recorded: the backfill's wall time and size, the time to the welcome, from the clock to the first frame,
/// the longest gap, the peak pending depth and the server's peak RSS. These latency bounds are for
/// `since: null`; a resume near the head waits for the read after the `clock` (`PROTOCOL.md` §5.8, QS11C-8).
///
/// Every platform: the shutdown statistics need a graceful stop, which `Server::interrupt` gives on
/// Unix and Windows alike (step-12 §17.14, R-S13-W1; step-14 §15, QW-3).
#[tokio::test]
#[ignore = "CA-13: needs a 300-day save (minutes to make); run explicitly in S11-C's close"]
async fn a_resume_of_a_long_save_does_not_stall_the_world() {
    let made = fresh("perceived-ca13-300");
    let save = std::env::var("MINEWORLD_CA13_SAVE")
        .unwrap_or_else(|_| made.to_str().expect("a printable path").to_owned());
    if !std::path::Path::new(&save).join("world.sqlite").exists() {
        let output = mineworld(&[
            "run",
            support::MARKET_PACK,
            "--headless",
            "--seed",
            "7",
            "--days",
            "300",
            "--save",
            &save,
        ]);
        assert!(output.status.success(), "{}", stderr(&output));
    }
    let facts = facts_of(std::path::Path::new(&save)).len();

    let (mut server, output) = Server::start_captured(
        &[
            "server",
            support::MARKET_PACK,
            "--town",
            "--invite",
            support::INVITE,
            "--save",
            &save,
        ],
        None,
    )
    .await;
    let rss = PeakRss::watch(server.pid());
    let mut client = Client::connect(server.address).await;
    let started = Instant::now();
    client.send(joining("wanderer", None, Value::Null)).await;
    let (mut welcomed, mut clocked) = (None, None);
    let mut frames: Vec<Instant> = Vec::new();
    let mut backfilled = 0usize;
    loop {
        let frame = client.frame().await;
        let now = Instant::now();
        match frame {
            ServerFrame::Welcome { .. } => {
                welcomed.get_or_insert(now);
            }
            ServerFrame::Clock { .. } => {
                clocked.get_or_insert(now);
            }
            ServerFrame::Perceived { events, .. } => {
                backfilled += events.len();
                frames.push(now);
            }
            ServerFrame::Observation { .. } => break,
            other => panic!("the backfill ended in {other:?}"),
        }
    }
    let backfill = started.elapsed();
    // The world keeps running, and the client keeps reading, for a few seconds more.
    let ends = Instant::now() + Duration::from_secs(5);
    while Instant::now() < ends {
        if let ServerFrame::Closing { reason, .. } = client.frame().await {
            panic!("the connection was closed: {reason:?}");
        }
    }
    let peak_rss = rss.stop();
    let welcome = welcomed.expect("a welcome") - started;
    let clock = clocked.expect("a clock") - started;
    let first = frames
        .first()
        .expect("a backfill frame")
        .saturating_duration_since(clocked.expect("a clock"));
    let gap = frames
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .max()
        .unwrap_or_default();
    let ms = |duration: Duration| duration.as_millis();
    // Printed before the stop, so that a run of a server that prints no backlog line (the base, for its
    // RSS) still records what it measured.
    println!(
        "CA-13: {facts} facts in the save; backfill of {backfilled} facts in {} frames, {:.1} s; welcome {} ms, \
         clock {} ms after the join; first frame {} ms after the clock; longest gap {} ms; server peak RSS {}",
        frames.len(),
        backfill.as_secs_f64(),
        ms(welcome),
        ms(clock),
        ms(first),
        ms(gap),
        peak_rss.map_or_else(
            || "not measured here".to_owned(),
            |kib| format!("{} MiB", kib / 1024)
        ),
    );
    let ended = server.interrupt();
    assert!(ended.success(), "Ctrl-C is a clean stop: {ended:?}");
    let ticks = TickStats::parse(&output.line_starting("[world] ticks ").await);
    let (peak, bound) = backlog_peak(
        &output
            .line_starting("[world] perceived backlog peak ")
            .await,
    );
    println!(
        "CA-13: perceived backlog peak {peak} of {bound}; tick {}",
        ticks.summary()
    );
    assert!(backfilled > 0, "the wanderer learned something in 300 days");
    assert!(
        frames.len() >= 2,
        "not vacuous: a gap needs two frames ({})",
        frames.len()
    );
    assert!(
        welcome <= CA13_BOUND,
        "the welcome came {welcome:?} after the join"
    );
    assert!(
        clock <= CA13_BOUND,
        "the clock came {clock:?} after the join"
    );
    assert!(
        first <= CA13_BOUND,
        "the first backfill frame came {first:?} after the clock"
    );
    assert!(
        gap <= CA13_BOUND,
        "{gap:?} passed between two backfill frames"
    );
    assert!(
        peak * 2 <= bound,
        "the connection's pending live facts reached {peak}, past half of {bound}"
    );
    ticks.assert_within_budget();
}

/// `[world] perceived backlog peak N of B` → (N, B).
fn backlog_peak(line: &str) -> (usize, usize) {
    let numbers: Vec<usize> = line
        .split_whitespace()
        .filter_map(|word| word.parse().ok())
        .collect();
    let [peak, bound] = numbers[..] else {
        panic!("not a backlog line: {line}")
    };
    (peak, bound)
}

/// F-6 through the binary (pr-ca13 §6.4): a client whose socket takes in little joins a 10-day market-town
/// save with `since: null` and then reads nothing, so the server's backfill reader is left waiting mid-read,
/// holding the save. A graceful stop ends it — the stop ends every reader before it closes the world — and
/// then the save directory can be moved: on Windows a handle left open on the save would refuse the rename.
#[tokio::test]
async fn a_stop_mid_backfill_lets_go_of_the_save() {
    let save = fresh("perceived-stop-mid-backfill");
    let path = save.to_str().expect("a printable path").to_owned();
    let made = mineworld(&[
        "run",
        support::MARKET_PACK,
        "--headless",
        "--seed",
        "7",
        "--days",
        "10",
        "--save",
        &path,
    ]);
    assert!(made.status.success(), "{}", stderr(&made));
    let mut server = Server::start(&["server", support::MARKET_PACK, "--save", &path]).await;

    let socket = tokio::net::TcpSocket::new_v4().expect("a socket");
    socket
        .set_recv_buffer_size(4_096)
        .expect("a receive buffer");
    let stream = socket.connect(server.address).await.expect("connected");
    let (mut client, _) = tokio_tungstenite::client_async(
        format!("ws://{}/ws", server.address),
        tokio_tungstenite::MaybeTlsStream::Plain(stream),
    )
    .await
    .expect("upgraded");
    let join = joining("wanderer", None, Value::Null).to_string();
    client
        .send(tokio_tungstenite::tungstenite::Message::Text(join.into()))
        .await
        .expect("sent");
    // The welcome, and then nothing more is read until the server has stopped.
    loop {
        let message = tokio::time::timeout(support::PATIENCE, client.next())
            .await
            .expect("an answer")
            .expect("open")
            .expect("readable");
        if let tokio_tungstenite::tungstenite::Message::Text(text) = message {
            match serde_json::from_str::<ServerFrame>(&text).expect("a frame") {
                ServerFrame::Welcome { .. } => break,
                ServerFrame::Clock { .. } => {}
                other => panic!("expected the welcome, got {other:?}"),
            }
        }
    }
    tokio::time::sleep(Duration::from_secs(1)).await;
    let stopping = Instant::now();
    let ended = server.interrupt();
    let took = stopping.elapsed();
    assert!(ended.success(), "Ctrl-C is a clean stop: {ended:?}");

    // Mid-backfill: what the socket still holds is less than the whole backfill.
    let mut received = 0usize;
    while let Ok(Some(Ok(message))) = tokio::time::timeout(support::PATIENCE, client.next()).await {
        if let tokio_tungstenite::tungstenite::Message::Text(text) = message
            && let Ok(ServerFrame::Perceived { events, .. }) = serde_json::from_str(&text)
        {
            received += events.len();
        }
    }
    let export = mineworld(&[
        "perceived",
        support::MARKET_PACK,
        "--save",
        &path,
        "--person",
        "wanderer",
    ]);
    assert!(export.status.success(), "{}", stderr(&export));
    let lines: Vec<&str> = std::str::from_utf8(&export.stdout)
        .expect("text")
        .lines()
        .collect();
    eprintln!(
        "F-6 (binary): stopped in {} ms with {received} of {} backfilled facts sent",
        took.as_millis(),
        lines.len()
    );
    assert!(
        received < lines.len(),
        "the stop came mid-backfill ({received} of {} sent)",
        lines.len()
    );
    let moved = std::path::PathBuf::from(format!("{path}-moved"));
    std::fs::rename(&path, &moved).expect("the save directory moves: no handle on it remains");
    std::fs::rename(&moved, &path).expect("and back");
}
