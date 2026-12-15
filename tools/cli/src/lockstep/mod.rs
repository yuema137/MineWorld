//! `mineworld run --cognition -- CMD ARGS…`: the run's external seats driven by an out-of-process cognition
//! process in lockstep (`pr-ma-3-world-day-budgets.md` §4, `ARC-383`).
//!
//! ```text
//! frames    the lockstep frames and the turn they alternate in
//! child     the cognition process: spawn, hello/ready, bye, kill and reap
//! hearing   what each external seat perceived since its last `through` (presence's audience rule)
//! (here)    one instant of one external seat: step → submit/answer … → done
//! ```
//!
//! `run` keeps sole ownership of world time. At an external seat's instant the loop sends `step` and then only
//! reads: world time does not move until `done`, because nothing in this single-threaded loop calls `advance_to`
//! with a later instant meanwhile (§4.3). It is not host pacing state, it is not journaled, and no fact or System
//! sees it (`ARC-67`). Every request still goes the one authority path — the actor checked against the seat's
//! person, an `ActionIntent` allocated by `run` at the step's instant, journaled first, dispatched — so the child
//! proposes and never mutates (`INV-1`, `NETWORKING.md` §2).

pub mod child;
pub mod frames;
pub mod hearing;
pub mod journal;

use std::collections::BTreeMap;
use std::path::Path;

use mineworld_contracts::{
    ActionId, ActionRequest, EntityId, EntityKey, EventId, SimDuration, WorldTime,
};
use mineworld_decision::ResolvedDecisions;
use mineworld_persistence::{Durability, Manifest, PersistenceBackend, SqliteBackend, format};
use mineworld_server::{WireObservation, WirePayload, WorldInstanceId};
use mineworld_worldpack::WorldPack;

use child::Cognition;
use frames::{Answered, ChildFrame, Handback, HelloSeat, HostFrame, LOCKSTEP_VERSION};
use hearing::Hearing;
use journal::{DriverJournal, HostedSeat};

/// What `run`'s header says of a seat the cognition process hosts (`; alice: lm (lockstep cognition)`).
pub const HOSTED: &str = "lockstep cognition";

/// The roster indices of the seats `--cognition` hosts: every seat whose resolved chain starts at an external
/// model. Empty without `--cognition`, and then nothing about the run changes (QS24-12 stands).
///
/// # Errors
///
/// `--cognition` without `--save`, or with no such seat — before the world loads, by name (§7).
pub fn externals(
    pack: &WorldPack,
    resolved: &ResolvedDecisions,
    cognition: bool,
    saved: bool,
) -> Result<Vec<usize>, String> {
    if !cognition {
        return Ok(Vec::new());
    }
    if !saved {
        return Err(
            "[mineworld] --cognition requires --save: the cognition process keys its memory home and its \
             budget ledger by the saved world's instance, and a research run is replayed from its journal"
                .to_owned(),
        );
    }
    let external: Vec<usize> = resolved
        .seats()
        .iter()
        .enumerate()
        .filter(|(_, seat)| seat.assigned.is_some())
        .map(|(k, _)| k)
        .collect();
    if external.is_empty() {
        return Err(format!(
            "[mineworld] --cognition: no seat of {} is assigned an out-of-process model, so there is nothing \
             for the cognition process to drive (assign one with --decisions or --seat-model)",
            pack.id()
        ));
    }
    Ok(external)
}

