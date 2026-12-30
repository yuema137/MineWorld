//! The `perceived` backfill, sent as it is read (`PROTOCOL.md` §5.8; pr-ca13-streamed-backfill §6.4).
//!
//! Every test here runs a real server over real sockets, with a history the test scripts: how many
//! facts it holds, how large, whether and where its reads fail, how slowly it folds, and a gate the test
//! opens. The scripted history counts what the server asked of it — full reads, probes, opens, reads
//! still open — which is what the latch and the stop are judged by.
//!
//! ```text
//! F-1   the frames are byte-equal to the golden file captured before the backfill was streamed
//! F-2   a read that fails once ends lagged; the resume is probed, admitted, and served the rest
//! F-2b  a read that always fails: one welcome, one lagged, then cursor_unavailable (Godot's rule)
//! F-2d  the probe passes and the read always fails: two welcomes, then a sticky refusal (SDK's rule)
//! F-3   a history that cannot be opened is cursor_unavailable, and nothing is granted
//! F-4   a client that goes mid-backfill stops the reader, and its seat is held
//! F-5   a client that reads nothing is released lagged within the stall bound, and the read ends
//! F-6   a server stop ends every reader first: while frames stream, and during a near-head fold
//! F-8   live facts come after the backfill's last frame, none lost and none doubled
//! F-9   who comes back reads what they missed in the words of the moment (#1091)
//! ```
//!
//! F-1 is `backfill/golden.rs`; the scripted history is `backfill/scripted.rs`. F-7, the reader's bound
//! ahead of a session that reads nothing, is `server/src/session/backfill/tests.rs`'s: socket buffers
//! would absorb that here.

mod support;

#[path = "backfill/golden.rs"]
mod golden;
#[path = "backfill/scripted.rs"]
mod scripted;

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use mineworld_contracts::EntityId;
use mineworld_server::{RefusalCode, ServerFrame, WorldHost};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use scripted::{Fail, Script, admitted, line, serve};
use support::{BOB, INVITE};

const PATIENCE: Duration = Duration::from_secs(5);

/// The stall bound `PROTOCOL.md` §5.5 publishes for one backfill frame's send.
const STALL: Duration = Duration::from_secs(10);

// ---------------------------------------------------------------------------------------------
// A client.
// ---------------------------------------------------------------------------------------------

pub struct Client {
    socket: WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>,
}

impl Client {
    async fn connect(address: SocketAddr) -> Self {
        let (socket, _) = tokio_tungstenite::connect_async(format!("ws://{address}/ws"))
            .await
            .expect("upgraded");
        Self { socket }
    }

    /// A client whose socket takes in little before it is read: one that stops reading stops the
    /// server's sends almost at once.
    async fn connect_small(address: SocketAddr) -> Self {
        let socket = tokio::net::TcpSocket::new_v4().expect("a socket");
        socket
            .set_recv_buffer_size(4_096)
            .expect("a receive buffer");
        let stream = socket.connect(address).await.expect("connected");
        let (socket, _) = tokio_tungstenite::client_async(
            format!("ws://{address}/ws"),
            MaybeTlsStream::Plain(stream),
        )
        .await
        .expect("upgraded");
        Self { socket }
    }

    async fn send(&mut self, frame: &Value) {
        self.socket
            .send(Message::Text(frame.to_string().into()))
            .await
            .expect("sent");
    }

    /// The next frame, its text beside it; the host clock's frames are skipped.
    async fn frame_and_text(&mut self) -> (ServerFrame, String) {
        loop {
            let message = tokio::time::timeout(PATIENCE, self.socket.next())
                .await
                .expect("a frame within patience")
                .expect("open")
                .expect("well formed");
            if let Message::Text(text) = message {
                match serde_json::from_str(&text).expect("a server frame") {
                    ServerFrame::Clock { .. } => continue,
                    frame => return (frame, text.to_string()),
                }
            }
        }
    }

    async fn frame(&mut self) -> ServerFrame {
        self.frame_and_text().await.0
    }

