//! When `mineworld run` consults each seat (`ARC-27`, `ARC-341`, `ARC-392`), and the loop that does it.
//!
//! ```text
//! rounds        seat k at genesis + k + n·stride; every pace / stride-th round is the lattice
//! the lattice   a deciding consult; between lattice instants only a walker (its next stride) or an
//!               external lockstep seat (its step) is consulted
//! replies       a reply consult one world second after a fact addressed the seat (run/replies.rs), run in
//!               (instant, roster) order between the rounds, and merged into a round's consult at the same
//!               (instant, seat)
//! resume        a position (instant, roster k), not an instant: consults may share an instant (D-b-5)
//! ```
//!
//! Extracted from `run()` (red team C1 on #852) so that the command reads as setup, loop and report.

use std::path::Path;
use std::sync::Arc;

use mineworld_contracts::{EntityId, EntityKey, EventEnvelope, PersonId, SimDuration, WorldTime};
use mineworld_decision::{SeatModel, Seed};
use mineworld_persistence::{Durability, PersistenceBackend, SqliteBackend, format};

use super::consult::{Consult, Fallback, Kind};
use super::host::RunHost;
use super::replies::{Position, Replies};
use super::{BUCKET_DAYS, Begun, DAY, Tally, instant, stopped, walking};
use crate::lockstep::Hosting;
use crate::scheduled::SeatSchedule;

/// One invocation's consult schedule: the roster, each seat's model, the cadence, and where it starts.
pub(super) struct ConsultSchedule<'a> {
    pub(super) seats: &'a [EntityKey],
    pub(super) observers: &'a [EntityId],
    pub(super) persons: &'a [Option<PersonId>],
    pub(super) models: &'a [Option<Arc<dyn SeatModel>>],
    /// The seats the cognition process steps in lockstep, when it hosts any (`ARC-383`).
    pub(super) external: &'a [usize],
    pub(super) genesis: i64,
    pub(super) end: i64,
    pub(super) days: i64,
    pub(super) seed: Seed,
    pub(super) pace: SimDuration,
    pub(super) stride: SimDuration,
    /// Where this invocation's first consult falls ([`ConsultSchedule::begin`]).
    pub(super) start: Position,
}

