//! One client's whole conversation with the world.
//!
//! A session does four things and nothing else: it admits the connection, it seats it, it forwards
//! that observer's observations, and it carries submitted requests to the world and the answers
//! back. It holds no world state, evaluates no rule, and computes no perception.
//!
//! # The two phases, and why joining is a phase
//!
//! ```text
//! handshake   nothing streams yet; the only frame that gets anywhere is a join that passes
//!             PROTOCOL.md §4.1's checks, in order: protocol, invite, nickname, resume, seat
//! seated      observations flow, and requests are dispatched as this connection's observer
//! ```
//!
//! A connection acquires its observer exactly once, from the world's seat roster, and there is no
//! frame that changes it afterwards — a second join is refused. That is what makes `INV-13`
//! structural here: perception cannot be widened by asking, because nothing in the protocol asks
//! for perception at all. What a client can say is a seat it wants, a request it would like
//! resolved, and that it is leaving.
//!
//! # Where the invite and the nickname stop
//!
//! Both are checked here, in the connection's own task, before the world is asked for anything. The
//! world thread never receives either (`WorldHost::join` takes a seat only), so neither can reach a
//! journal, a fact or a save. The fixed delay before an `unauthorized` answer is slept here too: it
//! holds up this connection and nothing else.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{CloseFrame, Message, WebSocket, close_code};
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{FutureExt, Sink, SinkExt, StreamExt};
use tokio::time::Instant;

use crate::admin::registry::{Joined, Registered, Registry};
use crate::admission::{Admission, Credential, Nickname};
use crate::host::{Seated, Streamed, Streams, SubscriptionId, WorldHost};
use crate::protocol::{
    ClientFrame, ClosingReason, PROTOCOL_VERSION, Refusal, RefusalCode, ServerFrame, SessionId,
    delta, into_kernel_request,
};
use crate::seats::Departure;
use backfill::{Ended, STALL, Streaming};
use join::{Joining, Offered, join};

mod backfill;
mod join;

pub(crate) use backfill::Backfills;

type Outgoing = SplitSink<WebSocket, Message>;
/// Peekable, so that the check before a welcome reads what has arrived without taking a text frame from the
/// stream (#760).
type Incoming = futures_util::stream::Peekable<SplitStream<WebSocket>>;

/// What arrived on the socket.
enum Received {
    /// A text frame, which is the only kind this protocol carries.
    Text(String),
    /// A frame that is not text and not a control frame.
    NotText,
    /// The connection ended.
    Gone,
}

/// How the seated phase ended.
enum Ending {
    /// The socket closed or failed; there is nobody to tell.
    Gone,
    /// A frame could not be written: the client is gone, and what it sent before going may not have been
    /// read yet (#911).
    Unwritable,
    /// The client sent `leave`.
    Left,
    /// The world stopped streaming.
    WorldStopped,
    /// The world unbound this connection from its seat: another connection took it over or
    /// superseded it.
    Released(ClosingReason),
    /// Its backfill stalled or could not be read to the end (pr-ca13 §4, §5 (a)): the connection is
    /// released `lagged` with its seat held, and the refusal says which.
    Lagged(String),
}

/// What a session is given besides its socket: the world, who may join it, and its own identity.
pub(crate) struct Connection {
    /// The hosted world.
    pub(crate) host: WorldHost,
    /// The invite check.
    pub(crate) admission: std::sync::Arc<Admission>,
    /// Which connection this is.
    pub(crate) session: SessionId,
    /// Where a seated connection is listed for the admin surface.
    pub(crate) registry: Arc<Registry>,
}

