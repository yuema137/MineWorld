//! Re-executing a journal through the kernel's one pipeline, and refusing any divergence.
//!
//! Nothing here reduces a fact. An input is applied with the same public `World` call that applied it
//! the first time — `genesis`, `dispatch`, `advance_to` — and what that call answers and records is
//! compared, **as bytes**, with what the save recorded (`ARC-25`). A single differing byte refuses the
//! load and names the revision; nothing is repaired.

use mineworld_contracts::{EventEnvelope, WorldTime};
use mineworld_kernel::{Advanced, Dispatched, InstalledSystemRecord, KernelError, World};

use crate::backend::{FactRow, PersistenceBackend, StoredRevision};
use crate::difference;
use crate::error::PersistError;
use crate::format::{Manifest, check_format, decode, decode_snapshot, encode, snapshot_json};
use crate::input::{JournalEntry, Outcome, WorldInput, WorldRevision};

/// What a request's dispatch amounts to in the journal: its answer, or the fault, and its facts.
pub(crate) fn dispatched(
    result: &Result<Dispatched, KernelError>,
) -> (Outcome, Vec<EventEnvelope>) {
    match result {
        Ok(dispatched) => (
            Outcome::Dispatched(dispatched.result().clone()),
            dispatched.events().to_vec(),
        ),
        Err(error) => (Outcome::Fault(error.to_string()), Vec::new()),
    }
}

/// What an advance amounts to in the journal — or `None` when it fired nothing, which is not
/// journaled: it only moved the clock, and every later input carries its own instant.
pub(crate) fn advanced(
    result: &Result<Advanced, KernelError>,
) -> Option<(Outcome, Vec<EventEnvelope>)> {
    match result {
        Ok(advanced) if advanced.instants() == 0 => None,
        Ok(advanced) => Some((
            Outcome::Advanced {
                instants: advanced.instants(),
                skipped: advanced.skipped(),
            },
            advanced.events().to_vec(),
        )),
        Err(error) => Some((Outcome::Fault(error.to_string()), Vec::new())),
    }
}

/// Applies one journaled input to `world` through the public kernel call that applied it the first
/// time, returning what it answered and recorded.
fn apply(
    world: &mut World,
    input: &WorldInput,
) -> Result<(Outcome, Vec<EventEnvelope>), PersistError> {
    Ok(match input {
        WorldInput::Genesis { before, at, facts } => {
            world.restore(before.as_ref().clone())?;
            match world.genesis(*at, facts.clone()) {
                Ok(recorded) => (Outcome::Began, recorded),
                Err(error) => (Outcome::Fault(error.to_string()), Vec::new()),
            }
        }
        WorldInput::Dispatch { intent, at } => dispatched(&world.dispatch(intent, *at)),
        WorldInput::Advance { until } => {
            let result = world.advance_to(*until);
            advanced(&result).unwrap_or((
                Outcome::Advanced {
                    instants: 0,
                    skipped: 0,
                },
                Vec::new(),
            ))
        }
    })
}

/// Re-executes one stored revision and requires it to reproduce, byte for byte, the entry and the facts
/// the save recorded — read live or out of a sealed block alike (`ARC-89` I-SRB-2). Returns how many
/// facts were compared.
fn reproduce(world: &mut World, stored: &StoredRevision) -> Result<usize, PersistError> {
    let revision = stored.revision;
    let entry: JournalEntry = decode(&stored.entry, "journal entry")?;
    let (outcome, facts) = apply(world, &entry.input)?;
    let replayed = encode(&JournalEntry {
        input: entry.input,
        outcome: outcome.clone(),
    })?;
    if replayed != stored.entry {
        return Err(PersistError::ReplayDiverged {
            revision,
            detail: format!(
                "the world answered {outcome:?}; the save recorded {:?}",
                entry.outcome
            ),
        });
    }

    let logged = &stored.facts;
    if logged.len() != facts.len() {
        return Err(PersistError::ReplayDiverged {
            revision,
            detail: format!(
                "re-execution recorded {} facts; the save logged {}",
                facts.len(),
                logged.len()
            ),
        });
    }
    for (fact, FactRow { id, bytes }) in facts.iter().zip(logged) {
        if fact.id().raw() != *id || encode(fact)? != *bytes {
            return Err(PersistError::ReplayDiverged {
                revision,
                detail: format!("fact {} differs from the logged fact {id}", fact.id()),
            });
        }
    }
    Ok(facts.len())
}

/// The manifest of a save, once its format has been accepted.
pub(crate) fn manifest(backend: &dyn PersistenceBackend) -> Result<Manifest, PersistError> {
    let row = backend.manifest()?;
    check_format(row.format)?;
    decode(&row.body, "manifest")
}

