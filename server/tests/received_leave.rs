//! A `leave` the server has received counts, even when the server learns first, from a failed send, that the
//! client is gone (#911; `PROTOCOL.md` §4.2: a connection that sends `leave` gives its seat back at once).
//!
//! The race is between two sockets, so it is not raced here: [`Wire`] is the server's end of a real connection and
//! makes the order certain. What the client sent has arrived and is not yet read when a write fails.
//!
//! ```text
//! leave                          free at once
//! a frame, then leave            free at once; the frame is not carried out
//! a frame, no leave              held, as any dropped connection
//! join and leave in one go       welcomed, then the clock cannot be written: free at once
//! ```

mod support;

use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use axum::serve::Listener;
use futures_util::{SinkExt, StreamExt};
use mineworld_server::{RefusalCode, ServerFrame, TookOver, WorldHost, app};
use serde_json::{Value, json};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use support::{ALICE, brisk, build, join_frame};

type Client = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// How long a test waits for something that should take milliseconds: far less than the 30 s hold.
const PATIENCE: Duration = Duration::from_secs(5);

/// When the first connection's writes begin to fail.
#[derive(Clone)]
enum Fails {
    /// Once this many bytes have arrived since it was set; until then they are kept from the server. 0: never.
    WhenArrived(Arc<AtomicUsize>),
    /// After the write that carries the `welcome`.
    AfterWelcome,
}

/// The server's end of a connection whose writes fail when the test says.
struct Wire {
    socket: TcpStream,
    fails: Option<Fails>,
    /// What arrived while it was kept from the server.
    arrived: Vec<u8>,
    failed: bool,
    reader: Option<Waker>,
}

impl Wire {
    fn awaited(&self) -> usize {
        match &self.fails {
            Some(Fails::WhenArrived(bytes)) => bytes.load(Ordering::SeqCst),
            _ => 0,
        }
    }
}

impl AsyncRead for Wire {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        into: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.failed {
            // What had arrived, then the end of the stream.
            let taken = self.arrived.len().min(into.remaining());
            into.put_slice(&self.arrived[..taken]);
            self.arrived.drain(..taken);
            return Poll::Ready(Ok(()));
        }
        let awaited = self.awaited();
        if awaited == 0 {
            return Pin::new(&mut self.socket).poll_read(cx, into);
        }
        self.reader = Some(cx.waker().clone());
        while self.arrived.len() < awaited {
            let mut bytes = [0; 1_024];
            let mut chunk = ReadBuf::new(&mut bytes);
            std::task::ready!(Pin::new(&mut self.socket).poll_read(cx, &mut chunk))?;
            assert!(!chunk.filled().is_empty(), "the client stays connected");
            self.arrived.extend_from_slice(chunk.filled());
        }
        Poll::Pending
    }
}

impl AsyncWrite for Wire {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        let awaited = self.awaited();
        if self.failed || (awaited > 0 && self.arrived.len() >= awaited) {
            self.failed = true;
            if let Some(reader) = self.reader.take() {
                reader.wake();
            }
            return Poll::Ready(Err(io::ErrorKind::BrokenPipe.into()));
        }
        let written = std::task::ready!(Pin::new(&mut self.socket).poll_write(cx, bytes))?;
        if matches!(self.fails, Some(Fails::AfterWelcome)) {
            let welcome = br#""t":"welcome""#;
            self.failed = bytes.windows(welcome.len()).any(|part| part == welcome);
        }
        Poll::Ready(Ok(written))
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.socket).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.socket).poll_shutdown(cx)
    }
}

/// Accepts [`Wire`]s, the first of which fails.
struct Wires {
    listener: TcpListener,
    first: Option<Fails>,
}

impl Listener for Wires {
    type Io = Wire;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Wire, SocketAddr) {
        let (socket, from) = self.listener.accept().await.expect("a connection");
        let wire = Wire {
            socket,
            fails: self.first.take(),
            arrived: Vec::new(),
            failed: false,
            reader: None,
        };
        (wire, from)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }
}

