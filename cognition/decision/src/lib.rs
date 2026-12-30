//! The decision-model extension point: how each seat decides, as a selectable, typed choice
//! (`docs/MODULE_SPEC.md` §5.1; `docs/DECISIONS.md` `ARC-84`, `ARC-85`).
//!
//! ```text
//! DecisionModel, SeatModel, Configured   the trait every in-process model implements, and what a
//!                                        host holds per seat (model.rs)
//! Seed, Consult                          what a consult is given besides the parameters
//! Draw, mix                              the seeded, counter-based draws (draw.rs)
//! PerHour, chance_ppm, check_period      initiative as a world-time rate, and its consult bound (rate.rs)
//! LeavesOwnWill                          a model that decides in a person's place (own_will.rs)
//! ModelParameters, bounded               typed, bounded parameters (parameters.rs)
//! file_schema                            decisions.yaml as JSON Schema, for the reference (schema.rs)
//! ActAdapter, ScheduledAct, Act          a scheduled act's adapter and its decoded runtime (act.rs)
//! ScheduledEntry                         one checked `scheduled:` act: instant, window, act (scheduled.rs)
//! ```
//!
//! A model is a Controller Pack's model, never a new pack type. It reads an `Observation` and returns at
//! most one `ActionRequest`; what it may attempt is whatever an installed System offered, revalidated at
//! dispatch, so no model can grant itself an action (`INV-10`). The rule controller is the first model
//! (`rule`), and with no decision list every seat is `rule` and every byte of every world as before.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod act;
mod draw;
mod format;
mod json;
mod model;
mod models;
mod own_will;
mod parameters;
mod rate;
mod read;
mod resolve;
mod schedule_json;
mod scheduled;
mod schema;

pub use act::{Act, ActAdapter, ActRefusal, ScheduledAct};
pub use draw::{Draw, mix};
pub use format::{ClassRef, JsonObject, PolicyId, Position, Roster, ScopeId, SeatEntry};
pub use json::{
    JSON_FORMAT, MemoryPolicyChoiceJson, MemoryScopeChoiceJson, ModelJson, ResolvedDecisionsJson,
    SeatJson, SourceSpanJson,
};
pub use mineworld_sdk::Package;
pub use model::{
    Configured, Consult, DecisionModel, Lattice, ModelId, Occasions, Outlook, SeatModel, Seed,
    answerable_from, occasion_instant, occasion_lookback,
};
pub use models::{Catalog, Decoded};
pub use own_will::LeavesOwnWill;
pub use parameters::{ModelParameters, bounded};
pub use rate::{CadenceTooSlow, MILLION, PerHour, chance_ppm, check_period, longest_gap};
pub use read::{CHAIN_LINKS, DecisionList, DecisionsError, Fallback, MemoryChoice};
pub use resolve::{
    MemoryPolicyChoice, Origin, ResolvedDecisions, ResolvedSeat, SeatOverride, Source, SourceSpan,
};
pub use schedule_json::ScheduledActJson;
pub use scheduled::{DAY_SECONDS, ScheduledEntry, WINDOW_DEFAULT, WINDOW_MAX, WINDOW_MIN};
pub use schema::file_schema;

/// What the [`models!`] macro expands to. Not part of the API.
#[doc(hidden)]
pub mod __private {
    pub use schemars;
    pub use serde::de::{Deserializer, Error as DeError};
    /// An act's fields, as the catalog hands them to an adapter.
    pub type JsonMap = serde_json::Map<String, serde_json::Value>;
}

#[cfg(test)]
mod draw_tests;

#[cfg(test)]
mod own_will_tests;

#[cfg(test)]
mod parameters_tests;

#[cfg(test)]
mod rate_tests;

#[cfg(test)]
mod read_tests;
