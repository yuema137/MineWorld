//! A model that decides in a person's place leaves the person's own will alone (`DECISIONS.md` `ARC-407`).
//!
//! ```text
//! who      a seat assigned an external model, driven by its fallback; a seat a connection has driven and left
//! what     the acts the installed Systems declare (`System::own_will`): this crate names none of them
//! how      `decide` sees the observation without those offers, so the model makes its next choice
//! same     id, busiest_draw, addressed, lines_counted, occasions and lattice are the model's own: when the seat is consulted
//!          does not move
//! ```

use std::collections::BTreeSet;
use std::sync::Arc;

use mineworld_contracts::{
    ActionRequest, ActionTypeId, Affordance, EntityId, EventEnvelope, Observation, SimDuration,
    WorldTime,
};
use serde_json::Value;

use crate::model::{Consult, Lattice, ModelId, Occasions, SeatModel, Takes};
use crate::rate::PerHour;

/// `model`, never shown an offer of the declared acts.
pub struct LeavesOwnWill {
    model: Arc<dyn SeatModel>,
    acts: BTreeSet<ActionTypeId>,
}

impl LeavesOwnWill {
    /// `model`, leaving `acts` alone.
    pub fn new(model: Arc<dyn SeatModel>, acts: impl IntoIterator<Item = ActionTypeId>) -> Self {
        Self {
            model,
            acts: acts.into_iter().collect(),
        }
    }

    /// The observation without the declared offers; `None` when it has none, so nothing is copied.
    fn without(&self, observation: &Observation<Value>) -> Option<Observation<Value>> {
        if !observation
            .affordances()
            .iter()
            .any(|offer| self.is_declared(offer))
        {
            return None;
        }
        let kept = observation
            .affordances()
            .iter()
            .filter(|offer| !self.is_declared(offer))
            .cloned()
            .collect();
        Some(observation.clone().offering(kept))
    }

    fn is_declared(&self, offer: &Affordance<Value>) -> bool {
        self.acts.contains(offer.action_type())
    }
}

impl SeatModel for LeavesOwnWill {
    fn id(&self) -> &ModelId {
        self.model.id()
    }

    fn decide(&self, consult: &Consult<'_>) -> Option<ActionRequest> {
        match self.without(consult.observation) {
            None => self.model.decide(consult),
            Some(observation) => self.model.decide(&Consult {
                observation: &observation,
                ..*consult
            }),
        }
    }

    fn busiest_draw(&self) -> PerHour {
        self.model.busiest_draw()
    }

    fn addressed(&self, observer: EntityId, fact: &EventEnvelope) -> Option<WorldTime> {
        self.model.addressed(observer, fact)
    }

    fn lines_counted(&self) -> usize {
        self.model.lines_counted()
    }

    fn in_a_world(&self, gap: SimDuration, takes: &Takes<'_>) -> Option<Arc<dyn SeatModel>> {
        Some(Arc::new(Self {
            model: self.model.in_a_world(gap, takes)?,
            acts: self.acts.clone(),
        }))
    }

    fn occasions(&self) -> Occasions {
        self.model.occasions()
    }

    fn lattice(&self) -> Lattice {
        self.model.lattice()
    }
}
