//! Running the real 2D client (`clients/2d`) from a test: the Godot process, what it printed, a world
//! that can be killed and started again on the same port, and a revision-1 stub server that lies.
//!
//! The client prints one fact per line (`clients/2d/scripts/harness/drive.gd`): `REQUEST`, `RESULT`,
//! `PLACE`, `STATE`, `EVIDENCE`, `SHOWN`, `[PASS]`/`[FAIL]` and `drive complete`. A test reads those
//! and checks them against an oracle of its own — the save's fact log, another client's observation,
//! or what the stub knows it said.

#![allow(dead_code)]

use std::io::{BufRead, BufReader};
use std::net::SocketAddr;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, Once};
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;

use crate::support::{INVITE, body, get};

pub mod worlds;

/// The client's Godot project.
pub const PROJECT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../clients/2d");
/// The world the client is demonstrated in.
pub const MARKET_TOWN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");
/// How long one scripted client run may take before the test calls it hung.
pub const RUN_LIMIT: Duration = Duration::from_secs(150);

/// The Godot binary, from `GODOT` or `PATH`. These tests are `#[ignore]`d and run only with
/// `--ignored`; without Godot they fail loudly rather than pass (a test not run is not a pass).
pub fn godot() -> String {
    let binary = std::env::var("GODOT").unwrap_or_else(|_| "godot".to_owned());
    let found = Command::new(&binary)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    assert!(
        found,
        "Godot 4.7 is needed on PATH (or GODOT=…) to run the 2D client"
    );
    binary
}

/// Prints one line a client printed, as it happens (ARC-291). libtest captures `eprintln!`, also in
/// the threads a test spawns, and drops it when the test passes, so a slow run and a hung one looked
/// the same; a write to the stderr handle itself is not captured.
pub fn echo(tag: &str, line: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr().lock(), "[{tag}] {line}");
}

/// Judges the `SKIP` lines of a check's output `out`: a case the check could not measure. A passing test's output is
/// not shown, so in CI a skip fails the test, or a check that measured nothing would read as green (#720); elsewhere it
/// is printed, with the command that fetches the cast's bodies. Every test that runs a check which prints `SKIP` calls
/// this (`scripts/test_ci_execution.py`).
pub fn no_skip(script: &str, out: &str) {
    judge_skips(script, out, std::env::var_os("CI").is_some());
}

/// [`no_skip`], told whether this is CI.
pub fn judge_skips(script: &str, out: &str, ci: bool) {
    let skipped: Vec<&str> = out
        .lines()
        .filter(|l| l.trim_start().starts_with("SKIP"))
        .collect();
    if skipped.is_empty() {
        return;
    }
    for line in &skipped {
        echo(script, line);
    }
    echo(
        script,
        "for the cast's bodies: git lfs pull --include \"clients/3d-spike/assets/characters/cast/**\"",
    );
    assert!(
        !ci,
        "{script} skipped a case, so this CI job measured less than it says; it needs \
         `.github/actions/cast-lfs` before its Godot step: {skipped:?}"
    );
}

/// The flags every harness launch of the 3D slice passes (ARC-291): trilinear filtering instead of
/// anisotropic (the hosted macOS GPU cannot bind the anisotropic repeat samplers), and the low render
/// cost (half render scale, GI none, no shadows, SSAO or glow) a software rasteriser can draw in time.
pub const SLICE_3D_CI: [&str; 2] = ["--aniso=off", "--render-cost=low"];

