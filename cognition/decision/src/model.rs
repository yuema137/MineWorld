//! The trait every in-process decision model implements, and the object-safe form a host holds.
//!
//! ```text
//! DecisionModel        a model type: an id, a package, typed parameters, decide — pure, &self
//! Configured<M>        that model with the parameters a decision list gave it
//! SeatModel            what a host holds per seat: Arc<dyn SeatModel>, built by the installed set
//! ```
//!
//! `DecisionModel` has a constant and an associated type, so it is not object-safe; a host never names a
//! model type, only `SeatModel` (`pr-dl-a-decision-list.md` SD-DLa-1).

use core::fmt;
use std::sync::Arc;

use mineworld_contracts::{
    ActionRequest, EntityId, EventEnvelope, Observation, SimDuration, SystemId, WorldTime,
};
use mineworld_sdk::Package;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::parameters::ModelParameters;
use crate::rate::PerHour;

/// The run's seed, the same for every seat. Every draw a model takes is mixed from it ([`crate::Draw`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Seed(u64);

impl Seed {
    /// A seed.
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }

    /// Its value.
    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// What every consult is given besides the model's parameters: host context, never preferences.
#[derive(Debug, Clone, Copy)]
pub struct Consult<'a> {
    /// The run's seed.
    pub seed: Seed,
    /// The world time since this seat's previous consult, lattice or reply (`ARC-392`): both the answer
    /// window `(t − elapsed, t]` and the exposure `Δt` every initiative chance is derived from
    /// ([`crate::chance_ppm`]). Consecutive consults' windows tile time, so each line lies in exactly one
    /// window and each second of initiative exposure is counted once. A seat's first consult is given one
    /// [`Consult::period`].
    pub elapsed: SimDuration,
    /// The host's lattice period: the longest it waits before consulting this seat again. The look-ahead
    /// of condition rungs ("would waiting until the next consult make me late?"); never an answer window
    /// and never an exposure, which are [`Consult::elapsed`] (`ARC-392`; it replaces the old `pace`).
    pub period: SimDuration,
    /// What the seat perceives now, and nothing else (`INV-13`).
    pub observation: &'a Observation<Value>,
}

/// A decision model's id, as `decisions.yaml` names it: the identifier rule of a system id (lowercase
/// ASCII letters, digits, `-` and `_`, 1 to 64 bytes, no separator at either end).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct ModelId(SystemId);

impl ModelId {
    /// Validates an id.
    ///
    /// # Errors
    ///
    /// The identifier rule's refusal.
    pub fn new(value: impl Into<String>) -> Result<Self, mineworld_contracts::ContractError> {
        SystemId::new(value).map(Self)
    }

    /// The id as text.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl<'de> Deserialize<'de> for ModelId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::new(text.as_str()).map_err(|error| {
            serde::de::Error::custom(format!("'{text}' is not a model id: {error}"))
        })
    }
}

impl fmt::Display for ModelId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What a host consults a seat on, between its lattice consults (`ARC-398`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occasions {
    /// A fact that addresses the seat's Person ([`DecisionModel::addressed`]): the reply consults of
    /// `ARC-392`.
    Addressed,
    /// Every fact the seat's Person perceives, and every instant at which something they own, perceive or
    /// are offered changes with time alone (the host-only channel, `mineworld_presence::OccasionProvider`).
    Perceived,
}

/// Whether a host also consults a seat on its fixed rhythm, the lattice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lattice {
    /// Every pace, besides its occasions.
    On,
    /// On its occasions alone.
    Off,
}

/// How long saying a line takes in a world.
pub type Takes<'a> = dyn Fn(&str) -> SimDuration + 'a;

