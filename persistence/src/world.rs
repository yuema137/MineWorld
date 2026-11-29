//! A world with a save: every input journaled, every fact logged, before anybody is told.

use std::collections::BTreeSet;

use mineworld_contracts::{ActionIntent, EventEnvelope, WorldTime};
use mineworld_kernel::{Advanced, Dispatched, Emission, World, WorldSnapshot};

use crate::backend::{FactRow, ManifestRow, PersistenceBackend, RevisionRow, RevisionSpan};
use crate::error::PersistError;
use crate::format::{
    Manifest, SAVE_FORMAT, decode, decode_snapshot, encode, encode_snapshot, instance_text,
};
use crate::host::{HostRecord, PacingChange, read_journal};
use crate::input::{JournalEntry, Outcome, WorldInput, WorldRevision};
use crate::operation::{OperationEvent, OperationRecord, read_operations};
use crate::replay::{self, advanced, check_composition, dispatched};

/// How often a persisted world writes a snapshot, unless told otherwise: every 64 revisions.
pub const DEFAULT_SNAPSHOT_INTERVAL: u64 = 64;

/// How many scheduled snapshots apart two anchors are: an anchor is kept at every multiple of
/// `ANCHOR_EVERY × interval` revisions — 4 096 at the default interval (`ARC-81`, QSR-2).
const ANCHOR_EVERY: u64 = 64;

/// The retention rule (`ARC-81`, design D-SR-3): which stored snapshots to delete once the scheduled
/// snapshot at `n` is committed. Kept are genesis, every anchor, `n` itself and `n − interval`; every
/// other stored revision below `n` goes — an off-lattice checkpoint included, which is kept only until
/// the next scheduled snapshot.
///
/// A function of `n`, the interval and the stored set and of nothing else, so that a killed and
/// resumed run holds exactly the rows an uninterrupted one does (`ARC-27`).
fn retired(
    n: WorldRevision,
    interval: u64,
    stored: &BTreeSet<WorldRevision>,
) -> Vec<WorldRevision> {
    let anchor = ANCHOR_EVERY * interval;
    let kept = |revision: u64| {
        revision == WorldRevision::GENESIS.raw()
            || revision.is_multiple_of(anchor)
            || revision + interval == n.raw()
    };
    stored
        .range(..n)
        .copied()
        .filter(|revision| !kept(revision.raw()))
        .collect()
}

/// The sealing rule (`ARC-89`, design D-SRB-2): which span of live rows to seal into one block when
/// revision `n` is committed. With `A = ANCHOR_EVERY × interval`, an anchor commit `n` (a multiple of
/// `A`, at least `2A`) seals every live revision after `sealed_through` up to `n − A`; any other commit
/// seals nothing.
///
/// One span late, so that the newest block always ends below the newest anchor and a resume — which
/// restores a snapshot at or after that anchor — reads no block. A function of its three arguments and
/// of nothing else, so a killed and resumed run seals exactly the blocks an uninterrupted one does
/// (`ARC-27`). Reading `sealed_through` rather than assuming `n − 2A` keeps a save resumed under another
/// interval well-formed: its next block starts where the last one ended.
fn sealing(n: WorldRevision, interval: u64, sealed_through: WorldRevision) -> Option<RevisionSpan> {
    let anchor = ANCHOR_EVERY * interval;
    let n = n.raw();
    if !n.is_multiple_of(anchor) || n < 2 * anchor || n - anchor <= sealed_through.raw() {
        return None;
    }
    Some(RevisionSpan {
        first: WorldRevision::from_raw(sealed_through.raw() + 1),
        last: WorldRevision::from_raw(n - anchor),
    })
}

/// What a new save is created with, beyond the world itself.
#[derive(Debug, Clone)]
pub struct Creation {
    /// Which world this is — allocated by the caller, kept for the world's whole life.
    pub instance: u128,
    /// The World Pack it came from, for a person reading the save.
    pub pack: String,
    /// The instant it begins at.
    pub at: WorldTime,
    /// What is true of it as it begins: its genesis facts, not yet applied.
    pub facts: Vec<Emission>,
}

