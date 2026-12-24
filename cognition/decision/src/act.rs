//! A scheduled act's adapter: what a decision list's `scheduled:` entry may ask a seat to do at a set
//! instant, as an installed, typed choice (`docs/MODULE_SPEC.md` §4.1; `pr-scheduled-acts.md` §§4.1,
//! 4.3b).
//!
//! ```text
//! ActAdapter      an act type: the action type it is named by, its package, its fields' decoder and
//!                 schema — one line per act in `cognition/installed`
//! ScheduledAct    one decoded act, as the band drives it: the request, whether it is offered, whether
//!                 the world shows it done, whether a dispatched request was it
//! Act             a decoded act with its canonical fields, for the digest and `decisions --json`
//! ```
//!
//! The adapters live beside the System Packs whose published types they build requests from
//! (`cognition/scheduled`), never here: this crate resolves configuration and names no System Pack. The
//! traits are declared here, as `DecisionModel` is, so the reader can hand an act's fields to the
//! build's catalog and a host can drive the result without naming an adapter type.

use core::fmt;
use std::sync::Arc;

use mineworld_contracts::{ActionRecord, ActionRequest, EntityId, Observation, WorldTime};
use mineworld_sdk::Package;
use schemars::{Schema, SchemaGenerator};
use serde_json::{Map, Value};

/// One decoded act: pure, `&self`, no clock and no state, so a band built after a restart decides
/// exactly as the one that died (`ARC-27`).
pub trait ScheduledAct: fmt::Debug + Send + Sync {
    /// The request the seat `actor` makes to perform the act.
    fn request(&self, actor: EntityId) -> ActionRequest;

    /// Whether the world offers the act to this seat now (`INV-10`: the world decides what may be
    /// attempted; an act that is not offered is not tried).
    fn offered(&self, observation: &Observation<Value>) -> bool;

    /// Whether this seat's own observation shows the act done at or after `since`, the act's instant.
    /// Read from the world, never from controller state, so it holds across a restart.
    fn done(&self, observation: &Observation<Value>, since: WorldTime) -> bool;

    /// Whether `record`, a request this seat dispatched, is this act: how a host rebuilds the acts a
    /// seat has already submitted from durable records (`pr-scheduled-acts.md` D-SA-1).
    fn realised_by(&self, record: &ActionRecord) -> bool;

    /// The window bound this act sets, in minutes: `window_minutes` must be **less** than it, or `None`
    /// for no bound beyond the generic one. A `publish-notice` returns its validity, so a copy posted
    /// earlier in the window is still current at every later consult in it (§4.1).
    fn window_below(&self) -> Option<u32>;

    /// The key two acts of one seat may not share while their windows overlap, or `None`. A
    /// `publish-notice` returns its topic: the board keeps only the newest notice of each (topic,
    /// publisher), so a second act on the topic inside the first's window would supersede it (§4.1,
    /// red team 799 R1(a)).
    fn exclusive_key(&self) -> Option<String>;
}

/// A refusal of an act's own fields: which field, when one is to blame, and why. The reader positions
/// it at that field's key, else at the act.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActRefusal {
    /// The field to blame, as written.
    pub field: Option<String>,
    /// What was wrong.
    pub detail: String,
}

impl ActRefusal {
    /// A refusal naming `field`.
    pub fn at(field: &str, detail: impl Into<String>) -> Self {
        Self {
            field: Some(field.to_owned()),
            detail: detail.into(),
        }
    }

    /// A refusal of the act as a whole.
    pub fn whole(detail: impl Into<String>) -> Self {
        Self {
            field: None,
            detail: detail.into(),
        }
    }
}

/// An act type a build installs: one `act Name => crate::Type,` line in `cognition/installed`.
pub trait ActAdapter: 'static {
    /// The act's name in `decisions.yaml`: the action type it requests, such as `publish-notice`.
    const ID: &'static str;
    /// The adapter crate's package identity (`ARC-53`).
    const PACKAGE: Package;

    /// Decodes and bounds the act's own fields (every key of the act but `day`, `at`, `act` and
    /// `window_minutes`), refusing an unknown key, a missing field and a value out of its bound.
    ///
    /// # Errors
    ///
    /// The first refusal, naming its field.
    fn decode(fields: &Map<String, Value>) -> Result<Act, ActRefusal>;

    /// The act's own fields as JSON Schema, for the generated reference (`ARC-90`).
    fn schema(generator: &mut SchemaGenerator) -> Schema;
}

/// A decoded act: the adapter's runtime and its fields in canonical form.
#[derive(Clone)]
pub struct Act {
    name: &'static str,
    act: Arc<dyn ScheduledAct>,
    /// The fields as the adapter writes them back: typed, defaults applied, keys sorted.
    fields: Map<String, Value>,
}

impl Act {
    /// The act `name` (its adapter's `ID`), driven by `act`, written back as `fields`.
    pub fn new(name: &'static str, act: Arc<dyn ScheduledAct>, fields: Map<String, Value>) -> Self {
        Self { name, act, fields }
    }

    /// The act's name: the action type it requests.
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The runtime the band drives.
    pub fn act(&self) -> &dyn ScheduledAct {
        &*self.act
    }

    /// The fields in canonical form, for the digest and `decisions --json`.
    pub const fn fields(&self) -> &Map<String, Value> {
        &self.fields
    }
}

impl fmt::Debug for Act {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {:?}", self.name, self.fields)
    }
}

impl PartialEq for Act {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.fields == other.fields
    }
}
