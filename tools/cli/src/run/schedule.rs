//! When `mineworld run` consults each seat (`ARC-27`, `ARC-341`, `ARC-392`), and the loop that does it.
//!
//! ```text
//! rounds        seat k at genesis + k + n·period: the period is the pace, or the lockstep step when the
//!               cognition process hosts a seat; every pace / period-th round is the lattice
//! the lattice   a deciding consult; between lattice instants only an external lockstep seat (its step) is
//!               consulted — movement strides every walk itself (ARC-391)
//! occasions     the consults the world's facts and passing time owe a seat (run/occasions.rs), run in (instant,
//!               roster) order between the rounds, and merged into a round's consult at the same (instant, seat)
//! resume        a position (instant, roster k), not an instant: consults may share an instant (D-b-5)
//! ```
//!
//! Extracted from `run()` (red team C1 on #852) so that the command reads as setup, loop and report.

use std::path::Path;
use std::sync::Arc;

use mineworld_contracts::{EntityId, EntityKey, EventEnvelope, SimDuration, WorldTime};
use mineworld_decision::{Lattice, SeatModel, Seed};
use mineworld_kernel::World;
use mineworld_persistence::{
    Durability, PersistenceBackend, SqliteBackend, WorldRevision, format, world_before,
};
use mineworld_presence::audience::Whereabouts;
use mineworld_presence::occasion::OccasionProvider;
use mineworld_worldpack::WorldPack;

use super::consult::{Consult, Fallback};
use super::host::RunHost;
use super::occasions::{Asks, Occasions, Owed, Position, Seat};
use super::{BUCKET_DAYS, Begun, DAY, Tally, described, instant, stopped};
use crate::lockstep::Hosting;
use crate::scheduled::SeatSchedule;

/// One invocation's consult schedule: the roster, each seat's model, the cadence, and where it starts.
pub(super) struct ConsultSchedule<'a> {
    pub(super) seats: &'a [EntityKey],
    pub(super) observers: &'a [EntityId],
    pub(super) models: &'a [Option<Arc<dyn SeatModel>>],
    /// The seats the cognition process steps in lockstep, when it hosts any (`ARC-383`).
    pub(super) external: &'a [usize],
    pub(super) genesis: i64,
    pub(super) end: i64,
    pub(super) days: i64,
    pub(super) seed: Seed,
    pub(super) pace: SimDuration,
    /// The rounds' period: the pace, or the lockstep step with an external seat (`run::rounds`).
    pub(super) round: SimDuration,
    /// Where this invocation's first consult falls ([`ConsultSchedule::begin`]).
    pub(super) start: Position,
}

/// What moves as the loop goes: the world, the tally, the seats' scheduled acts and the next day to print.
pub(super) struct Going<'a> {
    pub(super) begun: &'a mut Begun,
    pub(super) tally: &'a mut Tally,
    pub(super) schedules: &'a mut [Option<SeatSchedule>],
    pub(super) next_day: i64,
}

/// How a consult schedule begins, besides its cadence.
pub(super) struct Beginning<'a> {
    /// The save a resumed world's occasions are recomputed from.
    pub(super) save: Option<&'a Path>,
    /// Whether the cognition process hosts the external seats.
    pub(super) lockstep: bool,
    /// The head's request was an external seat's, whose step is taken again (`ARC-383`).
    pub(super) restep_head: bool,
    /// `--lattice`: for the seats consulted on what they perceive, instead of their model's own choice.
    pub(super) lattice: Option<Lattice>,
    /// The world's pack, which composes the world a resumed one stood at before its head.
    pub(super) pack: &'a WorldPack,
    /// The packs' host-only scheduling channel (`ARC-398`).
    pub(super) providers: Vec<Box<dyn OccasionProvider>>,
}