/// How a resumed world was rebuilt — reported, so that a log or a test can see that a snapshot was
/// read and a tail was re-executed, rather than assume it (`ARC-23`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resumed {
    /// The revision of the snapshot the world was restored from.
    pub snapshot: WorldRevision,
    /// How many journal rows after it were re-executed.
    pub replayed: u64,
    /// How many facts those rows reproduced, byte for byte.
    pub facts: u64,
    /// The head the world resumed at.
    pub head: WorldRevision,
}

/// A world and its save.
///
/// Owns the [`World`] and hands out only reads of it: the two ways it can be moved — a request and
/// an advance of the clock — are this type's methods, and each journals what it did before it
/// returns. A mutation that bypassed them would be state no replay could reproduce, so there is no
/// way to make one (step-06 PD-8).
pub struct PersistentWorld {
    world: World,
    backend: Box<dyn PersistenceBackend>,
    revision: WorldRevision,
    instance: u128,
    snapshot_interval: u64,
    /// The revisions the save holds a snapshot at — read once when the world is created or resumed,
    /// then kept in step with every commit and checkpoint, so that retention needs no query.
    stored: BTreeSet<WorldRevision>,
    /// The last revision the newest sealed block holds, or revision 0 when nothing is sealed — read once
    /// when the world is created or resumed, then kept in step with every commit (`ARC-89`).
    sealed_through: WorldRevision,
    /// Set when a commit failed: the world in memory is then ahead of its save, and refuses
    /// every further input.
    ahead_of_save: Option<(WorldRevision, String)>,
    /// The world's instant when the head revision was committed: the instant the state at the head
    /// has, which a checkpoint must match.
    committed_at: WorldTime,
}

impl PersistentWorld {
    /// Creates a save for a world that has been assembled — systems installed, entities created —
    /// and has not begun: genesis runs here, so that what is journaled as genesis is exactly what
    /// was applied. Returns the world and the facts it began with.
    ///
    /// `backend` already exists, so a world whose genesis is refused leaves it as it was made (an
    /// empty save, for a file-backed one). For a caller holding a scratch or in-memory backend that is
    /// what it asked for; a caller that would otherwise create a save file for this world uses
    /// [`create_with_backend`](Self::create_with_backend) instead (`ARC-370`).
    pub fn create(
        backend: Box<dyn PersistenceBackend>,
        world: World,
        creation: Creation,
    ) -> Result<(Self, Vec<EventEnvelope>), PersistError> {
        Self::create_with_backend(world, creation, || Ok(backend))
    }

    /// [`create`](Self::create), with the backend made by `make_backend` only once the world's genesis
    /// has been applied in memory and its manifest, genesis revision and snapshot have been encoded
    /// (`ARC-370`): a world an owner refuses at genesis (`KernelError::InvalidGenesisContent`, or any
    /// other error) never calls it, so no save artifact exists for it. `make_backend` runs at most
    /// once; a storage failure after it (making or initializing the backend) is returned with no world,
    /// and what it may have left on disk is not promised absent.
    pub fn create_with_backend<F>(
        mut world: World,
        creation: Creation,
        make_backend: F,
    ) -> Result<(Self, Vec<EventEnvelope>), PersistError>
    where
        F: FnOnce() -> Result<Box<dyn PersistenceBackend>, PersistError>,
    {
        let before = world.snapshot()?;
        let began = world.genesis(creation.at, creation.facts.clone())?;
        let manifest = Manifest {
            instance: instance_text(creation.instance),
            pack: creation.pack,
            composition: world.composition(),
        };
        let input = WorldInput::Genesis {
            before: Box::new(before),
            at: creation.at,
            facts: creation.facts,
        };
        let row = revision_row(
            WorldRevision::GENESIS,
            input,
            Outcome::Began,
            &began,
            Some(&world.snapshot()?),
        )?;
        let manifest = ManifestRow {
            format: SAVE_FORMAT,
            body: encode(&manifest)?,
        };
        let mut backend = make_backend()?;
        backend.initialize(&manifest, &row)?;
        Ok((
            Self {
                committed_at: world.now(),
                world,
                backend,
                revision: WorldRevision::GENESIS,
                instance: creation.instance,
                snapshot_interval: DEFAULT_SNAPSHOT_INTERVAL,
                stored: BTreeSet::from([WorldRevision::GENESIS]),
                sealed_through: WorldRevision::from_raw(0),
                ahead_of_save: None,
            },
            began,
        ))
    }

