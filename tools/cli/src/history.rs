//! Reading a save's history: its fact log as a stream, and what one Person perceived of it.
//!
//! [`SavedHistory`] is the server's `perceived` backfill for a persisted world (`server/PROTOCOL.md`
//! §5.8, `docs/DECISIONS.md` `ARC-43`): the same function `mineworld perceived` runs, over the same
//! save, so that a resumed stream and an offline export agree fact for fact. It is called off the
//! world's thread, and it opens its own connection for each read and drops it before returning — a
//! second reader beside the world thread's writer, which SQLite's WAL mode allows, and no handle that
//! outlives the read, so that on Windows the save can still be moved once the server stops
//! (step-12 §17.14).
//!
//! The log is read as a stream, one sealed block at a time (`ARC-89`, `F-S24-1`): no reader here holds
//! the whole log in memory, only what it keeps of it. A backfill read hands each fact on as it is
//! judged, and stops as soon as its reader asks (pr-ca13 §3.3–§3.4).

use std::cell::Cell;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use mineworld_contracts::{EntityId, EventEnvelope, EventId};
use mineworld_persistence::backend::Facts;
use mineworld_persistence::{Durability, PersistError, PersistenceBackend, SqliteBackend, format};
use mineworld_presence::audience::perceived_by;
use mineworld_server::{HistoryUnavailable, PerceivedHistory, ReadEnd};

/// The facts of a save, decoded one at a time, as an infallible iterator for consumers such as
/// [`perceived_by`]: the first error ends the stream and is kept, so that the caller reports it rather
/// than a truncated success — with the fact it failed at.
struct Decoded<'a> {
    rows: Facts<'a>,
    /// The last fact decoded.
    last: Option<u64>,
    error: Option<(PersistError, u64)>,
}

impl Iterator for Decoded<'_> {
    type Item = EventEnvelope;

    fn next(&mut self) -> Option<EventEnvelope> {
        if self.error.is_some() {
            return None;
        }
        // A row that cannot be read names no fact: the one after the last decoded is where it failed.
        let next = self.last.map_or(1, |last| last.saturating_add(1));
        let decoded = match self.rows.next()? {
            Ok(row) => {
                format::decode::<EventEnvelope>(&row.bytes, "fact").map_err(|error| (error, row.id))
            }
            Err(error) => Err((error, next)),
        };
        match decoded {
            Ok(fact) => {
                self.last = Some(fact.id().raw());
                Some(fact)
            }
            Err(failed) => {
                self.error = Some(failed);
                None
            }
        }
    }
}

/// Runs `read` over every fact the save holds after `after` (from the first when `None`), oldest
/// first, streamed from a connection opened for this read and closed before it returns. `read` may
/// stop early. A fact that cannot be read is the error, with its id, whatever `read` made of the facts
/// before it.
fn read_saved_facts<T>(
    save: &Path,
    after: Option<u64>,
    read: impl FnOnce(&mut dyn Iterator<Item = EventEnvelope>) -> T,
) -> Result<T, (PersistError, Option<u64>)> {
    let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(|e| (e, None))?;
    let mut facts = Decoded {
        rows: backend.facts_after(after).map_err(|e| (e, None))?,
        last: after,
        error: None,
    };
    let result = read(&mut facts);
    match facts.error {
        Some((error, at)) => Err((error, Some(at))),
        None => Ok(result),
    }
}

/// Runs `read` over every fact the save holds, oldest first, streamed from a connection opened for
/// this read and closed before it returns. `read` may stop early. A fact that cannot be read is the
/// error, whatever `read` made of the facts before it.
pub(crate) fn with_saved_facts<T>(
    save: &Path,
    read: impl FnOnce(&mut dyn Iterator<Item = EventEnvelope>) -> T,
) -> Result<T, PersistError> {
    read_saved_facts(save, None, read).map_err(|(error, _)| error)
}

/// A persisted world's `perceived` backfill: the save's log, judged by presence's audience rule.
pub struct SavedHistory {
    save: PathBuf,
}

impl SavedHistory {
    /// The history of the save in `save`.
    pub const fn new(save: PathBuf) -> Self {
        Self { save }
    }
}

/// A save read that failed, as the server reports it: the cause, and the fact it failed at.
fn unavailable((error, at): (PersistError, Option<u64>)) -> HistoryUnavailable {
    let failed = HistoryUnavailable::new(format!("the save could not be read: {error}"));
    match at {
        Some(at) => failed.at(EventId::from_raw(at)),
        None => failed,
    }
}

impl PerceivedHistory for SavedHistory {
    fn perceived(
        &self,
        observer: EntityId,
        since: Option<EventId>,
        through: EventId,
        stop: &AtomicBool,
        each: &mut dyn FnMut(EventEnvelope) -> ControlFlow<()>,
    ) -> Result<ReadEnd, HistoryUnavailable> {
        // The audience rule applies whereabouts from the first fact, so the stream starts at genesis;
        // it stops at `through`, since no later fact is asked for (`ARC-89` D-SRB-8). The stop flag is
        // read on every folded fact: a cursor near the head folds the whole log before its first
        // learned fact, and a stop must not wait for that (pr-ca13 §3.3).
        let stopped = Cell::new(false);
        read_saved_facts(&self.save, None, |facts| {
            let folded = facts.take_while(|fact| {
                if stop.load(Ordering::Relaxed) {
                    stopped.set(true);
                    return false;
                }
                fact.id() <= through
            });
            for fact in perceived_by(folded, observer, since) {
                if each(fact).is_break() {
                    return ReadEnd::Stopped;
                }
            }
            if stopped.get() {
                ReadEnd::Stopped
            } else {
                ReadEnd::Completed
            }
        })
        .map_err(unavailable)
    }

    fn verify(&self, at: Option<EventId>) -> Result<(), HistoryUnavailable> {
        // The sealed block that holds `at` (or the first fact), decoded and let go of.
        let after = at
            .and_then(|at| at.raw().checked_sub(1))
            .filter(|after| *after > 0);
        read_saved_facts(&self.save, after, |facts| {
            facts.next();
        })
        .map_err(unavailable)
    }
}
