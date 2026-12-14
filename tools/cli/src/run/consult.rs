//! One consult of one seat at one instant in `mineworld run`: observe, ask the model, dispatch what it asked.

use mineworld_contracts::{ActionId, ActionIntent, EntityId, EntityKey, SimDuration, WorldTime};
use mineworld_decision::{SeatModel, Seed};
use mineworld_presence::{PerceptionProvider, observe};

use super::{Begun, Tally};
use crate::scheduled::SeatSchedule;

/// Which consult this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// On the lattice: the scheduled acts, else `decide`, and the next stride when `decide` answers nothing
    /// for a walker (step-11 N-D13). A reply consult owed at the same instant is this one.
    Lattice,
    /// A reply consult one world second after a fact addressed the seat (`ARC-392`): `decide`, then the
    /// stride, never the scheduled acts, which run on the lattice only (`pr-scheduled-acts.md` §4.2).
    Reply,
    /// Between lattice instants, for a walker: only the next stride (SD-N15, SD-N16).
    Stride,
}

/// One consult of one seat at one instant: observe, ask the controller, dispatch what it asked.
pub(super) struct Consult<'a> {
    pub(super) seat: &'a EntityKey,
    /// The seat's roster index.
    pub(super) k: usize,
    pub(super) observer: EntityId,
    pub(super) at: i64,
    pub(super) kind: Kind,
    /// The world time since the seat's last deciding consult (`Consult::elapsed`, `ARC-392`).
    pub(super) elapsed: SimDuration,
    pub(super) bucket: i64,
    /// The run's stride cadence (`--stride`, `ARC-341`), told to the model as `Consult::stride`.
    pub(super) stride: SimDuration,
}

impl Consult<'_> {
    pub(super) fn run(
        &self,
        model: &dyn SeatModel,
        schedule: Option<&mut SeatSchedule>,
        seed: Seed,
        pace: SimDuration,
        begun: &mut Begun,
        tally: &mut Tally,
    ) -> Result<(), String> {
        let at = WorldTime::from_seconds(self.at);
        let borrowed: Vec<&dyn PerceptionProvider> =
            begun.providers.iter().map(AsRef::as_ref).collect();
        let seen = observe(begun.driven.world(), self.observer, at, &borrowed);
        tally.consults += 1;
        // `elapsed` is the answer window and the initiative exposure; the pace is the lattice period, the
        // look-ahead of condition rungs (ARC-392).
        let asked = mineworld_decision::Consult {
            seed,
            elapsed: self.elapsed,
            period: pace,
            stride: self.stride,
            observation: &seen,
        };
        if self.kind != Kind::Stride {
            begun.replies.decided(self.k, self.at);
        }
        // On the lattice a seat with scheduled acts runs its band first (§4.2); strides are the model's alone.
        let decided = match (&schedule, self.kind) {
            (Some(schedule), Kind::Lattice) => {
                schedule
                    .band
                    .consult(model, &asked, true, &schedule.submitted)
                    .0
            }
            (_, Kind::Lattice | Kind::Reply) => model.decide(&asked).or_else(|| model.step(&asked)),
            (_, Kind::Stride) => model.step(&asked),
        };
        let Some(decided) = decided else {
            return Ok(());
        };
        let action = decided.payload().action_type().as_str().to_owned();
        let intent = ActionIntent::allocate(decided, ActionId::from_raw(begun.next_action), at);
        begun.next_action += 1;
        let dispatched = begun.dispatch(&intent, at)?;
        // Journaled whatever the world answered, so submitted as the journal will say on resume (D-SA-1).
        if let Some(schedule) = schedule {
            schedule.record(intent.payload(), at);
        }
        match dispatched {
            Some(dispatched) => tally.answered(self.seat, self.bucket, &action, &dispatched),
            None => tally.faults += 1,
        }
        Ok(())
    }
}
