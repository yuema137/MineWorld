//! A world and its save, in one process: create, drive, drop, resume, verify — and every way a save
//! can fail to be trusted (step-06 C3).
//!
//! Every test drives a real `PersistentWorld` against a real SQLite file. An in-memory twin — the bare
//! kernel, driven with the same calls — is the independent oracle for "the same world": what the save
//! rebuilds is compared with what a world that never touched a save became.

mod support;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use mineworld_contracts::{
    ActionResult, EntityId, Event, EventEnvelope, EventSchemaVersion, EventTypeId, Rejection,
    SystemId, Visibility,
};
use mineworld_kernel::{
    Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, World,
    WorldView,
};
use mineworld_persistence::backend::{
    FactRow, Facts, ManifestRow, RevisionRow, RevisionSpan, Revisions, SealedSpan,
};
use mineworld_persistence::block::{self, BlockKeys};
use mineworld_persistence::{
    Creation, Durability, PersistError, PersistenceBackend, PersistentWorld, SqliteBackend,
    WorldRevision, replay_until, verify, world_before,
};
use support::{
    Echo, Ledger, Noted, Scratch, Step, assembled, composed, encode, genesis_facts, script, t,
};

const INSTANCE: u128 = 0x5eed_0000_0000_0000_0000_0000_0000_0007;
const INTERVAL: u64 = 16;
const STEPS: usize = 151;

fn create(scratch: &Scratch) -> (PersistentWorld, Vec<EntityId>) {
    let backend = SqliteBackend::create(scratch.path(), Durability::ProcessCrash).expect("creates");
    let (world, people) = assembled();
    let (persisted, _) = PersistentWorld::create(
        Box::new(backend),
        world,
        Creation {
            instance: INSTANCE,
            pack: "test".to_owned(),
            at: t(0),
            facts: genesis_facts(&people),
        },
    )
    .expect("a save is created");
    (persisted.snapshot_every(INTERVAL), people)
}

fn open(scratch: &Scratch) -> Box<dyn PersistenceBackend> {
    Box::new(SqliteBackend::open(scratch.path(), Durability::ProcessCrash).expect("opens"))
}

/// The twin: the bare kernel, assembled and begun exactly as `create` does.
fn twin() -> (World, Vec<EventEnvelope>) {
    let (mut world, people) = assembled();
    let facts = world.genesis(t(0), genesis_facts(&people)).expect("begins");
    (world, facts)
}

/// Drives a persisted world: advance to each step's instant, then dispatch it. Returns the facts.
fn drive(
    persisted: &mut PersistentWorld,
    people: &[EntityId],
    steps: &[Step],
) -> Vec<EventEnvelope> {
    let mut facts = Vec::new();
    for step in steps {
        facts.extend(
            persisted
                .advance_to(t(step.at))
                .expect("advances")
                .into_events(),
        );
        match persisted.dispatch(&step.intent(people), t(step.at)) {
            Ok(dispatched) => facts.extend(dispatched.events().to_vec()),
            Err(error) => panic!("dispatch failed: {error}"),
        }
    }
    facts
}

/// Drives the twin with the same calls. Returns the facts and how many advances fired something.
fn drive_twin(world: &mut World, people: &[EntityId], steps: &[Step]) -> (Vec<EventEnvelope>, u64) {
    let (mut facts, mut fired) = (Vec::new(), 0);
    for step in steps {
        let advanced = world.advance_to(t(step.at)).expect("advances");
        if advanced.instants() > 0 {
            fired += 1;
        }
        facts.extend(advanced.into_events());
        facts.extend(
            world
                .dispatch(&step.intent(people), t(step.at))
                .expect("dispatches")
                .events()
                .to_vec(),
        );
    }
    (facts, fired)
}

fn snapshot_bytes(world: &World) -> Vec<u8> {
    encode(&world.snapshot().expect("snapshots"))
}

// ---------------------------------------------------------------------------------------------
// a save rebuilds the world it saved
// ---------------------------------------------------------------------------------------------

#[test]
fn a_resumed_world_is_the_world_that_was_saved_and_continues_like_its_twin() {
    let scratch = Scratch::new("resume");
    // 151 steps: the head then falls between two snapshots (asserted below), so resuming has to
    // re-execute a tail rather than merely load.
    let steps = script(STEPS, 10, 1);
    let (mut persisted, people) = create(&scratch);
    let saved_facts = drive(&mut persisted, &people, &steps);
    let head = persisted.revision();
    drop(persisted);

    let (mut world, mut twin_facts) = twin();
    let (driven, fired) = drive_twin(&mut world, &people, &steps);
    twin_facts.extend(driven);

    // Located first (ARC-23): genesis, one revision per request whatever its answer, one per advance
    // that fired — counted on the twin, which knows nothing about saves.
    assert_eq!(
        head.raw(),
        1 + STEPS as u64 + fired,
        "the journal holds exactly the inputs that moved it"
    );
    assert!(fired > 20, "the script exercises advances: {fired}");
    assert_eq!(
        encode(&saved_facts),
        encode(&twin_facts[4..]),
        "persisting changed no fact"
    );

    let (mut resumed, how) = PersistentWorld::resume(open(&scratch), composed()).expect("resumes");
    let expected_snapshot = head.raw() - head.raw() % INTERVAL;
    assert_eq!(how.head, head);
    assert_eq!(
        how.snapshot.raw(),
        expected_snapshot,
        "the newest snapshot was read"
    );
    assert_eq!(
        how.replayed,
        head.raw() % INTERVAL,
        "and the tail after it re-executed"
    );
    assert!(
        how.replayed > 0,
        "the tail is not empty, so re-execution was exercised"
    );
    assert_eq!(resumed.instance(), INSTANCE, "the same world, by identity");
    assert_eq!(
        snapshot_bytes(resumed.world()),
        snapshot_bytes(&world),
        "the rebuilt state is the twin's, byte for byte"
    );

    let more = script(40, 10 + 37 * STEPS as i64, 1_000);
    let after_resume = drive(&mut resumed, &people, &more);
    let (after_twin, _) = drive_twin(&mut world, &people, &more);
    assert!(
        after_twin.len() > 40,
        "the continuation records facts: {}",
        after_twin.len()
    );
    assert_eq!(
        after_resume[0].id().raw(),
        u64::try_from(twin_facts.len()).expect("small") + 1,
        "identity continues at the next EventId"
    );
    assert_eq!(
        encode(&after_resume),
        encode(&after_twin),
        "and the facts continue identically"
    );
    assert_eq!(snapshot_bytes(resumed.world()), snapshot_bytes(&world));
}

