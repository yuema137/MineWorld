//! The scheduled band: what a host runs before a seat's decision model at a lattice consult
//! (`pr-scheduled-acts.md` §4.2, ruling D-SA-1).
//!
//! ```text
//! 1  due        the seat's acts with P ≤ t ≤ P + W, earliest by (P, list order)
//! 2  skipped    an act this seat already submitted (D-SA-1: its outcome is the world's, a refusal final)
//!               or that its own observation shows done since P
//! 3  offered    the first remaining act, if the world offers it now → its request
//! 4  otherwise  (none remains, or the first is not offered) the seat's model decides, unchanged
//! ```
//!
//! The band is a pure function of (schedule, observation, acts already submitted): no clock, no state of
//! its own. The host supplies the submitted acts from durable records — `run` and the in-server
//! controller from the journal, through [`Scheduled::realised`] — so a resumed run decides exactly as an
//! uninterrupted one. It runs at lattice consults only: a walk's next stride ([`Scheduled::step`]) is the
//! model's alone.

use std::collections::BTreeSet;

use mineworld_contracts::{ActionRecord, ActionRequest, Observation, SimDuration, WorldTime};
use mineworld_decision::{Consult, ScheduledEntry, SeatModel};
use serde_json::Value;

/// The acts of one seat already submitted, by their index in its schedule (D-SA-1).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Submitted(BTreeSet<usize>);

impl Submitted {
    /// None yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Act `index` was submitted.
    pub fn insert(&mut self, index: usize) {
        self.0.insert(index);
    }

    /// Whether act `index` was submitted.
    pub fn contains(&self, index: usize) -> bool {
        self.0.contains(&index)
    }

    /// The submitted acts' indices, ascending.
    pub fn indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.iter().copied()
    }
}

/// One seat's schedule, as the band drives it.
#[derive(Debug, Clone)]
pub struct Scheduled {
    acts: Vec<ScheduledEntry>,
    /// Indices into `acts`, by (P, list order).
    order: Vec<usize>,
}

impl Scheduled {
    /// The band over `acts` (a resolved seat's `scheduled`, in list order); `None` when there are none, so a
    /// host wraps only the seats that have acts and every other seat decides exactly as before.
    pub fn new(acts: Vec<ScheduledEntry>) -> Option<Self> {
        if acts.is_empty() {
            return None;
        }
        let mut order: Vec<usize> = (0..acts.len()).collect();
        order.sort_by_key(|&index| (acts[index].instant(), index));
        Some(Self { acts, order })
    }

    /// The acts, in list order.
    pub fn acts(&self) -> &[ScheduledEntry] {
        &self.acts
    }

    /// The shortest firing window among the acts: a lattice whose pace is longer could miss one (§4.1).
    pub fn shortest_window(&self) -> Option<(SimDuration, &ScheduledEntry)> {
        self.acts
            .iter()
            .map(|act| (act.window(), act))
            .min_by_key(|(window, _)| window.seconds())
    }

    /// The act to perform now, with its index (§4.2 steps 1–4): the earliest due act, by (P, list order), that
    /// is neither submitted nor done — and only if the world offers it. When that act is not offered, nothing:
    /// the seat's model decides, and no later act is fired in its place (red team 807 N3; the frozen text).
    pub fn due(
        &self,
        observation: &Observation<Value>,
        submitted: &Submitted,
    ) -> Option<(usize, ActionRequest)> {
        let now = observation.at();
        let index = self
            .order
            .iter()
            .copied()
            .filter(|&index| self.acts[index].covers(now))
            .filter(|&index| !submitted.contains(index))
            .find(|&index| {
                let entry = &self.acts[index];
                !entry.act.act().done(observation, entry.instant())
            })?;
        let act = self.acts[index].act.act();
        act.offered(observation)
            .then(|| (index, act.request(observation.observer())))
    }

    /// A lattice consult: the band, else the seat's model (and, for a walker the model leaves idle, its next
    /// stride, as every host asks). Returns the request and, when the band made it, the act's index.
    pub fn decide(
        &self,
        model: &dyn SeatModel,
        consult: &Consult<'_>,
        submitted: &Submitted,
    ) -> (Option<ActionRequest>, Option<usize>) {
        match self.due(consult.observation, submitted) {
            Some((index, request)) => (Some(request), Some(index)),
            None => (model.decide(consult).or_else(|| model.step(consult)), None),
        }
    }

    /// A stride consult: the model's next stride only; the band never runs between lattice instants.
    pub fn step(model: &dyn SeatModel, consult: &Consult<'_>) -> Option<ActionRequest> {
        model.step(consult)
    }

    /// One consult as `run` makes it: [`Scheduled::decide`] on the lattice, [`Scheduled::step`] between lattice
    /// instants. The host's one entry, so the stride rule the shared vectors pin is the one `run` follows.
    pub fn consult(
        &self,
        model: &dyn SeatModel,
        consult: &Consult<'_>,
        lattice: bool,
        submitted: &Submitted,
    ) -> (Option<ActionRequest>, Option<usize>) {
        if lattice {
            self.decide(model, consult, submitted)
        } else {
            (Self::step(model, consult), None)
        }
    }

    /// The act a request this seat dispatched at `at` realises, if any (D-SA-1): the first act, by (P, list
    /// order), whose window covers `at`, not yet submitted, whose adapter recognises the request. A host calls
    /// it on every dispatched request of the seat — live, and over the journal on resume.
    pub fn realised(
        &self,
        record: &ActionRecord,
        at: WorldTime,
        submitted: &Submitted,
    ) -> Option<usize> {
        self.order.iter().copied().find(|&index| {
            let entry = &self.acts[index];
            entry.covers(at) && !submitted.contains(index) && entry.act.act().realised_by(record)
        })
    }
}