/// An in-process decision model: what a seat attempts, as a pure function of what it is given.
///
/// `&self`, no interior mutability (each model crate's `clippy.toml`), no clock, and no randomness but
/// [`crate::Draw`] over [`Consult::seed`]: what a model returns is a function of `(parameters, seed,
/// elapsed, period, observation)`, so a model rebuilt after a restart decides exactly as the one that died
/// (`DECISIONS.md` `ARC-27`). A model returns at most one request, which the world revalidates at
/// dispatch; its parameters change preferences among what the world offers, never what is offered.
pub trait DecisionModel: Default + Send + Sync + 'static {
    /// The id `decisions.yaml` names, such as `rule`. The installed set's guard test checks it against
    /// the identifier rule and refuses the reserved `none`.
    const ID: &'static str;
    /// The model crate's package identity (`DECISIONS.md` `ARC-53`): `mineworld_sdk::package!()`.
    const PACKAGE: Package;
    /// Typed, bounded parameters with defaults; `()` for none.
    type Parameters: ModelParameters;

    /// The consult: at most one request.
    fn decide(&self, parameters: &Self::Parameters, consult: &Consult<'_>)
    -> Option<ActionRequest>;

    // No `step`: a walk is strided by `movement` once a world second (`ARC-391`), never by a model.

    /// The largest sum of initiative rates that share one draw under `parameters` (`ARC-392`): a host refuses
    /// a consult period longer than `1 / this` ([`crate::check_period`]). [`PerHour::ZERO`] for a model that
    /// takes no initiative by chance.
    fn busiest_draw(&self, parameters: &Self::Parameters) -> PerHour;

    /// Whether `fact` addresses `observer`, this seat's Person, as a stimulus its reactive rungs answer (a
    /// line said to them, an invitation to them), and if so the instant the stimulus is complete: a line's
    /// end (`spoke.until`, CC-d `ARC-393`), or the fact's own instant for one that takes no time. A host then
    /// gives the seat a reply consult ([`occasion_instant`]). The model's to say, so no host or server learns
    /// conversation vocabulary (`ARC-392`). A pure function of the fact, so a resumed host recomputes it from
    /// the log.
    fn addressed(
        &self,
        parameters: &Self::Parameters,
        observer: EntityId,
        fact: &EventEnvelope,
    ) -> Option<WorldTime>;

    /// How many remembered lines of one speaker this model counts to decide what to say, 0 for a model that
    /// counts none. A host refuses a world in which the seat's Person remembers no more lines than this: the
    /// count could never pass its end (`ARC-423`).
    fn lines_counted(&self, _parameters: &Self::Parameters) -> usize {
        0
    }

    /// `parameters` for a world where a silence longer than `gap` ends a talk and a line takes as long as `takes` says, or
    /// none for a model to which that says nothing. The world's own numbers, so no decision list states a second one
    /// (`ARC-423`).
    fn in_a_world(
        &self,
        _parameters: &Self::Parameters,
        _gap: SimDuration,
        _takes: &Takes<'_>,
    ) -> Option<Self::Parameters> {
        None
    }

    /// What this model is consulted on. [`Occasions::Addressed`] unless the model says otherwise.
    fn occasions(&self, _parameters: &Self::Parameters) -> Occasions {
        Occasions::Addressed
    }

    /// Whether this model needs the lattice. [`Lattice::On`] unless the model says otherwise: a model whose
    /// initiative is a rate must be asked often enough to exercise it. Only a model consulted on
    /// [`Occasions::Perceived`] may turn it off.
    fn lattice(&self, _parameters: &Self::Parameters) -> Lattice {
        Lattice::On
    }
}

/// The object-safe form a host holds per seat: a model with its decoded parameters.
pub trait SeatModel: Send + Sync {
    /// The model's id.
    fn id(&self) -> &ModelId;

