//! The lockstep frames between `mineworld run --cognition` and its cognition process: one JSON object per
//! line over the child's stdin and stdout (`pr-ma-3-world-day-budgets.md` §4.2, `ARC-383`).
//!
//! ```text
//! run → cog   hello    {version, world_instance, step, seats:[{seat, entity}], since:{seat: cursor|null}}
//! cog → run   ready    {version, cursors:{seat: cursor|null}}             the memory home's cursors
//! cog → run   fatal    {seat|null, reason}                                unrecoverable; the child then exits
//! run → cog   step     {seat, at, observation, perceived, through}
//! cog → run   submit   {seat, request}                                    0 … MAX_SUBMITS per step
//! run → cog   answer   {seat, result, perceived, through}                 the dispatched result at the same `at`
//! cog → run   done     {seat, handback: null|{cause, consult}}            finished; handback: run the fallback now
//! run → cog   bye      {}                                                 end of run; the child exits 0
//! ```
//!
//! Version 2 (MC-0, `mt-conversation.md` §8.2): a handback names its [`FallbackCause`] and the consult number of
//! the seat's decision record, so the host can journal every fallback act with why it happened.
//!
//! A host-to-controller transport, like the server's protocol module, and so not world vocabulary: the frames
//! live in this composition root, not in `contracts/`. The payloads are the existing wire encodings, unchanged —
//! the server's [`WireObservation`], a fact as [`mineworld_server::wire_fact`] writes it, a submitted
//! `ActionRequest<WirePayload>` and the world's [`ActionResult`] or a protocol [`RefusalCode`]. The Python mirror is
//! `mineworld_sdk.wire.lockstep`; `tests/lockstep_frames/` holds the golden files both sides are checked against.
//!
//! One step is in flight at a time, so the exchange strictly alternates and carries no ids. [`Awaiting`] is the
//! turn: what the host will accept next, and every other frame is refused by name.

use std::collections::BTreeMap;
use std::fmt;

use mineworld_contracts::{
    ActionId, ActionRequest, ActionResult, EntityId, EntityKey, EventId, WorldTime,
};
use mineworld_server::{RefusalCode, WireObservation, WirePayload, WorldInstanceId};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The revision of these frames. `hello` states it and `ready` must echo it.
pub const LOCKSTEP_VERSION: u32 = 2;

/// Why a consult handed its seat back (`mt-conversation.md` §8.2): the class of the consult's cause. The precise
/// cause is in the seat's decision record, found by [`Handback::consult`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FallbackCause {
    /// A cost control refused the call (a world-day or wall budget).
    Budget,
    /// The model was asked and no usable act came of it (invalid, unsupported or capped answers).
    Content,
    /// A link failed: the seat, the transport or the frame.
    Disconnected,
    /// The trigger aged out (a deadline, a stale streak).
    Stale,
}

/// A seat handed back for this instant: why, and which of its consults did (the handback id).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Handback {
    pub cause: FallbackCause,
    /// The seat's decision record's `consult` number.
    pub consult: u64,
}

/// The most `submit` frames one step may carry: one scheduled act, and two tries of each half of a decision that holds
/// words and an act (`ARC-402`). A sixth is refused and stops the run. The lockstep seat keeps the same number
/// (`cognition/lm-controller`, `controller/lockstep.py`) and refuses at start a retry setting that could need more.
pub const MAX_SUBMITS: u8 = 5;

/// One fact as the `perceived` stream carries it (`server/PROTOCOL.md` §5.8).
pub type WireFact = mineworld_contracts::PerceivedEvent<Value>;

/// A seat the cognition process is asked to drive, and the entity it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelloSeat {
    pub seat: EntityKey,
    pub entity: EntityId,
}

