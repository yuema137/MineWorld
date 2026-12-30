//! One consult of one seat at one instant in `mineworld run`: observe, ask the model, dispatch what it asked.

use mineworld_contracts::{
    ActionId, ActionIntent, ActionResult, EntityId, EntityKey, SimDuration, WorldTime,
};
use mineworld_decision::{SeatModel, Seed};
use mineworld_server::{Perception, PerceptionContext};

use super::occasions::Asks;
use super::schedule::Going;
use crate::lockstep::{Hosting, frames::Handback};

/// One consult of one seat at one instant: observe, ask the controller, dispatch what it asked.
pub(super) struct Consult<'a> {
    pub(super) seat: &'a EntityKey,
    /// The seat's roster index.
    pub(super) k: usize,
    pub(super) observer: EntityId,
    pub(super) at: i64,
    /// Its scheduled acts, its model, or both.
    pub(super) asks: Asks,
    /// The world time since the seat's last deciding consult (`Consult::elapsed`, `ARC-392`).
    pub(super) elapsed: SimDuration,
    pub(super) bucket: i64,
    /// After a handback of a hosted seat: where its fallback's requests are journaled, and why (MC-0).
    pub(super) fallback: Option<Fallback<'a>>,
}

/// A hosted seat's handback, for the journal row each request of its fallback gets before dispatch (MC-0).
pub(super) struct Fallback<'a> {
    pub(super) hosting: &'a mut Hosting,
    pub(super) k: usize,
    pub(super) handback: Handback,
}

impl Consult<'_> {
    pub(super) fn run(
        self,
        model: &dyn SeatModel,
        seed: Seed,
        pace: SimDuration,
        going: &mut Going<'_>,
    ) -> Result<(), String> {
        let begun = &mut *going.begun;
        let tally = &mut *going.tally;
        let schedule = going.schedules[self.k].as_mut();
        let at = WorldTime::from_seconds(self.at);
        let context = PerceptionContext::new(begun.driven.world(), self.observer, at, &[]);
        let seen = begun.perception.observe(&context);
        tally.consults += 1;
        // `elapsed` is the answer window and the initiative exposure; the pace is the lattice period, the
        // look-ahead of condition rungs (ARC-392).
        let asked = mineworld_decision::Consult {
            seed,
            elapsed: self.elapsed,
            period: pace,
            observation: &seen,
        };
        if self.asks.model {
            begun.occasions.decided(self.k, self.at);
            tally.outlooks.saw(self.k, self.at, model.outlook(&asked));
        }
        // A seat with scheduled acts runs its band first (§4.2); a walk is movement's (ARC-391).
        // The band's index when a scheduled act, not the model, made the request.
        let (decided, scheduled) = match (&schedule, self.asks) {
            (
                Some(schedule),
                Asks {
                    band: true,
                    model: true,
                },
            ) => schedule
                .band
                .consult(model, &asked, true, &schedule.submitted),
            (
                Some(schedule),
                Asks {
                    band: true,
                    model: false,
                },
            ) => schedule
                .band
                .due(&seen, &schedule.submitted)
                .map_or((None, None), |(index, request)| {
                    (Some(request), Some(index))
                }),
            (_, Asks { model: true, .. }) => (model.decide(&asked), None),
            (_, Asks { model: false, .. }) => (None, None),
        };
        let Some(decided) = decided else {
            return Ok(());
        };
        let action = decided.payload().action_type().as_str().to_owned();
        let id = ActionId::from_raw(begun.next_action);
        // A hosted seat's fallback request is journaled before it is dispatched, so the journal never misses one.
        if let Some(fallback) = self.fallback {
            let by = scheduled.map(|_| "scheduled");
            fallback
                .hosting
                .journal_fallback(fallback.k, id, self.at, fallback.handback, by)?;
        }
        let intent = ActionIntent::allocate(decided, id, at);
        begun.next_action += 1;
        let dispatched = begun.dispatch(&intent, at)?;
        // Journaled whatever the world answered, so submitted as the journal will say on resume (D-SA-1).
        if let Some(schedule) = schedule {
            schedule.record(intent.payload(), at);
        }
        let accepted = |result: &ActionResult| matches!(result, ActionResult::Accepted { .. });
        if !dispatched.as_ref().is_some_and(|it| accepted(it.result())) {
            begun.occasions.refused(self.k);
        }
        match dispatched {
            Some(dispatched) => tally.answered(self.seat, self.bucket, &action, &dispatched),
            None => tally.faults += 1,
        }
        Ok(())
    }
}
