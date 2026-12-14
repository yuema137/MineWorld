//! The host journal of who drove a hosted seat's Person (MC-0, `mt-conversation.md` §8.2): `<save>/drivers.jsonl`.
//!
//! ```text
//! {"kind":"opened","next_action":"N","seats":[{"seat","entity","fallback"}…]}        once per invocation
//! {"kind":"fallback","action","seat","entity","at","driver":"fallback","model","cause","consult"}
//!                                                                                   every fallback request
//! ```
//!
//! After a handback, `run` drives the seat's Person with the seat's fallback model at the same instant (§4.3). Each
//! request that model makes is a row here, written and synced **before** it is dispatched, keyed by the `ActionId`
//! `run` allocated — the `caused_by.action` of every fact it causes — with the handback's cause and the decision
//! record's consult number. The world does not know who drives a Person (`ENGINEERING_RULES.md` E-8): facts, the save
//! and observations are unchanged, and analysis joins them to this file by request id. A request the child submits
//! has no row; it is the hosted model's.
//!
//! Every `run` of a save that holds this file reconciles it first ([`reconcile`]), with or without `--cognition`: a
//! `fallback` row is kept only when the save holds request `action` **and** that request's actor is the row's
//! `entity` (a row journaled before a kill whose request never reached the save, or whose id a later invocation gave
//! another seat's request, is dropped — red team C1 on #855); an `opened` row only when its `next_action` is not past
//! the save's. An invocation that hosts no seat (no `--cognition`) appends an `opened` row with no seats, so analysis
//! knows that the requests from there on were not hosted.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use mineworld_contracts::{ActionId, EntityId, EntityKey};
use mineworld_persistence::{
    Durability, JournalEntry, PersistenceBackend, SqliteBackend, WorldInput, WorldRevision, format,
};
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

/// The part of a row reconciliation reads.
#[derive(Deserialize)]
struct Keyed {
    kind: String,
    #[serde(default)]
    action: Option<ActionId>,
    #[serde(default)]
    entity: Option<EntityId>,
    #[serde(default)]
    next_action: Option<ActionId>,
}

/// The journal, open for appending.
pub struct DriverJournal {
    file: File,
    path: PathBuf,
}

impl DriverJournal {
    /// Opens `<save>/drivers.jsonl` for appending and writes this invocation's `opened` row. The caller has
    /// [`reconcile`]d the file with the save first.
    ///
    /// # Errors
    ///
    /// The file cannot be opened or written — by name.
    pub fn open(save: &Path, next_action: u64, seats: &[HostedSeat]) -> Result<Self, String> {
        let path = save.join(FILE);
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|error| format!("[mineworld] {}: {error}", path.display()))?;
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

    /// One row, synced to disk before the dispatch it precedes (red team N1 on #855): the save's own write is synced
    /// by SQLite, so a power loss after it must not lose the row.
    fn write(&mut self, row: &Row<'_>) -> Result<(), String> {
        let mut line = serde_json::to_string(row).expect("a journal row encodes");
        line.push('\n');
        self.file
            .write_all(line.as_bytes())
            .and_then(|()| self.file.sync_data())
            .map_err(|error| format!("[mineworld] {}: {error}", self.path.display()))
    }
}

/// Reconciles `<save>/drivers.jsonl`, when the save holds one, with the save whose next request id is
/// `next_action`; then, when this invocation hosts no seat, appends an `opened` row with no seats.
///
/// # Errors
///
/// The file or the save cannot be read, or the file cannot be rewritten, or a line of it is not a row — by name.
pub fn reconcile(save: &Path, next_action: u64, hosts_none: bool) -> Result<(), String> {
    let path = save.join(FILE);
    if !path.exists() {
        return Ok(());
    }
    let rows = read_rows(&path)?;
    let wanted: BTreeSet<u64> = rows
        .iter()
        .filter_map(|(_, row)| row.action.map(ActionId::raw))
        .collect();
    let actors = save_actors(save, &wanted)?;
    let kept = kept_rows(rows, next_action, |action| actors.get(&action).copied());
    let staged = save.join(format!("{FILE}.tmp"));
    let failed = |error: std::io::Error| format!("[mineworld] {}: {error}", path.display());
    fs::write(&staged, kept.concat()).map_err(failed)?;
    fs::rename(&staged, &path).map_err(failed)?;
    if hosts_none {
        DriverJournal::open(save, next_action, &[])?;
    }
    Ok(())
}

/// The actor of each request in `wanted` that the save holds.
fn save_actors(save: &Path, wanted: &BTreeSet<u64>) -> Result<BTreeMap<u64, EntityId>, String> {
    let damaged = |error: mineworld_persistence::PersistError| format!("[mineworld] {error}");
    let mut actors = BTreeMap::new();
    if wanted.is_empty() {
        return Ok(actors);
    }
    let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(damaged)?;
    for stored in backend
        .revisions_after(WorldRevision::from_raw(0))
        .map_err(damaged)?
    {
        let entry: JournalEntry =
            format::decode(&stored.map_err(damaged)?.entry, "journal entry").map_err(damaged)?;
        if let WorldInput::Dispatch { intent, .. } = &entry.input {
            let id = intent.action_id().raw();
            if wanted.contains(&id) {
                actors.insert(id, intent.actor());
            }
        }
    }
    Ok(actors)
}

