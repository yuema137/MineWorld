//! MSG-a a5 — letters through the real World Pack loader and the export (`pr-messages-pack.md` §10,
//! §12; `docs/decisions/ARC-389.md`).
//!
//! A scratch copy of `worlds/social-cafe`, which enables `home` and houses alice and carol at the
//! apartments (carol starts there; HOME-b), adds `messages` with the default configuration. A save is created from
//! the loaded pack; alice posts a letter to carol; two days later carol reads it at home.
//!
//! ```text
//! export_lists_the_outbox_and_the_inbox    `mineworld perceived --json`: alice's message-sent, carol's
//!                                          message-read with the body; letter-delivered in nobody's
//!                                          export, though the save holds it; bob perceives none
//! ```

mod headless;

use std::path::{Path, PathBuf};

use headless::{Scratch, fresh, mineworld, stderr, stdout};
use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, EntityKey, EntityType, Event,
    EventEnvelope, PerceivedEvent, PersonId, WorldTime,
};
use mineworld_messages::{LetterBody, MessageRead, MessageSent, ReadMessage, SendMessage};
use mineworld_persistence::{Creation, Durability, PersistentWorld, SqliteBackend};
use mineworld_worldpack::WorldPack;
use serde_json::Value;

const INSTANCE: u128 = 0x5eed_0000_0000_0000_0000_0000_0000_0799;
const DAY: i64 = 86_400;
const BODY: &str = "Dear Carol, the stairs light is fixed. Alice";

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("writable");
    for entry in std::fs::read_dir(from).expect("readable") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a type").is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copied");
        }
    }
}

fn replaced_once(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "exactly one {old:?}");
    text.replacen(old, new, 1)
}

/// The scratch copy: `systems` gains `extra` after posture, `configure/messages.yaml` holds
/// `configuration`, and alice and carol live at the apartments.
fn town(name: &str, configuration: &str) -> (Scratch, PathBuf) {
    let scratch = fresh(name);
    let world = scratch.join("social-cafe");
    copy_dir(Path::new(headless::PACK), &world);
    let manifest = world.join("world.yaml");
    let original = std::fs::read_to_string(&manifest).expect("reads");
    // Social Café enables `home` and houses its people (HOME-b, ARC-388); only `messages` is added.
    let text = replaced_once(&original, "  - home\n", "  - home\n  - messages\n");
    let text = replaced_once(&text, "\nconfigure:\n", "\nconfigure:\n  - messages\n");
    std::fs::write(&manifest, text).expect("writes");
    std::fs::write(world.join("configure/messages.yaml"), configuration).expect("writes");
    for person in ["alice", "carol"] {
        let file =
            std::fs::read_to_string(world.join(format!("people/{person}.yaml"))).expect("reads");
        assert!(
            file.contains("home: { place: apartments }"),
            "{person} lives at the apartments in the default world"
        );
    }
    (scratch, world)
}

fn intent<A: Action + serde::Serialize>(
    actor: mineworld_contracts::EntityId,
    action: &A,
    id: u64,
    at: WorldTime,
) -> ActionIntent {
    let record = ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes"));
    ActionIntent::new(ActionId::from_raw(id), actor, record, at)
}

/// `mineworld perceived --json` for `person`: the event types, and the raw lines.
fn exported(world: &Path, save: &Path, person: &str) -> (Vec<String>, Vec<PerceivedEvent<Value>>) {
    let output = mineworld(&[
        "perceived",
        world.to_str().expect("UTF-8"),
        "--save",
        save.to_str().expect("UTF-8"),
        "--person",
        person,
        "--json",
    ]);
    assert!(
        output.status.success(),
        "perceived {person}: {}",
        stderr(&output)
    );
    let events: Vec<PerceivedEvent<Value>> = stdout(&output)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a PerceivedEvent per line"))
        .collect();
    let kinds = events
        .iter()
        .map(|event| event.envelope().event_type().as_str().to_owned())
        .collect();
    (kinds, events)
}