/// Refuses a running world composed differently from the saved one, naming the first difference —
/// and, where the difference is only a system's version, which way it goes.
pub(crate) fn check_composition(
    saved: &[InstalledSystemRecord],
    running: &[InstalledSystemRecord],
) -> Result<(), PersistError> {
    for position in 0..saved.len().max(running.len()) {
        let (left, right) = (saved.get(position), running.get(position));
        if left == right {
            continue;
        }
        if let (Some(left), Some(right)) = (left, right) {
            let (was, is) = (&left.declaration, &right.declaration);
            if was.system() == is.system() && was.version() != is.version() {
                let system = is.system().clone();
                let (saved, running) = (was.version(), is.version());
                return Err(if saved > running {
                    PersistError::PersistedSystemTooNew {
                        system,
                        saved,
                        running,
                    }
                } else {
                    PersistError::PersistedSystemOutdated {
                        system,
                        saved,
                        running,
                    }
                });
            }
        }
        return Err(PersistError::CompositionDiffers {
            position,
            saved: left.map(|record| record.declaration.system().clone()),
            running: right.map(|record| record.declaration.system().clone()),
            difference: difference::between(left, right),
        });
    }
    Ok(())
}

/// Re-executes every revision after `from` into `world`, in order, each required to reproduce — one
/// pass over the backend's revision stream, holding at most one sealed block (`ARC-89` D-SRB-7). Calls
/// `after_each` with each revision once it has reproduced. Returns `(rows, facts)` compared.
pub(crate) fn replay_after(
    world: &mut World,
    backend: &dyn PersistenceBackend,
    from: WorldRevision,
    mut after_each: impl FnMut(&World, WorldRevision) -> Result<(), PersistError>,
) -> Result<(u64, u64), PersistError> {
    let mut expected = from.next();
    let (mut rows, mut facts) = (0, 0);
    for stored in backend.revisions_after(from)? {
        let stored = stored?;
        let revision = stored.revision;
        if revision != expected {
            return Err(PersistError::Damaged {
                detail: format!(
                    "the journal skips from {} to {revision}",
                    expected.raw() - 1
                ),
            });
        }
        facts += reproduce(world, &stored)? as u64;
        rows += 1;
        after_each(world, revision)?;
        expected = revision.next();
    }
    Ok((rows, facts))
}

/// The saved world as it stood at the end of the second before `at`, rebuilt into a world with its systems
/// installed and nothing else; `None` when it began at `at` or later.
///
/// `composed` makes one such world. The newest snapshot from before `at` is restored and the revisions after it
/// that lie before `at` are re-executed, each required to reproduce, exactly as a resume does. An advance that
/// went on to `at` or past it is taken only as far as the second before. Reads the save and writes nothing.
///
/// For a host that must know what a world expected at an instant whose own events may have removed every trace
/// of it (`ARC-398`: a resumed run's scheduling channel).
pub fn world_before(
    backend: &dyn PersistenceBackend,
    mut composed: World,
    at: WorldTime,
) -> Result<Option<World>, PersistError> {
    let manifest = manifest(backend)?;
    check_composition(&manifest.composition, &composed.composition())?;
    let mut newest = backend.head()?;
    let from = loop {
        let Some((revision, bytes)) = backend.latest_snapshot(newest)? else {
            return Ok(None);
        };
        let snapshot = decode_snapshot(&bytes, revision)?;
        if snapshot.time.now < at {
            composed.restore(snapshot)?;
            break revision;
        }
        if revision <= WorldRevision::GENESIS {
            return Ok(None);
        }
        newest = WorldRevision::from_raw(revision.raw() - 1);
    };
    for stored in backend.revisions_after(from)? {
        let stored = stored?;
        let entry: JournalEntry = decode(&stored.entry, "journal entry")?;
        let until = match &entry.input {
            WorldInput::Genesis { at, .. } | WorldInput::Dispatch { at, .. } => *at,
            WorldInput::Advance { until } => *until,
        };
        if until >= at {
            break;
        }
        reproduce(&mut composed, &stored)?;
    }
    let _ = composed.advance_to(WorldTime::from_seconds(at.seconds() - 1))?;
    Ok(Some(composed))
}

/// What verifying a save from genesis compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verified {
    /// The save's head.
    pub head: WorldRevision,
    /// Journal rows re-executed — every revision, genesis included.
    pub revisions: u64,
    /// Facts compared byte for byte.
    pub facts: u64,
    /// Stored snapshots compared byte for byte with the state the history produces at their revision.
    pub snapshots: u64,
}

