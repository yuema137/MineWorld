//! The host journal of who drove a hosted seat's Person (MC-0, `mt-conversation.md` §8.2): `<save>/drivers.jsonl`.
//!
//! ```text
//! {"kind":"opened","next_action":"N","seats":[{"seat","entity","fallback"}…]}        once per invocation
//! {"kind":"fallback","action","seat","entity","at","driver":"fallback","model","cause","consult"}
//!                                                                                   every fallback request
//! ```
//!
//! After a handback, `run` drives the seat's Person with the seat's fallback model at the same instant (§4.3). Each
//! request that model makes is a row here, written and flushed **before** it is dispatched, keyed by the `ActionId`
//! `run` allocated — the `caused_by.action` of every fact it causes — with the handback's cause and the decision
//! record's consult number. The world does not know who drives a Person (`ENGINEERING_RULES.md` E-8): facts, the save
//! and observations are unchanged, and analysis joins them to this file by request id. A request the child submits
//! has no row; it is the hosted model's.
//!
//! Opening drops every row whose `action` is at or past the save's next action: a request journaled here whose
//! dispatch never reached the save (the run was killed between the two). The resumed run allocates that id again, so
//! the file and the save agree after any resume.

use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use mineworld_contracts::{ActionId, EntityId, EntityKey};
use serde::{Deserialize, Serialize};

use super::frames::{FallbackCause, Handback};

/// The journal's file name inside the save directory.
pub const FILE: &str = "drivers.jsonl";

/// One hosted seat as the `opened` row names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HostedSeat {
    pub seat: EntityKey,
    pub entity: EntityId,
    /// The model `run` drives the seat with after a handback (`rule` today; `drive` after MC-2).
    pub fallback: String,
}

/// One row of the journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Row<'a> {
    Opened {
        next_action: ActionId,
        seats: &'a [HostedSeat],
    },
    Fallback {
        action: ActionId,
        seat: &'a EntityKey,
        entity: EntityId,
        at: i64,
        driver: &'static str,
        model: &'a str,
        cause: FallbackCause,
        consult: u64,
    },
}

/// The part of a row opening reads: its kind, and the action or next action it names.
#[derive(Deserialize)]
struct Keyed {
    kind: String,
    #[serde(default)]
    action: Option<ActionId>,
    #[serde(default)]
    next_action: Option<ActionId>,
}

/// The journal, open for appending.
pub struct DriverJournal {
    file: File,
    path: PathBuf,
}

impl DriverJournal {
    /// Opens `<save>/drivers.jsonl`, drops the rows at or past `next_action`, and appends this invocation's `opened`
    /// row.
    ///
    /// # Errors
    ///
    /// The file cannot be read, rewritten or appended to, or a line of it is not a row of this journal — by name.
    pub fn open(save: &Path, next_action: u64, seats: &[HostedSeat]) -> Result<Self, String> {
        let path = save.join(FILE);
        let failed = |error: std::io::Error| format!("[mineworld] {}: {error}", path.display());
        if path.exists() {
            let kept = kept_rows(&path, next_action)?;
            let staged = save.join(format!("{FILE}.tmp"));
            fs::write(&staged, kept.concat()).map_err(failed)?;
            fs::rename(&staged, &path).map_err(failed)?;
        }
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(failed)?;
        let mut journal = Self { file, path };
        journal.write(&Row::Opened {
            next_action: ActionId::from_raw(next_action),
            seats,
        })?;
        Ok(journal)
    }

    /// Journals one request of `seat`'s fallback, before it is dispatched; `by` names another model that made it (a
    /// scheduled act the fallback's band ran).
    ///
    /// # Errors
    ///
    /// The row cannot be written.
    pub fn fallback(
        &mut self,
        action: ActionId,
        seat: &HostedSeat,
        at: i64,
        handback: Handback,
        by: Option<&str>,
    ) -> Result<(), String> {
        self.write(&Row::Fallback {
            action,
            seat: &seat.seat,
            entity: seat.entity,
            at,
            driver: "fallback",
            model: by.unwrap_or(&seat.fallback),
            cause: handback.cause,
            consult: handback.consult,
        })
    }

    fn write(&mut self, row: &Row<'_>) -> Result<(), String> {
        let mut line = serde_json::to_string(row).expect("a journal row encodes");
        line.push('\n');
        self.file
            .write_all(line.as_bytes())
            .and_then(|()| self.file.flush())
            .map_err(|error| format!("[mineworld] {}: {error}", self.path.display()))
    }
}