/// Runs one connection to completion, then releases its subscription.
pub(crate) async fn run(socket: WebSocket, connection: Connection) {
    let (mut outgoing, incoming) = socket.split();
    let mut incoming = incoming.peekable();
    let Some((mut seated, nickname, credential, backfill)) =
        handshake(&mut outgoing, &mut incoming, &connection).await
    else {
        return;
    };

    let joined = Joined {
        nickname: nickname.clone(),
        seat: seated.seat().clone(),
        observer: seated.observer(),
        connected_at: unix_seconds(),
        credential,
    };
    let welcome = ServerFrame::Welcome {
        protocol: PROTOCOL_VERSION,
        seat: seated.seat().clone(),
        observer: seated.observer(),
        nickname,
        session: connection.session,
        resume: Some(seated.resume().clone()),
        hold_seconds: seated.hold_seconds(),
        took_over: seated.took_over(),
        world: seated.world().clone(),
    };
    let clock = seated.clock_at_welcome().into_frame();
    let greeting = Greeting {
        session: connection.session,
        joined,
        welcome,
        clock,
    };
    // A seat is held only for a welcomed connection (`PROTOCOL.md` §4.2, #760): a client already gone
    // before its welcome is written gives the seat back as `leave` does — no `resume` reached anybody.
    if gone_before_welcome(&mut incoming) {
        connection.host.leave(seated, Departure::Left);
        return;
    }
    let listed = match greet(&mut outgoing, &connection.registry, greeting).await {
        Greeted::Welcomed(listed) => Some(listed),
        Greeted::NotWelcomed => {
            connection.host.leave(seated, Departure::Left);
            return;
        }
        Greeted::GoneAfterWelcome => None,
    };
    let ending = if let Some(listed) = listed {
        let ending = stream(
            (&mut outgoing, &mut incoming),
            &connection.host,
            &mut seated,
            &listed,
            backfill,
        )
        .await;
        // Off the admin surface as soon as the stream ends — before the closing handshake.
        drop(listed);
        ending
    } else {
        Ending::Unwritable
    };
    // Explicit rather than left to the sweep that would reap a closed channel anyway: a client that
    // leaves or disconnects should stop counting as a connected client immediately — and the world
    // must learn how it ended, because a dropped socket's seat is held and a left one is not
    // (`PROTOCOL.md` §4.2). A released connection no longer holds a seat; there is nothing to say.
    let host = &connection.host;
    match ending {
        Ending::Gone => host.leave(seated, Departure::Dropped),
        Ending::Unwritable => {
            let departure = if left_unread(&mut incoming).await {
                Departure::Left
            } else {
                Departure::Dropped
            };
            host.leave(seated, departure);
        }
        Ending::Left => {
            host.leave(seated, Departure::Left);
            close(&mut outgoing, &mut incoming, ClosingReason::Left).await;
        }
        Ending::WorldStopped => {
            host.leave(seated, Departure::Left);
            close(&mut outgoing, &mut incoming, ClosingReason::WorldStopped).await;
        }
        Ending::Released(ClosingReason::Lagged) => {
            // `PROTOCOL.md` §5.5: the refusal says what to do (rejoin with the cursor), then closing.
            let lagged = Refusal::new(RefusalCode::Lagged).detail(
                "the perceived stream fell too far behind; rejoin with resume and your cursor",
            );
            if send(&mut outgoing, &lagged.into_frame()).await.is_ok() {
                close(&mut outgoing, &mut incoming, ClosingReason::Lagged).await;
            }
        }
        Ending::Released(reason) => close(&mut outgoing, &mut incoming, reason).await,
        Ending::Lagged(detail) => {
            host.lagged(seated);
            // Bounded: a client that stopped reading would otherwise hold this task for good.
            let _ = tokio::time::timeout(STALL, async {
                let lagged = Refusal::new(RefusalCode::Lagged).detail(detail);
                if send(&mut outgoing, &lagged.into_frame()).await.is_ok() {
                    close(&mut outgoing, &mut incoming, ClosingReason::Lagged).await;
                }
            })
            .await;
        }
    }
}

/// What a seated connection is told first, and what it is listed as.
struct Greeting {
    session: SessionId,
    joined: Joined,
    welcome: ServerFrame,
    clock: ServerFrame,
}

/// How a greeting went.
enum Greeted {
    /// The welcome and the clock were written; the session is listed.
    Welcomed(Registered),
    /// The welcome could not be written: the connection was never welcomed (#760).
    NotWelcomed,
    /// The welcome was written, and the connection went before the clock was.
    GoneAfterWelcome,
}

/// Whether the client is already gone — its close, or the end of its socket, has arrived — before its
/// welcome is written (`PROTOCOL.md` §4.2, #760). Waits for nothing: it reads only what has arrived, takes a
/// ping or pong (axum answers pings as they are read), and leaves any other frame for the stream.
fn gone_before_welcome(incoming: &mut Incoming) -> bool {
    loop {
        let control = match std::pin::Pin::new(&mut *incoming).peek().now_or_never() {
            None => return false,
            Some(None | Some(Err(_) | Ok(Message::Close(_)))) => return true,
            Some(Some(Ok(Message::Ping(_) | Message::Pong(_)))) => true,
            Some(Some(Ok(_))) => false,
        };
        if !control {
            return false;
        }
        let _ = incoming.next().now_or_never();
    }
}

