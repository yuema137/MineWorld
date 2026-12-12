//! `run`'s world as the lockstep host sees it (`lockstep::Host`, `ARC-383`): one external seat's instant goes through
//! the same advance, perception, allocation and dispatch as a rule seat's consult in `run.rs`.

use mineworld_contracts::{ActionId, ActionIntent, ActionRequest, EntityId, EntityKey, WorldTime};
use mineworld_presence::{PerceptionProvider, observe};
use mineworld_server::{RefusalCode, WireObservation, WirePayload};

use super::{Begun, Tally};
use crate::lockstep::{Host, PerceivedSlice, frames::Answered};
use crate::scheduled::SeatSchedule;

/// The run's world as one external seat's instant sees it (`lockstep::Host`): the same advance, perception,
/// allocation and dispatch a rule seat's consult goes through.
pub(super) struct RunHost<'a> {
    pub(super) begun: &'a mut Begun,
    pub(super) tally: &'a mut Tally,
    pub(super) seat: &'a EntityKey,
    pub(super) bucket: i64,
    /// The seat's scheduled acts, when it has any: a request the cognition process makes that realises one is
    /// submitted, as the journal will say on resume (`pr-scheduled-acts.md` D-SA-1).
    pub(super) schedule: Option<&'a mut SeatSchedule>,
}

impl Host for RunHost<'_> {
    fn advance_to(&mut self, at: WorldTime) -> Result<(), String> {
        let fired = self.begun.advance_to(at)?;
        self.tally.facts(&fired);
        Ok(())
    }

    fn observe(&self, observer: EntityId, at: WorldTime) -> WireObservation {
        let borrowed: Vec<&dyn PerceptionProvider> =
            self.begun.providers.iter().map(AsRef::as_ref).collect();
        observe(self.begun.driven.world(), observer, at, &borrowed)
    }

    fn submit(
        &mut self,
        observer: EntityId,
        request: &ActionRequest<WirePayload>,
        at: WorldTime,
    ) -> Result<Answered, String> {
        let refused = |code, detail: String| Answered::Refused {
            code,
            detail: Some(detail),
        };
        let request = match mineworld_server::protocol::into_kernel_request(request) {
            Ok(request) => request,
            Err(error) => return Ok(refused(RefusalCode::MalformedFrame, error.to_string())),
        };
        // The authority rule the server applies to every request (`NETWORKING.md` §2).
        if request.actor() != observer {
            return Ok(refused(
                RefusalCode::ActorNotObserver,
                "a controller acts only as its own seat's person".to_owned(),
            ));
        }
        let action = request.action_type().as_str().to_owned();
        let action_id = ActionId::from_raw(self.begun.next_action);
        let intent = ActionIntent::allocate(request, action_id, at);
        self.begun.next_action += 1;
        let dispatched = self.begun.dispatch(&intent, at)?;
        if let Some(schedule) = self.schedule.as_deref_mut() {
            schedule.record(intent.payload(), at);
        }
        match dispatched {
            Some(dispatched) => {
                let result = dispatched.result().clone();
                self.tally
                    .answered(self.seat, self.bucket, &action, &dispatched);
                Ok(Answered::Result { action_id, result })
            }
            None => {
                self.tally.faults += 1;
                Ok(refused(
                    RefusalCode::DispatchFailed,
                    "a system broke its own contract".to_owned(),
                ))
            }
        }
    }

    fn perceived(&mut self, k: usize) -> Result<PerceivedSlice, String> {
        self.begun
            .hearing
            .as_mut()
            .map_or(Ok((Vec::new(), None)), |hearing| hearing.take(k))
    }
}