    /// Rebuilds a saved world into `composed` — a world with its systems installed and nothing else.
    ///
    /// The save's format and composition are checked first, then the newest snapshot is restored and
    /// every journal row after it is re-executed and required to reproduce its logged answer and facts
    /// byte for byte (`ARC-25`). Any difference refuses the load.
    pub fn resume(
        backend: Box<dyn PersistenceBackend>,
        mut composed: World,
    ) -> Result<(Self, Resumed), PersistError> {
        let manifest = replay::manifest(backend.as_ref())?;
        check_composition(&manifest.composition, &composed.composition())?;
        let head = backend.head()?;
        let (snapshot, bytes) =
            backend
                .latest_snapshot(head)?
                .ok_or_else(|| PersistError::Damaged {
                    detail: "the save has no snapshot, not even at genesis".to_owned(),
                })?;
        composed.restore(decode_snapshot(&bytes, snapshot)?)?;
        let (replayed, facts) =
            replay::replay_after(&mut composed, backend.as_ref(), snapshot, |_, _| Ok(()))?;
        let instance = manifest.instance_number()?;
        let stored = backend.snapshot_revisions()?.into_iter().collect();
        let sealed_through = backend
            .sealed()?
            .last()
            .map_or(WorldRevision::from_raw(0), |sealed| sealed.span.last);
        Ok((
            Self {
                committed_at: composed.now(),
                world: composed,
                backend,
                revision: head,
                instance,
                snapshot_interval: DEFAULT_SNAPSHOT_INTERVAL,
                stored,
                sealed_through,
                ahead_of_save: None,
            },
            Resumed {
                snapshot,
                replayed,
                facts,
                head,
            },
        ))
    }

    /// Writes a snapshot every `interval` revisions instead of every [`DEFAULT_SNAPSHOT_INTERVAL`].
    #[must_use]
    pub fn snapshot_every(mut self, interval: u64) -> Self {
        self.snapshot_interval = interval.max(1);
        self
    }

    /// The world, to read.
    pub const fn world(&self) -> &World {
        &self.world
    }

    /// The newest revision committed to the save.
    pub const fn revision(&self) -> WorldRevision {
        self.revision
    }

    /// The world's instant at the newest committed revision — the durable instant a restart resumes at.
    /// The in-memory clock may be later: an advance that fired nothing is not a revision (`ARC-25`).
    pub const fn committed_at(&self) -> WorldTime {
        self.committed_at
    }

    /// Which world this is.
    pub const fn instance(&self) -> u128 {
        self.instance
    }

    /// The highest `ActionId` any request in this world's journal carried — where a host's
    /// request allocator resumes, so that no identity is issued twice across a restart.
    pub fn highest_action_id(&self) -> Result<Option<u64>, PersistError> {
        self.backend.highest_action_id()
    }

    /// The newest `count` facts in the log, oldest first.
    pub fn recent_facts(&self, count: usize) -> Result<Vec<EventEnvelope>, PersistError> {
        self.backend
            .last_facts(count)?
            .iter()
            .map(|fact| decode(&fact.bytes, "fact"))
            .collect()
    }