/// Lists the session on the admin surface, then sends the welcome and the clock as it stood at the
/// welcome (`PROTOCOL.md` §5.9); the backfill follows in the stream (pr-ca13 §3.2). `None` if the
/// connection went while they were being sent — and the session is off the list again, because the
/// guard is dropped with it.
async fn greet<S>(outgoing: &mut S, registry: &Arc<Registry>, greeting: Greeting) -> Greeted
where
    S: Sink<Message> + Unpin,
{
    // Listed first: the welcome is the client's proof that it is seated, so from the moment it can
    // be read the admin surface must list this session (F-SD1).
    let listed = registry.register(greeting.session, greeting.joined);
    if send(outgoing, &greeting.welcome).await.is_err() {
        return Greeted::NotWelcomed;
    }
    if send(outgoing, &greeting.clock).await.is_err() {
        return Greeted::GoneAfterWelcome;
    }
    Greeted::Welcomed(listed)
}

/// Reads frames until the connection has a seat, refusing everything else.
async fn handshake(
    outgoing: &mut Outgoing,
    incoming: &mut Incoming,
    connection: &Connection,
) -> Option<(Seated, Nickname, Credential, Option<Streaming>)> {
    loop {
        let received = receive(incoming).await;
        let arrived = Instant::now();
        let refusal = match received {
            Received::Gone => return None,
            Received::NotText => not_text(),
            Received::Text(text) => match ClientFrame::decode(&text) {
                Err(refusal) => refusal,
                Ok(ClientFrame::Join {
                    protocol,
                    invite,
                    nickname,
                    seat,
                    resume,
                    take_over,
                    perceived,
                }) => {
                    let offered = Offered {
                        protocol,
                        invite,
                        nickname,
                        resume,
                        take_over,
                        perceived,
                    };
                    match join(connection, offered, seat, arrived).await {
                        Joining::Seated(seated, nickname, credential, backfill) => {
                            return Some((*seated, nickname, credential, backfill));
                        }
                        Joining::Refused(refusal) => refusal,
                        Joining::Closed(refusal, reason) => {
                            if send(outgoing, &refusal.into_frame()).await.is_ok() {
                                close(outgoing, incoming, reason).await;
                            }
                            return None;
                        }
                    }
                }
                Ok(ClientFrame::Submit { token, .. }) => Refusal::new(RefusalCode::NotJoined)
                    .about(Some(token))
                    .detail("join a seat before submitting a request"),
                Ok(ClientFrame::Leave {}) => {
                    // Nothing to release; a client that asks to go is let go.
                    close(outgoing, incoming, ClosingReason::Left).await;
                    return None;
                }
            },
        };
        send(outgoing, &refusal.into_frame()).await.ok()?;
    }
}

