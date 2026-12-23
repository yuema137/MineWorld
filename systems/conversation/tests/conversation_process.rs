//! AD-a — a conversation has an end: the `conversation` Process
//! (`.structured-coding/plans/action-duration/overall.md` D-AD-1, AC-AD-1 conversation half; B1, B2
//! of the red-team review of #669).
//!
//! ```text
//! a line after a silence          conversation-started, the Process begins
//! a reply, a line exactly `gap`   spoke only: the same conversation, the Process kept
//!   seconds after the last
//! the silence passes the gap      conversation-ended { first_line_at, last_line_at, lines },
//!                                 caused by the Process, for the pair only
//! a line after the end            a new conversation: conversation-started again
//! save, drop, resume mid-talk     the Process and its wake come back from the file; one more line,
//!                                 and the end states every line, before and after the restart
//! ```
//!
//! Every test runs in a real SQLite save, through `PersistentWorld`, the path a headless run or a
//! server takes; the clock is advanced before each request, as both do.

use mineworld_contracts::{
    ActionId, ActionIntent, ActionRecord, ActionResult, Causation, EntityId, EntityKey, EntityType,
    Event, EventEnvelope, LocalPosition, Location, Millimetres, PersonId, PlaceId, Visibility,
    WorldTime,
};
use mineworld_conversation::{
    CONVERSATION_GAP, Closing, Conversation, ConversationEnded, ConversationSystem, Talk, Utterance,
};
use mineworld_kernel::{Emission, ProcessKind, World};
use mineworld_persistence::{
    Creation, Durability, PersistenceBackend, PersistentWorld, SqliteBackend, verify,
};
use mineworld_presence::{PresenceSystem, arrival};
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use serde::Deserialize;

const INSTANCE: u128 = 0x5eed_0000_0000_0000_0000_0000_00ad_000a;
const GENESIS: WorldTime = WorldTime::from_seconds(3_600);

/// World seconds after genesis.
const fn t(seconds: i64) -> WorldTime {
    WorldTime::from_seconds(GENESIS.seconds() + seconds)
}

/// The gap in seconds: the conversation lasts while the silence is at most this long.
const GAP: i64 = CONVERSATION_GAP.seconds();

struct Scratch(mineworld_test_support::Scratch);

fn open(scratch: &Scratch) -> Box<dyn PersistenceBackend> {
    Box::new(SqliteBackend::open(&scratch.0, Durability::ProcessCrash).expect("opens"))
}

/// The same composition every time: presence and conversation, nothing else.
fn compose() -> World {
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence installs");
    world
        .install(ConversationSystem)
        .expect("conversation installs");
    world
}

/// A café with Alice, Bob and Carol in reach of each other, in a fresh save.
struct Cafe {
    world: PersistentWorld,
    alice: EntityId,
    bob: EntityId,
    carol: EntityId,
    next: u64,
}

impl Cafe {
    fn create(scratch: &Scratch) -> Self {
        Self::configured(scratch, None)
    }

    /// A café whose world configures this pack's section with `section` (JSON), if any.
    fn configured(scratch: &Scratch, section: Option<&str>) -> Self {
        let mut world = compose();
        let mut create = |key: &str, entity_type| {
            world
                .create_entity(EntityKey::new(key).expect("a key"), entity_type)
                .expect("created")
        };
        let cafe =
            PlaceId::new(create("cafe", EntityType::Place), EntityType::Place).expect("a place");
        let (alice, bob, carol) = (
            create("alice", EntityType::Person),
            create("bob", EntityType::Person),
            create("carol", EntityType::Person),
        );
        let mut facts: Vec<Emission> = section.map(configuration).into_iter().collect();
        let placed = [(alice, 0), (bob, 900), (carol, 1_800)]
            .into_iter()
            .map(|(person, x)| {
                let person = PersonId::new(person, EntityType::Person).expect("a person");
                let here = Location::in_place(cafe).with_local(LocalPosition::on_ground(
                    Millimetres::new(x),
                    Millimetres::ZERO,
                ));
                arrival(&world.read(), person, here).expect("presence admits it")
            })
            .collect::<Vec<_>>();
        facts.extend(placed);
        let backend = SqliteBackend::create(&scratch.0, Durability::ProcessCrash).expect("creates");
        let (world, _) = PersistentWorld::create(
            Box::new(backend),
            world,
            Creation {
                instance: INSTANCE,
                pack: "conversation-process-test".to_owned(),
                at: GENESIS,
                facts,
            },
        )
        .expect("a save is created");
        Self {
            world,
            alice,
            bob,
            carol,
            next: 1,
        }
    }

    /// Advances to `at`, as a run loop does, and returns what fell due on the way.
    fn advance(&mut self, at: WorldTime) -> Vec<EventEnvelope> {
        self.world
            .advance_to(at)
            .expect("advances")
            .events()
            .to_vec()
    }

