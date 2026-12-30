//! This pack's payload encoding: JSON, its own (see conversation's `codec.rs`).

use mineworld_contracts::{Action, ActionRecord, ContractError, Event, EventRecord};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// Encodes a payload or a state this pack declared; infallible for its structs of ids, strings and integers.
pub(crate) fn encode<T: Serialize>(value: &T) -> Vec<u8> {
    serde_json::to_vec(value).expect("this pack's payloads are JSON-representable by construction")
}

/// Reads one of this pack's event payloads as `E`, through `payload_for`.
pub(crate) fn event_payload<E: Event + DeserializeOwned>(
    record: &EventRecord,
) -> Result<E, ContractError> {
    let payload = record.payload_for::<E>()?;
    serde_json::from_slice(payload).map_err(|_| ContractError::EventTypeMismatch {
        expected: E::EVENT_TYPE,
        actual: record.event_type().clone(),
    })
}

/// Reads one of this pack's action payloads as `A`.
pub(crate) fn action_payload<A: Action + DeserializeOwned>(
    record: &ActionRecord,
) -> Result<A, ContractError> {
    let payload = record.payload_for::<A>()?;
    serde_json::from_slice(payload).map_err(|_| ContractError::ActionTypeMismatch {
        expected: A::ACTION_TYPE,
        actual: record.action_type().clone(),
    })
}