/// The seated phase: the backfill, then observations out; requests in throughout; until either end
/// stops.
///
/// One task, so the two directions take turns rather than running concurrently. That is a
/// deliberate limit and not a coupling: the work between turns is a `serde_json` encode and a
/// message to the world thread, and the *world* never waits for any of it — it delivers
/// observations with `try_send` and answers requests without touching a client.
///
/// While a backfill runs it is the stream's first source (pr-ca13 §3.2): its frames are sent in order,
/// and the connection's observations, live facts and clock stay queued exactly as they did when the
/// backfill was sent before the stream, so none precedes its last frame (`PROTOCOL.md` §5.8 Order). Its
/// release, a world stop and its incoming frames are still heard, and every send is bounded by
/// [`STALL`] (§4), so a client that stops reading cannot hold the backfill's read for good.
async fn stream(
    (outgoing, incoming): (&mut Outgoing, &mut Incoming),
    host: &WorldHost,
    seated: &mut Seated,
    listed: &Registered,
    mut backfill: Option<Streaming>,
) -> Ending {
    let observer = seated.observer();
    #[cfg(feature = "test-hooks")]
    let seated_world = seated.world().instance;
    let subscription = seated.subscription();
    let mut encoder = delta::Encoder::new(seated.keyframe_every());
    let Streams {
        observations,
        released,
        clock,
    } = seated.streams();

    loop {
        let backfilling = backfill.is_some();
        // `None` only from the backfill: every frame of it has been taken.
        let next = tokio::select! {
            // First, so that a connection unbound from its seat is told why rather than being
            // told the world stopped when its observation stream ends with the binding.
            biased;
            reason = &mut *released => {
                return reason.map_or(Ending::WorldStopped, Ending::Released);
            }
            observation = observations.recv(), if !backfilling => {
                // `None` means the world has stopped, or unbound this connection — which the
                // `released` branch, polled first, has said if so. The connection ends with it.
                let Some(streamed) = observation else {
                    return released.try_recv().map_or(Ending::WorldStopped, Ending::Released);
                };
                Some(match streamed {
                    Streamed::Facts { through, events } => ServerFrame::Perceived {
                        through,
                        events: events.iter().map(|event| (**event).clone()).collect(),
                    },
                    // Whole at keyframes, a delta otherwise; entities in id order (§§5.2, 5.3).
                    Streamed::Observation(perceived) => encoder.frame(
                        listed.next_seq(),
                        perceived.revision,
                        perceived.acted_through,
                        perceived.observation,
                    ),
                })
            }
            changed = clock.changed(), if !backfilling => {
                // The world thread holds the sender for as long as it runs.
                if changed.is_err() {
                    return released.try_recv().map_or(Ending::WorldStopped, Ending::Released);
                }
                Some(clock.borrow_and_update().into_frame())
            }
            received = receive(incoming) => Some(match received {
                Received::Gone => return Ending::Gone,
                Received::NotText => not_text().into_frame(),
                Received::Text(text) => match ClientFrame::decode(&text) {
                    Err(refusal) => refusal.into_frame(),
                    Ok(ClientFrame::Join { .. }) => Refusal::new(RefusalCode::AlreadyJoined)
                        .detail("a connection holds one seat for its whole life")
                        .into_frame(),
                    Ok(ClientFrame::Submit { token, request }) => {
                        submit(host, (subscription, observer), token, &request).await
                    }
                    Ok(ClientFrame::Leave {}) => return Ending::Left,
                },
            }),
            // After the client's frames, so that a long backfill does not keep a `leave` waiting.
            frame = next_of(&mut backfill), if backfilling => frame,
        };
        let Some(frame) = next else {
            match backfilled(backfill.take()).await {
                Some(ending) => return ending,
                None => continue,
            }
        };
        if backfill.is_some() {
            #[cfg(feature = "test-hooks")]
            let began = std::time::Instant::now();
            if let Err(ending) = send_bounded(outgoing, &frame, released).await {
                // `lagged` comes out of a backfill send only when it stalled (pr-ca13 §4).
                #[cfg(feature = "test-hooks")]
                if matches!(ending, Ending::Lagged(_)) {
                    crate::test_hooks::stalled(seated_world, began);
                }
                return ending;
            }
        } else if send(outgoing, &frame).await.is_err() {
            return Ending::Unwritable;
        }
    }
}

/// Once a backfill's frames have all been taken: `None` to go on with the live stream, or how the
/// connection ends — `world_stopped` for a reader stopped by the server's stop, `lagged` for a history
/// that could not be read to the end (pr-ca13 §5 (a)).
async fn backfilled(streaming: Option<Streaming>) -> Option<Ending> {
    match streaming?.ended().await {
        Ended::Completed => None,
        Ended::Stopped => Some(Ending::WorldStopped),
        Ended::Failed(failure) => Some(Ending::Lagged(format!(
            "the history could not be read: {failure}"
        ))),
    }
}

/// The backfill's next frame, or `None` once it has none left; never completes without a backfill.
async fn next_of(backfill: &mut Option<Streaming>) -> Option<ServerFrame> {
    match backfill {
        Some(streaming) => streaming.next().await,
        None => std::future::pending().await,
    }
}

/// Sends one frame while a backfill runs (pr-ca13 §4): within [`STALL`], or the connection is released
/// `lagged`; raced against its release and a world stop, which end the stream as they would anywhere.
async fn send_bounded(
    outgoing: &mut Outgoing,
    frame: &ServerFrame,
    released: &mut tokio::sync::oneshot::Receiver<ClosingReason>,
) -> Result<(), Ending> {
    tokio::select! {
        biased;
        reason = &mut *released => Err(reason.map_or(Ending::WorldStopped, Ending::Released)),
        sent = tokio::time::timeout(STALL, send(outgoing, frame)) => match sent {
            Ok(Ok(())) => Ok(()),
            Ok(Err(ConnectionGone)) => Err(Ending::Unwritable),
            Err(_) => Err(Ending::Lagged("the backfill stalled".to_owned())),
        },
    }
}