/// `world_before(at)` is the twin driven only through the inputs before `at` and then moved to the second before it:
/// before the head's instant, across a snapshot, inside an advance, and nothing at the world's first instant.
#[test]
fn the_world_before_an_instant_is_the_twin_that_never_reached_it() {
    let scratch = Scratch::new("before");
    let steps = script(STEPS, 10, 1);
    let (mut persisted, people) = create(&scratch);
    drive(&mut persisted, &people, &steps);
    let head = persisted.world().now().seconds();
    drop(persisted);
    let backend = open(&scratch);

    let mut instants = vec![head, head + 1, 1, 2, 11];
    instants.extend(
        steps
            .iter()
            .step_by(13)
            .flat_map(|step| [step.at, step.at + 1, step.at + 301]),
    );
    for at in instants.into_iter().filter(|at| *at <= head + 1) {
        let before = world_before(backend.as_ref(), composed(), t(at))
            .expect("reads")
            .expect("it had begun");
        let (mut world, _) = twin();
        let earlier: Vec<Step> = script(STEPS, 10, 1)
            .into_iter()
            .take_while(|step| step.at < at)
            .collect();
        drive_twin(&mut world, &people, &earlier);
        let _ = world.advance_to(t(at - 1)).expect("advances");
        assert_eq!(
            snapshot_bytes(&before),
            snapshot_bytes(&world),
            "the world before {at}"
        );
    }
    let none = world_before(backend.as_ref(), composed(), t(0)).expect("reads");
    assert!(none.is_none(), "nothing stood before the world began");
}

#[test]
fn verification_re_executes_every_revision_and_every_snapshot_from_genesis() {
    let scratch = Scratch::new("verify");
    let steps = script(120, 10, 1);
    let (mut persisted, people) = create(&scratch);
    drive(&mut persisted, &people, &steps);
    let head = persisted.revision();
    drop(persisted);

    let (mut world, mut twin_facts) = twin();
    twin_facts.extend(drive_twin(&mut world, &people, &steps).0);

    let verified = verify(open(&scratch).as_ref(), composed()).expect("the history reproduces");
    assert_eq!(verified.head, head);
    assert_eq!(
        verified.revisions,
        head.raw(),
        "every revision, genesis included"
    );
    assert_eq!(
        verified.facts,
        u64::try_from(twin_facts.len()).expect("small"),
        "every fact the twin recorded was compared"
    );
    // Retention (ARC-81): below the first anchor (64 · INTERVAL) the save keeps genesis and the
    // newest two scheduled snapshots, and each of them equals the history's state.
    assert!(
        head.raw() / INTERVAL > 2,
        "pruning has happened: head {head}"
    );
    assert!(
        head.raw() < 64 * INTERVAL,
        "and no anchor exists yet: head {head}"
    );
    assert_eq!(
        verified.snapshots, 3,
        "genesis and the newest two scheduled snapshots, each equal to the history's state"
    );
}

/// `replay_until` gives the world as it stood at an instant that lies between two requests, inside an
/// advance the save journaled as one, and at the instant of a request, with what it did. Mutants: the advance
/// is applied whole, or not at all; what happened at the instant itself is left out.
#[test]
fn a_save_gives_the_world_as_it_stood_at_an_instant_gone_by() {
    let scratch = Scratch::new("until");
    let steps = script(120, 10, 1);
    let (mut persisted, people) = create(&scratch);
    drive(&mut persisted, &people, &steps);
    drop(persisted);

    let mut between = 0;
    for cut in [1, 40, 41, 42, 119] {
        let at = t(steps[cut].at - 1);
        let (mut world, _) = twin();
        drive_twin(&mut world, &people, &steps[..cut]);
        if world.advance_to(at).expect("advances").instants() > 0 {
            between += 1;
        }
        let mut seen = 0;
        let replayed = replay_until(open(&scratch).as_ref(), composed(), at, |_| seen += 1)
            .expect("the history reproduces");
        assert_eq!(
            snapshot_bytes(&replayed),
            snapshot_bytes(&world),
            "cut {cut}"
        );
        assert!(seen > cut, "every revision was shown: {seen}");

        // The instant somebody acted: what they did then is part of it.
        let at = steps[cut].at;
        let through = steps.partition_point(|step| step.at <= at);
        let (mut world, _) = twin();
        drive_twin(&mut world, &people, &steps[..through]);
        let replayed = replay_until(open(&scratch).as_ref(), composed(), t(at), |_| {})
            .expect("the history reproduces");
        assert_eq!(
            snapshot_bytes(&replayed),
            snapshot_bytes(&world),
            "at the act of cut {cut}"
        );
    }
    assert!(
        between > 0,
        "some instant lies inside an advance that fired"
    );
    assert!(matches!(
        replay_until(open(&scratch).as_ref(), composed(), t(-1), |_| {}),
        Err(PersistError::NotBegun { .. })
    ));
    // The last instant of the save is its own; the one after it is nobody's.
    let end = steps.last().expect("steps").at;
    assert!(replay_until(open(&scratch).as_ref(), composed(), t(end), |_| {}).is_ok());
    assert!(matches!(
        replay_until(open(&scratch).as_ref(), composed(), t(end + 1), |_| {}),
        Err(PersistError::AfterTheEnd { at, last }) if at == t(end + 1) && last == t(end)
    ));
}