/// A world served over [`Wires`].
async fn start(first: Fails) -> (WorldHost, SocketAddr) {
    let host = WorldHost::spawn(brisk(), build)
        .await
        .expect("the world is assembled and its thread starts");
    let (listener, address) = app::bind("127.0.0.1:0".parse().expect("a literal address"))
        .await
        .expect("an ephemeral port");
    let wires = Wires {
        listener,
        first: Some(first),
    };
    let router = app::router(host.clone(), support::admission());
    tokio::spawn(async move {
        let _ = axum::serve(wires, router).await;
    });
    (host, address)
}

async fn connect(address: SocketAddr) -> Client {
    let (socket, _) = tokio_tungstenite::connect_async(format!("ws://{address}/ws"))
        .await
        .expect("the server upgrades the connection");
    socket
}

fn text(frame: &Value) -> Message {
    Message::Text(frame.to_string().into())
}

/// A client's text frame on the wire: a 2-byte header, a 4-byte mask and the text (RFC 6455 §5.2).
fn bytes_of(frame: &Value) -> usize {
    let length = frame.to_string().len();
    assert!(length < 126, "a short frame");
    2 + 4 + length
}

/// The answer to a join: a welcome's `took_over`, or the refusal's code.
async fn answer(client: &mut Client) -> Result<TookOver, RefusalCode> {
    loop {
        let next = tokio::time::timeout(PATIENCE, client.next()).await;
        let next = next.expect("an answer in time").expect("still connected");
        let Message::Text(text) = next.expect("a frame") else {
            continue;
        };
        match serde_json::from_str(&text).expect("a server frame") {
            ServerFrame::Welcome { took_over, .. } => return Ok(took_over),
            ServerFrame::Refused { code, .. } => return Err(code),
            _ => {}
        }
    }
}

/// What somebody else's join to the same seat is answered once the server has let the first connection go.
async fn next_join(host: &WorldHost, address: SocketAddr) -> Result<TookOver, RefusalCode> {
    tokio::time::timeout(PATIENCE, async {
        while host.status().await.expect("the world runs").clients > 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the server lets the connection go");
    let mut other = connect(address).await;
    let join = join_frame(ALICE, "other");
    other.send(text(&join)).await.expect("sent");
    answer(&mut other).await
}

/// A seated client whose `frames` have all arrived, unread, when the server's next write fails; then the next join.
async fn after_unread(frames: &[Value]) -> Result<TookOver, RefusalCode> {
    let awaited = Arc::new(AtomicUsize::new(0));
    let (host, address) = start(Fails::WhenArrived(Arc::clone(&awaited))).await;
    let mut client = connect(address).await;
    let join = join_frame(ALICE, "first");
    client.send(text(&join)).await.expect("sent");
    assert_eq!(answer(&mut client).await, Ok(TookOver::None));
    awaited.store(frames.iter().map(bytes_of).sum(), Ordering::SeqCst);
    for frame in frames {
        client.send(text(frame)).await.expect("sent");
    }
    next_join(&host, address).await
}

fn leave() -> Value {
    json!({ "t": "leave" })
}

/// A frame a seated client may send that asks for nothing: it is answered `already_joined`.
fn another() -> Value {
    json!({ "t": "join", "protocol": 2, "invite": "x", "nickname": "x", "seat": "x" })
}

#[tokio::test]
async fn a_leave_already_received_frees_the_seat_though_a_send_fails_first() {
    assert_eq!(after_unread(&[leave()]).await, Ok(TookOver::None));
}

#[tokio::test]
async fn a_leave_behind_another_unread_frame_counts_too() {
    assert_eq!(
        after_unread(&[another(), leave()]).await,
        Ok(TookOver::None)
    );
}

#[tokio::test]
async fn a_client_that_did_not_say_leave_keeps_its_hold() {
    assert_eq!(
        after_unread(&[another()]).await,
        Err(RefusalCode::SeatOccupied)
    );
}

#[tokio::test]
async fn a_leave_sent_with_the_join_counts_when_the_clock_cannot_be_written() {
    let (host, address) = start(Fails::AfterWelcome).await;
    let mut client = connect(address).await;
    let join = join_frame(ALICE, "first");
    client.feed(text(&join)).await.expect("queued");
    client.send(text(&leave())).await.expect("sent");
    assert_eq!(answer(&mut client).await, Ok(TookOver::None));
    assert_eq!(next_join(&host, address).await, Ok(TookOver::None));
}