/// Carries one submitted request to the world and turns the answer into a frame.
///
/// The client's token goes onto whichever frame comes back, answer or refusal, because pairing a
/// reply with a request is what the token is for. The `action_id` on the answer is the identity the
/// *server* allocated, which is what lets a client recognize a later fact whose `Causation` names
/// its own request.
async fn submit(
    host: &WorldHost,
    (subscription, observer): (SubscriptionId, mineworld_contracts::EntityId),
    token: crate::protocol::CorrelationToken,
    request: &mineworld_contracts::ActionRequest<crate::protocol::WirePayload>,
) -> ServerFrame {
    let kernel_request = match into_kernel_request(request) {
        Ok(request) => request,
        Err(error) => {
            return Refusal::new(RefusalCode::MalformedFrame)
                .about(Some(token))
                .detailed(error)
                .into_frame();
        }
    };
    match host
        .submit_on(Some(subscription), observer, kernel_request)
        .await
    {
        Ok(submitted) => ServerFrame::Result {
            token,
            action_id: submitted.action_id(),
            result: submitted.result().clone(),
            wording: submitted.wording().cloned(),
        },
        Err(refusal) => refusal.about(Some(token)).into_frame(),
    }
}

/// Reads the next frame that means anything, letting axum answer the control frames.
async fn receive(incoming: &mut Incoming) -> Received {
    loop {
        return match incoming.next().await {
            None | Some(Err(_)) | Some(Ok(Message::Close(_))) => Received::Gone,
            Some(Ok(Message::Text(text))) => Received::Text(text.to_string()),
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
            Some(Ok(Message::Binary(_))) => Received::NotText,
        };
    }
}

/// Whether a client that can no longer be written to had sent `leave` (`PROTOCOL.md` §4.2, #911): reads what it
/// sent before it went, to the end of its stream. That end is normally already there; [`CLOSE_GRACE`] bounds
/// the wait for a socket that never reports it. Any other frame is passed over, as nobody can be answered.
async fn left_unread(incoming: &mut Incoming) -> bool {
    tokio::time::timeout(CLOSE_GRACE, async {
        loop {
            match receive(incoming).await {
                Received::Gone => return false,
                Received::Text(text)
                    if matches!(ClientFrame::decode(&text), Ok(ClientFrame::Leave {})) =>
                {
                    return true;
                }
                Received::Text(_) | Received::NotText => {}
            }
        }
    })
    .await
    .unwrap_or(false)
}

fn not_text() -> Refusal {
    Refusal::new(RefusalCode::MalformedFrame)
        .detail("this protocol carries JSON text frames; a binary frame is not one")
}

/// How long the server waits for a client to answer its close before dropping the connection, and for the end
/// of the stream of one it can no longer write to.
const CLOSE_GRACE: Duration = Duration::from_secs(2);

/// Says why, then closes the connection (`PROTOCOL.md` §5.6).
///
/// The client is given the chance to close first: after `closing`, whatever it still sends is read
/// and ignored until it closes the connection itself or [`CLOSE_GRACE`] passes, and only then does
/// the server send its own close frame. Closing at once instead loses the frames just sent to a
/// client whose WebSocket discards what it has not yet read when a close arrives in the same read —
/// measured with Godot's `WebSocketPeer`, which reported a bare closed connection and never the
/// refusal and `closing` before it. A client that is already gone simply does not hear it.
async fn close(outgoing: &mut Outgoing, incoming: &mut Incoming, reason: ClosingReason) {
    let said = send(
        outgoing,
        &ServerFrame::Closing {
            reason,
            detail: None,
        },
    )
    .await;
    if said.is_ok() {
        let _ = tokio::time::timeout(CLOSE_GRACE, async {
            while !matches!(receive(incoming).await, Received::Gone) {}
        })
        .await;
        let goodbye = CloseFrame {
            code: close_code::NORMAL,
            reason: "".into(),
        };
        let _ = outgoing.send(Message::Close(Some(goodbye))).await;
    }
    let _ = outgoing.close().await;
}

/// Sends one frame, or reports that the connection is gone.
///
/// A frame that cannot be serialized is a defect in the server rather than in the client, so it is
/// reported and the connection continues: the alternative is a silent disconnect whose cause is
/// invisible at both ends.
async fn send<S>(outgoing: &mut S, frame: &ServerFrame) -> Result<(), ConnectionGone>
where
    S: Sink<Message> + Unpin,
{
    let text = match serde_json::to_string(frame) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("[session] a server frame would not serialize: {error}");
            return Ok(());
        }
    };
    outgoing
        .send(Message::Text(text.into()))
        .await
        .map_err(|_| ConnectionGone)
}

/// Wall-clock Unix seconds, for `connected_at` on the admin surface — host state, never a
/// `WorldTime`.
fn unix_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// The connection ended while the server was writing to it.
struct ConnectionGone;

#[cfg(test)]
mod tests;