    /// Dispatches a request and journals it, whatever the answer.
    ///
    /// `Err(PersistError::Kernel)` is a system breaking its contract: the fault is journaled as this
    /// request's outcome and the world goes on, exactly as an unpersisted world would. Any other error
    /// means the save could not be written, and the world refuses every later input.
    pub fn dispatch(
        &mut self,
        intent: &ActionIntent,
        at: WorldTime,
    ) -> Result<Dispatched, PersistError> {
        self.refuse_if_ahead()?;
        let result = self.world.dispatch(intent, at);
        let (outcome, facts) = dispatched(&result);
        self.commit(
            WorldInput::Dispatch {
                intent: intent.clone(),
                at,
            },
            outcome,
            &facts,
        )?;
        result.map_err(PersistError::from)
    }

    /// Advances the clock to `until`, journaling the advance if anything was due on the way.
    ///
    /// An advance that fired nothing only moved the clock; it is not a revision (`ARC-25`).
    pub fn advance_to(&mut self, until: WorldTime) -> Result<Advanced, PersistError> {
        self.refuse_if_ahead()?;
        let result = self.world.advance_to(until);
        if let Some((outcome, facts)) = advanced(&result) {
            self.commit(WorldInput::Advance { until }, outcome, &facts)?;
        }
        result.map_err(PersistError::from)
    }

    /// Writes a snapshot of the current revision, unless one is already stored there — what a clean
    /// shutdown does, so that the next start re-executes nothing. Returns whether it wrote.
    ///
    /// Writes nothing if the clock has moved since the last revision. Idle advances are not journaled
    /// (`ARC-25`), so the state *at* the head revision has the head's instant; a snapshot taken after
    /// the clock idled forward would hold an instant no re-execution of the history produces, and
    /// verification would rightly refuse it (step-06 §9, F-12).
    pub fn checkpoint(&mut self) -> Result<bool, PersistError> {
        self.refuse_if_ahead()?;
        if self.world.now() != self.committed_at {
            return Ok(false);
        }
        let snapshot = encode_snapshot(&self.world.snapshot()?)?;
        self.backend.checkpoint(self.revision, &snapshot)?;
        self.stored.insert(self.revision);
        Ok(true)
    }

    /// Records a pacing change in the host journal, at the head revision (`ARC-69`). A host record is
    /// not a revision: nothing is committed to the input journal, the facts or the snapshots, and the
    /// world's state is untouched.
    pub fn record_host(&mut self, change: PacingChange, at: WorldTime) -> Result<(), PersistError> {
        self.refuse_if_ahead()?;
        let record = HostRecord {
            at,
            revision: self.revision,
            change,
        };
        self.backend.append_host_record(&record.row()?)
    }

    /// The host journal, in the order it was written, checked for coherence (`ARC-69` item 7).
    pub fn host_records(&self) -> Result<Vec<HostRecord>, PersistError> {
        read_journal(self.backend.as_ref(), self.revision)
    }

    /// Records one change in a host operation's lifecycle, at the head revision and the world's instant
    /// `at` (`ARC-374`). Like a pacing change, not a revision: the world's state, its inputs, its facts
    /// and its snapshots are untouched. Returns the record written.
    pub fn record_operation(
        &mut self,
        event: OperationEvent,
        at: WorldTime,
    ) -> Result<OperationRecord, PersistError> {
        self.refuse_if_ahead()?;
        let record = OperationRecord {
            at,
            revision: self.revision,
            event,
        };
        self.backend.append_operation_record(&record.row()?)?;
        Ok(record)
    }

    /// The host operations, in the order written, checked for coherence (`ARC-374`).
    pub fn operations(&self) -> Result<Vec<OperationRecord>, PersistError> {
        read_operations(self.backend.as_ref(), self.revision)
    }

    fn refuse_if_ahead(&self) -> Result<(), PersistError> {
        match &self.ahead_of_save {
            Some((revision, cause)) => Err(PersistError::WorldAheadOfSave {
                revision: *revision,
                cause: cause.clone(),
            }),
            None => Ok(()),
        }
    }