// ---------------------------------------------------------------------------------------------
// what is journaled
// ---------------------------------------------------------------------------------------------

#[test]
fn every_request_is_a_revision_and_an_idle_advance_is_not() {
    let scratch = Scratch::new("journaling");
    let (mut persisted, people) = create(&scratch);
    let begun = persisted.revision();
    assert_eq!(begun, WorldRevision::GENESIS);

    let _ = persisted.advance_to(t(50)).expect("advances");
    assert_eq!(
        persisted.revision(),
        begun,
        "nothing was due: the clock moved, nothing else"
    );

    let at = |seconds, action, text: &str| Step {
        at: seconds,
        action: mineworld_contracts::ActionId::from_raw(action),
        actor: 0,
        target: Some(1),
        text: Some(text.to_owned()),
    };
    let rejected = persisted
        .dispatch(&at(60, 1, "").intent(&people), t(60))
        .expect("answered");
    assert_eq!(
        *rejected.result(),
        ActionResult::Rejected(Rejection::PreconditionFailed)
    );
    assert_eq!(
        persisted.revision().raw(),
        2,
        "a rejected request is journaled"
    );

    let fault = persisted
        .dispatch(&at(70, 2, "fault").intent(&people), t(70))
        .expect_err("the system breaks its contract");
    assert!(
        matches!(
            fault,
            PersistError::Kernel(KernelError::ActionNotResolvedBySystem { .. })
        ),
        "{fault:?}"
    );
    assert_eq!(
        persisted.revision().raw(),
        3,
        "a fault is journaled as the request's outcome"
    );

    let _ = persisted
        .dispatch(&at(80, 3, "kept").intent(&people), t(80))
        .expect("accepted");
    let _ = persisted.advance_to(t(500)).expect("the reminder fires");
    assert_eq!(
        persisted.revision().raw(),
        5,
        "and an advance that fired something is a revision"
    );
    assert_eq!(persisted.highest_action_id().expect("reads"), Some(3));
    let world_now = persisted.world().now();
    drop(persisted);

    let (mut resumed, how) = PersistentWorld::resume(open(&scratch), composed()).expect("resumes");
    assert_eq!(
        (how.snapshot.raw(), how.replayed),
        (1, 4),
        "the fault re-executed to the same error"
    );
    assert_eq!(
        resumed.world().now(),
        t(500),
        "the clock resumes at the last revision's instant"
    );
    assert_eq!(world_now, t(500));
    verify(open(&scratch).as_ref(), composed()).expect("and the history verifies");

    assert!(
        resumed.checkpoint().expect("checkpoints"),
        "at the head's instant a checkpoint is written"
    );
    let _ = resumed.advance_to(t(600)).expect("an idle advance");
    assert!(
        !resumed.checkpoint().expect("answers"),
        "after an idle advance it is not: the clock moved past every state the history produces (F-12)"
    );
    verify(open(&scratch).as_ref(), composed()).expect("and the checkpoint agrees with history");
}