impl ConsultSchedule<'_> {
    /// Sets the start position and the reply consults each in-process seat is owed: none for a new world; for a
    /// resumed save, recomputed from its facts (N1). `restep_head`: the head's request was an external seat's,
    /// whose step is taken again (`ARC-383`).
    pub(super) fn begin(
        &mut self,
        begun: &mut Begun,
        save: Option<&Path>,
        lockstep: bool,
        restep_head: bool,
    ) -> Result<(), String> {
        self.start = start_position(begun, self.observers, restep_head);
        begun.replies = Replies::new(
            (0..self.seats.len())
                .map(|k| {
                    let hosted = lockstep && self.external.contains(&k);
                    let model = self.models[k].as_ref().filter(|_| !hosted)?;
                    Some((self.observers[k], Arc::clone(model)))
                })
                .collect(),
        );
        if let (Some(save), true) = (save, begun.how.starts_with("resumed")) {
            // The world's own longest line (CC-d): a reply consult is due at a line's end, up to that long
            // after the line began.
            let longest_line =
                mineworld_conversation::max_line_duration(&begun.driven.world().read());
            let facts = facts_since(
                save,
                Replies::look_back_from(self.start, self.pace, longest_line),
            )?;
            begun
                .replies
                .resumed(facts, self.start, self.genesis, self.pace);
        }
        Ok(())
    }

    /// The first day whose line this invocation prints.
    pub(super) fn first_day(&self) -> i64 {
        ((self.start.0 - self.genesis) / DAY + 1).max(1)
    }

    /// Every consult from the start to the end, in time order, ties by roster.
    pub(super) fn run(
        &self,
        begun: &mut Begun,
        tally: &mut Tally,
        schedules: &mut [Option<SeatSchedule>],
        hosting: &mut Option<Hosting>,
        next_day: &mut i64,
    ) -> Result<(), String> {
        let seat_count = i64::try_from(self.seats.len()).unwrap_or(i64::MAX);
        let per_pace = self.pace.seconds() / self.stride.seconds();
        let first_round =
            ((self.start.0 - self.genesis - seat_count) / self.stride.seconds()).max(0);
        for round in first_round.. {
            // Rounds of the stride: every pace / stride-th round is the lattice (ARC-27 note, 2026-10-09).
            let lattice = round % per_pace == 0;
            for k in 0..self.seats.len() {
                let at = instant(
                    self.genesis,
                    i64::try_from(k).unwrap_or(0),
                    round,
                    self.stride.seconds(),
                );
                // The reply consults ordered before this one go first, in time order, ties by roster (ARC-392).
                self.replies_before((at.min(self.end), k), begun, tally, schedules, next_day)?;
                if at >= self.end {
                    return Ok(());
                }
                self.round_consult(k, at, lattice, begun, tally, schedules, hosting, next_day)?;
            }
        }
        Ok(())
    }

    /// Seat `k`'s round instant `at`: its lattice consult, a reply consult owed there, its next stride while it
    /// walks, or an external seat's step — or nothing.
    #[allow(clippy::too_many_arguments)]
    fn round_consult(
        &self,
        k: usize,
        at: i64,
        lattice: bool,
        begun: &mut Begun,
        tally: &mut Tally,
        schedules: &mut [Option<SeatSchedule>],
        hosting: &mut Option<Hosting>,
        next_day: &mut i64,
    ) -> Result<(), String> {
        let hosted = hosting.is_some() && self.external.contains(&k);
        // A seat whose fallback chain ends at `none` is never consulted, unless the cognition process hosts it.
        if self.models[k].is_none() && !hosted {
            return Ok(());
        }
        // A reply consult owed at this very consult is this consult (ARC-392).
        let reply = !hosted && begun.replies.take((at, k));
        // Between lattice instants only a walker is consulted, or a seat owed a reply. A Walking is created only by
        // a request, so a seat not walking now is not walking at `at`, and its clock need not move. An external
        // seat in lockstep is stepped at every stride instant (Q-MA3b-1).
        let walks = |begun: &Begun| walking(&begun.driven, self.persons[k]);
        if (at, k) < self.start || (!lattice && !reply && !hosted && !walks(begun)) {
            return Ok(());
        }
        self.days_to(at, begun, tally, next_day);
        let fired = begun.advance_to(WorldTime::from_seconds(at))?;
        tally.facts(&fired);
        let bucket = (at - self.genesis) / (BUCKET_DAYS * DAY);
        // The handback that hands this instant to the seat's fallback, journaled with each of its requests (MC-0).
        let mut handed = None;
        if let (true, Some(hosting)) = (hosted, hosting.as_mut()) {
            let seat = &self.seats[k];
            let mut host = RunHost {
                begun,
                tally,
                seat,
                bucket,
                schedule: schedules[k].as_mut(),
            };
            let handback = hosting.step(&mut host, (k, seat, self.observers[k]), at)?;
            // A handback runs the fallback at this same instant, exactly as for a rule seat (§4.3).
            if handback.is_none() || !(lattice || walks(begun)) {
                return Ok(());
            }
            handed = handback;
        }
        let Some(model) = &self.models[k] else {
            return Ok(());
        };
        let kind = match (lattice, reply) {
            (true, _) => Kind::Lattice,
            (false, true) => Kind::Reply,
            // A reaction during the advance may have ended the walk.
            (false, false) if !walks(begun) => return Ok(()),
            (false, false) => Kind::Stride,
        };
        // An external seat's fallback is told one pace: the cognition process, not this loop, tracks it.
        let elapsed = if hosted {
            self.pace
        } else {
            begun.replies.elapsed(k, at, self.pace)
        };
        let fallback = handed
            .zip(hosting.as_mut())
            .map(|(handback, hosting)| Fallback {
                hosting,
                k,
                handback,
            });
        self.consult(k, at, kind, elapsed, bucket, fallback).run(
            &**model,
            schedules[k].as_mut(),
            self.seed,
            self.pace,
            begun,
            tally,
        )
    }

    fn consult<'a>(
        &'a self,
        k: usize,
        at: i64,
        kind: Kind,
        elapsed: SimDuration,
        bucket: i64,
        fallback: Option<Fallback<'a>>,
    ) -> Consult<'a> {
        Consult {
            seat: &self.seats[k],
            k,
            observer: self.observers[k],
            at,
            kind,
            elapsed,
            bucket,
            stride: self.stride,
            fallback,
        }
    }

    /// Prints each day's line once the loop reaches its first instant.
    pub(super) fn days_to(&self, at: i64, begun: &Begun, tally: &Tally, next_day: &mut i64) {
        while *next_day <= self.days && self.genesis + *next_day * DAY <= at {
            tally.day(*next_day, begun.driven.revision());
            *next_day += 1;
        }
    }

    /// Runs every reply consult owed before `position`, in order. One owed before this invocation's `start`
    /// was run by the invocation that recorded its fact; one at or after the end is the next invocation's.
    fn replies_before(
        &self,
        position: Position,
        begun: &mut Begun,
        tally: &mut Tally,
        schedules: &mut [Option<SeatSchedule>],
        next_day: &mut i64,
    ) -> Result<(), String> {
        while let Some((at, k)) = begun.replies.next_before(position) {
            if (at, k) < self.start || at >= self.end {
                continue;
            }
            let Some(model) = &self.models[k] else {
                continue;
            };
            self.days_to(at, begun, tally, next_day);
            let fired = begun.advance_to(WorldTime::from_seconds(at))?;
            tally.facts(&fired);
            let elapsed = begun.replies.elapsed(k, at, self.pace);
            let bucket = (at - self.genesis) / (BUCKET_DAYS * DAY);
            self.consult(k, at, Kind::Reply, elapsed, bucket, None)
                .run(
                    &**model,
                    schedules[k].as_mut(),
                    self.seed,
                    self.pace,
                    begun,
                    tally,
                )?;
        }
        Ok(())
    }
}

/// Where this invocation's first consult falls (step-08 HD-7, `ARC-392`). A request at the save's head was its
/// seat's consult, so the consults after it at that instant, in roster order, are still to come — or, for an
/// external seat whose step may have stopped before its consult, that seat's own step again (`ARC-383`).
/// Anything else at the head leaves its whole instant to be consulted.
fn start_position(begun: &Begun, observers: &[EntityId], restep_head: bool) -> Position {
    let head_seat = begun
        .head_actor
        .and_then(|actor| observers.iter().position(|observer| *observer == actor));
    match head_seat {
        // `begun.start` is the instant after the head's when the head was a request.
        Some(k) => (begun.start - 1, if restep_head { k } else { k + 1 }),
        None => (begun.start, 0),
    }
}

/// A save's facts recorded at or after `from`, in log order: what a resume recomputes its reply consults from.
fn facts_since(save: &Path, from: i64) -> Result<Vec<EventEnvelope>, String> {
    let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(stopped)?;
    let mut kept = Vec::new();
    // Streamed, one sealed block at a time (`ARC-89`); only the tail is kept.
    for fact in backend.facts_after(None).map_err(stopped)? {
        let fact: EventEnvelope =
            format::decode(&fact.map_err(stopped)?.bytes, "fact").map_err(stopped)?;
        if fact.at().seconds() >= from {
            kept.push(fact);
        }
    }
    Ok(kept)
}