    /// Fills a scheduled revision's storage work: the snapshots the retention rule retires (`ARC-81`)
    /// and the span the sealing rule seals (`ARC-89`). Both rules are below the revision by
    /// construction; the checks keep a future edit of either from deleting the snapshot a resume would
    /// read, or sealing rows a resume would re-execute.
    fn schedule_storage(&self, row: &mut RevisionRow) -> Result<(), PersistError> {
        let revision = row.revision;
        row.retire = retired(revision, self.snapshot_interval, &self.stored);
        if let Some(late) = row.retire.iter().find(|retired| **retired >= revision) {
            debug_assert!(false, "the rule retired {late} at {revision}");
            return Err(PersistError::Damaged {
                detail: format!("the retention rule retired {late} at {revision}"),
            });
        }
        row.seal = sealing(revision, self.snapshot_interval, self.sealed_through);
        let anchor = ANCHOR_EVERY * self.snapshot_interval;
        if let Some(span) = row.seal
            && span.last.raw() + anchor > revision.raw()
        {
            debug_assert!(false, "the rule sealed {span} at {revision}");
            return Err(PersistError::Damaged {
                detail: format!(
                    "the sealing rule sealed {span} at {revision}, within one anchor of it"
                ),
            });
        }
        Ok(())
    }

    /// Commits the next revision, or marks the world as ahead of its save.
    fn commit(
        &mut self,
        input: WorldInput,
        outcome: Outcome,
        facts: &[EventEnvelope],
    ) -> Result<(), PersistError> {
        let revision = self.revision.next();
        let scheduled = revision.raw().is_multiple_of(self.snapshot_interval);
        let committed = (|| {
            let snapshot = if scheduled {
                Some(self.world.snapshot()?)
            } else {
                None
            };
            let mut row = revision_row(revision, input, outcome, facts, snapshot.as_ref())?;
            if scheduled {
                self.schedule_storage(&mut row)?;
            }
            self.backend.commit(&row)?;
            Ok::<_, PersistError>((row.retire, row.seal))
        })();
        match committed {
            Ok((retire, seal)) => {
                self.revision = revision;
                self.committed_at = self.world.now();
                if scheduled {
                    self.stored.insert(revision);
                }
                for retired in retire {
                    self.stored.remove(&retired);
                }
                if let Some(span) = seal {
                    self.sealed_through = span.last;
                }
                Ok(())
            }
            Err(error) => {
                let cause = error.to_string();
                self.ahead_of_save = Some((revision, cause.clone()));
                Err(PersistError::WorldAheadOfSave { revision, cause })
            }
        }
    }
}