/// Builds the project's class cache once per test binary (`ADOPTION.md` §1).
pub fn imported() -> String {
    static IMPORT: Once = Once::new();
    let binary = godot();
    IMPORT.call_once(|| {
        let status = Command::new(&binary)
            .args(["--headless", "--path", PROJECT, "--import"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("godot runs");
        assert!(status.success(), "the 2D project imports");
        // A script that does not parse leaves Godot running an empty scene until the run limit;
        // parse the composition root (and through its preloads, every script) first, and say why.
        let parsed = Command::new(&binary)
            .args([
                "--headless",
                "--path",
                PROJECT,
                "--check-only",
                "--script",
                "res://scripts/app.gd",
            ])
            .output()
            .expect("godot runs");
        let said = String::from_utf8_lossy(&parsed.stderr).into_owned()
            + &String::from_utf8_lossy(&parsed.stdout);
        assert!(
            !said.contains("SCRIPT ERROR"),
            "the client's scripts do not parse:\n{said}"
        );
    });
    binary
}

/// One run of the scripted client.
pub struct Drive {
    child: Child,
    lines: Arc<Mutex<Vec<String>>>,
}

impl Drive {
    /// `godot --headless --path clients/2d -- --server=… --seat=… <arguments>`.
    pub fn start(server: SocketAddr, seat: &str, arguments: &[&str]) -> Self {
        Self::start_with(server, seat, arguments, &["--headless"])
    }

    /// The same with other engine arguments before the project's: `&[]` for a real window (S20
    /// AC-SET-11, where the display settings are the property under test).
    pub fn start_with(server: SocketAddr, seat: &str, arguments: &[&str], engine: &[&str]) -> Self {
        Self::launch(server, Some(seat), arguments, engine, &[])
    }

    /// [`Drive::start`] with environment variables for the client process only — the admin token a
    /// launcher hands its client (`clients/shared/HOST.md` §6), never this test process's own environment.
    pub fn start_env(
        server: SocketAddr,
        seat: &str,
        arguments: &[&str],
        environment: &[(&str, &str)],
    ) -> Self {
        Self::launch(server, Some(seat), arguments, &["--headless"], environment)
    }

    /// The client started with no `--seat`, so it shows its join screen (PR 13e, `ARC-344`); a
    /// `--drive=join` scenario operates the screen.
    pub fn start_seatless(server: SocketAddr, arguments: &[&str]) -> Self {
        Self::launch(server, None, arguments, &["--headless"], &[])
    }

    fn launch(
        server: SocketAddr,
        seat: Option<&str>,
        arguments: &[&str],
        engine: &[&str],
        environment: &[(&str, &str)],
    ) -> Self {
        let binary = imported();
        // The world the client presents, for its far field (RL-e0 SD-FF-7): Market Town (or a copy
        // of it, or the stub standing in for it) unless the caller names another.
        let world_key = if arguments.iter().any(|a| a.starts_with("--world-key=")) {
            None
        } else {
            Some("--world-key=market-town")
        };
        let mut child = Command::new(binary)
            .args(engine)
            .args(["--path", PROJECT, "--"])
            .arg(format!("--server={server}"))
            .args(seat.map(|seat| format!("--seat={seat}")))
            .arg(format!("--invite={INVITE}"))
            .arg("--nickname=client-2d-test")
            .args(world_key)
            .args(arguments)
            .envs(environment.iter().copied())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("godot runs");
        let stdout = child.stdout.take().expect("piped");
        let lines = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&lines);
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                eprintln!("[2d] {line}");
                sink.lock().expect("lines").push(line);
            }
        });
        Self { child, lines }
    }

    /// Everything printed so far.
    pub fn lines(&self) -> Vec<String> {
        self.lines.lock().expect("lines").clone()
    }

    /// Waits until what was printed satisfies `ready`.
    pub async fn until(&self, what: &str, ready: impl Fn(&[String]) -> bool) {
        let deadline = Instant::now() + RUN_LIMIT;
        while Instant::now() < deadline {
            if ready(&self.lines()) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!(
            "the client never printed {what}; it printed:\n{}",
            self.lines().join("\n")
        );
    }

    /// Waits for the run to end by itself, and returns how and what it printed.
    pub async fn finish(mut self) -> (ExitStatus, Vec<String>) {
        let deadline = Instant::now() + RUN_LIMIT;
        loop {
            if let Some(status) = self.child.try_wait().expect("the process can be waited on") {
                // Let the reader drain the pipe.
                tokio::time::sleep(Duration::from_millis(200)).await;
                return (status, self.lines());
            }
            if Instant::now() > deadline {
                let _ = self.child.kill();
                panic!("the client hung; it printed:\n{}", self.lines().join("\n"));
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// Waits for the run to end by itself, within `limit`, and returns how and what it printed; a client that
    /// prints nothing new for `stall` (a window the OS stopped drawing: covered, minimised or the display
    /// asleep) or outlives `limit` is killed and reported as an `INCONCLUSIVE …` reason instead, so a
    /// display stall never hangs a test or passes for a failure of the client.
    pub async fn finish_or_stall(
        mut self,
        stall: Duration,
        limit: Duration,
    ) -> Result<(ExitStatus, Vec<String>), String> {
        let deadline = Instant::now() + limit;
        let (mut seen, mut since) = (0, Instant::now());
        loop {
            if let Some(status) = self.child.try_wait().expect("the process can be waited on") {
                tokio::time::sleep(Duration::from_millis(200)).await;
                return Ok((status, self.lines()));
            }
            let printed = self.lines().len();
            if printed != seen {
                (seen, since) = (printed, Instant::now());
            }
            let why = if since.elapsed() > stall {
                Some(format!("printed nothing for {} s", stall.as_secs()))
            } else if Instant::now() > deadline {
                Some(format!("still running after {} s", limit.as_secs()))
            } else {
                None
            };
            if let Some(why) = why {
                let _ = self.child.kill();
                let _ = self.child.wait();
                return Err(format!(
                    "INCONCLUSIVE: the 2D client {why} (a display that stopped drawing stalls a \
                     windowed capture); it printed:\n{}",
                    self.lines().join("\n")
                ));
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// `SIGKILL`: no goodbye, no close frame — the client simply stops existing.
    pub fn kill(&mut self) -> ExitStatus {
        self.child.kill().expect("SIGKILL is delivered");
        self.child.wait().expect("reaped")
    }
}

impl Drop for Drive {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The JSON after `prefix` on every line that starts with it.
pub fn tagged(lines: &[String], prefix: &str) -> Vec<Value> {
    lines
        .iter()
        .filter_map(|line| line.strip_prefix(prefix))
        .map(|rest| serde_json::from_str(rest).unwrap_or_else(|e| panic!("{prefix}{rest}: {e}")))
        .collect()
}

/// Every `EVIDENCE` object that has `key`, as its value under that key.
pub fn evidence(lines: &[String], key: &str) -> Vec<Value> {
    tagged(lines, "EVIDENCE ")
        .into_iter()
        .filter_map(|value| value.get(key).cloned())
        .collect()
}

/// The place ids of the `PLACE` lines, in order.
pub fn places(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|line| line.strip_prefix("PLACE "))
        .map(|rest| rest.split(' ').next().unwrap_or("").to_owned())
        .collect()
}

/// Whether the run's own assertions all passed.
pub fn passed(lines: &[String]) -> bool {
    lines.iter().any(|line| line == "drive complete: PASS")
        && !lines.iter().any(|line| line.contains("[FAIL]"))
}

/// A hosted world that a test may kill and start again on the same address.
///
/// Started the way an operator starts one (S11-A): `--listen 127.0.0.1:0`, so the system picks a
/// port nobody holds, and the address is read from the one join line the server prints. The test's
/// invite is given (`--invite`), so that line carries no secret. Only this test's own child process is
/// ever killed.
pub struct World {
    child: Option<Child>,
    pub address: SocketAddr,
    arguments: Vec<String>,
}

/// The line a server prints when it was given its invite (`tools/cli/src/invite.rs`).
const JOIN_LINE: &str = "[mineworld] join with: ";

impl World {
    /// `mineworld server <arguments> --listen 127.0.0.1:0` — or `--listen <address>` when a test
    /// replaces a world it has just killed on that address (AC-W4).
    pub async fn start(arguments: &[&str], address: Option<SocketAddr>) -> Self {
        let mut world = Self {
            child: None,
            address: address.unwrap_or_else(|| "127.0.0.1:0".parse().expect("an address")),
            arguments: arguments.iter().map(|a| (*a).to_owned()).collect(),
        };
        world.launch().await;
        world
    }

    /// Starts the process again, with the same arguments, on the address it was bound to.
    pub async fn restart(&mut self) {
        assert_ne!(self.address.port(), 0, "a world restarts where it was");
        self.launch().await;
    }

    async fn launch(&mut self) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_mineworld"))
            .args(&self.arguments)
            .args(["--listen", &self.address.to_string(), "--invite", INVITE])
            .env_remove("MINEWORLD_INVITE")
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("the mineworld binary runs");
        let stdout = child.stdout.take().expect("piped");
        self.child = Some(child);
        let (sender, joined) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            // Read every line, so the server never blocks on a full pipe; pass on the join line.
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if let Some(rest) = line.strip_prefix(JOIN_LINE) {
                    let _ = sender.send(rest.split(' ').next().unwrap_or("").to_owned());
                }
            }
        });
        let deadline = Instant::now() + Duration::from_secs(30);
        let printed = loop {
            if let Ok(address) = joined.try_recv() {
                break address;
            }
            let child = self.child.as_mut().expect("running");
            if let Some(status) = child.try_wait().expect("the process can be waited on") {
                panic!("the world exited before printing its join line: {status}");
            }
            assert!(
                Instant::now() < deadline,
                "the world printed no join line in 30 s"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        };
        let printed: SocketAddr = printed
            .parse()
            .unwrap_or_else(|e| panic!("the join line's address {printed:?}: {e}"));
        if self.address.port() != 0 {
            assert_eq!(printed, self.address, "restarted where it was");
        }
        self.address = printed;
        while Instant::now() < deadline {
            if get(self.address, "/health").await.is_some() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("the world did not answer on {}", self.address);
    }

    /// `SIGKILL`, and returns how it ended.
    pub fn kill(&mut self) -> ExitStatus {
        let mut child = self.child.take().expect("running");
        child.kill().expect("SIGKILL is delivered");
        child.wait().expect("reaped")
    }

    /// What the world says it is (`GET /status`).
    pub async fn status(&self) -> Value {
        body(&get(self.address, "/status").await.expect("/status answers"))
    }
}

impl Drop for World {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// How the stub answers the client's `n`-th submitted request, and how it walks the `n`-th stride of
/// a walk (both 1-based).
///
/// The stub walks a walk itself, as movement does since `ARC-391`: once a `walk-to` is accepted, one
/// stride of at most [`STUB_SPEED_MM_S`] toward the destination every world second (every wall second
/// at the default time scale of 1), disclosed in the observer's `walking` record until the walk ends.
/// The client asks for no stride.
#[derive(Clone, Copy, Debug, Default)]
pub struct StubScript {
    /// Answer this request `rejected too_far_away` and leave the observer where they were.
    pub reject: Option<usize>,
    /// After this stride, move the observer 5 m north, with no request asking for it; the walk goes on.
    pub teleport_after: Option<usize>,
    /// After this stride, end the walk where it is (movement's `stalled`): the record is gone.
    pub stall_after: Option<usize>,
    /// Offer `move` as unavailable (`too_far_away`) in every observation.
    pub move_unavailable: bool,
    /// Place the observer after this stride as the world would resolve a stride that met something
    /// (step-11 §19: a body stopped short, or slid along a solid).
    pub resolve: Option<(usize, Resolve)>,
    /// World seconds per wall second, told in the welcome (`time_scale`, `ARC-69`); 0 means 1. A
    /// stride then comes every 1 000 / scale wall milliseconds.
    pub time_scale: u32,
    /// What to answer the `n`-th request with instead, if anything: a frame without its token.
    pub answer: Option<fn(usize) -> Option<Value>>,
}

impl StubScript {
    /// The stub's time scale, at least 1.
    pub fn scale(&self) -> u32 {
        self.time_scale.max(1)
    }

    /// One world second of wall time: how often the stub strides a walk.
    fn stride_every(&self) -> Duration {
        Duration::from_micros(1_000_000 / u64::from(self.scale()))
    }
}

/// The stub's walking speed, millimetres per world second: movement's default (`ARC-391`).
pub const STUB_SPEED_MM_S: i64 = 1_340;

/// Where an accepted stride leaves the observer, against the point it asked for.
#[derive(Clone, Copy, Debug)]
pub enum Resolve {
    /// This fraction of the way along the stride's own line (0: no progress at all).
    Along(f64),
    /// At the asked point, this many millimetres to the left of the stride's direction.
    Aside(i64),
}

impl Resolve {
    /// Where a stride from `from` asking for `to` ends.
    pub fn place(self, from: (i64, i64), to: (i64, i64)) -> (i64, i64) {
        let (dx, dy) = ((to.0 - from.0) as f64, (to.1 - from.1) as f64);
        match self {
            Self::Along(fraction) => (
                from.0 + (dx * fraction).round() as i64,
                from.1 + (dy * fraction).round() as i64,
            ),
            Self::Aside(mm) => {
                let length = dx.hypot(dy).max(1.0);
                (
                    to.0 + (-dy / length * mm as f64).round() as i64,
                    to.1 + (dx / length * mm as f64).round() as i64,
                )
            }
        }
    }
}

/// What the stub saw and said.
#[derive(Debug, Default)]
pub struct StubLog {
    /// Every `submit` frame's request, in arrival order, with when it arrived.
    pub submitted: Vec<(Instant, Value)>,
    /// When the stub teleported the observer, and to where (millimetres).
    pub teleported: Option<(Instant, (i64, i64))>,
    /// The observer's position the stub last told the client.
    pub position: (i64, i64),
    /// Where the observer's own walk goes while one is disclosed (`walk-to` accepted, not yet arrived).
    pub walking: Option<(i64, i64)>,
    /// Where each stride the stub walked left the observer, in order, with when.
    pub strides: Vec<(Instant, (i64, i64))>,
    /// How many connections the interaction stub ([`offering`]) seated.
    pub connections: usize,
    /// Every frame the client sent to [`stub`], in arrival order, exactly as received (S20 SET-a,
    /// AC-SET-5: the oracle for "settings never reach the server").
    pub frames: Vec<Value>,
    /// When the interaction stub first sent a frame of [`StubWorld::offers_from`]'s offers (PR CC-d).
    pub offers_from_sent: Option<Instant>,
}

/// A revision-1 server that seats one client in a bare room and answers by script, so a test can
/// make the world say what a real one would only say by accident (step-13 §8.2, `ARC-47`).
pub async fn stub(script: StubScript) -> (SocketAddr, Arc<Mutex<StubLog>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let address = listener.local_addr().expect("bound");
    let log = Arc::new(Mutex::new(StubLog {
        position: (3000, 2000),
        ..StubLog::default()
    }));
    let shared = Arc::clone(&log);
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("the client connects");
        let mut socket = tokio_tungstenite::accept_async(stream)
            .await
            .expect("a WebSocket");
        let mut seq = 0_u64;
        // Strides are timed on a 10 ms tick (a stride is 83 ms apart at 12×); an observation goes out
        // every tenth, 100 ms apart, as before.
        let mut tick = tokio::time::interval(Duration::from_millis(10));
        let mut ticks = 0_u64;
        let mut seated = false;
        // `acted_through` (`PROTOCOL.md` §5): the newest request of this connection dispatched.
        let mut acted: Option<usize> = None;
        // When the walk under way takes its next stride.
        let mut next_stride: Option<Instant> = None;
        loop {
            tokio::select! {
                _ = tick.tick() => {
                    ticks += 1;
                    if let Some(due) = next_stride.filter(|due| Instant::now() >= *due) {
                        let mut log = shared.lock().expect("log");
                        next_stride = stub_stride(&mut log, &script).then(|| due + script.stride_every());
                    }
                    if seated && ticks.is_multiple_of(10) {
                        seq += 1;
                        let (position, walking) = {
                            let log = shared.lock().expect("log");
                            (log.position, log.walking)
                        };
                        let frame = stub_observation(seq, position, walking, script.move_unavailable, acted);
                        if socket.send(Message::Text(frame.to_string().into())).await.is_err() {
                            return;
                        }
                    }
                }
                incoming = socket.next() => {
                    let Some(Ok(Message::Text(text))) = incoming else { return };
                    let frame: Value = serde_json::from_str(&text).expect("JSON");
                    shared.lock().expect("log").frames.push(frame.clone());
                    match frame["t"].as_str() {
                        Some("join") => {
                            // Revision 2 (`PROTOCOL.md` §§2, 5): the client must present the
                            // invite and say which revision it speaks.
                            assert_eq!(frame["protocol"], 2, "the client speaks revision 2");
                            assert_eq!(frame["invite"], INVITE, "the client presents the invite");
                            seated = true;
                            let welcome = json!({ "t": "welcome", "protocol": 2, "seat": frame["seat"], "observer": "9",
                                "nickname": frame["nickname"], "session": "1", "resume": null, "hold_seconds": 0,
                                "took_over": "none",
                                "world": { "protocol": 2, "instance": "5705b0000000000000000000000057ab", "at": 0,
                                    "entities": 2, "systems": [], "seats": [frame["seat"]], "clients": 1,
                                    "observations_dropped": 0, "faults": 0, "revision": null,
                                    "time_scale": script.scale() } });
                            let _ = socket.send(Message::Text(welcome.to_string().into())).await;
                        }
                        Some("submit") => {
                            let request = frame["request"].clone();
                            let next = shared.lock().expect("log").submitted.len() + 1;
                            if let Some(mut said) = script.answer.and_then(|answer| answer(next)) {
                                shared.lock().expect("log").submitted.push((Instant::now(), request));
                                said["token"] = frame["token"].clone();
                                let _ = socket.send(Message::Text(said.to_string().into())).await;
                                continue;
                            }
                            let (n, result) = {
                                let mut log = shared.lock().expect("log");
                                log.submitted.push((Instant::now(), request.clone()));
                                let n = log.submitted.len();
                                let accepted = json!({ "accepted": { "events": [n.to_string()] } });
                                let result = if script.reject == Some(n) {
                                    json!({ "rejected": "too_far_away" })
                                } else if request["action_type"] == "walk-to" {
                                    // movement's `walk-to` (`ARC-75`): the walk is recorded, nobody moves
                                    // yet; the world strides it a second later (`ARC-391`).
                                    let to = &request["payload"]["payload"]["to"]["place"]["local"];
                                    log.walking = Some((to["x"].as_i64().expect("x"), to["y"].as_i64().expect("y")));
                                    next_stride = Some(Instant::now() + script.stride_every());
                                    accepted
                                } else if request["action_type"] == "move" {
                                    // A `move` of the walker's own ends the walk (`walk-ended { stopped }`).
                                    let to = &request["payload"]["payload"]["to"]["local"];
                                    log.position = (to["x"].as_i64().expect("x"), to["y"].as_i64().expect("y"));
                                    log.walking = None;
                                    next_stride = None;
                                    accepted
                                } else {
                                    // Anything else — `walk-step` among them since `ARC-391` — is no action here.
                                    json!({ "rejected": "no_supported_interaction" })
                                };
                                (n, result)
                            };
                            acted = Some(n);
                            let answer = json!({ "t": "result", "token": frame["token"], "action_id": n.to_string(), "result": result });
                            let _ = socket.send(Message::Text(answer.to_string().into())).await;
                        }
                        _ => {}
                    }
                }
            }
        }
    });
    (address, log)
}

/// What the interaction stub (step-13 §15.3 AC-I4, AC-I5, AC-I12) shows and how it answers: a bare
/// room, the observer `9` and the people listed, the offers exactly as listed (raw JSON, as a server
/// writes them), and components disclosed about the observer and the place.
#[derive(Clone, Debug, Default)]
pub struct StubWorld {
    /// Everybody but the observer: id, display name, position in millimetres.
    pub people: Vec<(&'static str, &'static str, (i64, i64))>,
    /// The affordances every observation offers, in this order.
    pub offers: Vec<Value>,
    /// After this many submits, these offers replace `offers`.
    pub later_offers: Option<(usize, Vec<Value>)>,
    /// Component records disclosed about the observer, each with the last frame number it is in
    /// (`None`: every frame).
    pub own: Vec<(Value, Option<u64>)>,
    /// Component records disclosed about the place.
    pub place: Vec<Value>,
    /// Close the connection without answering this submit (1-based), then seat the reconnect.
    pub hang_up_on: Option<usize>,
    /// Answer every request of this action type `rejected too_far_away`.
    pub too_far_for: Option<&'static str>,
    /// Answer this submit (1-based) `rejected too_far_away`, whatever it asks for.
    pub too_far_at: Option<usize>,
    /// Per frame (by its `seq`): component records added to the place's, and the observation's
    /// `events` — a world that moves and unlists things on a schedule (PR 13d).
    pub frames: Option<FrameSchedule>,
    /// From this frame `seq` on, these offers replace `offers` (unless `later_offers` applies): a world whose
    /// offer changes with no request from the client (PR CC-d: talk re-offered when a line ends).
    pub offers_from: Option<(u64, Vec<Value>)>,
    /// Per frame (by its `seq`): component records disclosed about the listed people (PR CC-d: `speaking`).
    pub about_people: Option<PeopleSchedule>,
    /// Per frame (by its `seq`): the observation's `at`, world seconds (`None`: 0 in every frame).
    pub at_of: Option<fn(u64) -> i64>,
}

/// A stub frame's scheduled place components and events, by the frame's `seq`.
pub type FrameSchedule = fn(u64) -> (Vec<Value>, Vec<Value>);

/// A stub frame's component records about people, by the frame's `seq`: (person id, record).
pub type PeopleSchedule = fn(u64) -> Vec<(&'static str, Value)>;

/// The observer's id in every stub, and where it stands (millimetres).
pub const STUB_OBSERVER: &str = "9";
const STUB_AT: (i64, i64) = (3000, 2000);

/// A component record as an observation carries one.
pub fn record(entity: &str, component_type: &str, payload: Value) -> Value {
    json!({ "component_type": component_type, "entity": entity, "payload": payload, "schema_version": 1 })
}

/// A revision-2 server that seats the client (again after a hang-up) and offers what `world` lists,
/// answering every submit `accepted` except the one it hangs up on.
pub async fn offering(world: StubWorld) -> (SocketAddr, Arc<Mutex<StubLog>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let address = listener.local_addr().expect("bound");
    let log = Arc::new(Mutex::new(StubLog {
        position: STUB_AT,
        ..StubLog::default()
    }));
    let shared = Arc::clone(&log);
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let Ok(socket) = tokio_tungstenite::accept_async(stream).await else {
                continue;
            };
            shared.lock().expect("log").connections += 1;
            if !serve(socket, &world, &shared).await {
                return;
            }
        }
    });
    (address, log)
}

/// One connection of [`offering`]. `true` when the stub hung up on purpose and waits for a reconnect.
async fn serve(
    mut socket: tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>,
    world: &StubWorld,
    log: &Arc<Mutex<StubLog>>,
) -> bool {
    let mut seq = 0_u64;
    let mut seated = false;
    let mut tick = tokio::time::interval(Duration::from_millis(100));
    // `acted_through` of this connection (`PROTOCOL.md` §5): a reconnect starts again at none.
    let mut acted: Option<usize> = None;
    loop {
        tokio::select! {
            _ = tick.tick() => {
                if seated {
                    seq += 1;
                    let submits = log.lock().expect("log").submitted.len();
                    let frame = offering_observation(world, seq, submits, acted);
                    if world.offers_from.as_ref().is_some_and(|(from, _)| *from == seq) {
                        log.lock().expect("log").offers_from_sent.get_or_insert_with(Instant::now);
                    }
                    if socket.send(Message::Text(frame.to_string().into())).await.is_err() {
                        return false;
                    }
                }
            }
            incoming = socket.next() => {
                let Some(Ok(Message::Text(text))) = incoming else { return false };
                let frame: Value = serde_json::from_str(&text).expect("JSON");
                match frame["t"].as_str() {
                    Some("join") => {
                        assert_eq!(frame["protocol"], 2, "the client speaks revision 2");
                        assert_eq!(frame["invite"], INVITE, "the client presents the invite");
                        seated = true;
                        let welcome = json!({ "t": "welcome", "protocol": 2, "seat": frame["seat"],
                            "observer": STUB_OBSERVER, "nickname": frame["nickname"], "session": "1",
                            "resume": null, "hold_seconds": 0, "took_over": "none",
                            "world": { "protocol": 2, "instance": "5705b0000000000000000000000057ab", "at": 0,
                                "entities": 2 + world.people.len(), "systems": [], "seats": [frame["seat"]],
                                "clients": 1, "observations_dropped": 0, "faults": 0, "revision": null } });
                        let _ = socket.send(Message::Text(welcome.to_string().into())).await;
                    }
                    Some("submit") => {
                        let n = {
                            let mut log = log.lock().expect("log");
                            log.submitted.push((Instant::now(), frame["request"].clone()));
                            log.submitted.len()
                        };
                        if world.hang_up_on == Some(n) {
                            let _ = socket.close(None).await;
                            return true;
                        }
                        acted = Some(n);
                        let too_far = world.too_far_at == Some(n)
                            || world.too_far_for.is_some_and(|kind| frame["request"]["action_type"] == kind);
                        let result = if too_far {
                            json!({ "rejected": "too_far_away" })
                        } else {
                            json!({ "accepted": { "events": [n.to_string()] } })
                        };
                        let answer = json!({ "t": "result", "token": frame["token"], "action_id": n.to_string(),
                            "result": result });
                        let _ = socket.send(Message::Text(answer.to_string().into())).await;
                    }
                    _ => {}
                }
            }
        }
    }
}

fn offering_observation(
    world: &StubWorld,
    seq: u64,
    submits: usize,
    acted: Option<usize>,
) -> Value {
    let place = json!({ "entity": "1", "entity_type": "place" });
    let at = |(x, y): (i64, i64)| json!({ "place": place, "local": { "x": x, "y": y, "z": 0 }, "facing": null });
    let mut own = vec![record(
        STUB_OBSERVER,
        "display-name",
        json!({ "name": "Stub Person" }),
    )];
    own.extend(
        world
            .own
            .iter()
            .filter(|(_, last)| last.is_none_or(|last| seq <= last))
            .map(|(component, _)| component.clone()),
    );
    let (scheduled, events) = world
        .frames
        .map_or_else(|| (Vec::new(), Vec::new()), |at| at(seq));
    let mut place_components = world.place.clone();
    place_components.extend(scheduled);
    let mut entities = vec![
        json!({ "id": "1", "entity_type": "place", "location": null, "tags": ["room"], "components": place_components }),
        json!({ "id": STUB_OBSERVER, "entity_type": "person", "location": at(STUB_AT), "tags": [], "components": own }),
    ];
    let about = world.about_people.map_or_else(Vec::new, |of| of(seq));
    for (id, name, position) in &world.people {
        let mut components = vec![record(id, "display-name", json!({ "name": name }))];
        components.extend(
            about
                .iter()
                .filter(|(who, _)| who == id)
                .map(|(_, component)| component.clone()),
        );
        entities.push(
            json!({ "id": id, "entity_type": "person", "location": at(*position), "tags": [],
            "components": components }),
        );
    }
    let offers = match &world.later_offers {
        Some((after, later)) if submits >= *after => later,
        _ => match &world.offers_from {
            Some((from, changed)) if seq >= *from => changed,
            _ => &world.offers,
        },
    };
    let acted = acted.map(|n| n.to_string());
    let now = world.at_of.map_or(0, |of| of(seq));
    json!({ "t": "observation", "seq": seq, "revision": null, "acted_through": acted, "observation": {
        "observer": STUB_OBSERVER, "at": now, "self_location": at(STUB_AT), "entities": entities,
        "relations": [], "events": events, "affordances": offers } })
}

/// The end of one stride from `from` toward `goal`: at most [`STUB_SPEED_MM_S`] × 1 s, never past it.
fn stride_toward(from: (i64, i64), goal: (i64, i64)) -> (i64, i64) {
    let (dx, dy) = ((goal.0 - from.0) as f64, (goal.1 - from.1) as f64);
    let length = dx.hypot(dy);
    if length <= STUB_SPEED_MM_S as f64 {
        return goal;
    }
    let k = STUB_SPEED_MM_S as f64 / length;
    (
        from.0 + (dx * k).round() as i64,
        from.1 + (dy * k).round() as i64,
    )
}

/// The world's stride of the walk under way, as the script says it resolves; `true` while the walk goes
/// on (the record is gone once the walk arrives or the script stalls it).
fn stub_stride(log: &mut StubLog, script: &StubScript) -> bool {
    let Some(goal) = log.walking else {
        return false;
    };
    let n = log.strides.len() + 1;
    let from = log.position;
    let asked = stride_toward(from, goal);
    log.position = match script.resolve {
        Some((at, how)) if at == n => how.place(from, asked),
        _ => asked,
    };
    let now = Instant::now();
    log.strides.push((now, log.position));
    if script.teleport_after == Some(n) {
        log.position.1 += 5000;
        log.teleported = Some((now, log.position));
    }
    if log.position == goal || script.stall_after == Some(n) {
        log.walking = None;
    }
    log.walking.is_some()
}

fn stub_observation(
    seq: u64,
    position: (i64, i64),
    walking: Option<(i64, i64)>,
    move_unavailable: bool,
    acted: Option<usize>,
) -> Value {
    let place = json!({ "entity": "1", "entity_type": "place" });
    let here = json!({ "place": place, "local": { "x": position.0, "y": position.1, "z": 0 }, "facing": null });
    let requirement = json!({ "place": "any", "within_range": null, "requires_line_of_access": false,
        "requires_target_available": false });
    // `move` and `walk-to` are offered alike: once, against nobody, incomplete (step-11 SD-N7).
    let offers: Vec<Value> = ["move", "walk-to"]
        .iter()
        .map(|action_type| {
            if move_unavailable {
                json!({ "action_type": action_type, "target": null, "available": false,
                    "unavailable_reason": "too_far_away", "requirement": requirement })
            } else {
                json!({ "action_type": action_type, "target": null, "available": true,
                    "unavailable_reason": null, "requirement": requirement })
            }
        })
        .collect();
    let mut own = vec![
        json!({ "component_type": "display-name", "entity": "9", "payload": { "name": "Stub Person" }, "schema_version": 1 }),
    ];
    if let Some(goal) = walking {
        own.push(json!({ "component_type": "walking", "entity": "9", "schema_version": 1,
            "payload": { "destination": { "place": { "place": place, "local": { "x": goal.0, "y": goal.1, "z": 0 }, "facing": null } },
                "speed_mm_s": STUB_SPEED_MM_S } }));
    }
    let acted = acted.map(|n| n.to_string());
    json!({ "t": "observation", "seq": seq, "revision": null, "acted_through": acted, "observation": {
        "observer": "9", "at": 0, "self_location": here,
        "entities": [
            { "id": "1", "entity_type": "place", "location": null, "tags": ["room"], "components": [] },
            { "id": "9", "entity_type": "person", "location": here, "tags": [], "components": own }
        ],
        "relations": [], "events": [], "affordances": offers } })
}