/// The cognition process, greeted and ready, and what each of its seats perceived and has not yet absorbed.
///
/// # Errors
///
/// The save's manifest cannot be read; the child does not start, does not answer `hello` in time, or answers
/// wrongly; a memory home's cursor is ahead of the save (a home from another branch of history); the host journal
/// (`journal`) cannot be opened — by name.
pub fn open(
    command: &[String],
    save: &Path,
    since: Option<EventId>,
    hosted: Vec<(usize, HostedSeat)>,
    next_action: u64,
    stride: SimDuration,
    live: Option<(&mineworld_kernel::World, &dyn mineworld_server::Perception)>,
) -> Result<(Hosting, Hearing), String> {
    let seats: Vec<(usize, EntityKey, EntityId)> = hosted
        .iter()
        .map(|(k, seat)| (*k, seat.seat.clone(), seat.entity))
        .collect();
    let listed: Vec<HostedSeat> = hosted.iter().map(|(_, seat)| seat.clone()).collect();
    let journal = DriverJournal::open(save, next_action, &listed)?;
    let damaged = |error: mineworld_persistence::PersistError| format!("[mineworld] {error}");
    let manifest: Manifest = {
        let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(damaged)?;
        let row = backend.manifest().map_err(damaged)?;
        format::decode(&row.body, "manifest").map_err(damaged)?
    };
    let instance = WorldInstanceId::from_raw(manifest.instance_number().map_err(damaged)?);
    let mut cognition = Cognition::spawn(command)?;
    let cursors = cognition.hello(
        &HostFrame::Hello {
            version: LOCKSTEP_VERSION,
            world_instance: instance,
            stride: u32::try_from(stride.seconds()).unwrap_or(u32::MAX),
            seats: seats
                .iter()
                .map(|(_, seat, entity)| HelloSeat {
                    seat: seat.clone(),
                    entity: *entity,
                })
                .collect(),
            since: seats
                .iter()
                .map(|(_, seat, _)| (seat.clone(), since))
                .collect(),
        },
        child::hello_patience(),
    )?;
    let mut by_index = BTreeMap::new();
    for (k, seat, _) in &seats {
        let cursor = cursors.get(seat).copied().ok_or_else(|| {
            format!("[mineworld] the cognition process's `ready` names no cursor for seat {seat}")
        })?;
        if let (Some(cursor), home) = (cursor, since)
            && home.is_none_or(|since| cursor > since)
        {
            return Err(format!(
                "[mineworld] seat {seat}: the memory home has absorbed up to fact {}, past the save's newest \
                     ({}): it is a home of another branch of this world's history. Delete the home to rebuild it \
                     from the perceived stream",
                cursor.raw(),
                home.map_or_else(|| "none".to_owned(), |since| since.raw().to_string()),
            ));
        }
        by_index.insert(*k, cursor);
    }
    let mut hearing = Hearing::new(seats.iter().map(|(k, _, entity)| (*k, *entity)));
    crate::history::with_saved_facts(save, |facts| hearing.catch_up(facts, &by_index, live))
        .map_err(damaged)??;
    Ok((
        Hosting {
            cognition,
            steps: 0,
            submits: 0,
            handbacks: 0,
            journal,
            hosted: hosted.into_iter().collect(),
        },
        hearing,
    ))
}

/// The cognition process for the rest of the run, and what it was asked.
pub struct Hosting {
    cognition: Cognition,
    steps: u64,
    submits: u64,
    handbacks: u64,
    /// Who drove each hosted seat's Person after a handback (`journal`, MC-0).
    journal: DriverJournal,
    /// The hosted seats by roster index.
    hosted: BTreeMap<usize, HostedSeat>,
}

impl Hosting {
    /// One instant of one external seat ([`step`]); the handback, when the seat was handed back for this instant.
    ///
    /// # Errors
    ///
    /// As [`step`].
    pub fn step(
        &mut self,
        host: &mut impl Host,
        seat: (usize, &EntityKey, EntityId),
        at: i64,
    ) -> Result<Option<Handback>, String> {
        let stepped = step(&mut self.cognition, host, seat, WorldTime::from_seconds(at))?;
        self.steps += 1;
        let (Stepped::Done { submits } | Stepped::HandBack { submits, .. }) = stepped;
        self.submits += u64::from(submits);
        let handback = match stepped {
            Stepped::HandBack { handback, .. } => Some(handback),
            Stepped::Done { .. } => None,
        };
        self.handbacks += u64::from(handback.is_some());
        Ok(handback)
    }