/// Encodes one revision for the backend.
fn revision_row(
    revision: WorldRevision,
    input: WorldInput,
    outcome: Outcome,
    facts: &[EventEnvelope],
    snapshot: Option<&WorldSnapshot>,
) -> Result<RevisionRow, PersistError> {
    let action_id = match &input {
        WorldInput::Dispatch { intent, .. } => Some(intent.action_id().raw()),
        _ => None,
    };
    let at = input.at().seconds();
    Ok(RevisionRow {
        revision,
        at,
        action_id,
        entry: encode(&JournalEntry { input, outcome })?,
        facts: facts
            .iter()
            .map(|fact| {
                Ok(FactRow {
                    id: fact.id().raw(),
                    bytes: encode(fact)?,
                })
            })
            .collect::<Result<_, PersistError>>()?,
        snapshot: snapshot.map(encode_snapshot).transpose()?,
        retire: Vec::new(),
        seal: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn revisions(raw: &[u64]) -> BTreeSet<WorldRevision> {
        raw.iter().copied().map(WorldRevision::from_raw).collect()
    }

    fn retired_raw(n: u64, interval: u64, stored: &[u64]) -> Vec<u64> {
        retired(WorldRevision::from_raw(n), interval, &revisions(stored))
            .into_iter()
            .map(WorldRevision::raw)
            .collect()
    }

    /// One case: what, n, interval, stored before the commit, expected retired.
    type Case = (&'static str, u64, u64, &'static [u64], &'static [u64]);

    /// D-SR-3 over the cases a save can be in: the steady state, the first anchor, an anchor that
    /// has just become older than the newest two, off-lattice checkpoints below and between the
    /// newest two, another interval, and rows the rule never sees (the new snapshot and above).
    #[test]
    fn the_rule_keeps_genesis_anchors_and_the_newest_two_and_retires_the_rest() {
        let cases: [Case; 9] = [
            ("first scheduled", 64, 64, &[1], &[]),
            ("second scheduled", 128, 64, &[1, 64], &[]),
            ("steady state", 320, 64, &[1, 192, 256], &[192]),
            ("at an anchor", 4_096, 64, &[1, 3_968, 4_032], &[3_968]),
            ("past an anchor", 4_224, 64, &[1, 4_096, 4_160], &[]),
            (
                "anchor ages",
                4_288,
                64,
                &[1, 4_096, 4_160, 4_224],
                &[4_160],
            ),
            (
                "checkpoints",
                512,
                64,
                &[1, 384, 400, 448, 470],
                &[384, 400, 470],
            ),
            ("interval 8", 1_032, 8, &[1, 512, 1_016, 1_024], &[1_016]),
            ("never above n", 128, 64, &[1, 64, 128, 130], &[]),
        ];
        for (what, n, interval, stored, expected) in cases {
            assert_eq!(retired_raw(n, interval, stored), expected, "{what}");
        }
    }

    fn sealing_raw(n: u64, interval: u64, sealed_through: u64) -> Option<(u64, u64)> {
        sealing(
            WorldRevision::from_raw(n),
            interval,
            WorldRevision::from_raw(sealed_through),
        )
        .map(|span| (span.first.raw(), span.last.raw()))
    }

    /// One case: what, n, interval, sealed through before the commit, expected span.
    type SealCase = (&'static str, u64, u64, u64, Option<(u64, u64)>);

    /// D-SRB-2 over the cases a save can be in, each expected value written from the rule as `ARC-89`
    /// states it: nothing before `2A`, the first block at `2A`, the steady state one span late, nothing
    /// off the anchor lattice, nothing twice, another interval, a save resumed under a smaller interval,
    /// and never a span reaching past `n − A`.
    #[test]
    fn the_rule_seals_the_span_one_anchor_behind_each_anchor_commit_and_nothing_else() {
        let cases: [SealCase; 11] = [
            ("first anchor", 4_096, 64, 0, None),
            ("below 2A", 8_000, 64, 0, None),
            ("first seal at 2A", 8_192, 64, 0, Some((1, 4_096))),
            ("steady state", 12_288, 64, 4_096, Some((4_097, 8_192))),
            ("off the lattice", 12_352, 64, 4_096, None),
            ("scheduled, not an anchor", 12_224, 64, 4_096, None),
            ("already sealed", 12_288, 64, 8_192, None),
            ("interval 2", 256, 2, 0, Some((1, 128))),
            ("interval 2, later", 640, 2, 384, Some((385, 512))),
            ("after a smaller interval", 1_536, 8, 1_024, None),
            (
                "resumed under interval 8",
                2_048,
                8,
                1_024,
                Some((1_025, 1_536)),
            ),
        ];
        for (what, n, interval, sealed_through, expected) in cases {
            let sealed = sealing_raw(n, interval, sealed_through);
            assert_eq!(sealed, expected, "{what}");
            if let Some((first, last)) = sealed {
                assert!(
                    first == sealed_through + 1 && last < n - 64 * interval + 1,
                    "{what}: the span starts after the last block and ends at or before n − A"
                );
            }
        }
    }
}