#[test]
fn a_committed_revision_is_on_disk_when_dispatch_returns() {
    let scratch = Scratch::new("durable");
    let (mut persisted, people) = create(&scratch);
    for step in script(5, 10, 1) {
        let _ = persisted.advance_to(t(step.at)).expect("advances");
        let _ = persisted
            .dispatch(&step.intent(&people), t(step.at))
            .expect("answered");
        let other = SqliteBackend::open(scratch.path(), Durability::ProcessCrash).expect("opens");
        assert_eq!(
            other.head().expect("reads"),
            persisted.revision(),
            "a second connection sees the revision: committed, not buffered"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// state that existed only in memory is detected
// ---------------------------------------------------------------------------------------------

/// A system that breaks INV-7: it keeps a count in a process-wide variable rather than in a
/// component, and states it in every fact it emits. Exactly the state a save cannot carry.
struct Forgetful;

static REMEMBERED_ONLY_IN_MEMORY: AtomicU32 = AtomicU32::new(0);

impl SystemIdentity for Forgetful {
    const ID: SystemId = SystemId::from_static("forgetful");
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Counted {
    count: u32,
}

impl Event for Counted {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("counted");
    const OWNER: SystemId = Forgetful::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl System for Forgetful {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .emitting::<Counted>()
            .subscribing_to::<Noted>()
    }

    fn react(
        &self,
        _: &mut WorldView<'_, Self>,
        _: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        let count = REMEMBERED_ONLY_IN_MEMORY.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(vec![Emission::new::<Counted>(
            encode(&Counted { count }),
            Visibility::SystemInternal,
        )])
    }
}

fn forgetful_world() -> World {
    let mut world = composed();
    world.install(Forgetful).expect("installs");
    world
}

#[test]
fn state_kept_outside_the_stores_is_detected_as_a_divergence_at_the_revision_it_shows() {
    let scratch = Scratch::new("forgetful");
    let backend = SqliteBackend::create(scratch.path(), Durability::ProcessCrash).expect("creates");
    let mut world = forgetful_world();
    let people: Vec<EntityId> = support::PEOPLE
        .iter()
        .map(|key| {
            world
                .create_entity(
                    mineworld_contracts::EntityKey::new(*key).expect("a key"),
                    mineworld_contracts::EntityType::Person,
                )
                .expect("created")
        })
        .collect();
    let (persisted, _) = PersistentWorld::create(
        Box::new(backend),
        world,
        Creation {
            instance: INSTANCE,
            pack: "test".to_owned(),
            at: t(0),
            facts: genesis_facts(&people),
        },
    )
    .expect("creates");
    let mut persisted = persisted.snapshot_every(8);

    // Record, per revision, whether it recorded a `noted` fact — which is when the count shows.
    let mut shows = Vec::new();
    for step in script(30, 10, 1) {
        let _ = persisted.advance_to(t(step.at)).expect("advances");
        let before = persisted.revision();
        let dispatched = persisted
            .dispatch(&step.intent(&people), t(step.at))
            .expect("answered");
        if dispatched
            .events()
            .iter()
            .any(|fact| *fact.event_type() == Noted::EVENT_TYPE)
        {
            shows.push(WorldRevision::from_raw(before.raw() + 1));
        }
    }
    let head = persisted.revision();
    drop(persisted);

    let snapshot = head.raw() - head.raw() % 8;
    let first_after = *shows
        .iter()
        .find(|revision| revision.raw() > snapshot)
        .expect("the tail holds a revision that shows the count");
    let resumed = PersistentWorld::resume(open(&scratch), forgetful_world());
    assert!(
        matches!(&resumed, Err(PersistError::ReplayDiverged { revision, .. }) if *revision == first_after),
        "resume refuses at the first tail revision whose facts carry the count ({first_after}): {:?}",
        resumed.err()
    );

    let verified = verify(open(&scratch).as_ref(), forgetful_world());
    assert!(
        matches!(&verified, Err(PersistError::ReplayDiverged { revision, .. }) if *revision == WorldRevision::GENESIS),
        "verification refuses at genesis, whose four `born` facts the count already followed: {verified:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// a damaged save is refused
// ---------------------------------------------------------------------------------------------

fn sql(scratch: &Scratch, statement: &str) {
    let connection =
        rusqlite::Connection::open(SqliteBackend::file(scratch.path())).expect("opens");
    let changed = connection.execute(statement, []).expect("executes");
    assert!(changed > 0, "the tampering touched a row: {statement}");
}

fn saved(scratch: &Scratch, steps: usize) -> WorldRevision {
    let (mut persisted, people) = create(scratch);
    drive(&mut persisted, &people, &script(steps, 10, 1));
    persisted.revision()
}

#[test]
fn an_altered_fact_or_snapshot_is_refused_where_it_was_altered() {
    let scratch = Scratch::new("tamper-fact");
    let head = saved(&scratch, 40);
    let altered: i64 = rusqlite::Connection::open(SqliteBackend::file(scratch.path()))
        .expect("opens")
        .query_row(
            "SELECT revision FROM facts WHERE event_id = (SELECT MAX(event_id) FROM facts)",
            [],
            |row| row.get(0),
        )
        .expect("the newest fact's revision");
    let altered = u64::try_from(altered).expect("a revision");
    assert!(
        altered > head.raw() - head.raw() % INTERVAL,
        "the altered fact ({altered}) lies after the newest snapshot, in the re-executed tail"
    );
    sql(
        &scratch,
        "UPDATE facts SET fact = CAST(REPLACE(CAST(fact AS TEXT), 'public', 'system_internal') AS BLOB)
         WHERE event_id = (SELECT MAX(event_id) FROM facts)",
    );
    let resumed = PersistentWorld::resume(open(&scratch), composed());
    assert!(
        matches!(&resumed, Err(PersistError::ReplayDiverged { revision, .. }) if revision.raw() == altered),
        "refused at exactly the revision whose fact was altered ({altered}): {:?}",
        resumed.err()
    );

    // A stored snapshot is a zstd frame of its JSON (ARC-81). (a) Bytes that are no frame at all are
    // damage, named with the revision — by resume when it is the snapshot resume reads, and by verify.
    let scratch = Scratch::new("tamper-snapshot-frame");
    let head = saved(&scratch, 40);
    let newest = open(&scratch)
        .latest_snapshot(head)
        .expect("reads")
        .expect("a snapshot")
        .0;
    assert!(
        newest.raw() > 1,
        "the newest snapshot is a scheduled one: {newest}"
    );
    sql(
        &scratch,
        &format!(
            "UPDATE snapshots SET snapshot = CAST('{{}}' AS BLOB) WHERE revision = {}",
            newest.raw()
        ),
    );
    let not_a_frame = format!("the snapshot at {newest} does not decompress");
    let resumed = PersistentWorld::resume(open(&scratch), composed());
    assert!(
        matches!(&resumed, Err(PersistError::Damaged { detail }) if detail.starts_with(&not_a_frame)),
        "{:?}",
        resumed.err()
    );
    let verified = verify(open(&scratch).as_ref(), composed());
    assert!(
        matches!(&verified, Err(PersistError::Damaged { detail }) if detail.starts_with(&not_a_frame)),
        "{verified:?}"
    );

    // (b) A valid frame of other JSON — genesis' snapshot copied over a later one — decompresses and
    // decodes, and disagrees with history at exactly that revision.
    let scratch = Scratch::new("tamper-snapshot-state");
    let head = saved(&scratch, 40);
    let newest = open(&scratch)
        .latest_snapshot(head)
        .expect("reads")
        .expect("a snapshot")
        .0;
    sql(
        &scratch,
        &format!(
            "UPDATE snapshots SET snapshot = (SELECT snapshot FROM snapshots WHERE revision = 1)
             WHERE revision = {}",
            newest.raw()
        ),
    );
    let verified = verify(open(&scratch).as_ref(), composed());
    assert!(
        matches!(&verified, Err(PersistError::SnapshotDisagreesWithHistory { revision }) if *revision == newest),
        "{verified:?}"
    );
}

#[test]
fn saves_written_by_the_format_2_and_format_3_builds_are_refused_by_name() {
    // Format 2 was written by the build before SR (pr-s6-save-retention.md §14.1): uncompressed
    // snapshot rows. Format 3 by the build before SR-b (pr-sr-b-log-compression.md §14.2): no `sealed`
    // table, and snapshots referencing the journal. Each is copied first, because opening a save in WAL
    // mode writes beside it.
    for older in [2, 3] {
        let scratch = Scratch::new(&format!("format-{older}"));
        let fixture = std::path::PathBuf::from(format!(
            "{}/tests/fixtures/format-{older}",
            env!("CARGO_MANIFEST_DIR")
        ));
        std::fs::copy(
            SqliteBackend::file(&fixture),
            SqliteBackend::file(scratch.path()),
        )
        .expect("the fixture copies");
        let outdated = |result: Result<(), PersistError>| {
            assert!(
                matches!(
                    result,
                    Err(PersistError::SaveFormatOutdated { saved, supported: 4 }) if saved == older
                ),
                "format {older}: {result:?}"
            );
        };
        outdated(PersistentWorld::resume(open(&scratch), composed()).map(|_| ()));
        outdated(verify(open(&scratch).as_ref(), composed()).map(|_| ()));
        let stored = open(&scratch).manifest().expect("the manifest row reads");
        assert_eq!(
            stored.format, older,
            "the refusal read the fixture's own format"
        );
    }
}

#[test]
fn a_save_of_another_format_or_another_composition_is_refused_by_name() {
    let scratch = Scratch::new("format");
    saved(&scratch, 3);
    sql(&scratch, "UPDATE manifest SET format = 5");
    assert!(matches!(
        PersistentWorld::resume(open(&scratch), composed()),
        Err(PersistError::SaveFormatTooNew {
            saved: 5,
            supported: 4
        })
    ));
    // Format 1 is S5's, written before a declaration recorded the owners of borrowed vocabularies
    // (ARC-26); format 2 stored snapshots uncompressed (ARC-81); format 3 kept every log row live
    // (ARC-89). Each is refused by name rather than decoded on a guess.
    for older in [1, 2, 3] {
        sql(&scratch, &format!("UPDATE manifest SET format = {older}"));
        assert!(matches!(
            PersistentWorld::resume(open(&scratch), composed()),
            Err(PersistError::SaveFormatOutdated { saved, supported: 4 }) if saved == older
        ));
    }

    let scratch = Scratch::new("composition");
    saved(&scratch, 3);
    let mut missing = World::new();
    missing.install(Ledger).expect("installs");
    assert!(matches!(
        PersistentWorld::resume(open(&scratch), missing),
        Err(PersistError::CompositionDiffers { position: 1, saved: Some(saved), running: None, .. })
            if saved == Echo::ID
    ));
    let mut swapped = World::new();
    swapped.install(Echo).expect("installs");
    swapped.install(Ledger).expect("installs");
    assert!(matches!(
        PersistentWorld::resume(open(&scratch), swapped),
        Err(PersistError::CompositionDiffers { position: 0, .. })
    ));
}

struct Plain;
struct PlainNext;

impl SystemIdentity for Plain {
    const ID: SystemId = SystemId::from_static("plain");
}
impl SystemIdentity for PlainNext {
    const ID: SystemId = SystemId::from_static("plain");
}
impl System for Plain {
    const VERSION: SystemVersion = SystemVersion::new(1);
    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
    }
}
impl System for PlainNext {
    const VERSION: SystemVersion = SystemVersion::new(2);
    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
    }
}

fn plain_save(scratch: &Scratch, world: World) {
    let backend = SqliteBackend::create(scratch.path(), Durability::ProcessCrash).expect("creates");
    PersistentWorld::create(
        Box::new(backend),
        world,
        Creation {
            instance: INSTANCE,
            pack: "plain".to_owned(),
            at: t(0),
            facts: Vec::new(),
        },
    )
    .expect("creates");
}

fn with<S: System>(system: S) -> World {
    let mut world = World::new();
    world.install(system).expect("installs");
    world
}

#[test]
fn a_save_written_by_another_version_of_a_system_is_refused_whichever_way_it_differs() {
    let scratch = Scratch::new("newer");
    plain_save(&scratch, with(PlainNext));
    assert!(matches!(
        PersistentWorld::resume(open(&scratch), with(Plain)),
        Err(PersistError::PersistedSystemTooNew { saved, running, .. })
            if saved == SystemVersion::new(2) && running == SystemVersion::new(1)
    ));

    let scratch = Scratch::new("older");
    plain_save(&scratch, with(Plain));
    assert!(matches!(
        PersistentWorld::resume(open(&scratch), with(PlainNext)),
        Err(PersistError::PersistedSystemOutdated { saved, running, .. })
            if saved == SystemVersion::new(1) && running == SystemVersion::new(2)
    ));
}

#[test]
fn a_save_is_never_created_over_another_nor_opened_where_there_is_none() {
    let scratch = Scratch::new("exists");
    saved(&scratch, 1);
    assert!(matches!(
        SqliteBackend::create(scratch.path(), Durability::ProcessCrash),
        Err(PersistError::SaveExists { .. })
    ));
    let empty = Scratch::new("empty");
    assert!(matches!(
        SqliteBackend::open(empty.path(), Durability::ProcessCrash),
        Err(PersistError::NoSave { .. })
    ));
}

// ---------------------------------------------------------------------------------------------
// a reader sees one history while the writer seals (ARC-89 I-SRB-5)
// ---------------------------------------------------------------------------------------------

/// Drives `persisted` with the script's next steps until its head reaches `head`.
fn drive_to<'a>(
    persisted: &mut PersistentWorld,
    people: &[EntityId],
    steps: &mut impl Iterator<Item = &'a Step>,
    head: u64,
) {
    while persisted.revision().raw() < head {
        let Some(step) = steps.next() else {
            panic!("the script ended before r{head}");
        };
        let _ = persisted.advance_to(t(step.at)).expect("advances");
        let _ = persisted.dispatch(&step.intent(people), t(step.at));
    }
}

#[test]
fn a_cursor_reads_one_history_while_another_connection_seals_the_rows_ahead_of_it() {
    // Interval 16: anchors every 1 024 revisions, so the live tail outgrows one page of the cursor
    // (1 024 rows) before the first seal at 2 048 — the reader has rows left to read in the tail when
    // the writer moves them into a block.
    let scratch = Scratch::new("concurrent-seal");
    let (mut persisted, people) = create(&scratch);
    let script = script(4_000, 10, 1);
    let mut steps = script.iter();
    drive_to(&mut persisted, &people, &mut steps, 2_040);
    let opened_at = persisted.revision().raw();
    assert!(
        open(&scratch).sealed().expect("reads").is_empty(),
        "nothing is sealed yet at r{opened_at}"
    );

    let reader = open(&scratch);
    let mut cursor = reader
        .revisions_after(WorldRevision::from_raw(0))
        .expect("a cursor");
    let first = cursor.next().expect("a revision").expect("reads");
    assert_eq!(first.revision, WorldRevision::GENESIS);

    // The writer seals 1–1 024 at r2 048 and 1 025–2 048 at r3 072, while the cursor is open.
    drive_to(&mut persisted, &people, &mut steps, 3_080);
    let sealed = open(&scratch).sealed().expect("reads");
    assert_eq!(
        sealed
            .iter()
            .map(|block| block.span.to_string())
            .collect::<Vec<_>>(),
        ["r1–r1024", "r1025–r2048"],
        "the rows ahead of the cursor were sealed meanwhile"
    );

    let rest: Vec<u64> = cursor
        .map(|stored| stored.expect("the cursor reads on").revision.raw())
        .collect();
    assert_eq!(
        rest,
        (2..=opened_at).collect::<Vec<_>>(),
        "every revision of the history the cursor opened on, once, in order — none missed, none \
         repeated, none from after it opened"
    );

    // A cursor opened now reads the new history: two blocks, then the tail, to the new head.
    let head = persisted.revision().raw();
    let now: Vec<u64> = reader
        .revisions_after(WorldRevision::from_raw(1_000))
        .expect("a cursor")
        .map(|stored| stored.expect("reads").revision.raw())
        .collect();
    assert_eq!(now, (1_001..=head).collect::<Vec<_>>());
}

// ---------------------------------------------------------------------------------------------
// a damaged block is refused where it was damaged; resume never reads one (ARC-89 ASRB-9)
// ---------------------------------------------------------------------------------------------

/// The keys and both frames of the first sealed block, read as stored.
fn first_block(scratch: &Scratch) -> (BlockKeys, Vec<u8>, Vec<u8>) {
    let connection =
        rusqlite::Connection::open(SqliteBackend::file(scratch.path())).expect("opens");
    connection
        .query_row(
            "SELECT first_revision, last_revision, first_event_id, last_event_id, max_action_id,
                    journal, facts FROM sealed ORDER BY first_revision LIMIT 1",
            [],
            |row| {
                let raw = |value: i64| u64::try_from(value).expect("stored non-negative");
                let keys = BlockKeys {
                    span: RevisionSpan {
                        first: WorldRevision::from_raw(raw(row.get(0)?)),
                        last: WorldRevision::from_raw(raw(row.get(1)?)),
                    },
                    first_event_id: row.get::<_, Option<i64>>(2)?.map(raw),
                    last_event_id: row.get::<_, Option<i64>>(3)?.map(raw),
                    max_action_id: row.get::<_, Option<i64>>(4)?.map(raw),
                };
                Ok((keys, row.get(5)?, row.get(6)?))
            },
        )
        .expect("a sealed block")
}

fn replace_first_facts_frame(scratch: &Scratch, frame: &[u8]) {
    let connection =
        rusqlite::Connection::open(SqliteBackend::file(scratch.path())).expect("opens");
    let changed = connection
        .execute(
            "UPDATE sealed SET facts = ?1 WHERE first_revision = 1",
            [frame],
        )
        .expect("executes");
    assert_eq!(changed, 1);
}

/// A save at interval 16 past r2 048, so that r1–r1 024 is sealed.
fn sealed_save(scratch: &Scratch) -> WorldRevision {
    let (mut persisted, people) = create(scratch);
    let script = script(1_400, 10, 1);
    drive_to(&mut persisted, &people, &mut script.iter(), 2_100);
    persisted.revision()
}

#[test]
fn a_damaged_block_is_refused_naming_its_span_and_a_changed_fact_where_it_was_logged() {
    // (a) A facts frame that is no zstd frame at all: damage, named with the block's span, from
    // verify and from a reader of the log; resume reads no block and still succeeds (I-SRB-4).
    let scratch = Scratch::new("tamper-block-frame");
    let head = sealed_save(&scratch);
    let (keys, _, _) = first_block(&scratch);
    assert_eq!(
        keys.span.to_string(),
        "r1–r1024",
        "located: the first block"
    );
    replace_first_facts_frame(&scratch, b"not a zstd frame");
    let named = |result: Result<(), PersistError>, by: &str| {
        assert!(
            matches!(&result, Err(PersistError::Damaged { detail })
                if detail.starts_with("the sealed block r1–r1024 does not decompress")),
            "{by}: {result:?}"
        );
    };
    named(
        verify(open(&scratch).as_ref(), composed()).map(|_| ()),
        "verify",
    );
    let reader = open(&scratch);
    named(
        reader
            .facts_after(None)
            .expect("a cursor")
            .try_for_each(|fact| fact.map(|_| ())),
        "the fact stream",
    );
    let (_, how) = PersistentWorld::resume(open(&scratch), composed())
        .expect("resume never reads a sealed block");
    assert_eq!(how.head, head);

    // (b) A valid frame of the same rows with one byte of one fact changed: it decodes, and replay
    // refuses at exactly the revision that logged that fact; resume still succeeds.
    let scratch = Scratch::new("tamper-block-fact");
    let head = sealed_save(&scratch);
    let (keys, journal, facts) = first_block(&scratch);
    let journal = block::decode_journal(&keys, &journal).expect("decodes");
    let mut facts = block::decode_facts(&keys, &facts).expect("decodes");
    let chosen = facts.len() / 2;
    let changed_at = facts[chosen].revision;
    let bytes = &mut facts[chosen].fact.bytes;
    let public = bytes
        .windows(6)
        .position(|window| window == b"public")
        .expect("a public fact");
    bytes[public] = b'P';
    let forged = block::encode_block(keys.span, &journal, &facts).expect("re-seals");
    assert_eq!(forged.keys, keys, "the same rows, so the same keys");
    replace_first_facts_frame(&scratch, &forged.facts);
    let verified = verify(open(&scratch).as_ref(), composed());
    assert!(
        matches!(&verified, Err(PersistError::ReplayDiverged { revision, .. }) if *revision == changed_at),
        "refused at {changed_at}, the revision of the changed fact: {verified:?}"
    );
    let (_, how) = PersistentWorld::resume(open(&scratch), composed()).expect("resumes");
    assert_eq!(how.head, head);
}

// ---------------------------------------------------------------------------------------------
// a world that cannot save stops
// ---------------------------------------------------------------------------------------------

/// A real SQLite backend whose commits can be made to fail on demand.
struct Failing {
    inner: SqliteBackend,
    fail: Rc<Cell<bool>>,
}

impl PersistenceBackend for Failing {
    fn initialize(
        &mut self,
        manifest: &ManifestRow,
        genesis: &RevisionRow,
    ) -> Result<(), PersistError> {
        self.inner.initialize(manifest, genesis)
    }
    fn manifest(&self) -> Result<ManifestRow, PersistError> {
        self.inner.manifest()
    }
    fn head(&self) -> Result<WorldRevision, PersistError> {
        self.inner.head()
    }
    fn commit(&mut self, revision: &RevisionRow) -> Result<(), PersistError> {
        if self.fail.get() {
            return Err(PersistError::Storage {
                detail: "disk full (injected)".to_owned(),
            });
        }
        self.inner.commit(revision)
    }
    fn revisions_after(&self, after: WorldRevision) -> Result<Revisions<'_>, PersistError> {
        self.inner.revisions_after(after)
    }
    fn facts_after(&self, after: Option<u64>) -> Result<Facts<'_>, PersistError> {
        self.inner.facts_after(after)
    }
    fn facts_of(&self, revision: WorldRevision) -> Result<Vec<FactRow>, PersistError> {
        self.inner.facts_of(revision)
    }
    fn last_facts(&self, count: usize) -> Result<Vec<FactRow>, PersistError> {
        self.inner.last_facts(count)
    }
    fn latest_snapshot(
        &self,
        at_most: WorldRevision,
    ) -> Result<Option<(WorldRevision, Vec<u8>)>, PersistError> {
        self.inner.latest_snapshot(at_most)
    }
    fn snapshot_revisions(&self) -> Result<Vec<WorldRevision>, PersistError> {
        self.inner.snapshot_revisions()
    }
    fn snapshot_at(&self, revision: WorldRevision) -> Result<Option<Vec<u8>>, PersistError> {
        self.inner.snapshot_at(revision)
    }
    fn highest_action_id(&self) -> Result<Option<u64>, PersistError> {
        self.inner.highest_action_id()
    }
    fn sealed(&self) -> Result<Vec<SealedSpan>, PersistError> {
        self.inner.sealed()
    }
    fn checkpoint(&mut self, revision: WorldRevision, snapshot: &[u8]) -> Result<(), PersistError> {
        self.inner.checkpoint(revision, snapshot)
    }
    fn append_host_record(
        &mut self,
        row: &mineworld_persistence::backend::HostRow,
    ) -> Result<(), PersistError> {
        self.inner.append_host_record(row)
    }
    fn host_records(&self) -> Result<Vec<mineworld_persistence::backend::HostRow>, PersistError> {
        self.inner.host_records()
    }
    fn append_operation_record(
        &mut self,
        row: &mineworld_persistence::backend::HostRow,
    ) -> Result<(), PersistError> {
        self.inner.append_operation_record(row)
    }
    fn operation_records(
        &self,
    ) -> Result<Vec<mineworld_persistence::backend::HostRow>, PersistError> {
        self.inner.operation_records()
    }
}

#[test]
fn a_world_whose_commit_failed_refuses_every_later_input() {
    let scratch = Scratch::new("failing");
    let fail = Rc::new(Cell::new(false));
    let backend = Failing {
        inner: SqliteBackend::create(scratch.path(), Durability::ProcessCrash).expect("creates"),
        fail: Rc::clone(&fail),
    };
    let (world, people) = assembled();
    let (mut persisted, _) = PersistentWorld::create(
        Box::new(backend),
        world,
        Creation {
            instance: INSTANCE,
            pack: "test".to_owned(),
            at: t(0),
            facts: genesis_facts(&people),
        },
    )
    .expect("creates");
    let steps = script(3, 10, 1);
    let _ = persisted
        .dispatch(&steps[0].intent(&people), t(steps[0].at))
        .expect("committed");

    fail.set(true);
    let refused = persisted.dispatch(&steps[1].intent(&people), t(steps[1].at));
    assert!(
        matches!(&refused, Err(PersistError::WorldAheadOfSave { revision, .. }) if revision.raw() == 3),
        "{:?}",
        refused.err()
    );
    fail.set(false);
    let still = persisted.dispatch(&steps[2].intent(&people), t(steps[2].at));
    assert!(
        matches!(still, Err(PersistError::WorldAheadOfSave { .. })),
        "the storage recovered, the world did not: it is ahead of its save"
    );
    assert_eq!(persisted.revision().raw(), 2);
    assert_eq!(
        open(&scratch).head().expect("reads").raw(),
        2,
        "nothing past revision 2 on disk"
    );
}

// ---------------------------------------------------------------------------------------------
// a new save is made only once genesis has succeeded in memory (ARC-370, PR FE-a C2)
// ---------------------------------------------------------------------------------------------

/// What a genesis note asks the stub owner below to do when it hears it.
const CONTRADICTORY: &str = "contradictory";
const UNENCODABLE: &str = "unencodable";
const PICKY_CODE: &str = "picky-contradiction";

/// A stub owner that hears the genesis notes: one saying [`CONTRADICTORY`] is refused as authored
/// content (`InvalidGenesisContent`); one saying [`UNENCODABLE`] leaves a component no snapshot can
/// encode; anything else is accepted silently.
struct Picky;

impl SystemIdentity for Picky {
    const ID: SystemId = SystemId::from_static("picky");
}

/// A component whose encoding always fails — what makes a post-genesis encode fail.
#[derive(serde::Deserialize)]
struct Unencodable;

impl serde::Serialize for Unencodable {
    fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom("this component never encodes"))
    }
}