impl ConsultSchedule<'_> {
    /// Sets the start position and the occasions each in-process seat is owed: a new world's first consults;
    /// for a resumed save, recomputed from its facts and its state (N1).
    pub(super) fn begin(
        &mut self,
        begun: &mut Begun,
        schedules: &[Option<SeatSchedule>],
        beginning: Beginning<'_>,
    ) -> Result<(), String> {
        let Beginning {
            save,
            lockstep,
            restep_head,
            lattice,
            pack,
            providers,
        } = beginning;
        self.start = start_position(begun, self.observers, restep_head);
        let seats = (0..self.seats.len())
            .map(|k| {
                if lockstep && self.external.contains(&k) {
                    return Some(Seat::external(self.observers[k]));
                }
                let model = self.models[k].as_ref()?;
                let acts = schedules[k]
                    .iter()
                    .flat_map(|schedule| schedule.band.acts());
                let opens = acts.map(|act| act.instant().seconds()).collect();
                Some(Seat::new(
                    self.observers[k],
                    Arc::clone(model),
                    lattice,
                    opens,
                ))
            })
            .collect();
        let whereabouts = Whereabouts::from_world(&begun.driven.world().read());
        begun.occasions = Occasions::new(seats, providers, whereabouts, self.genesis, self.start);
        if restep_head {
            begun.occasions.step_again(self.start);
        }
        if lattice.is_some() && !begun.occasions.perceiving() {
            return Err(
                "[mineworld] --lattice: no seat's model is consulted on what its Person perceives, so every \
                 seat needs its lattice"
                    .to_owned(),
            );
        }
        if let (Some(save), true) = (save, begun.how.starts_with("resumed")) {
            self.recall(save, pack, begun)?;
        }
        Ok(())
    }

    /// What a resumed run is owed, from the save's log, streamed one sealed block at a time (`ARC-89`), and then
    /// from the state it left the world in.
    fn recall(&self, save: &Path, pack: &WorldPack, begun: &mut Begun) -> Result<(), String> {
        // The world's own longest line (CC-d): a reply consult is due at a line's end, up to that long
        // after the line began.
        let longest_line = mineworld_conversation::max_line_duration(&begun.driven.world().read());
        let from = Occasions::look_back_from(self.start, self.pace, longest_line);
        let decoded = |bytes: &[u8]| format::decode::<EventEnvelope>(bytes, "fact");
        let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(stopped)?;
        let genesis = backend.facts_of(WorldRevision::GENESIS).map_err(stopped)?;
        let began = genesis
            .last()
            .map(|fact| decoded(&fact.bytes))
            .transpose()
            .map_err(stopped)?
            .map(|fact| fact.id());
        begun.occasions.resume(self.start, self.genesis, self.pace);
        for fact in backend.facts_after(None).map_err(stopped)? {
            let fact = decoded(&fact.map_err(stopped)?.bytes).map_err(stopped)?;
            begun.occasions.recall(&fact, self.start, from, began);
        }
        let now = WorldTime::from_seconds(self.start.0);
        let before = if begun.occasions.watching() && self.start.0 > self.genesis {
            let composed = pack.compose().map_err(described)?;
            world_before(&backend, composed.world, now).map_err(stopped)?
        } else {
            None
        };
        let before = before.as_ref().map(World::read);
        let world = begun.driven.world().read();
        begun.occasions.settle(&world, before.as_ref(), self.start)
    }

    /// The first day whose line this invocation prints.
    pub(super) fn first_day(&self) -> i64 {
        ((self.start.0 - self.genesis) / DAY + 1).max(1)
    }

    /// Every consult from the start to the end, in time order, ties by roster.
    pub(super) fn run(
        &self,
        going: &mut Going<'_>,
        hosting: &mut Option<Hosting>,
    ) -> Result<(), String> {
        let seat_count = i64::try_from(self.seats.len()).unwrap_or(i64::MAX);
        let per_pace = self.pace.seconds() / self.round.seconds();
        let first_round =
            ((self.start.0 - self.genesis - seat_count) / self.round.seconds()).max(0);
        for round in first_round.. {
            // Every pace / period-th round is the lattice (ARC-27 note, 2026-10-09; ARC-391).
            let lattice = round % per_pace == 0;
            for k in 0..self.seats.len() {
                let at = instant(
                    self.genesis,
                    i64::try_from(k).unwrap_or(0),
                    round,
                    self.round.seconds(),
                );
                // The occasions ordered before this consult go first, in time order, ties by roster (ARC-392).
                self.occasions_before((at.min(self.end), k), going, hosting)?;
                if at >= self.end {
                    return Ok(());
                }
                self.at_position((at, k), lattice, going, hosting)?;
            }
        }
        Ok(())
    }

    /// Everything seat `k` is consulted for at `at`: whatever it is owed there and, at a round's own instant
    /// (`lattice`: is it one, and does the lattice fall there), that round. One consult.
    fn at_position(
        &self,
        (at, k): Position,
        lattice: bool,
        going: &mut Going<'_>,
        hosting: &mut Option<Hosting>,
    ) -> Result<(), String> {
        let owed = going.begun.occasions.take((at, k));
        match hosting.as_mut().filter(|_| self.external.contains(&k)) {
            Some(hosting) => self.step_hosted((at, k), lattice, owed, going, hosting),
            None => self.in_process((at, k), lattice, owed, going),
        }
    }

    /// One consult of a seat `run` drives itself, at the lattice (`lattice`) or for what it is owed there —
    /// or nothing: a seat whose fallback chain ends at `none` is never consulted, nobody is asked for a stride
    /// (ARC-391), and one before this invocation's `start` was made by the invocation that recorded its fact.
    fn in_process(
        &self,
        (at, k): Position,
        lattice: bool,
        owed: Owed,
        going: &mut Going<'_>,
    ) -> Result<(), String> {
        let Some(model) = &self.models[k] else {
            return Ok(());
        };
        if (at, k) < self.start || !going.begun.occasions.calls(k, lattice, owed) {
            return Ok(());
        }
        self.reach(at, going)?;
        let asks = going.begun.occasions.asks(k, at, owed, lattice);
        if asks == Asks::NOTHING {
            return Ok(());
        }
        let elapsed = going.begun.occasions.elapsed(k, at, self.pace);
        self.consult((at, k), asks, elapsed, None)
            .run(&**model, self.seed, self.pace, going)
    }

    /// One step of a seat the cognition process hosts, at every step instant (Q-MA3b-1) and whenever its
    /// Person's state changes with time alone (D-MT2-7), and the consult of its fallback when it is handed back
    /// on the lattice.
    fn step_hosted(
        &self,
        (at, k): Position,
        lattice: bool,
        owed: Owed,
        going: &mut Going<'_>,
        hosting: &mut Hosting,
    ) -> Result<(), String> {
        if (at, k) < self.start {
            return Ok(());
        }
        self.reach(at, going)?;
        if owed.changed {
            going.begun.occasions.stepped(k);
        }
        let seat = &self.seats[k];
        let mut host = RunHost {
            begun: &mut *going.begun,
            tally: &mut *going.tally,
            seat,
            bucket: self.bucket(at),
            schedule: going.schedules[k].as_mut(),
        };
        let handback = hosting.step(&mut host, (k, seat, self.observers[k]), at)?;
        // A handback runs the fallback at this same instant, exactly as for a rule seat (§4.3): on the lattice.
        // It is journaled with each of the fallback's requests (MC-0).
        let (Some(handback), true, Some(model)) = (handback, lattice, &self.models[k]) else {
            return Ok(());
        };
        let fallback = Fallback {
            hosting,
            k,
            handback,
        };
        // An external seat's fallback is told one pace: the cognition process, not this loop, tracks it.
        self.consult((at, k), Asks::LATTICE, self.pace, Some(fallback))
            .run(&**model, self.seed, self.pace, going)
    }

    fn consult<'a>(
        &'a self,
        (at, k): Position,
        asks: Asks,
        elapsed: SimDuration,
        fallback: Option<Fallback<'a>>,
    ) -> Consult<'a> {
        Consult {
            seat: &self.seats[k],
            k,
            observer: self.observers[k],
            at,
            asks,
            elapsed,
            bucket: self.bucket(at),
            fallback,
        }
    }

    fn bucket(&self, at: i64) -> i64 {
        (at - self.genesis) / (BUCKET_DAYS * DAY)
    }

    /// Advances the world to `at`, printing the days it passes and counting what fired.
    fn reach(&self, at: i64, going: &mut Going<'_>) -> Result<(), String> {
        self.days_to(at, going.begun, going.tally, &mut going.next_day);
        let fired = going.begun.advance_to(WorldTime::from_seconds(at))?;
        going.tally.facts(&fired);
        Ok(())
    }

    /// Prints each day's line once the loop reaches its first instant.
    pub(super) fn days_to(&self, at: i64, begun: &Begun, tally: &Tally, next_day: &mut i64) {
        while *next_day <= self.days && self.genesis + *next_day * DAY <= at {
            tally.day(*next_day, begun.driven.revision());
            *next_day += 1;
        }
    }

    /// Runs every consult owed before `position`, in order; one at or after the end is the next invocation's.
    ///
    /// With a seat consulted on what its Person perceives, the world is stepped from one scheduled instant to
    /// the next, so that each fact is heard — and the channel asked again — before anything later happens.
    /// Without one it moves from consult to consult, as it always did.
    fn occasions_before(
        &self,
        position: Position,
        going: &mut Going<'_>,
        hosting: &mut Option<Hosting>,
    ) -> Result<(), String> {
        let watching = going.begun.occasions.watching();
        loop {
            going.begun.refresh_occasions()?;
            let owed = going
                .begun
                .occasions
                .first()
                .filter(|owed| *owed < position);
            let until = owed.map_or(position.0, |(at, _)| at);
            if watching
                && let Some(next) = going.begun.driven.world().next_instant()
                && next.seconds() < until
            {
                self.reach(next.seconds(), going)?;
                continue;
            }
            let Some((at, k)) = owed else {
                return Ok(());
            };
            if at >= self.end {
                return Ok(());
            }
            self.at_position((at, k), false, going, hosting)?;
        }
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