/// What `run` says to the cognition process.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case", deny_unknown_fields)]
pub enum HostFrame {
    /// The run's world, its step and its external seats; `since` is the save's newest fact per seat.
    Hello {
        version: u32,
        world_instance: WorldInstanceId,
        /// World seconds between two of a seat's instants (`--step`). Not a walking cadence: movement walks
        /// a walk (`ARC-391`).
        step: u32,
        seats: Vec<HelloSeat>,
        since: BTreeMap<EntityKey, Option<EventId>>,
    },
    /// One instant of one seat: what it observes at `at`, and the facts it perceived since its last `through`.
    Step {
        seat: EntityKey,
        at: WorldTime,
        observation: WireObservation,
        perceived: Vec<WireFact>,
        through: Option<EventId>,
    },
    /// What one `submit` came to, dispatched at the step's `at`, and what the seat perceived since.
    Answer {
        seat: EntityKey,
        result: Answered,
        perceived: Vec<WireFact>,
        through: Option<EventId>,
    },
    /// The run is over: the child exits 0.
    Bye {},
}

/// The world's answer to one `submit`: the server's `result` frame without its token, or its `refused` frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case", deny_unknown_fields)]
pub enum Answered {
    /// Dispatched: the identity `run` allocated, and the world's answer.
    Result {
        action_id: ActionId,
        result: ActionResult,
        /// The resolving pack's wording of a refusal, for the actor (`ARC-396`); absent otherwise.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wording: Option<mineworld_contracts::Wording>,
    },
    /// Not a request the world could take, as the server would refuse it: nothing was dispatched.
    Refused {
        code: RefusalCode,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
}

/// What the cognition process says to `run`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case", deny_unknown_fields)]
pub enum ChildFrame {
    /// The memory home is open: its cursor per seat.
    Ready {
        version: u32,
        cursors: BTreeMap<EntityKey, Option<EventId>>,
    },
    /// The process cannot go on (a model that failed past its retries, a cassette miss); it exits next.
    Fatal {
        #[serde(default)]
        seat: Option<EntityKey>,
        reason: String,
    },
    /// One request of the stepped seat.
    Submit {
        seat: EntityKey,
        request: ActionRequest<WirePayload>,
    },
    /// The stepped seat is finished with this instant; a `handback` asks `run` to consult its fallback now.
    Done {
        seat: EntityKey,
        handback: Option<Handback>,
    },
}

/// Why a line from the child is not a frame `run` takes, by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    /// Not one JSON frame of this protocol, or one whose fields do not fit.
    Malformed(String),
    /// A frame of a kind that is not this turn's.
    OutOfTurn { got: &'static str, awaiting: String },
    /// A frame naming a seat that is not the one stepped (or not one of the run's).
    UnknownSeat { got: EntityKey, awaiting: String },
    /// `ready` spoke another revision.
    Version { got: u32 },
    /// More than [`MAX_SUBMITS`] submits in one step.
    TooManySubmits { seat: EntityKey },
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed(why) => write!(f, "not a lockstep frame: {why}"),
            Self::OutOfTurn { got, awaiting } => {
                write!(f, "a `{got}` frame out of turn (awaiting {awaiting})")
            }
            Self::UnknownSeat { got, awaiting } => {
                write!(f, "a frame for seat '{got}' (awaiting {awaiting})")
            }
            Self::Version { got } => write!(
                f,
                "the cognition process speaks lockstep version {got}; this run speaks {LOCKSTEP_VERSION}"
            ),
            Self::TooManySubmits { seat } => write!(
                f,
                "seat {seat} submitted more than {MAX_SUBMITS} requests in one step"
            ),
        }
    }
}

impl ChildFrame {
    /// One line from the child, or why it is not a frame.
    pub fn decode(line: &str) -> Result<Self, FrameError> {
        serde_json::from_str(line).map_err(|error| FrameError::Malformed(error.to_string()))
    }

    const fn kind(&self) -> &'static str {
        match self {
            Self::Ready { .. } => "ready",
            Self::Fatal { .. } => "fatal",
            Self::Submit { .. } => "submit",
            Self::Done { .. } => "done",
        }
    }
}