    /// Sends a join for `seat` with `extra` fields; the first frame back.
    async fn join(&mut self, seat: &str, extra: Value) -> ServerFrame {
        let mut frame = json!({ "t": "join", "protocol": 2, "invite": INVITE, "nickname": "t",
                                "seat": seat });
        if let (Some(frame), Some(extra)) = (frame.as_object_mut(), extra.as_object()) {
            frame.extend(extra.clone());
        }
        self.send(&frame).await;
        self.frame().await
    }

    /// Joins `seat` asking for the backfill since `since`, resuming with `resume` when given.
    async fn join_since(
        &mut self,
        seat: &str,
        since: Option<u64>,
        resume: Option<&str>,
    ) -> ServerFrame {
        let since = since.map_or(Value::Null, |since| json!(since.to_string()));
        self.join(
            seat,
            json!({ "resume": resume, "perceived": { "since": since } }),
        )
        .await
    }

    /// Reads the backfill until the connection is released, and returns its frames' fact ids, its last
    /// cursor and the refusal's detail. Fails on anything but `perceived`, then `refused lagged`, then
    /// `closing lagged`.
    async fn backfill_until_lagged(&mut self) -> (Vec<u64>, Option<u64>, String) {
        let mut ids = Vec::new();
        let mut cursor = None;
        loop {
            match self.frame().await {
                ServerFrame::Perceived { through, events } => {
                    ids.extend(events.iter().map(|event| event.envelope().id().raw()));
                    cursor = Some(through.raw());
                }
                ServerFrame::Refused { code, detail, .. } => {
                    assert_eq!(code, RefusalCode::Lagged, "{detail:?}");
                    let closing = self.frame().await;
                    assert!(
                        matches!(
                            closing,
                            ServerFrame::Closing {
                                reason: mineworld_server::ClosingReason::Lagged,
                                ..
                            }
                        ),
                        "{closing:?}"
                    );
                    return (ids, cursor, detail.unwrap_or_default());
                }
                other => panic!("expected the backfill and then lagged, got {other:?}"),
            }
        }
    }

    /// Reads the backfill to its end — its last frame's `through` is `head` — and returns its fact ids.
    async fn backfill_to(&mut self, head: u64) -> Vec<u64> {
        let mut ids = Vec::new();
        loop {
            match self.frame().await {
                ServerFrame::Perceived { through, events } => {
                    ids.extend(events.iter().map(|event| event.envelope().id().raw()));
                    if through.raw() == head {
                        return ids;
                    }
                }
                other => panic!("expected the backfill, got {other:?}"),
            }
        }
    }

    /// Sends `leave` and reads until the server's `closing`: the seat was given up before it was sent.
    async fn leave(mut self) {
        self.send(&json!({ "t": "leave" })).await;
        while !matches!(self.frame().await, ServerFrame::Closing { .. }) {}
    }
}

fn welcomed(frame: &ServerFrame) -> String {
    match frame {
        ServerFrame::Welcome { resume, .. } => {
            resume.as_ref().expect("a resume").reveal().to_owned()
        }
        other => panic!("expected a welcome, got {other:?}"),
    }
}

fn refused(frame: &ServerFrame, expected: RefusalCode) -> String {
    match frame {
        ServerFrame::Refused { code, detail, .. } if *code == expected => {
            detail.clone().unwrap_or_default()
        }
        other => panic!("expected refused {expected:?}, got {other:?}"),
    }
}