mineworld_kernel::owned_component! {
    component = Unencodable,
    owner = Picky,
    component_type = "unencodable",
    schema_version = 1,
}

impl System for Picky {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .owning::<Unencodable>()
            .subscribing_to::<support::Noted>()
    }

    fn install(
        &self,
        tables: &mut mineworld_kernel::Declarations<'_, Self>,
    ) -> Result<(), KernelError> {
        tables.component::<Unencodable>()
    }

    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        let note: support::Noted =
            serde_json::from_slice(event.payload().payload()).expect("a note decodes");
        let subject = event.subjects()[0];
        if note.text == CONTRADICTORY {
            let key = world.read().entity(subject).expect("exists").key().clone();
            return Err(KernelError::InvalidGenesisContent {
                system: Self::ID,
                subject: key,
                code: mineworld_contracts::RejectionCode::from_static(PICKY_CODE),
                field: "note.text".into(),
                detail: "a note may not contradict itself".into(),
            });
        }
        if note.text == UNENCODABLE {
            world.insert(subject, Unencodable)?;
        }
        Ok(Vec::new())
    }
}

/// The stub world: the support systems and `Picky`, with every person noted `text` at genesis.
fn picky(text: &str) -> (World, Creation) {
    let (mut world, people) = assembled();
    world.install(Picky).expect("installs");
    let facts = people
        .iter()
        .map(|person| {
            Emission::new::<support::Noted>(
                encode(&support::Noted {
                    text: text.to_owned(),
                }),
                Visibility::Public,
            )
            .about(vec![*person])
        })
        .collect();
    let creation = Creation {
        instance: INSTANCE,
        pack: "picky".to_owned(),
        at: t(0),
        facts,
    };
    (world, creation)
}

