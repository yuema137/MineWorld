//! For tests: what somebody is told about what was said to them.

use std::collections::BTreeMap;

use mineworld_contracts::{ComponentRecord, EntityId};
use mineworld_conversation::{ConversationHistory, DisclosedHistory, Heard, Running};
use serde_json::Value;

/// `me`'s record when `heard` was said to them and every one of those conversations still runs, with the other's line as
/// its latest: each line waits for an answer.
pub(crate) fn waiting(me: EntityId, heard: &[Heard]) -> ComponentRecord<Value> {
    let mut history = ConversationHistory::default();
    let mut running = BTreeMap::new();
    for line in heard {
        history.remember(line.clone());
        running.insert(
            line.speaker().entity_id(),
            Running {
                with: line.speaker(),
                until: line.until(),
            },
        );
    }
    let told = DisclosedHistory {
        history,
        conversations: running.into_values().collect(),
    };
    ComponentRecord::new::<ConversationHistory>(me, serde_json::to_value(told).expect("serializes"))
}