/// Polls `condition` every 10 ms for up to `limit`; how long it took, or `None` if it never held.
async fn within(limit: Duration, mut condition: impl FnMut() -> bool) -> Option<Duration> {
    let started = Instant::now();
    while started.elapsed() <= limit {
        if condition() {
            return Some(started.elapsed());
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    None
}

async fn clients(host: &WorldHost) -> usize {
    host.status().await.expect("status").clients
}

// ---------------------------------------------------------------------------------------------
// F-2, F-2b, F-2d: a read that fails after the welcome, and the latch.
// ---------------------------------------------------------------------------------------------

/// F-2: the read fails once, at line 600. The client is sent the frames before it — whose last `through`
/// is a cursor — then `refused lagged` and `closing lagged`. Its resume with that cursor is probed (the
/// latch is set), admitted, and receives exactly the remaining lines.
#[tokio::test]
async fn a_read_that_fails_once_ends_lagged_and_the_resume_serves_the_rest() {
    let script = Arc::new(Script {
        fail: Fail::Once(line(600)),
        ..Script::new()
    });
    let (_host, address) = serve(&script, 1_000, 8, false).await;
    let head = line(1_000);

    let mut first = Client::connect(address).await;
    let resume = welcomed(&first.join_since(BOB, None, None).await);
    let (before, cursor, detail) = first.backfill_until_lagged().await;
    assert!(
        detail.starts_with("the history could not be read: "),
        "{detail}"
    );
    let cursor = cursor.expect("frames before the failure");
    assert_eq!(
        cursor,
        line(512),
        "two whole frames were sent before line 600 failed"
    );
    assert_eq!(before, (line(1)..=cursor).collect::<Vec<_>>());

    let mut second = Client::connect(address).await;
    welcomed(&second.join_since(BOB, Some(cursor), Some(&resume)).await);
    let rest = second.backfill_to(head).await;
    assert_eq!(
        rest,
        (cursor + 1..=head).collect::<Vec<_>>(),
        "exactly the remaining lines"
    );
    assert_eq!(
        script.asked(),
        (2, 1, 1),
        "(reads, probes, opens): the resume was probed, not opened"
    );
    assert_eq!(script.reading(), 0);
}

/// F-2b, Godot's rule (`world_client.gd`): resume one second after `lagged`, stop on
/// `cursor_unavailable`. The read always fails at line 600, and so does the probe of line 600: one
/// welcome, one `lagged`, then `cursor_unavailable` with nothing granted — two reads of the history in
/// all, the failing read and the probe of its failed fact — and then nothing more.
#[tokio::test]
async fn a_history_that_always_fails_is_refused_after_one_lagged() {
    let script = Arc::new(Script {
        fail: Fail::Always(line(600)),
        probe_fails: true,
        ..Script::new()
    });
    let (host, address) = serve(&script, 1_000, 8, false).await;

    let mut first = Client::connect(address).await;
    let resume = welcomed(&first.join_since(BOB, None, None).await);
    let (_, cursor, _) = first.backfill_until_lagged().await;
    tokio::time::sleep(Duration::from_secs(1)).await;

    let mut again = Client::connect(address).await;
    let answer = again.join_since(BOB, cursor, Some(&resume)).await;
    let detail = refused(&answer, RefusalCode::CursorUnavailable);
    assert_eq!(
        detail,
        format!(
            "the history could not be read at {}: a scripted failure",
            line(600)
        )
    );
    assert_eq!(script.asked(), (1, 1, 1), "(reads, probes, opens)");
    assert_eq!(clients(&host).await, 0, "nothing is granted");

    // Quiet: no reader runs and nothing more is asked of the history.
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!(script.asked(), (1, 1, 1));
    assert_eq!(script.reading(), 0);
}

/// F-2d, the SDK's rule (`reconnect.py`): retry at once on `lagged`, stop on `cursor_unavailable`. The
/// probe always passes but the read always fails at line 600: the first failure sets the latch, the
/// passing probe admits one retry without clearing it, the second failure makes it sticky, and the third
/// join is refused with no welcome, no probe and no third read.
#[tokio::test]
async fn a_passing_probe_admits_one_retry_and_a_second_failure_is_sticky() {
    let script = Arc::new(Script {
        fail: Fail::Always(line(600)),
        ..Script::new()
    });
    let (host, address) = serve(&script, 1_000, 8, false).await;

    let mut first = Client::connect(address).await;
    let resume = welcomed(&first.join_since(BOB, None, None).await);
    let (_, cursor, _) = first.backfill_until_lagged().await;

    let mut second = Client::connect(address).await;
    let resume = welcomed(&second.join_since(BOB, cursor, Some(&resume)).await);
    let (_, again, _) = second.backfill_until_lagged().await;
    let cursor = again.or(cursor);

    let mut third = Client::connect(address).await;
    let answer = third.join_since(BOB, cursor, Some(&resume)).await;
    let detail = refused(&answer, RefusalCode::CursorUnavailable);
    assert!(
        detail.starts_with(&format!("the history could not be read at {}", line(600))),
        "{detail}"
    );
    assert_eq!(
        script.asked(),
        (2, 1, 1),
        "(reads, probes, opens): no probe and no read for the third"
    );
    assert_eq!(clients(&host).await, 0, "nothing is granted");

    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(script.asked(), (2, 1, 1));
    assert_eq!(script.reading(), 0);
}

// ---------------------------------------------------------------------------------------------
// F-3, F-4: a history that will not open, and a client that goes.
// ---------------------------------------------------------------------------------------------

/// F-3: a history that cannot be opened is `cursor_unavailable` before the welcome, and nothing is
/// granted — the seat is free for the next join.
#[tokio::test]
async fn a_history_that_cannot_be_opened_is_cursor_unavailable_and_grants_nothing() {
    let script = Arc::new(Script {
        open_fails: true,
        ..Script::new()
    });
    let (_host, address) = serve(&script, 10, 8, false).await;
    let mut client = Client::connect(address).await;
    let answer = client.join_since(BOB, None, None).await;
    assert_eq!(
        refused(&answer, RefusalCode::CursorUnavailable),
        "a scripted history that will not open"
    );
    assert_eq!(script.asked(), (0, 0, 1));
    // The connection stays, and the seat was not granted: a join without a backfill is welcomed.
    welcomed(&client.join(BOB, json!({})).await);
}

/// F-4: a client that disconnects mid-backfill stops the reader — `Stopped`, its read closed — and its
/// seat is held, as for any dropped socket.
#[tokio::test]
async fn a_client_that_goes_mid_backfill_stops_the_reader() {
    let script = Arc::new(Script {
        gate_after: Some(300),
        ..Script::new()
    });
    let (_host, address) = serve(&script, 1_000, 8, false).await;
    let mut client = Client::connect(address).await;
    welcomed(&client.join_since(BOB, None, None).await);
    assert!(
        matches!(client.frame().await, ServerFrame::Perceived { .. }),
        "one frame, then the gate"
    );
    drop(client);

    let ended = within(Duration::from_secs(1), || script.reading() == 0).await;
    assert!(ended.is_some(), "the reader stopped once the client went");
    assert_eq!(
        script.stopped.load(Ordering::SeqCst),
        1,
        "Stopped, not completed"
    );
    assert_eq!(script.completed.load(Ordering::SeqCst), 0);
    let mut other = Client::connect(address).await;
    let answer = other.join(BOB, json!({})).await;
    refused(&answer, RefusalCode::SeatOccupied);
}

// ---------------------------------------------------------------------------------------------
// F-5, F-6: a client that reads nothing, and a server stop.
// ---------------------------------------------------------------------------------------------

/// F-5: a client sends `join` and then reads nothing at all, not even its welcome. Its backfill frames are
/// larger than the sockets between them take in, so a send stalls: the first on macOS and Linux, a later
/// one where the loopback takes more first (Windows took two ~600 KB frames over 1.4 s, run 47761400575).
/// The bound is per send (`PROTOCOL.md` §5.5, pr-ca13 Q2b): the connection is released `lagged` — its seat
/// held — between S and S + 1 s after the stalled send began (the server's test hook says when), and the
/// read is closed. Stated beside it, not tuned: join to release ≤ S + 1 s + the time before the stall.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_client_that_reads_nothing_is_released_lagged_within_the_stall_bound() {
    let script = Arc::new(Script::new());
    let (host, address) = serve(&script, 4_000, 2_048, true).await;
    let mut client = Client::connect_small(address).await;
    let joined = Instant::now();
    client
        .send(
            &json!({ "t": "join", "protocol": 2, "invite": INVITE, "nickname": "t", "seat": BOB,
                       "perceived": { "since": null } }),
        )
        .await;
    while clients(&host).await == 0 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(
        script.reading(),
        1,
        "the read is held open while the send is stalled"
    );
    while clients(&host).await == 1 && joined.elapsed() < STALL * 2 {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let release = Instant::now();
    let instance = host.status().await.expect("status").instance;
    let stalls = mineworld_server::test_hooks::backfill_stalls(instance);
    let [stalled] = stalls[..] else {
        panic!(
            "one stalled send, not {}; released {:?} after the join",
            stalls.len(),
            release - joined
        )
    };
    let (before, after) = (stalled - joined, release - stalled);
    eprintln!(
        "F-5: the stalled send began {} ms after the join; released {} ms after it began ({} ms after the join)",
        before.as_millis(),
        after.as_millis(),
        (release - joined).as_millis()
    );
    assert!(
        after >= STALL && after <= STALL + Duration::from_secs(1),
        "released {after:?} after the stalled send began; the bound is [{STALL:?}, {STALL:?} + 1 s]"
    );
    assert!(
        release - joined <= STALL + Duration::from_secs(1) + before,
        "join to release {:?}, over S + 1 s + the {before:?} before the stall",
        release - joined
    );
    assert!(
        within(Duration::from_secs(1), || script.reading() == 0)
            .await
            .is_some(),
        "the read is closed"
    );
    assert_eq!(script.stopped.load(Ordering::SeqCst), 1);
    // Released `lagged` (`PROTOCOL.md` §5.5), so its seat is held for its resume: a plain join is refused.
    let mut other = Client::connect(address).await;
    refused(&other.join(BOB, json!({})).await, RefusalCode::SeatOccupied);

    // What the stalled client is told once it reads again — within the bounded epilogue: its welcome, the
    // frames already on their way, then `refused lagged` ("the backfill stalled") and `closing lagged`.
    let resume = welcomed(&client.frame().await);
    let ending = loop {
        match client.frame().await {
            ServerFrame::Perceived { .. } => {}
            ServerFrame::Refused { code, detail, .. } => break (code, detail),
            other => panic!("expected the backfill, then the refusal; got {other:?}"),
        }
    };
    assert_eq!(
        ending,
        (RefusalCode::Lagged, Some("the backfill stalled".to_owned())),
        "a stalled backfill is released lagged"
    );
    let closing = client.frame().await;
    assert!(
        matches!(
            closing,
            ServerFrame::Closing {
                reason: mineworld_server::ClosingReason::Lagged,
                ..
            }
        ),
        "{closing:?}"
    );
    // And the held seat is resumed with the welcome's secret, as `lagged` tells the client to do.
    let mut again = Client::connect(address).await;
    let answer = again
        .join(
            BOB,
            json!({ "resume": resume, "perceived": { "since": null } }),
        )
        .await;
    assert!(
        matches!(
            answer,
            ServerFrame::Welcome {
                took_over: mineworld_server::TookOver::Held,
                ..
            }
        ),
        "the held seat is resumed: {answer:?}"
    );
}

/// F-6, while frames stream: the client reads nothing, so the reader waits on a full channel. The stop
/// returns within a second, and by then every reader has ended and the history is let go.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stop_while_frames_stream_ends_every_reader_first() {
    let script = Arc::new(Script::new());
    let (host, address) = serve(&script, 4_000, 2_048, true).await;
    let mut client = Client::connect_small(address).await;
    client
        .send(
            &json!({ "t": "join", "protocol": 2, "invite": INVITE, "nickname": "t", "seat": BOB,
                       "perceived": { "since": null } }),
        )
        .await;
    // The reader has run ahead as far as it can and waits.
    let mut last = 0;
    loop {
        tokio::time::sleep(Duration::from_millis(300)).await;
        let now = script.offered.load(Ordering::SeqCst);
        if now > 0 && now == last {
            break;
        }
        last = now;
    }
    assert!(
        last < 4_000,
        "the reader is blocked, not done: {last} offered"
    );
    assert_eq!(script.reading(), 1);

    let stopping = Instant::now();
    host.shutdown().await;
    let took = stopping.elapsed();
    eprintln!("F-6 (streaming): the stop took {} ms", took.as_millis());
    assert_eq!(
        script.reading(),
        0,
        "every reader ended before the stop returned"
    );
    assert_eq!(script.stopped.load(Ordering::SeqCst), 1);
    assert!(took < Duration::from_secs(1), "the stop took {took:?}");
    drop(client);
}

/// F-6, during a near-head fold: a join whose cursor is one fact short of the head folds the whole
/// history before its first learned fact, so no frame exists yet. The stop returns within a second and
/// one fact's fold, the read closed: the reader checks its stop on every folded fact.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stop_during_a_near_head_fold_ends_the_reader() {
    let per_fact = Duration::from_millis(1);
    let script = Arc::new(Script {
        per_fact,
        ..Script::new()
    });
    let (host, address) = serve(&script, 3_000, 8, false).await;
    let mut client = Client::connect(address).await;
    welcomed(&client.join_since(BOB, Some(line(2_999)), None).await);
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(script.reading(), 1, "folding");
    assert_eq!(
        script.offered.load(Ordering::SeqCst),
        0,
        "nothing offered yet: the fold is near-head"
    );

    let stopping = Instant::now();
    host.shutdown().await;
    let took = stopping.elapsed();
    eprintln!(
        "F-6 (near-head fold): the stop took {} ms",
        took.as_millis()
    );
    // A thread's sleep overshoots by a scheduler tick on some platforms: allow one such fact.
    assert!(
        took < Duration::from_secs(1) + per_fact + Duration::from_millis(20),
        "the stop took {took:?}"
    );
    assert_eq!(
        script.reading(),
        0,
        "the reader ended before the stop returned"
    );
    assert_eq!(script.stopped.load(Ordering::SeqCst), 1);
}