/// Creates with a factory that counts its calls and makes a real file-backed save in `directory`.
fn counted_create(
    directory: &std::path::Path,
    (world, creation): (World, Creation),
) -> (
    Result<(PersistentWorld, Vec<EventEnvelope>), PersistError>,
    u32,
) {
    let calls = Cell::new(0_u32);
    let result = PersistentWorld::create_with_backend(world, creation, || {
        calls.set(calls.get() + 1);
        let backend = SqliteBackend::create(directory, Durability::ProcessCrash)?;
        Ok(Box::new(backend) as Box<dyn PersistenceBackend>)
    });
    (result, calls.get())
}

/// A genesis an owner refuses, and a genesis whose state cannot be encoded, never call the factory:
/// the save directory that did not exist still does not. The refusal reaches the caller with the
/// owner, the code, the entity key and the field in its text, through `PersistError` and through the
/// loader's `PackError::Composition`.
#[test]
fn a_refused_or_unencodable_genesis_never_makes_a_backend() {
    let scratch = Scratch::new("refused-genesis");
    let save = scratch.path().join("never");
    let (result, calls) = counted_create(&save, picky(CONTRADICTORY));
    let Err(error @ PersistError::Kernel(KernelError::InvalidGenesisContent { .. })) = result
    else {
        panic!("expected InvalidGenesisContent");
    };
    assert_eq!(calls, 0, "no backend for a refused genesis");
    assert!(!save.exists(), "the absent save directory stays absent");
    let wrapped = mineworld_worldpack::PackError::from(match error {
        PersistError::Kernel(kernel) => kernel,
        _ => unreachable!(),
    })
    .to_string();
    for part in ["'picky'", PICKY_CODE, support::PEOPLE[0], "note.text"] {
        assert!(wrapped.contains(part), "{part:?} missing from: {wrapped}");
    }

    let (result, calls) = counted_create(&save, picky(UNENCODABLE));
    assert!(
        result.is_err(),
        "a genesis state no snapshot encodes is refused"
    );
    assert_eq!(calls, 0, "no backend when encoding fails");
    assert!(!save.exists());
}