    /// Advances to `at`, then `speaker` says something to `listener`; returns the line's own facts.
    fn talk(&mut self, speaker: EntityId, listener: EntityId, at: WorldTime) -> Vec<EventEnvelope> {
        let due = self.advance(at);
        assert!(
            due.is_empty(),
            "nothing fell due before this line: {:?}",
            types(&due)
        );
        let talk = Talk::new(Utterance::new("hello").expect("an utterance"));
        let intent = ActionIntent::new(
            ActionId::from_raw(self.next),
            speaker,
            ActionRecord::new::<Talk>(serde_json::to_vec(&talk).expect("encodes")),
            at,
        )
        .with_target(listener);
        self.next += 1;
        let dispatched = self.world.dispatch(&intent, at).expect("dispatches");
        assert!(
            matches!(dispatched.result(), ActionResult::Accepted { .. }),
            "{:?}",
            dispatched.result()
        );
        dispatched.events().to_vec()
    }

    /// The conversations running now.
    fn running(&self) -> usize {
        self.world
            .world()
            .read()
            .processes()
            .filter(|process| *process.process_type() == Conversation::PROCESS_TYPE)
            .count()
    }
}

/// The configured fact for this pack's section, built as the loader builds it.
fn configuration(section: &str) -> Emission {
    let section: Section<ConversationSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(section)).expect("decodes");
    let resolved =
        interactions::resolve(&section, &serde_json::from_str("[]").expect("no classes"))
            .expect("resolves");
    Emission::new::<SectionConfigured<ConversationSystem>>(
        <ConversationSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    )
}

fn types(events: &[EventEnvelope]) -> Vec<&str> {
    events
        .iter()
        .map(|event| event.event_type().as_str())
        .collect()
}

fn ended(event: &EventEnvelope) -> ConversationEnded {
    assert_eq!(*event.event_type(), ConversationEnded::EVENT_TYPE);
    serde_json::from_slice(event.payload().payload()).expect("decodes")
}

fn person(entity: EntityId) -> PersonId {
    PersonId::new(entity, EntityType::Person).expect("a person")
}

/// Create, talk, fall silent, end; a reply and a line exactly `gap` after the last continue it; a line
/// after the end begins a new one.
#[test]
fn a_conversation_ends_when_the_silence_passes_the_gap_and_a_later_line_starts_another() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "conversation-ends"));
    let mut cafe = Cafe::create(&scratch);
    let (alice, bob) = (cafe.alice, cafe.bob);

    assert_eq!(
        types(&cafe.talk(alice, bob, t(10))),
        ["conversation-started", "spoke"]
    );
    assert_eq!(cafe.running(), 1);
    assert_eq!(
        types(&cafe.talk(bob, alice, t(12))),
        ["spoke"],
        "a reply continues it"
    );
    // Exactly `gap` seconds of silence after the reply ends (each line here lasts 1 s, CC-d) is not
    // longer than the gap (B1): the same conversation.
    assert_eq!(types(&cafe.talk(alice, bob, t(13 + GAP))), ["spoke"]);
    assert_eq!(
        cafe.running(),
        1,
        "one conversation, keyed on the unordered pair"
    );

    // The last line's end (ARC-393: silence is measured from it).
    let last = 14 + GAP;
    assert!(
        cafe.advance(t(last + GAP)).is_empty(),
        "still going at the gap"
    );
    let due = cafe.advance(t(last + GAP + 1));
    assert_eq!(types(&due), ["conversation-ended"]);
    let end = ended(&due[0]);
    assert_eq!(
        (end.speaker(), end.listener()),
        (person(alice), person(bob)),
        "named as its start named them"
    );
    assert_eq!(
        (end.first_line_at(), end.last_line_at(), end.lines()),
        (t(10), t(last), 3)
    );
    assert_eq!(end.how(), Closing::Silence, "CC-a: it ended by silence");
    assert_eq!(
        due[0].at(),
        t(last + GAP + 1),
        "recorded when the silence passed the gap"
    );
    assert!(matches!(due[0].caused_by(), Causation::Process(_)));
    assert_eq!(*due[0].visibility(), Visibility::Participants);
    assert_eq!(due[0].participants(), [alice, bob]);
    assert_eq!(cafe.running(), 0);

    assert_eq!(
        types(&cafe.talk(bob, alice, t(last + GAP + 2))),
        ["conversation-started", "spoke"],
        "a line after the end begins a new conversation"
    );
    let due = cafe.advance(t(last + 2 * GAP + 4));
    let again = ended(&due[0]);
    assert_eq!(
        (again.speaker(), again.first_line_at(), again.lines()),
        (person(bob), t(last + GAP + 2), 1)
    );
}

/// Two pairs talk at once: each has its own conversation, and Carol's line to Alice neither keeps nor
/// ends Alice and Bob's.
#[test]
fn each_pair_has_its_own_conversation() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "conversation-pairs"));
    let mut cafe = Cafe::create(&scratch);
    let (alice, bob, carol) = (cafe.alice, cafe.bob, cafe.carol);

    cafe.talk(alice, bob, t(10));
    assert_eq!(
        types(&cafe.talk(carol, alice, t(200))),
        ["conversation-started", "spoke"]
    );
    assert_eq!(cafe.running(), 2);
    let due = cafe.advance(t(11 + GAP + 1));
    assert_eq!(types(&due), ["conversation-ended"]);
    assert_eq!(ended(&due[0]).listener(), person(bob));
    assert_eq!(ended(&due[0]).lines(), 1);
    assert_eq!(cafe.running(), 1, "Carol and Alice are still talking");
}