    /// Journals one request of hosted seat `k`'s fallback, made after `handback`, before it is dispatched (MC-0).
    ///
    /// # Errors
    ///
    /// `k` is not a hosted seat, or the row cannot be written.
    pub fn journal_fallback(
        &mut self,
        k: usize,
        action: ActionId,
        at: i64,
        handback: Handback,
        by: Option<&'static str>,
    ) -> Result<(), String> {
        let seat = self
            .hosted
            .get(&k)
            .ok_or_else(|| format!("[mineworld] seat {k} is not hosted, so it has no handback"))?;
        self.journal.fallback(action, seat, at, handback, by)
    }

    /// Says `bye`, reaps the child, and prints what it was asked.
    ///
    /// # Errors
    ///
    /// The child did not exit cleanly.
    pub fn finish(self) -> Result<(), String> {
        self.cognition.bye(child::BYE_PATIENCE)?;
        println!(
            "lockstep   {} steps, {} submits, {} handbacks (this invocation)",
            self.steps, self.submits, self.handbacks
        );
        Ok(())
    }
}

/// What the run's world does for one external seat's instant: the host side `step` needs.
pub trait Host {
    /// Advances the world to `at`, firing whatever is due at or before it; at the step's own instant it moves no
    /// clock, and is what lets a second submit follow work the first one scheduled for `at` (red team H2).
    fn advance_to(&mut self, at: WorldTime) -> Result<(), String>;
    /// What the seat's person observes at `at`, by the pack's own perception.
    fn observe(&self, observer: EntityId, at: WorldTime) -> WireObservation;
    /// One request of the seat, through the one authority path, dispatched at `at`.
    fn submit(
        &mut self,
        observer: EntityId,
        request: &ActionRequest<WirePayload>,
        at: WorldTime,
    ) -> Result<Answered, String>;
    /// The seat's undelivered perceived facts, in the wire form, and the cursor they run to.
    fn perceived(&mut self, k: usize) -> Result<PerceivedSlice, String>;
}

/// The child's side of one step's exchange: what [`Cognition`] is, and what a test scripts.
pub trait Turns {
    /// Sends a `step` or an `answer` of `seat`.
    fn send_turn(&mut self, seat: &EntityKey, frame: &HostFrame) -> Result<(), String>;
    /// The child's next frame of the turn (a `fatal` is an `Err`).
    fn receive(&mut self) -> Result<ChildFrame, String>;
}

impl Turns for Cognition {
    fn send_turn(&mut self, seat: &EntityKey, frame: &HostFrame) -> Result<(), String> {
        Self::send_turn(self, seat, frame)
    }

    fn receive(&mut self) -> Result<ChildFrame, String> {
        Self::receive(self)
    }
}

/// What one frame tells a seat it perceived: the facts, and the newest fact recorded.
pub type PerceivedSlice = (Vec<frames::WireFact>, Option<mineworld_contracts::EventId>);

/// How one external seat's instant ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stepped {
    /// The cognition process is finished with the instant.
    Done { submits: u8 },
    /// It handed the seat back: `run` consults the seat's fallback at this same instant, and journals why.
    HandBack { submits: u8, handback: Handback },
}