/// A valid genesis calls the factory exactly once, after which the save holds one genesis revision that
/// verification re-executes; `create` with a backend made beforehand is the same save.
#[test]
fn a_valid_genesis_makes_its_backend_once_and_saves_one_genesis() {
    let scratch = Scratch::new("valid-genesis");
    let save = scratch.path().join("made");
    let (result, calls) = counted_create(&save, picky("born"));
    let (persisted, began) = result.expect("a valid world is saved");
    assert_eq!(calls, 1);
    assert_eq!(persisted.revision(), WorldRevision::GENESIS);
    assert_eq!(began.len(), support::PEOPLE.len());
    drop(persisted);
    let mut fresh = composed();
    fresh.install(Picky).expect("installs");
    let (resumed, how) =
        PersistentWorld::resume(open_at(&save), fresh).expect("the created save resumes");
    assert_eq!(how.head, WorldRevision::GENESIS);
    assert_eq!(how.replayed, 0, "one genesis and nothing after it");
    assert_eq!(resumed.revision(), WorldRevision::GENESIS);

    let older = Scratch::new("valid-genesis-create");
    let backend = SqliteBackend::create(older.path(), Durability::ProcessCrash).expect("creates");
    let (world, creation) = picky("born");
    let (_, also) = PersistentWorld::create(Box::new(backend), world, creation)
        .expect("create with a backend made beforehand");
    assert_eq!(also.len(), began.len());
}

fn open_at(directory: &std::path::Path) -> Box<dyn PersistenceBackend> {
    Box::new(SqliteBackend::open(directory, Durability::ProcessCrash).expect("opens"))
}
