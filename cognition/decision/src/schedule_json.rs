//! A seat's scheduled acts as the cognition process reads them in `mineworld decisions --json` (format 4,
//! `pr-scheduled-acts.md` §4.3): the instant computed once here, so the LM seat's band and the
//! in-process band fire on the same `P` and window.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::json::SourceSpanJson;
use crate::scheduled::ScheduledEntry;

/// One scheduled act.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduledActJson {
    /// The act's name: the action type it requests (`publish-notice`).
    pub act: String,
    /// The absolute world day.
    pub day: u32,
    /// The time of day, `HH:MM`.
    pub at: String,
    /// The instant `P = day·86 400 + at`, in world seconds.
    pub instant: i64,
    /// The firing window `W`, in minutes: the act may fire at `t` with `P ≤ t ≤ P + 60·W`.
    pub window_minutes: u32,
    /// The act's own fields, as its adapter writes them back (typed, keys sorted).
    pub fields: Map<String, Value>,
    /// Where the act was written.
    pub source: SourceSpanJson,
}

impl ScheduledActJson {
    /// `entry`, written in the file `file`.
    pub fn of(entry: &ScheduledEntry, file: &str) -> Self {
        Self {
            act: entry.act.name().to_owned(),
            day: entry.day,
            at: entry.clock(),
            instant: entry.instant().seconds(),
            window_minutes: entry.window_minutes,
            fields: entry.act.fields().clone(),
            source: SourceSpanJson {
                file: file.to_owned(),
                line: entry.at.line,
                column: entry.at.column,
            },
        }
    }
}
