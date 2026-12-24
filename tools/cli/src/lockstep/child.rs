//! The cognition process `run --cognition` supervises: spawned with piped stdin and stdout, greeted with
//! `hello` and a bounded wall wait for `ready`, ended with `bye` and reaped — or, on any stop or panic, killed and
//! reaped (`pr-ma-3-world-day-budgets.md` §5 C-b2).
//!
//! ```text
//! spawn     CMD ARGS…, stdin and stdout piped, stderr passed through
//! hello     → ready within HELLO_PATIENCE (wall), else stop, naming the wait
//! turns     every line read is a frame of this turn (`frames::Awaiting`), else stop, naming it
//! bye       → the child exits 0 within BYE_PATIENCE, else it is killed; reaped either way
//! drop      a child still running is killed and reaped (`Child::kill`: SIGKILL, TerminateProcess on Windows)
//! ```
//!
//! The command is the operator's, exactly (`--cognition -- CMD ARGS…`): `run` never discovers an interpreter
//! (Q-MA3b-7). Only the `hello` wait is bounded: a step waits for the model as long as the model takes, because
//! world time does not move while it does (§4.3), and a model that fails is the child's to retry and then report
//! as `fatal` (§4.4 rule 3). No POSIX signal is used, so the same code supervises on Windows.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use mineworld_contracts::{EntityKey, EventId};

use super::frames::{Awaiting, ChildFrame, HostFrame};

/// How long the cognition process may take to open its memory home and answer `hello` (wall), unless
/// [`HELLO_PATIENCE_VARIABLE`] says otherwise.
pub const HELLO_PATIENCE: Duration = Duration::from_secs(120);

/// The environment variable that sets the `hello` wait in whole seconds, for an operator whose cognition process
/// starts slowly (a model server warming up) — and for the test that a hang is named without waiting two minutes.
pub const HELLO_PATIENCE_VARIABLE: &str = "MINEWORLD_COGNITION_HELLO_S";

/// The `hello` wait in effect.
pub fn hello_patience() -> Duration {
    std::env::var(HELLO_PATIENCE_VARIABLE)
        .ok()
        .and_then(|seconds| seconds.parse().ok())
        .map_or(HELLO_PATIENCE, Duration::from_secs)
}

/// How long the cognition process may take to close its cassette and exit after `bye` (wall).
pub const BYE_PATIENCE: Duration = Duration::from_secs(60);

/// How long to wait for the exit status of a process whose output just ended (wall).
const EXIT_PATIENCE: Duration = Duration::from_secs(5);

/// One line of the child's standard output, as the reader thread hands it over.
type Line = std::io::Result<String>;

/// A running cognition process and the turn of its exchange.
pub struct Cognition {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<Line>,
    awaiting: Awaiting,
    named: String,
    reaped: bool,
}