// ---------------------------------------------------------------------------------------------
// F-8: the live interleave.
// ---------------------------------------------------------------------------------------------

/// F-8 (I-CA13-5): the world records live facts while the backfill is held at a gate the test controls.
/// Every live fact arrives after the backfill's last frame (`through` = the head), with an id above the
/// head; none is lost or doubled across the boundary; no observation precedes a backfill frame.
#[tokio::test]
async fn live_facts_follow_the_backfill_with_none_lost_or_doubled() {
    let script = Arc::new(Script {
        gate_after: Some(300),
        ..Script::new()
    });
    let (host, address) = serve(&script, 600, 8, false).await;
    let head = line(600);
    let alice = script.alice.lock().expect("sound").expect("built");

    let mut client = Client::connect(address).await;
    let welcome = client.join_since(BOB, None, None).await;
    welcomed(&welcome);
    let ServerFrame::Welcome { observer: bob, .. } = welcome else {
        unreachable!("a welcome")
    };
    // Live lines while the backfill waits at the gate, swept towards the connection in between.
    for n in 0..5 {
        let wire: mineworld_contracts::ActionRequest<mineworld_server::WirePayload> =
            serde_json::from_value(support::speak_request(alice, bob, &format!("live {n}")))
                .expect("a request");
        let request = mineworld_server::protocol::into_kernel_request(&wire).expect("a request");
        host.submit(alice, request).await.expect("dispatched");
        tokio::time::sleep(Duration::from_millis(60)).await;
    }
    script.gate.open();

    #[derive(Debug)]
    enum Seen {
        Facts(u64, Vec<u64>),
        Observation,
    }
    let live: Vec<u64> = script
        .log
        .lock()
        .expect("sound")
        .iter()
        .filter(|fact| admitted(fact, bob))
        .map(|fact| fact.id().raw())
        .collect();
    assert_eq!(live.len(), 5, "five live lines recorded");
    let mut seen = Vec::new();
    let mut facts_seen = 0;
    while facts_seen < 600 + live.len() {
        match client.frame().await {
            ServerFrame::Perceived { through, events } => {
                let ids: Vec<u64> = events.iter().map(|e| e.envelope().id().raw()).collect();
                facts_seen += ids.len();
                seen.push(Seen::Facts(through.raw(), ids));
            }
            ServerFrame::Observation { .. } | ServerFrame::Delta { .. } => {
                seen.push(Seen::Observation)
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    let last_backfill = seen
        .iter()
        .position(|item| matches!(item, Seen::Facts(through, _) if *through == head))
        .expect("the backfill's last frame");
    assert!(
        seen[..last_backfill]
            .iter()
            .all(|item| matches!(item, Seen::Facts(..))),
        "no observation before the backfill's last frame: {:?}",
        &seen[..=last_backfill]
    );
    let ids = |items: &[Seen]| -> Vec<u64> {
        items
            .iter()
            .filter_map(|item| match item {
                Seen::Facts(_, ids) => Some(ids.clone()),
                Seen::Observation => None,
            })
            .flatten()
            .collect()
    };
    assert_eq!(
        ids(&seen[..=last_backfill]),
        (line(1)..=head).collect::<Vec<_>>(),
        "the backfill"
    );
    let after = ids(&seen[last_backfill + 1..]);
    assert!(
        after.iter().all(|id| *id > head),
        "live facts are newer than the head: {after:?}"
    );
    assert_eq!(
        after, live,
        "every live fact once, in order, after the backfill"
    );
}

// ---------------------------------------------------------------------------------------------
// F-9: what happened while nobody was connected (#1091).
// ---------------------------------------------------------------------------------------------

/// The ids and the words of the backfill's facts, read through `head`.
async fn worded_to(client: &mut Client, head: u64) -> Vec<(u64, Option<String>)> {
    let mut facts = Vec::new();
    loop {
        match client.frame().await {
            ServerFrame::Perceived { through, events } => {
                facts.extend(events.iter().map(|event| {
                    let words = event.wording().map(|wording| wording.text().to_owned());
                    (event.envelope().id().raw(), words)
                }));
                if through.raw() == head {
                    return facts;
                }
            }
            ServerFrame::Observation { .. } | ServerFrame::Delta { .. } => {}
            other => panic!("expected facts, got {other:?}"),
        }
    }
}

/// Alice says `words` to Bob; the id of the fact.
async fn said(
    script: &Script,
    host: &WorldHost,
    (alice, bob): (EntityId, EntityId),
    words: &str,
) -> u64 {
    let wire: mineworld_contracts::ActionRequest<mineworld_server::WirePayload> =
        serde_json::from_value(support::speak_request(alice, bob, words)).expect("a request");
    let request = mineworld_server::protocol::into_kernel_request(&wire).expect("a request");
    host.submit(alice, request).await.expect("dispatched");
    let log = script.log.lock().expect("sound");
    log.last().expect("recorded").id().raw()
}

/// How many facts keep their words is the host's to say: of two missed facts, a host that keeps one words the
/// newer, and a host that keeps none words neither. Every fact comes either way.
#[tokio::test]
async fn a_host_says_how_many_facts_keep_their_words() {
    for (words_kept, older, newer) in [(0, None, None), (1, None, Some("worded 2"))] {
        let script = Arc::new(Script {
            worded: Some(Arc::default()),
            words_kept,
            ..Script::new()
        });
        let (host, address) = serve(&script, 2, 8, false).await;
        let alice = script.alice.lock().expect("sound").expect("built");
        let mut client = Client::connect(address).await;
        let welcome = client.join_since(BOB, None, None).await;
        let ServerFrame::Welcome { observer: bob, .. } = welcome else {
            panic!("expected a welcome, got {welcome:?}")
        };
        worded_to(&mut client, line(2)).await;
        client.leave().await;
        let first = said(&script, &host, (alice, bob), "one").await;
        let second = said(&script, &host, (alice, bob), "two").await;

        let mut again = Client::connect(address).await;
        welcomed(&again.join_since(BOB, Some(line(2)), None).await);
        let read = worded_to(&mut again, second).await;
        let expected = [(first, older), (second, newer)];
        assert_eq!(
            read,
            expected.map(|(id, words)| (id, words.map(str::to_owned)))
        );
    }
}

/// F-9: a controller that stopped before it took in a fact, and missed another while it was gone, reads both
/// when it comes back, each once and in the words found as the fact was recorded. What was recorded before the
/// first join has none.
#[tokio::test]
async fn who_comes_back_reads_what_they_missed_in_the_words_of_the_moment() {
    let asked = Arc::new(AtomicUsize::new(0));
    let script = Arc::new(Script {
        worded: Some(Arc::clone(&asked)),
        ..Script::new()
    });
    let (host, address) = serve(&script, 2, 8, false).await;
    let alice = script.alice.lock().expect("sound").expect("built");
    let head = line(2);

    let mut client = Client::connect(address).await;
    let welcome = client.join_since(BOB, None, None).await;
    let ServerFrame::Welcome { observer: bob, .. } = welcome else {
        panic!("expected a welcome, got {welcome:?}")
    };
    assert_eq!(
        worded_to(&mut client, head).await,
        [(line(1), None), (line(2), None)],
        "recorded before anybody asked"
    );
    let say = async |words: &str| said(&script, &host, (alice, bob), words).await;
    let heard = say("sent, and not taken in").await;
    let live = worded_to(&mut client, heard).await;
    assert_eq!(live, [(heard, Some("worded 1".to_owned()))]);
    client.leave().await;
    let missed = say("said while nobody was there").await;

    // The cursor is the one from before the first line: the controller never stored what it was sent.
    for _ in 0..2 {
        let mut again = Client::connect(address).await;
        welcomed(&again.join_since(BOB, Some(head), None).await);
        assert_eq!(
            worded_to(&mut again, missed).await,
            [
                (heard, Some("worded 1".to_owned())),
                (missed, Some("worded 2".to_owned()))
            ],
            "each once, as it was worded then"
        );
        again.leave().await;
    }
    assert_eq!(asked.load(Ordering::SeqCst), 2, "no fact was worded again");
}

// ---------------------------------------------------------------------------------------------
// #760: a seat is held only for a welcomed connection (`PROTOCOL.md` §4.2, operator ruling 2026-12-07).
// ---------------------------------------------------------------------------------------------

/// P-1: a client joins `bob` — hosted by an in-server controller — and goes before its welcome can be written
/// (its history's open waits at a gate). It never held a `resume`, so its seat is released, not held: the
/// fallback drives `bob` again, and an immediate join is welcomed `took_over: hosted`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_connection_gone_before_its_welcome_releases_the_seat() {
    let decisions = Arc::new(AtomicUsize::new(0));
    let script = Arc::new(Script {
        hold_open: true,
        hosted_decisions: Some(Arc::clone(&decisions)),
        ..Script::new()
    });
    let (_host, address) = serve(&script, 10, 8, false).await;
    assert!(
        within(Duration::from_secs(5), || decisions.load(Ordering::SeqCst)
            > 0)
        .await
        .is_some(),
        "the fallback drives bob before anyone joins"
    );

    let mut gone = Client::connect(address).await;
    gone.send(
        &json!({ "t": "join", "protocol": 2, "invite": INVITE, "nickname": "t", "seat": BOB,
                       "perceived": { "since": null } }),
    )
    .await;
    assert!(
        within(Duration::from_secs(5), || script
            .opens
            .load(Ordering::SeqCst)
            == 1)
        .await
        .is_some(),
        "the join is granted and waits on the history's open"
    );
    // The seat is the joiner's: the fallback no longer decides.
    let granted = decisions.load(Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(1_500)).await;
    let held_still = decisions.load(Ordering::SeqCst);
    assert!(held_still <= granted + 1, "the fallback yielded the seat");

    // The client gives up before its welcome, then the welcome could be written.
    drop(gone);
    tokio::time::sleep(Duration::from_millis(300)).await;
    script.open_gate.open();

    assert!(
        within(Duration::from_secs(5), || decisions.load(Ordering::SeqCst)
            > held_still)
        .await
        .is_some(),
        "released, not held: the fallback drives bob again"
    );
    let mut next = Client::connect(address).await;
    let answer = next.join(BOB, json!({})).await;
    assert!(
        matches!(
            answer,
            ServerFrame::Welcome {
                took_over: mineworld_server::TookOver::Hosted,
                ..
            }
        ),
        "an immediate join takes the seat from the fallback: {answer:?}"
    );
}

/// P-2: a welcomed connection that drops without `leave` still leaves its seat held: a plain join is refused
/// `seat_occupied`, and the welcome's `resume` takes it back.
#[tokio::test]
async fn a_welcomed_connection_that_drops_still_holds_its_seat() {
    let script = Arc::new(Script::new());
    let (_host, address) = serve(&script, 10, 8, false).await;
    let mut first = Client::connect(address).await;
    let resume = welcomed(&first.join(BOB, json!({})).await);
    drop(first);
    tokio::time::sleep(Duration::from_millis(300)).await;

    let mut other = Client::connect(address).await;
    refused(&other.join(BOB, json!({})).await, RefusalCode::SeatOccupied);
    let mut again = Client::connect(address).await;
    let answer = again.join(BOB, json!({ "resume": resume })).await;
    assert!(
        matches!(
            answer,
            ServerFrame::Welcome {
                took_over: mineworld_server::TookOver::Held,
                ..
            }
        ),
        "the held seat is resumed: {answer:?}"
    );
}