#[test]
fn export_lists_the_outbox_and_the_inbox() {
    let (scratch, world) = town("messages-export", "{}\n");
    let save = scratch.join("save");
    std::fs::create_dir_all(&save).expect("writable");
    let pack = WorldPack::read(&world).expect("reads");
    let assembled = pack.assemble().expect("assembles");
    let backend = SqliteBackend::create(&save, Durability::ProcessCrash).expect("creates");
    let (mut persisted, _) = PersistentWorld::create(
        Box::new(backend),
        assembled.world,
        Creation {
            instance: INSTANCE,
            pack: pack.id().to_owned(),
            at: WorldTime::EPOCH,
            facts: assembled.facts,
        },
    )
    .expect("a save");
    let ids = pack.load(WorldTime::EPOCH).expect("loads");
    let id = |key: &str| {
        ids.id(&EntityKey::new(key).expect("a key"))
            .expect("declared")
    };
    let (alice, carol) = (id("alice"), id("carol"));
    let now = persisted.world().read().at().seconds();

    let carol_person = PersonId::new(carol, EntityType::Person).expect("a person");
    let send = SendMessage::letter(vec![carol_person], LetterBody::new(BODY));
    let posted = persisted
        .dispatch(
            &intent(alice, &send, 1, WorldTime::from_seconds(now + 60)),
            WorldTime::from_seconds(now + 60),
        )
        .expect("dispatches");
    assert!(
        matches!(posted.result(), ActionResult::Accepted { .. }),
        "{:?}",
        posted.result()
    );
    let sent: MessageSent = decode(&posted.events()[0]);
    let later = WorldTime::from_seconds(now + 2 * DAY);
    let advanced = persisted.advance_to(later).expect("advances");
    assert!(
        advanced
            .events()
            .iter()
            .any(|fact| fact.event_type().as_str() == "letter-delivered"),
        "delivered at its wake"
    );
    let read = persisted
        .dispatch(
            &intent(carol, &ReadMessage::new(sent.letter().id), 2, later),
            later,
        )
        .expect("dispatches");
    assert!(
        matches!(read.result(), ActionResult::Accepted { .. }),
        "carol reads at home: {:?}",
        read.result()
    );
    let log = persisted.recent_facts(10_000).expect("the log");
    drop(persisted);
    assert!(
        log.iter()
            .any(|fact| fact.event_type().as_str() == "letter-delivered"),
        "the save holds the delivery"
    );

    let (alice_kinds, _) = exported(&world, &save, "alice");
    assert!(
        alice_kinds.iter().any(|kind| kind == "message-sent"),
        "{alice_kinds:?}"
    );
    assert!(
        alice_kinds
            .iter()
            .all(|kind| kind != "message-read" && kind != "letter-delivered")
    );

    let (carol_kinds, carol_events) = exported(&world, &save, "carol");
    assert!(
        carol_kinds
            .iter()
            .all(|kind| kind != "message-sent" && kind != "letter-delivered")
    );
    let reads: Vec<&PerceivedEvent<Value>> = carol_events
        .iter()
        .filter(|event| event.envelope().event_type().as_str() == "message-read")
        .collect();
    assert_eq!(reads.len(), 1, "{carol_kinds:?}");
    let read: MessageRead = serde_json::from_value(
        reads[0]
            .envelope()
            .payload()
            .payload_for::<MessageRead>()
            .expect("its type")
            .clone(),
    )
    .expect("decodes");
    let text = read.body.text();
    assert!(text == BODY, "the inbox carries the body: {text}");

    let (bob_kinds, _) = exported(&world, &save, "bob");
    assert!(
        bob_kinds
            .iter()
            .all(|kind| !kind.starts_with("message") && kind != "letter-delivered")
    );
}

fn decode<E: Event + serde::de::DeserializeOwned>(fact: &EventEnvelope) -> E {
    serde_json::from_slice(fact.payload().payload_for::<E>().expect("its type")).expect("decodes")
}