/// One external seat, `seat` (roster index `k`, person `observer`), at instant `at`.
///
/// # Errors
///
/// Anything that stops the run: the child broke the exchange or ended, or the world could not be saved.
pub fn step(
    cognition: &mut impl Turns,
    host: &mut impl Host,
    (k, seat, observer): (usize, &EntityKey, EntityId),
    at: WorldTime,
) -> Result<Stepped, String> {
    host.advance_to(at)?;
    let observation = host.observe(observer, at);
    let (perceived, through) = host.perceived(k)?;
    cognition.send_turn(
        seat,
        &HostFrame::Step {
            seat: seat.clone(),
            at,
            observation,
            perceived,
            through,
        },
    )?;
    let mut submits = 0;
    loop {
        match cognition.receive()? {
            ChildFrame::Submit { request, .. } => {
                submits += 1;
                // Whatever the previous submit scheduled for `at` fires first, without moving the clock.
                host.advance_to(at)?;
                let result = host.submit(observer, &request, at)?;
                let (perceived, through) = host.perceived(k)?;
                cognition.send_turn(
                    seat,
                    &HostFrame::Answer {
                        seat: seat.clone(),
                        result,
                        perceived,
                        through,
                    },
                )?;
            }
            ChildFrame::Done { handback, .. } => {
                return Ok(match handback {
                    Some(handback) => Stepped::HandBack { submits, handback },
                    None => Stepped::Done { submits },
                });
            }
            other => unreachable!("the turn admits only submit, done or fatal, not {other:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use mineworld_contracts::ActionResult;

    use super::*;

    /// A host that writes down what the loop asks of it, in order.
    struct Recorder {
        calls: Vec<String>,
    }

    impl Host for Recorder {
        fn advance_to(&mut self, at: WorldTime) -> Result<(), String> {
            self.calls.push(format!("advance {}", at.seconds()));
            Ok(())
        }

        fn observe(&self, observer: EntityId, at: WorldTime) -> WireObservation {
            mineworld_contracts::Observation::new(observer, at)
        }

        fn submit(
            &mut self,
            _observer: EntityId,
            request: &ActionRequest<WirePayload>,
            at: WorldTime,
        ) -> Result<Answered, String> {
            self.calls
                .push(format!("submit {} {}", request.action_type(), at.seconds()));
            Ok(Answered::Result {
                action_id: ActionId::from_raw(1),
                result: ActionResult::Unavailable,
                wording: None,
            })
        }

        fn perceived(&mut self, _k: usize) -> Result<PerceivedSlice, String> {
            Ok((Vec::new(), None))
        }
    }

    /// The child's frames, scripted; what it was sent, kept.
    struct Script {
        frames: VecDeque<ChildFrame>,
        sent: Vec<&'static str>,
    }

    impl Turns for Script {
        fn send_turn(&mut self, _seat: &EntityKey, frame: &HostFrame) -> Result<(), String> {
            self.sent.push(match frame {
                HostFrame::Step { .. } => "step",
                HostFrame::Answer { .. } => "answer",
                HostFrame::Hello { .. } => "hello",
                HostFrame::Bye {} => "bye",
            });
            Ok(())
        }

        fn receive(&mut self) -> Result<ChildFrame, String> {
            Ok(self.frames.pop_front().expect("a scripted frame"))
        }
    }

    const HANDED: Handback = Handback {
        cause: frames::FallbackCause::Budget,
        consult: 9,
    };

    fn submit(seat: &EntityKey, action: &str) -> ChildFrame {
        let text = format!(
            r#"{{"t":"submit","seat":"{seat}","request":{{"actor":"7","action_type":"{action}","target":null,
            "payload":{{"action_type":"{action}","payload":{{}}}},"actor_location":null}}}}"#
        );
        ChildFrame::decode(&text).expect("a submit")
    }

    /// A-3's structure and A-4b's ordering (red team H2): between `step` and `done` the loop advances the world
    /// only ever to the step's own instant, and before each submit, so work an earlier submit left due at that
    /// instant would fire first; each submit is answered before the next frame is read.
    #[test]
    fn a_step_advances_only_to_its_instant_and_before_every_submit() {
        let seat = EntityKey::new("alice").expect("a key");
        let mut script = Script {
            frames: VecDeque::from([
                submit(&seat, "talk"),
                submit(&seat, "walk-to"),
                ChildFrame::Done {
                    seat: seat.clone(),
                    handback: Some(HANDED),
                },
            ]),
            sent: Vec::new(),
        };
        let mut host = Recorder { calls: Vec::new() };
        let at = WorldTime::from_seconds(4_112);
        let stepped = step(
            &mut script,
            &mut host,
            (2, &seat, EntityId::from_raw(7)),
            at,
        )
        .expect("steps");
        assert_eq!(
            stepped,
            Stepped::HandBack {
                submits: 2,
                handback: HANDED
            }
        );
        assert_eq!(
            host.calls,
            [
                "advance 4112",
                "advance 4112",
                "submit talk 4112",
                "advance 4112",
                "submit walk-to 4112",
            ]
        );
        assert_eq!(script.sent, ["step", "answer", "answer"]);
    }
}