    /// [`DecisionModel::decide`] with this seat's parameters.
    fn decide(&self, consult: &Consult<'_>) -> Option<ActionRequest>;

    /// [`DecisionModel::busiest_draw`] with this seat's parameters.
    fn busiest_draw(&self) -> PerHour;

    /// [`DecisionModel::addressed`] with this seat's parameters.
    fn addressed(&self, observer: EntityId, fact: &EventEnvelope) -> Option<WorldTime>;

    /// [`DecisionModel::lines_counted`] with this seat's parameters.
    fn lines_counted(&self) -> usize;

    /// This seat's model in a world where a silence longer than `gap` ends a talk ([`DecisionModel::in_a_world`]).
    fn in_a_world(&self, gap: SimDuration, takes: &Takes<'_>) -> Option<Arc<dyn SeatModel>>;

    /// [`DecisionModel::occasions`] with this seat's parameters.
    fn occasions(&self) -> Occasions;

    /// [`DecisionModel::lattice`] with this seat's parameters.
    fn lattice(&self) -> Lattice;
}

/// `SeatModel` stays object-safe: a host holds `Arc<dyn SeatModel>`, and this line stops compiling first.
const _: Option<&dyn SeatModel> = None;

/// A model with the parameters a decision list gave it.
#[derive(Debug, Clone)]
pub struct Configured<M: DecisionModel> {
    model: M,
    parameters: M::Parameters,
    id: ModelId,
}

impl<M: DecisionModel> Configured<M> {
    /// `M` with `parameters`.
    ///
    /// # Panics
    ///
    /// When `M::ID` breaks the identifier rule — which the installed set's guard test refuses before any
    /// build ships.
    pub fn new(parameters: M::Parameters) -> Self {
        Self {
            model: M::default(),
            parameters,
            id: ModelId::new(M::ID).unwrap_or_else(|error| panic!("model id '{}': {error}", M::ID)),
        }
    }

    /// The parameters.
    pub const fn parameters(&self) -> &M::Parameters {
        &self.parameters
    }
}

impl<M: DecisionModel> Default for Configured<M> {
    fn default() -> Self {
        Self::new(M::Parameters::default())
    }
}

impl<M: DecisionModel> SeatModel for Configured<M> {
    fn id(&self) -> &ModelId {
        &self.id
    }

    fn decide(&self, consult: &Consult<'_>) -> Option<ActionRequest> {
        self.model.decide(&self.parameters, consult)
    }

    fn busiest_draw(&self) -> PerHour {
        self.model.busiest_draw(&self.parameters)
    }

    fn addressed(&self, observer: EntityId, fact: &EventEnvelope) -> Option<WorldTime> {
        self.model.addressed(&self.parameters, observer, fact)
    }

    fn lines_counted(&self) -> usize {
        self.model.lines_counted(&self.parameters)
    }

    fn in_a_world(&self, gap: SimDuration, takes: &Takes<'_>) -> Option<Arc<dyn SeatModel>> {
        let parameters = self.model.in_a_world(&self.parameters, gap, takes)?;
        Some(Arc::new(Self::new(parameters)))
    }

    fn occasions(&self) -> Occasions {
        self.model.occasions(&self.parameters)
    }

    fn lattice(&self) -> Lattice {
        self.model.lattice(&self.parameters)
    }
}

/// The first instant a stimulus begun at `begun` and complete at `complete` can be answered: `max(begun + 1,
/// complete)`. A line cannot be answered while it is being said, because its speaker holds the floor (CC-d,
/// `ARC-393`), and nothing is answered at its own instant (`ARC-392`, Q-RP-6).
///
/// One rule for the host, which consults the seat then ([`occasion_instant`]), and for a model, which finds the lines
/// that became answerable since its last consult by it. Were the model to go by a line's beginning instead, a consult
/// that came while the line was being said would use the line up, and it would never be answered (issue #873).
pub fn answerable_from(begun: WorldTime, complete: WorldTime) -> WorldTime {
    WorldTime::from_seconds(begun.seconds().saturating_add(1)).max(complete)
}

/// The instant a host consults a seat because of `fact`, or `None` when the fact calls for no consult. The one
/// place it is decided, for `run` and the server alike; the time scale never enters.
///
/// ```text
/// Addressed   a fact that addresses the seat's Person ([`SeatModel::addressed`]): when the stimulus is
///             complete — a line's end, `until` (CC-d, `ARC-393`) — and never sooner than one world second
///             after the fact (`ARC-392`, Q-RP-6): `max(h + 1, until)`
/// Perceived   any fact handed to it, which the host has judged perceived (`admits`): `h + 1` (`ARC-398`).
///             A line is perceived as it starts; its end is an instant of the host-only channel
/// ```
pub fn occasion_instant(
    model: &dyn SeatModel,
    observer: EntityId,
    fact: &EventEnvelope,
) -> Option<WorldTime> {
    match model.occasions() {
        Occasions::Perceived => Some(answerable_from(fact.at(), fact.at())),
        Occasions::Addressed => {
            let complete = model.addressed(observer, fact)?;
            Some(answerable_from(fact.at(), complete))
        }
    }
}

/// How long before a resumed host's first instant a fact may have been recorded and still owe a consult
/// at or after that instant: the longest gap [`occasion_instant`] puts between a fact and its consult — one world
/// second (`ARC-392`), or the longest line the world allows, `longest_line` (the conversation pack's
/// `max_line_duration`, CC-d `ARC-393`), whichever is longer. The one place a resume's look-back is decided; a
/// host passes the world's own maximum, never a constant.
pub fn occasion_lookback(longest_line: SimDuration) -> SimDuration {
    SimDuration::from_seconds(longest_line.seconds().max(1))
}