/// Re-executes a save's whole journal from genesis into `composed` — a world with its systems
/// installed and nothing else — and requires every revision to reproduce its logged answer and facts,
/// and every stored snapshot to equal the state at its revision (`ARC-25`).
pub fn verify(
    backend: &dyn PersistenceBackend,
    mut composed: World,
) -> Result<Verified, PersistError> {
    let manifest = manifest(backend)?;
    check_composition(&manifest.composition, &composed.composition())?;
    reexecute(backend, &mut composed, WorldRevision::from_raw(0))
}

/// The world of a save as it stood at `at`: the journal re-executed from genesis into `composed`, with
/// [`verify`]'s comparison of every revision, up to and including what happened at `at`.
///
/// For a tool that asks what somebody held on a day gone by. `after_each` sees the world after every
/// revision applied, and once more at the end. Of an advance that ran past `at`, only what was due up to
/// `at` is applied, and that part is not compared: the save has no answer of its own for it. Reads the save
/// and writes nothing.
///
/// An instant after the save's last revision is refused by name ([`PersistError::AfterTheEnd`]): running on
/// would give a world in which nobody decided anything, and the save does not say that it was so.
pub fn replay_until(
    backend: &dyn PersistenceBackend,
    mut composed: World,
    at: WorldTime,
    mut after_each: impl FnMut(&World),
) -> Result<World, PersistError> {
    let manifest = manifest(backend)?;
    check_composition(&manifest.composition, &composed.composition())?;
    let mut expected = WorldRevision::GENESIS;
    let mut last: Option<WorldTime> = None;
    let mut ran_past = false;
    for stored in backend.revisions_after(WorldRevision::from_raw(0))? {
        let stored = stored?;
        if stored.revision != expected {
            return Err(PersistError::Damaged {
                detail: format!(
                    "the journal has {} where {expected} should be",
                    stored.revision
                ),
            });
        }
        let entry: JournalEntry = decode(&stored.entry, "journal entry")?;
        if entry.input.at() > at {
            ran_past = true;
            break;
        }
        reproduce(&mut composed, &stored)?;
        last = Some(entry.input.at());
        after_each(&composed);
        expected = expected.next();
    }
    let Some(last) = last else {
        return Err(PersistError::NotBegun { at });
    };
    if at > last && !ran_past {
        return Err(PersistError::AfterTheEnd { at, last });
    }
    let _ = composed.advance_to(at)?;
    after_each(&composed);
    Ok(composed)
}

/// Re-executes a save from a snapshot it holds — a retained anchor, typically — to its head, with
/// every check [`verify`] makes: each revision after `anchor` must reproduce its logged answer and
/// facts, and each later stored snapshot must equal the state at its revision (`ARC-81`, D-SR-6).
///
/// `anchor`'s own snapshot is restored, not compared: its agreement with history is what [`verify`]
/// from genesis, or `verify_from` an earlier anchor, establishes. The returned counts cover the
/// revisions after `anchor` only.
pub fn verify_from(
    backend: &dyn PersistenceBackend,
    mut composed: World,
    anchor: WorldRevision,
) -> Result<Verified, PersistError> {
    let manifest = manifest(backend)?;
    check_composition(&manifest.composition, &composed.composition())?;
    let Some(stored) = backend.snapshot_at(anchor)? else {
        return Err(PersistError::NoSnapshotAt {
            revision: anchor,
            retained: backend.snapshot_revisions()?,
        });
    };
    composed.restore(decode_snapshot(&stored, anchor)?)?;
    reexecute(backend, &mut composed, anchor)
}

/// Re-executes every revision after `from` into `world`, comparing every stored snapshot on the way,
/// and requires the re-execution to reach the head.
fn reexecute(
    backend: &dyn PersistenceBackend,
    world: &mut World,
    from: WorldRevision,
) -> Result<Verified, PersistError> {
    let head = backend.head()?;
    // The host journal and the host operations are never re-executed (`ARC-25`, `ARC-69`, `ARC-374`);
    // they are only checked for coherence.
    crate::host::read_journal(backend, head)?;
    crate::operation::read_operations(backend, head)?;
    let mut snapshots = 0;
    let (revisions, facts) = replay_after(world, backend, from, |world, revision| {
        if let Some(stored) = backend.snapshot_at(revision)? {
            if encode(&world.snapshot()?)? != snapshot_json(&stored, revision)? {
                return Err(PersistError::SnapshotDisagreesWithHistory { revision });
            }
            snapshots += 1;
        }
        Ok(())
    })?;
    if from.raw() + revisions != head.raw() {
        return Err(PersistError::Damaged {
            detail: format!("re-executed {revisions} revisions after {from}; the head is {head}"),
        });
    }
    Ok(Verified {
        head,
        revisions,
        facts,
        snapshots,
    })
}