/// Every row of `path`, with its line, or why a line is not a row.
fn read_rows(path: &Path) -> Result<Vec<(String, Keyed)>, String> {
    let failed = |error: String| format!("[mineworld] {}: {error}", path.display());
    let file = File::open(path).map_err(|error| failed(error.to_string()))?;
    let mut rows = Vec::new();
    for (n, line) in BufReader::new(file).lines().enumerate() {
        let line = line.map_err(|error| failed(error.to_string()))?;
        if line.is_empty() {
            continue;
        }
        let row: Keyed = serde_json::from_str(&line)
            .map_err(|error| failed(format!("line {} is not a journal row: {error}", n + 1)))?;
        let complete = match row.kind.as_str() {
            "opened" => row.next_action.is_some(),
            "fallback" => row.action.is_some() && row.entity.is_some(),
            other => {
                return Err(failed(format!(
                    "line {}: unknown row kind `{other}`",
                    n + 1
                )));
            }
        };
        if !complete {
            return Err(failed(format!("line {} lacks its ids", n + 1)));
        }
        rows.push((line, row));
    }
    Ok(rows)
}

/// The lines to keep, each with its line feed: an `opened` row not past `next_action` (one at exactly `next_action`
/// is an invocation that dispatched nothing, still true); a `fallback` row whose request the save holds (`actor`) with
/// the row's entity as its actor.
fn kept_rows(
    rows: Vec<(String, Keyed)>,
    next_action: u64,
    actor: impl Fn(u64) -> Option<EntityId>,
) -> Vec<String> {
    rows.into_iter()
        .filter(|(_, row)| match (row.next_action, row.action, row.entity) {
            (Some(opened), _, _) if row.kind == "opened" => opened.raw() <= next_action,
            (_, Some(action), Some(entity)) => {
                action.raw() < next_action && actor(action.raw()) == Some(entity)
            }
            _ => false,
        })
        .map(|(line, _)| line + "\n")
        .collect()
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

    fn scratch(name: &str) -> PathBuf {
        let save = std::env::temp_dir().join(format!("mc0-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&save);
        fs::create_dir_all(&save).expect("a directory");
        save
    }

    /// A row names the request id, the cause and the consult. Kept against a save whose next action is 8 and whose
    /// request 6 was Dev's (13): request 5 (Alice's) and the `opened` row stay; 6 (another seat's request under that
    /// id, M7), 7 (absent from the save), 8 and 9 (journaled, never dispatched, M4) go.
    #[test]
    fn rows_name_the_request_and_reconciling_keeps_only_alices_requests_the_save_holds() {
        let save = scratch("journal");
        let seat = alice();
        let mut journal =
            DriverJournal::open(&save, 5, std::slice::from_ref(&seat)).expect("opens");
        for (action, cause) in [
            (5, FallbackCause::Budget),
            (6, FallbackCause::Content),
            (7, FallbackCause::Content),
            (8, FallbackCause::Budget),
            (9, FallbackCause::Stale),
        ] {
            let handback = Handback {
                cause,
                consult: action * 10,
            };
            let at = 1_000 + i64::try_from(action).expect("small");
            journal
                .fallback(ActionId::from_raw(action), &seat, at, handback, None)
                .expect("writes");
        }
        drop(journal);
        let path = save.join(FILE);
        let text = fs::read_to_string(&path).expect("the journal");
        let third: serde_json::Value =
            serde_json::from_str(text.lines().nth(3).expect("a row")).expect("JSON");
        assert_eq!(
            third,
            serde_json::json!({"kind":"fallback","action":"7","seat":"alice","entity":"10","at":1007,
                "driver":"fallback","model":"rule","cause":"content","consult":70})
        );
        let save_actor = |action: u64| match action {
            5 | 8 => Some(EntityId::from_raw(10)),
            6 => Some(EntityId::from_raw(13)),
            _ => None,
        };
        let kept = kept_rows(read_rows(&path).expect("rows"), 8, save_actor);
        let kept: Vec<serde_json::Value> = kept
            .iter()
            .map(|line| serde_json::from_str(line).expect("a row"))
            .collect();
        let named: Vec<&str> = kept
            .iter()
            .map(|row| {
                row["action"]
                    .as_str()
                    .or(row["next_action"].as_str())
                    .expect("an id")
            })
            .collect();
        assert_eq!(named, ["5", "5"], "{kept:?}");
        fs::remove_dir_all(&save).expect("cleaned");
    }

    #[test]
    fn a_line_that_is_not_a_row_stops_reconciling_by_name() {
        let save = scratch("journal-bad");
        fs::write(
            save.join(FILE),
            "{\"kind\":\"opened\",\"next_action\":\"1\",\"seats\":[]}\nnot json\n",
        )
        .expect("written");
        let refused = read_rows(&save.join(FILE)).err().expect("refused");
        assert!(refused.contains("line 2 is not a journal row"), "{refused}");
        fs::remove_dir_all(&save).expect("cleaned");
    }
}