/// The script of AC-AD-4: three lines, then silence until the conversation ends. With `restart_after`
/// the save is dropped after that many lines and a freshly composed world resumes from the file.
/// Returns the end fact, and how many conversations were running just after the resume.
fn three_lines_then_silence(name: &str, restart_after: Option<usize>) -> (EventEnvelope, usize) {
    let scratch = Scratch(mineworld_test_support::scratch!(empty name));
    let mut cafe = Cafe::create(&scratch);
    let (alice, bob) = (cafe.alice, cafe.bob);
    let lines = [(alice, bob, 10), (bob, alice, 40), (alice, bob, 100)];
    let mut running_at_resume = usize::MAX;
    for (said, (speaker, listener, at)) in lines.into_iter().enumerate() {
        if restart_after == Some(said) {
            (cafe, running_at_resume) = restarted(cafe, &scratch);
        }
        cafe.talk(speaker, listener, t(at));
    }
    if restart_after == Some(lines.len()) {
        (cafe, running_at_resume) = restarted(cafe, &scratch);
    }
    assert!(
        cafe.advance(t(101 + GAP)).is_empty(),
        "still going at the gap after the last line's end"
    );
    let due = cafe.advance(t(101 + GAP + 1));
    assert_eq!(types(&due), ["conversation-ended"]);
    let end = due[0].clone();
    drop(cafe);
    let verified = verify(open(&scratch).as_ref(), compose()).expect("the history verifies");
    assert!(verified.revisions >= 5, "genesis, three lines and the end");
    (end, running_at_resume)
}

/// Drops the save and resumes it into a freshly composed world; the Process and its pending wake come
/// from the file.
fn restarted(cafe: Cafe, scratch: &Scratch) -> (Cafe, usize) {
    let (alice, bob, carol, next) = (cafe.alice, cafe.bob, cafe.carol, cafe.next);
    drop(cafe);
    let (world, _) = PersistentWorld::resume(open(scratch), compose()).expect("resumes");
    let cafe = Cafe {
        world,
        alice,
        bob,
        carol,
        next,
    };
    let running = cafe.running();
    (cafe, running)
}

/// AC-AD-4 (B2): a conversation in progress when the world is saved and restarted ends with the same
/// end fact as an uninterrupted run — after one line, after two, and after the last, when only the
/// wake is left to come from the file.
#[test]
fn a_conversation_running_at_a_restart_ends_exactly_as_an_uninterrupted_one() {
    let (uninterrupted, _) = three_lines_then_silence("conversation-whole", None);
    let end = ended(&uninterrupted);
    assert_eq!(
        (end.first_line_at(), end.last_line_at(), end.lines()),
        (t(10), t(101), 3)
    );
    for restart_after in 1..=3 {
        let (resumed, running) = three_lines_then_silence(
            &format!("conversation-restart-{restart_after}"),
            Some(restart_after),
        );
        assert_eq!(
            running, 1,
            "the conversation is running in the resumed world"
        );
        assert_eq!(
            (resumed.at(), resumed.payload(), resumed.caused_by()),
            (
                uninterrupted.at(),
                uninterrupted.payload(),
                uninterrupted.caused_by()
            ),
            "restarted after {restart_after} lines"
        );
    }
}

/// Where the start rule and the Process could part (B1): a listener who keeps nothing (`remember: off`)
/// makes repeated lines in one direction each begin a conversation, as the README has said since IL-e.
/// Each begins with the earlier one's end, at that line, so every conversation-started has its
/// conversation-ended and no two conversations of one pair overlap.
#[test]
fn a_line_the_start_rule_begins_anew_ends_the_running_conversation_first() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "conversation-remember-off"));
    let mut cafe = Cafe::configured(
        &scratch,
        Some(r#"{ "consequences": [ { "fact": "spoke", "remember": false } ] }"#),
    );
    let (alice, bob) = (cafe.alice, cafe.bob);

    assert_eq!(
        types(&cafe.talk(alice, bob, t(10))),
        ["conversation-started", "spoke"]
    );
    let again = cafe.talk(alice, bob, t(20));
    assert_eq!(
        types(&again),
        ["conversation-ended", "conversation-started", "spoke"]
    );
    let end = ended(&again[0]);
    assert_eq!(
        (end.first_line_at(), end.last_line_at(), end.lines()),
        (t(10), t(11), 1)
    );
    assert_eq!(
        end.how(),
        Closing::BegunAnew,
        "CC-a: ended by the line begun anew"
    );
    assert!(matches!(again[0].caused_by(), Causation::Action(_)));
    assert_eq!(cafe.running(), 1);
    let due = cafe.advance(t(21 + GAP + 1));
    assert_eq!(types(&due), ["conversation-ended"]);
    assert_eq!(ended(&due[0]).first_line_at(), t(20));
}
