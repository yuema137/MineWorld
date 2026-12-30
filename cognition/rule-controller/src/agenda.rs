//! The paced rule follows its day: where the observer's own Agenda says to be
//! (`step-09-social.md` §4.3.2, SD-15 as refined by QC-6; `DECISIONS.md` `ARC-32`).
//!
//! The schedule moves nobody; this is the controller choosing to walk where its day says, by asking
//! movement's `walk-to` for the agenda's place, then its strides one at a time — which is all a
//! schedule may ever cause. Movement plans the way, through as many doorways as it takes (`ARC-75`).
//! Read only from the observation (`ARC-27`):
//!
//! ```text
//! my own Agenda    disclosed to me by schedule: the place my day says, and for what
//! my location      where perception says I stand
//! my own walk      disclosed to me by movement: if it already goes there, nothing is asked again
//! ```
//!
//! When it sets out is `commute.rs`'s: one seeded delay for each part of the day, then certainly (`ARC-392`).
//!
//! An observation with no Agenda decides exactly what it decided before agendas existed: no draw is
//! taken and nothing is suppressed.

use mineworld_contracts::{Component, Observation};
use mineworld_schedule::Agenda;
use serde_json::Value;

/// The observer's own Agenda, decoded with schedule's type, if the observation discloses one.
pub(crate) fn own(observation: &Observation<Value>) -> Option<Agenda> {
    let me = observation.entity(observation.observer())?;
    let record = me
        .components()
        .iter()
        .find(|record| *record.component_type() == Agenda::COMPONENT_TYPE)?;
    serde_json::from_value(record.payload_for::<Agenda>().ok()?.clone()).ok()
}

/// Whether perception places the observer where the agenda says.
pub(crate) fn is_there(observation: &Observation<Value>, agenda: &Agenda) -> bool {
    observation
        .self_location()
        .is_some_and(|here| here.place() == agenda.place())
}