impl HostFrame {
    /// The frame's line, without its line feed.
    pub fn encode(&self) -> String {
        serde_json::to_string(self).expect("a lockstep frame of contract types encodes")
    }
}

/// What `run` takes next. `fatal` is always in turn: it ends the run with the child's reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Awaiting {
    /// After `hello`: `ready`.
    Ready,
    /// After a `step` or an `answer` of `seat`: a `submit` (while fewer than [`MAX_SUBMITS`] were sent) or `done`.
    Turn { seat: EntityKey, submits: u8 },
}

impl fmt::Display for Awaiting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ready => write!(f, "`ready`"),
            Self::Turn { seat, .. } => write!(f, "`submit` or `done` for seat {seat}"),
        }
    }
}

impl Awaiting {
    /// Checks `frame` against the turn: its kind, its seat, its version and the submit count. A `submit` that is
    /// accepted counts toward the step's [`MAX_SUBMITS`].
    pub fn accept(&mut self, frame: &ChildFrame) -> Result<(), FrameError> {
        let awaiting = self.to_string();
        match (&mut *self, frame) {
            (_, ChildFrame::Fatal { .. }) => Ok(()),
            (Self::Ready, ChildFrame::Ready { version, .. }) => {
                if *version == LOCKSTEP_VERSION {
                    Ok(())
                } else {
                    Err(FrameError::Version { got: *version })
                }
            }
            (
                Self::Turn { seat, submits },
                ChildFrame::Submit { seat: got, .. } | ChildFrame::Done { seat: got, .. },
            ) => {
                if got != seat {
                    return Err(FrameError::UnknownSeat {
                        got: got.clone(),
                        awaiting,
                    });
                }
                if matches!(frame, ChildFrame::Submit { .. }) {
                    if *submits >= MAX_SUBMITS {
                        return Err(FrameError::TooManySubmits { seat: seat.clone() });
                    }
                    *submits += 1;
                }
                Ok(())
            }
            (_, other) => Err(FrameError::OutOfTurn {
                got: other.kind(),
                awaiting,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// The golden files both this crate and `mineworld_sdk.wire.lockstep` are checked against.
    fn golden(name: &str) -> (String, Value) {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/lockstep_frames")
            .join(format!("{name}.json"));
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let value = serde_json::from_str(&text).expect("a golden file is JSON");
        (text, value)
    }

    const HOST: [&str; 6] = [
        "hello",
        "step",
        "answer-result",
        "answer-refused",
        "bye",
        "answer-rejected",
    ];
    const CHILD: [&str; 6] = [
        "ready",
        "fatal",
        "submit",
        "done",
        "done-handback",
        "fatal-unseated",
    ];

    #[test]
    fn every_golden_frame_round_trips_through_its_type() {
        for name in HOST {
            let (text, value) = golden(name);
            let frame: HostFrame =
                serde_json::from_str(&text).unwrap_or_else(|error| panic!("{name}.json: {error}"));
            let written: Value = serde_json::from_str(&frame.encode()).expect("JSON");
            assert_eq!(written, value, "{name}.json no longer round-trips");
        }
        for name in CHILD {
            let (text, value) = golden(name);
            let frame =
                ChildFrame::decode(&text).unwrap_or_else(|error| panic!("{name}.json: {error}"));
            let mut written = serde_json::to_value(&frame).expect("JSON");
            // A submitted payload is kept as the bytes of its JSON (`WirePayload`, as the server keeps it) and
            // writes as those bytes; read back as the value they are, it is the file's.
            if let Some(bytes) = written.pointer_mut("/request/payload/payload") {
                let raw: Vec<u8> = serde_json::from_value(bytes.take()).expect("bytes");
                *bytes = serde_json::from_slice(&raw).expect("the payload's JSON");
            }
            assert_eq!(written, value, "{name}.json no longer round-trips");
        }
    }

    #[test]
    fn an_unknown_field_or_kind_is_refused_by_name() {
        let (_, mut done) = golden("done");
        done["confidence"] = Value::from(1);
        let refused = ChildFrame::decode(&done.to_string()).expect_err("an unknown field");
        assert!(
            refused.to_string().contains("unknown field `confidence`"),
            "{refused}"
        );
        // A handback names one of the four causes (MC-0); any other, or a bare `true`, is refused.
        let (_, mut handed) = golden("done-handback");
        handed["handback"]["cause"] = Value::from("tired");
        let refused = ChildFrame::decode(&handed.to_string()).expect_err("an unknown cause");
        assert!(
            refused.to_string().contains("unknown variant `tired`"),
            "{refused}"
        );
        handed["handback"] = Value::from(true);
        assert!(
            ChildFrame::decode(&handed.to_string()).is_err(),
            "a version-1 handback"
        );
        let refused = ChildFrame::decode(r#"{"t":"assert","money":5000}"#).expect_err("a kind");
        assert!(
            refused.to_string().contains("not a lockstep frame"),
            "{refused}"
        );
        let refused = ChildFrame::decode("I am thinking...").expect_err("not JSON");
        assert!(matches!(refused, FrameError::Malformed(_)));
        // The host's frames are as closed: the child's mirror cannot send a host frame back.
        let (text, _) = golden("step");
        assert!(
            ChildFrame::decode(&text).is_err(),
            "a step is no child frame"
        );
    }

    #[test]
    fn a_wrong_version_is_refused() {
        let mut awaiting = Awaiting::Ready;
        let ready = ChildFrame::Ready {
            version: LOCKSTEP_VERSION + 1,
            cursors: BTreeMap::new(),
        };
        assert_eq!(
            awaiting.accept(&ready),
            Err(FrameError::Version {
                got: LOCKSTEP_VERSION + 1
            })
        );
        let ready = ChildFrame::Ready {
            version: LOCKSTEP_VERSION,
            cursors: BTreeMap::new(),
        };
        assert_eq!(awaiting.accept(&ready), Ok(()));
    }

    #[test]
    fn a_frame_out_of_turn_or_for_another_seat_is_refused_and_a_sixth_submit_too() {
        let alice = EntityKey::new("alice").expect("a key");
        let bob = EntityKey::new("bob").expect("a key");
        let done = |seat: &EntityKey| ChildFrame::Done {
            seat: seat.clone(),
            handback: None,
        };
        let mut awaiting = Awaiting::Ready;
        assert!(matches!(
            awaiting.accept(&done(&alice)),
            Err(FrameError::OutOfTurn { got: "done", .. })
        ));
        let mut awaiting = Awaiting::Turn {
            seat: alice.clone(),
            submits: 0,
        };
        let ready = ChildFrame::Ready {
            version: LOCKSTEP_VERSION,
            cursors: BTreeMap::new(),
        };
        assert!(matches!(
            awaiting.accept(&ready),
            Err(FrameError::OutOfTurn { got: "ready", .. })
        ));
        assert!(matches!(
            awaiting.accept(&done(&bob)),
            Err(FrameError::UnknownSeat { .. })
        ));
        let (text, _) = golden("submit");
        let submit = ChildFrame::decode(&text).expect("the golden submit");
        for _ in 0..MAX_SUBMITS {
            assert_eq!(awaiting.accept(&submit), Ok(()));
        }
        assert_eq!(
            awaiting.accept(&submit),
            Err(FrameError::TooManySubmits {
                seat: alice.clone()
            })
        );
        assert_eq!(awaiting.accept(&done(&alice)), Ok(()));
        let fatal = ChildFrame::Fatal {
            seat: None,
            reason: "x".to_owned(),
        };
        assert_eq!(Awaiting::Ready.accept(&fatal), Ok(()));
    }
}