impl Cognition {
    /// Starts `command` (the program and its arguments).
    ///
    /// # Errors
    ///
    /// An empty command, or one the operating system cannot start, by name.
    pub fn spawn(command: &[String]) -> Result<Self, String> {
        let (program, arguments) = command
            .split_first()
            .ok_or_else(|| "[mineworld] --cognition names no command after `--`".to_owned())?;
        let named = command.join(" ");
        let mut child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|error| {
                format!("[mineworld] the cognition process `{named}` did not start: {error}")
            })?;
        let stdin = child.stdin.take();
        let stdout = child.stdout.take().expect("stdout is piped");
        let (sender, lines) = mpsc::channel();
        // A thread per child, so the hello wait can be bounded on every platform; it ends with the pipe.
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let failed = line.is_err();
                if sender.send(line).is_err() || failed {
                    return;
                }
            }
        });
        Ok(Self {
            child,
            stdin,
            lines,
            awaiting: Awaiting::Ready,
            named,
            reaped: false,
        })
    }

    /// Sends `hello` and waits at most `patience` for `ready`: the memory home's cursor per seat.
    ///
    /// # Errors
    ///
    /// The child ended, wrote something that is not `ready`, answered with another version, reported `fatal`, or
    /// did not answer in time — each by name.
    pub fn hello(
        &mut self,
        hello: &HostFrame,
        patience: Duration,
    ) -> Result<BTreeMap<EntityKey, Option<EventId>>, String> {
        self.awaiting = Awaiting::Ready;
        self.send(hello)?;
        match self.receive_within(Some(patience))? {
            ChildFrame::Ready { cursors, .. } => Ok(cursors),
            other => unreachable!("the turn admits only ready or fatal, not {other:?}"),
        }
    }

    /// Sends a `step` or an `answer` of `seat`, after which the child's turn is a `submit` or `done` of that seat.
    ///
    /// # Errors
    ///
    /// The child can no longer be written to: it ended.
    pub fn send_turn(&mut self, seat: &EntityKey, frame: &HostFrame) -> Result<(), String> {
        let submits = match &self.awaiting {
            Awaiting::Turn {
                seat: same,
                submits,
            } if same == seat => *submits,
            _ => 0,
        };
        let submits = if matches!(frame, HostFrame::Step { .. }) {
            0
        } else {
            submits
        };
        self.awaiting = Awaiting::Turn {
            seat: seat.clone(),
            submits,
        };
        self.send(frame)
    }

    /// The child's next frame of this turn, waiting as long as it takes (a consult takes the model's time).
    ///
    /// # Errors
    ///
    /// As [`Cognition::hello`], without the wait.
    pub fn receive(&mut self) -> Result<ChildFrame, String> {
        self.receive_within(None)
    }

    /// Sends `bye` and waits at most `patience` for the child to exit; kills it after that. Reaped either way.
    ///
    /// # Errors
    ///
    /// The child exited with a failure status, or had to be killed.
    pub fn bye(mut self, patience: Duration) -> Result<(), String> {
        // A child that already ended cannot be told; its status says how it ended.
        let told = self.send(&HostFrame::Bye {});
        self.stdin = None;
        let status = self.wait_for_exit(patience);
        told?;
        match status {
            Some(status) if status.success() => Ok(()),
            Some(status) => Err(format!(
                "[mineworld] the cognition process `{}` ended with {status} after `bye`",
                self.named
            )),
            None => Err(format!(
                "[mineworld] the cognition process `{}` did not exit within {} s of `bye`; it was killed",
                self.named,
                patience.as_secs()
            )),
        }
    }

    fn send(&mut self, frame: &HostFrame) -> Result<(), String> {
        let line = frame.encode();
        let written = match self.stdin.as_mut() {
            None => Err(std::io::Error::other("its standard input is closed")),
            Some(stdin) => stdin
                .write_all(line.as_bytes())
                .and_then(|()| stdin.write_all(b"\n"))
                .and_then(|()| stdin.flush()),
        };
        written.map_err(|error| self.ended(&format!("could not be written to ({error})")))
    }

    fn receive_within(&mut self, patience: Option<Duration>) -> Result<ChildFrame, String> {
        let line = match patience {
            None => self
                .lines
                .recv()
                .map_err(|_| RecvTimeoutError::Disconnected),
            Some(patience) => self.lines.recv_timeout(patience),
        };
        let line = match line {
            Ok(Ok(line)) => line,
            Ok(Err(error)) => {
                return Err(self.ended(&format!("could not be read from ({error})")));
            }
            Err(RecvTimeoutError::Disconnected) => {
                return Err(self.ended(&format!("ended while {} was awaited", self.awaiting)));
            }
            Err(RecvTimeoutError::Timeout) => {
                return Err(format!(
                    "[mineworld] the cognition process `{}` did not answer `hello` within {} s",
                    self.named,
                    patience.map_or(0, |patience| patience.as_secs()),
                ));
            }
        };
        let frame = ChildFrame::decode(&line).map_err(|error| self.refused(&error.to_string()))?;
        self.awaiting
            .accept(&frame)
            .map_err(|error| self.refused(&error.to_string()))?;
        if let ChildFrame::Fatal { seat, reason } = frame {
            let seat = seat.map_or_else(String::new, |seat| format!(" (seat {seat})"));
            return Err(format!(
                "[mineworld] the cognition process stopped the run{seat}: {reason}"
            ));
        }
        Ok(frame)
    }

    fn refused(&self, why: &str) -> String {
        format!(
            "[mineworld] the cognition process `{}` broke the lockstep exchange: {why}",
            self.named
        )
    }

    /// Names a child whose pipe failed or closed, with its exit status when it has one.
    fn ended(&mut self, how: &str) -> String {
        self.stdin = None;
        let status = self.wait_for_exit(EXIT_PATIENCE).map_or_else(
            || "still running; killed".to_owned(),
            |status| status.to_string(),
        );
        format!(
            "[mineworld] the cognition process `{}` {how}: {status}",
            self.named
        )
    }

    /// The exit status within `patience`, or `None` after killing it. Reaps either way.
    fn wait_for_exit(&mut self, patience: Duration) -> Option<ExitStatus> {
        let deadline = Instant::now() + patience;
        loop {
            match self.child.try_wait() {
                Ok(Some(status)) => {
                    self.reaped = true;
                    return Some(status);
                }
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                _ => {
                    self.kill();
                    return None;
                }
            }
        }
    }

    fn kill(&mut self) {
        if !self.reaped {
            let _ = self.child.kill();
            let _ = self.child.wait();
            self.reaped = true;
        }
    }
}

impl Drop for Cognition {
    /// A run that stops for any reason — an error, a panic — leaves no cognition process behind.
    fn drop(&mut self) {
        self.stdin = None;
        self.kill();
    }
}