/// The lines of `path` to keep when the save's next action is `next_action`, each with its line feed.
fn kept_rows(path: &Path, next_action: u64) -> Result<Vec<String>, String> {
    let failed = |error: String| format!("[mineworld] {}: {error}", path.display());
    let file = File::open(path).map_err(|error| failed(error.to_string()))?;
    let mut kept = Vec::new();
    for (n, line) in BufReader::new(file).lines().enumerate() {
        let line = line.map_err(|error| failed(error.to_string()))?;
        if line.is_empty() {
            continue;
        }
        let row: Keyed = serde_json::from_str(&line)
            .map_err(|error| failed(format!("line {} is not a journal row: {error}", n + 1)))?;
        let named = match row.kind.as_str() {
            "opened" => row.next_action,
            "fallback" => row.action,
            other => {
                return Err(failed(format!(
                    "line {}: unknown row kind `{other}`",
                    n + 1
                )));
            }
        }
        .ok_or_else(|| failed(format!("line {} names no action", n + 1)))?;
        // An `opened` row at exactly `next_action` is an invocation that dispatched nothing: kept, it is still true.
        let reached = if row.kind == "opened" {
            named.raw() <= next_action
        } else {
            named.raw() < next_action
        };
        if reached {
            kept.push(line + "\n");
        }
    }
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alice() -> HostedSeat {
        HostedSeat {
            seat: EntityKey::new("alice").expect("a key"),
            entity: EntityId::from_raw(10),
            fallback: "rule".to_owned(),
        }
    }

    fn rows(save: &Path) -> Vec<serde_json::Value> {
        fs::read_to_string(save.join(FILE))
            .expect("the journal")
            .lines()
            .map(|line| serde_json::from_str(line).expect("a row"))
            .collect()
    }

    /// A row names the request id, the cause and the consult; reopening at a save whose next action is 8 drops the
    /// rows of requests 8 and 9 (journaled, never dispatched into the save) and keeps the rest (M4).
    #[test]
    fn rows_name_the_request_and_a_reopen_drops_what_the_save_never_reached() {
        let save = std::env::temp_dir().join(format!("mc0-journal-{}", std::process::id()));
        let _ = fs::remove_dir_all(&save);
        fs::create_dir_all(&save).expect("a directory");
        let seat = alice();
        let mut journal =
            DriverJournal::open(&save, 5, std::slice::from_ref(&seat)).expect("opens");
        for (action, cause) in [
            (5, FallbackCause::Budget),
            (7, FallbackCause::Content),
            (8, FallbackCause::Budget),
            (9, FallbackCause::Stale),
        ] {
            let handback = Handback {
                cause,
                consult: action * 10,
            };
            journal
                .fallback(
                    ActionId::from_raw(action),
                    &seat,
                    1_000 + i64::try_from(action).expect("small"),
                    handback,
                    None,
                )
                .expect("writes");
        }
        drop(journal);
        let first = rows(&save);
        assert_eq!(first.len(), 5);
        assert_eq!(
            first[2],
            serde_json::json!({"kind":"fallback","action":"7","seat":"alice","entity":"10","at":1007,
                "driver":"fallback","model":"rule","cause":"content","consult":70})
        );
        let _reopened =
            DriverJournal::open(&save, 8, std::slice::from_ref(&seat)).expect("reopens");
        let actions: Vec<String> = rows(&save)
            .iter()
            .map(|row| {
                format!(
                    "{} {}",
                    row["kind"].as_str().expect("a kind"),
                    row["action"]
                        .as_str()
                        .or(row["next_action"].as_str())
                        .expect("an id")
                )
            })
            .collect();
        assert_eq!(
            actions,
            ["opened 5", "fallback 5", "fallback 7", "opened 8"]
        );
        fs::remove_dir_all(&save).expect("cleaned");
    }

    #[test]
    fn a_line_that_is_not_a_row_stops_the_open_by_name() {
        let save = std::env::temp_dir().join(format!("mc0-journal-bad-{}", std::process::id()));
        let _ = fs::remove_dir_all(&save);
        fs::create_dir_all(&save).expect("a directory");
        fs::write(
            save.join(FILE),
            "{\"kind\":\"opened\",\"next_action\":\"1\",\"seats\":[]}\nnot json\n",
        )
        .expect("written");
        let refused = DriverJournal::open(&save, 3, &[]).err().expect("refused");
        assert!(refused.contains("line 2 is not a journal row"), "{refused}");
        fs::remove_dir_all(&save).expect("cleaned");
    }
}
