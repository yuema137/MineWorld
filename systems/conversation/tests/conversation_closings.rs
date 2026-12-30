//! CC-a — conversations close by farewell, by length or by silence, and a parted pair waits
//! (`.structured-coding/plans/research-use/pr-conversation-closings.md` §9.1 C1, V1–V8; `ARC-390`).
//!
//! ```text
//! end-conversation in a running conversation   spoke (if words), conversation-ended { farewell { by } }
//! talk between a parted pair                   refused conversation-closed; the offer says the same
//! the parted pair's gap passes                 the Process ends with no fact; a line starts anew
//! closes_at (only where longest_minutes > 0)   conversation-ended { length }; parted only with
//!                                              part_after_length
//! the framework default                        no length closing at all
//! ```
//!
//! Every test runs in a real SQLite save, through `PersistentWorld`, the path a headless run or a
//! server takes; the clock is advanced before each request, as both do.

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, Affordance, Causation, EntityId,
    EntityKey, EntityType, Event, EventEnvelope, LocalPosition, Location, Millimetres, PersonId,
    PlaceId, Rejection, Tag, Tags, Visibility, WorldTime,
};
use mineworld_conversation::{
    CONVERSATION_GAP, Closing, ConversationEnded, ConversationHistory, ConversationSystem,
    DisclosedHistory, EndConversation, Talk, Utterance,
};
use mineworld_kernel::{Emission, World};
use mineworld_persistence::{
    Creation, Durability, PersistenceBackend, PersistentWorld, SqliteBackend,
};
use mineworld_presence::{PerceptionProvider, PresenceSystem, arrival};
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use serde::Deserialize;
use serde_json::Value;

const INSTANCE: u128 = 0x5eed_0000_0000_0000_0000_0000_00cc_000a;
const GENESIS: WorldTime = WorldTime::from_seconds(3_600);
const GAP: i64 = CONVERSATION_GAP.seconds();

/// Mastroianni et al. (2021) Study 1, gamma p99 (design §2.1): the research worlds' backstop.
const BACKSTOP: &str =
    r#"{ "parameters": [ { "longest_minutes": 53, "part_after_length": true } ] }"#;
const BACKSTOP_UNPARTED: &str = r#"{ "parameters": [ { "longest_minutes": 53 } ] }"#;
const CLASSES: &str = r#"[ { "class": "staff", "of": "person", "tag": "staff" },
                           { "class": "herald", "of": "person", "tag": "herald" } ]"#;

/// World seconds after genesis.
const fn t(seconds: i64) -> WorldTime {
    WorldTime::from_seconds(GENESIS.seconds() + seconds)
}

struct Scratch(mineworld_test_support::Scratch);

fn open(scratch: &Scratch) -> Box<dyn PersistenceBackend> {
    Box::new(SqliteBackend::open(&scratch.0, Durability::ProcessCrash).expect("opens"))
}

fn compose() -> World {
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence installs");
    world
        .install(ConversationSystem)
        .expect("conversation installs");
    world
}

/// The section's configured fact, built as the loader builds it.
fn configuration(section: &str) -> Emission {
    let section: Section<ConversationSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(section)).expect("decodes");
    let resolved =
        interactions::resolve(&section, &serde_json::from_str(CLASSES).expect("classes"))
            .expect("resolves");
    Emission::new::<SectionConfigured<ConversationSystem>>(
        <ConversationSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    )
}

/// What a request came to: what fell due before it, its answer, and its own facts.
struct Step {
    due: Vec<EventEnvelope>,
    result: ActionResult,
    events: Vec<EventEnvelope>,
}

/// A café: Alice (a herald, whose voice carries) at 0 mm, Bob (staff) at 0.9 m, Carol at 1.8 m, Dave
/// across the room at 9 m.
struct Cafe {
    world: PersistentWorld,
    alice: EntityId,
    bob: EntityId,
    carol: EntityId,
    dave: EntityId,
    next: u64,
}

impl Cafe {
    fn configured(scratch: &Scratch, section: Option<&str>) -> Self {
        let mut world = compose();
        let cafe = world
            .create_entity(EntityKey::new("cafe").expect("a key"), EntityType::Place)
            .expect("created");
        let cafe = PlaceId::new(cafe, EntityType::Place).expect("a place");
        let mut facts: Vec<Emission> = section.map(configuration).into_iter().collect();
        let mut people = Vec::new();
        for (key, tag, x) in [
            ("alice", "herald", 0),
            ("bob", "staff", 900),
            ("carol", "visitor", 1_800),
            ("dave", "visitor", 9_000),
        ] {
            let id = world
                .create_authored_entity(
                    EntityKey::new(key).expect("a key"),
                    EntityType::Person,
                    Tags::new([Tag::new(tag).expect("a tag")]),
                    None,
                )
                .expect("created");
            let here = Location::in_place(cafe).with_local(LocalPosition::on_ground(
                Millimetres::new(x),
                Millimetres::ZERO,
            ));
            facts.push(arrival(&world.read(), person(id), here).expect("admitted"));
            people.push(id);
        }
        let backend = SqliteBackend::create(&scratch.0, Durability::ProcessCrash).expect("creates");
        let (world, _) = PersistentWorld::create(
            Box::new(backend),
            world,
            Creation {
                instance: INSTANCE,
                pack: "conversation-closings-test".to_owned(),
                at: GENESIS,
                facts,
            },
        )
        .expect("a save is created");
        Self {
            world,
            alice: people[0],
            bob: people[1],
            carol: people[2],
            dave: people[3],
            next: 1,
        }
    }

    fn advance(&mut self, at: WorldTime) -> Vec<EventEnvelope> {
        self.world
            .advance_to(at)
            .expect("advances")
            .events()
            .to_vec()
    }

    /// Advances to `at`, then `actor` requests `action` of `target`.
    fn request<A: Action + serde::Serialize>(
        &mut self,
        actor: EntityId,
        target: EntityId,
        action: &A,
        at: WorldTime,
    ) -> Step {
        let record = ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes"));
        self.request_record(actor, target, record, at)
    }

    /// Advances to `at`, then `actor` requests `record` of `target`.
    fn request_record(
        &mut self,
        actor: EntityId,
        target: EntityId,
        record: ActionRecord,
        at: WorldTime,
    ) -> Step {
        let due = self.advance(at);
        let intent =
            ActionIntent::new(ActionId::from_raw(self.next), actor, record, at).with_target(target);
        self.next += 1;
        let dispatched = self.world.dispatch(&intent, at).expect("dispatches");
        Step {
            due,
            result: dispatched.result().clone(),
            events: dispatched.events().to_vec(),
        }
    }

    fn talk(&mut self, speaker: EntityId, listener: EntityId, at: WorldTime) -> Step {
        self.request(speaker, listener, &Talk::new(words("thanks")), at)
    }

    fn farewell(&mut self, by: EntityId, to: EntityId, said: Option<&str>, at: WorldTime) -> Step {
        self.request(by, to, &EndConversation::new(said.map(words)), at)
    }

    /// What `observer` is offered of `action` against `target`, through perception.
    fn affordance(
        &self,
        observer: EntityId,
        action: &mineworld_contracts::ActionTypeId,
        target: EntityId,
    ) -> Option<Affordance<Value>> {
        let providers: [&dyn PerceptionProvider; 2] = [&PresenceSystem, &ConversationSystem];
        let at = self.world.world().read().at();
        mineworld_presence::observe(self.world.world(), observer, at, &providers)
            .affordances()
            .iter()
            .find(|offer| offer.action_type() == action && offer.target() == Some(target))
            .cloned()
    }

    /// The running conversations `observer`'s own observation tells them about `subject`: with whom, until when.
    fn told_running(&self, observer: EntityId, subject: EntityId) -> Vec<(EntityId, i64)> {
        let providers: [&dyn PerceptionProvider; 2] = [&PresenceSystem, &ConversationSystem];
        let at = self.world.world().read().at();
        let seen = mineworld_presence::observe(self.world.world(), observer, at, &providers);
        seen.entity(subject)
            .into_iter()
            .flat_map(|entity| entity.components())
            .filter_map(|record| record.payload_for::<ConversationHistory>().ok())
            .map(|told| serde_json::from_value::<DisclosedHistory>(told.clone()).expect("decodes"))
            .flat_map(|told| told.conversations)
            .map(|each| {
                (
                    each.with.entity_id(),
                    each.until.seconds() - GENESIS.seconds(),
                )
            })
            .collect()
    }

    /// Drops the save and resumes it into a freshly composed world.
    fn restarted(self, scratch: &Scratch) -> Self {
        let (alice, bob, carol, dave, next) =
            (self.alice, self.bob, self.carol, self.dave, self.next);
        drop(self);
        let (world, _) = PersistentWorld::resume(open(scratch), compose()).expect("resumes");
        Self {
            world,
            alice,
            bob,
            carol,
            dave,
            next,
        }
    }
}

fn words(said: &str) -> Utterance {
    Utterance::new(said).expect("an utterance")
}

fn person(entity: EntityId) -> PersonId {
    PersonId::new(entity, EntityType::Person).expect("a person")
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

fn accepted(step: &Step) -> bool {
    matches!(step.result, ActionResult::Accepted { .. })
}

fn closed_code(rejection: &Rejection) -> bool {
    matches!(rejection, Rejection::System { code, .. } if code.as_str() == "conversation-closed")
}

/// Offer and dispatch agree: `speaker`'s `talk` offer to `listener` is refused `conversation-closed`,
/// and the line requested at `at` is refused with the same rejection, writing nothing.
fn refused_alike(cafe: &mut Cafe, speaker: EntityId, listener: EntityId, at: WorldTime) {
    let _ = cafe.advance(at);
    let offer = cafe
        .affordance(speaker, &Talk::ACTION_TYPE, listener)
        .expect("talk is still offered");
    assert!(!offer.is_available(), "the offer is refused while parted");
    let reason = offer.unavailable_reason().cloned().expect("a reason");
    assert!(closed_code(&reason), "{reason:?}");
    let step = cafe.talk(speaker, listener, at);
    assert_eq!(
        step.result,
        ActionResult::Rejected(reason),
        "the offer said what dispatch answers"
    );
    assert!(step.events.is_empty());
}

/// V1, V8: a farewell ends the conversation (at its last line's end, since CC-d), parts the pair until the gap has passed, and the
/// clients' two fields say so.
#[test]
fn a_farewell_ends_the_conversation_and_parts_the_pair_until_the_gap_passes() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "closings-farewell"));
    let mut cafe = Cafe::configured(&scratch, None);
    let (alice, bob, carol) = (cafe.alice, cafe.bob, cafe.carol);

    assert!(
        cafe.affordance(alice, &EndConversation::ACTION_TYPE, bob)
            .is_none(),
        "no farewell before a conversation"
    );
    assert!(accepted(&cafe.talk(alice, bob, t(10))));
    assert!(accepted(&cafe.talk(bob, alice, t(20))));

    // V8: a complete, available farewell against the partner, the field both menus read.
    let offer = cafe
        .affordance(bob, &EndConversation::ACTION_TYPE, alice)
        .expect("a farewell is offered in a running conversation");
    assert!(offer.is_available());
    assert_eq!(
        offer.payload(),
        Some(&serde_json::json!({ "utterance": null }))
    );
    assert!(
        cafe.affordance(carol, &EndConversation::ACTION_TYPE, alice)
            .is_none(),
        "only to the partner"
    );

    // CC-d (ARC-393): the last line takes its speaking time ("Bye, Bob", 1 s) and the farewell lands
    // at its end, 31, caused by the conversation's Process rather than the request.
    let bye = cafe.farewell(alice, bob, Some("Bye, Bob"), t(30));
    assert!(accepted(&bye), "{:?}", bye.result);
    assert_eq!(types(&bye.events), ["spoke"]);
    let landed = cafe.advance(t(31));
    assert_eq!(types(&landed), ["conversation-ended"]);
    let end = ended(&landed[0]);
    assert_eq!(end.how(), Closing::Farewell { by: person(alice) });
    assert_eq!(
        (end.first_line_at(), end.last_line_at(), end.lines()),
        (t(10), t(31), 3)
    );
    assert!(matches!(landed[0].caused_by(), Causation::Process(_)));
    assert_eq!(*landed[0].visibility(), Visibility::Participants);

    // Parted from 31: both directions, offer and dispatch alike; a farewell is no longer offered or
    // accepted.
    refused_alike(&mut cafe, bob, alice, t(40));
    refused_alike(&mut cafe, alice, bob, t(31 + GAP));
    assert!(
        cafe.affordance(bob, &EndConversation::ACTION_TYPE, alice)
            .is_none()
    );
    let again = cafe.farewell(bob, alice, None, t(31 + GAP));
    assert_eq!(
        again.result,
        ActionResult::Rejected(Rejection::PreconditionFailed)
    );
    // A third party is unaffected.
    assert!(accepted(&cafe.talk(carol, alice, t(31 + GAP))));

    // The parted wake ends the Process with no fact; the next line begins a new conversation.
    let after = cafe.talk(bob, alice, t(31 + GAP + 1));
    assert!(
        types(&after.due)
            .iter()
            .all(|fact| *fact != "conversation-ended"),
        "{:?}",
        types(&after.due)
    );
    assert!(accepted(&after), "{:?}", after.result);
    assert_eq!(types(&after.events), ["conversation-started", "spoke"]);
    // Once Bob's line has been said (1 s), talk is offered again.
    let _ = cafe.advance(t(31 + GAP + 2));
    assert!(
        cafe.affordance(bob, &Talk::ACTION_TYPE, alice)
            .expect("offered")
            .is_available()
    );
}

/// The polite loop: A and B alternate one line every 30 world seconds for 3 world hours.
struct Loop {
    started: usize,
    lines: usize,
    refused: usize,
    lengths: Vec<WorldTime>,
    silences: usize,
}

const STRIDE: i64 = 30;
const HOURS_3: i64 = 3 * 3_600;

fn polite_loop(cafe: &mut Cafe) -> Loop {
    let (alice, bob) = (cafe.alice, cafe.bob);
    let mut tally = Loop {
        started: 0,
        lines: 0,
        refused: 0,
        lengths: Vec::new(),
        silences: 0,
    };
    let tally_ended = |events: &[EventEnvelope], tally: &mut Loop| {
        for event in events
            .iter()
            .filter(|event| *event.event_type() == ConversationEnded::EVENT_TYPE)
        {
            match ended(event).how() {
                Closing::Length => tally.lengths.push(event.at()),
                Closing::Silence => tally.silences += 1,
                other => panic!("unexpected closing {other:?}"),
            }
        }
    };
    for k in 0..HOURS_3 / STRIDE {
        let (speaker, listener) = if k % 2 == 0 {
            (alice, bob)
        } else {
            (bob, alice)
        };
        let step = cafe.talk(speaker, listener, t(k * STRIDE));
        tally_ended(&step.due, &mut tally);
        tally_ended(&step.events, &mut tally);
        if accepted(&step) {
            tally.lines += 1;
            tally.started += types(&step.events)
                .iter()
                .filter(|fact| **fact == "conversation-started")
                .count();
        } else {
            match &step.result {
                ActionResult::Rejected(reason) if closed_code(reason) => tally.refused += 1,
                other => panic!("unexpected answer {other:?}"),
            }
        }
    }
    tally
}

/// V2: with the research worlds' backstop (53 min, parted), the world closes the loop at exactly
/// first + 53 min, refuses for the gap, and a new conversation starts and closes again.
///
/// Closed form, stride 30 s, gap 300 s, closes 3 180 s after a conversation's first line: lines at
/// 0 … 3 150 (106) are accepted, the 11 at 3 180 … 3 480 are refused (the parted wake is at 3 481),
/// and the line at 3 510 begins the next cycle. Three full cycles of 3 510 s, then 9 lines from 10 530
/// to 10 770: 4 conversations, 3 length closings, 327 lines, 33 refusals, 360 attempts.
#[test]
fn the_backstop_closes_a_polite_loop_at_53_minutes_and_parts_it_for_the_gap() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "closings-loop"));
    let mut cafe = Cafe::configured(&scratch, Some(BACKSTOP));
    let tally = polite_loop(&mut cafe);
    assert_eq!(
        tally.lengths,
        [t(3_180), t(3_510 + 3_180), t(2 * 3_510 + 3_180)]
    );
    assert_eq!(
        (tally.started, tally.lines, tally.refused, tally.silences),
        (4, 327, 33, 0)
    );
}

/// V2b: the same loop with `part_after_length: false` (the player-safe split): each length closing is
/// followed by a new conversation at the next line, with no refusal. Cycles of 3 180 s: 4
/// conversations, 3 length closings, all 360 lines accepted.
#[test]
fn without_parting_a_length_closing_only_splits_the_conversation() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "closings-loop-unparted"));
    let mut cafe = Cafe::configured(&scratch, Some(BACKSTOP_UNPARTED));
    let tally = polite_loop(&mut cafe);
    assert_eq!(tally.lengths, [t(3_180), t(6_360), t(9_540)]);
    assert_eq!(
        (tally.started, tally.lines, tally.refused, tally.silences),
        (4, 360, 0, 0)
    );
}

/// V2c, V5's last case: unconfigured (the framework default `longest_minutes: 0`), the loop is one
/// conversation for 3 hours, never closed by length and never refused, as before CC-a.
#[test]
fn an_unconfigured_world_never_closes_by_length() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "closings-loop-default"));
    let mut cafe = Cafe::configured(&scratch, None);
    let tally = polite_loop(&mut cafe);
    assert!(tally.lengths.is_empty());
    assert_eq!(
        (tally.started, tally.lines, tally.refused, tally.silences),
        (1, 360, 0, 0)
    );
}

/// V7: a line at exactly `closes_at` comes after the wake. A line one second earlier is accepted into
/// the old conversation; at `closes_at` the length closing is stated first, then the line is refused
/// when the world parts the pair, or begins a new conversation when it does not.
#[test]
fn the_length_closing_at_closes_at_comes_before_a_line_at_that_instant() {
    for (name, section, parts) in [
        (
            "closings-at-parted",
            r#"{ "parameters": [ { "longest_minutes": 1, "part_after_length": true } ] }"#,
            true,
        ),
        (
            "closings-at-unparted",
            r#"{ "parameters": [ { "longest_minutes": 1 } ] }"#,
            false,
        ),
    ] {
        let scratch = Scratch(mineworld_test_support::scratch!(empty name));
        let mut cafe = Cafe::configured(&scratch, Some(section));
        let (alice, bob) = (cafe.alice, cafe.bob);
        assert!(accepted(&cafe.talk(alice, bob, t(0))));
        let early = cafe.talk(bob, alice, t(59));
        assert!(early.due.is_empty() && accepted(&early));
        assert_eq!(
            types(&early.events),
            ["spoke"],
            "{name}: into the old conversation"
        );

        let at = cafe.talk(alice, bob, t(60));
        assert_eq!(
            types(&at.due),
            ["conversation-ended"],
            "{name}: the wake runs first"
        );
        assert_eq!(ended(&at.due[0]).how(), Closing::Length);
        assert_eq!(ended(&at.due[0]).lines(), 2);
        assert!(matches!(at.due[0].caused_by(), Causation::Process(_)));
        if parts {
            assert!(
                matches!(&at.result, ActionResult::Rejected(reason) if closed_code(reason)),
                "{name}"
            );
            // A length parting is refused alike by offer and dispatch, both ways, as a farewell's is.
            refused_alike(&mut cafe, bob, alice, t(61));
            refused_alike(&mut cafe, alice, bob, t(60 + GAP));
            let after = cafe.talk(bob, alice, t(60 + GAP + 1));
            assert!(accepted(&after), "{name}: the gap has passed");
            assert_eq!(types(&after.events), ["conversation-started", "spoke"]);
        } else {
            assert!(accepted(&at), "{name}");
            assert_eq!(
                types(&at.events),
                ["conversation-started", "spoke"],
                "{name}"
            );
        }
    }
}

/// V3 (and M5): save, drop and resume (a) mid-talk before `closes_at`, (b) inside the parted phase.
/// The resumed world closes and refuses at the same instants with the same facts as an uninterrupted
/// run. `closes_at` is the one fixed when the conversation began, with Alice, the starter, as actor —
/// 53 minutes — never Bob's own `longest_minutes` of 10, though Bob says every other line.
#[test]
fn closings_and_parting_survive_a_restart_identically() {
    const SECTION: &str = r#"{ "parameters": [ { "longest_minutes": 53, "part_after_length": true },
                                               { "actor": "staff", "longest_minutes": 10 } ] }"#;
    let run = |name: &str, restart_at: Option<i64>| {
        let scratch = Scratch(mineworld_test_support::scratch!(empty name));
        let mut cafe = Cafe::configured(&scratch, Some(SECTION));
        let mut record = Vec::new();
        for k in 0..4_000 / STRIDE {
            if restart_at == Some(k * STRIDE) {
                cafe = cafe.restarted(&scratch);
            }
            let (speaker, listener) = if k % 2 == 0 {
                (cafe.alice, cafe.bob)
            } else {
                (cafe.bob, cafe.alice)
            };
            let step = cafe.talk(speaker, listener, t(k * STRIDE));
            let facts = |events: &[EventEnvelope]| {
                events
                    .iter()
                    .map(|event| {
                        (
                            event.at(),
                            event.event_type().clone(),
                            event.payload().payload().to_vec(),
                        )
                    })
                    .collect::<Vec<_>>()
            };
            record.push((facts(&step.due), step.result.clone(), facts(&step.events)));
        }
        record
    };
    let whole = run("closings-restart-whole", None);
    let closed: Vec<_> = whole
        .iter()
        .flat_map(|(due, _, _)| due.iter())
        .filter(|(_, fact, _)| *fact == ConversationEnded::EVENT_TYPE)
        .map(|(at, _, _)| *at)
        .collect();
    assert_eq!(
        closed,
        [t(3_180)],
        "closed once, at the starter's 53 minutes"
    );
    for (name, restart_at) in [
        ("closings-restart-talking", 1_500),
        ("closings-restart-parted", 3_300),
    ] {
        let resumed = run(name, Some(restart_at));
        assert_eq!(resumed.len(), whole.len());
        for (k, (a, b)) in whole.iter().zip(&resumed).enumerate() {
            assert_eq!(a, b, "{name}: diverged at line {k}");
        }
    }
}

/// V5: the negative cases of a farewell and of the section.
#[test]
fn a_farewell_needs_a_running_conversation_in_reach_and_the_section_is_bounded() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "closings-negative"));
    let herald = r#"{ "parameters": [ { "actor": "herald", "range": 20000 } ] }"#;
    let mut cafe = Cafe::configured(&scratch, Some(herald));
    let (alice, bob, dave) = (cafe.alice, cafe.bob, cafe.dave);

    let none = cafe.farewell(alice, bob, None, t(10));
    assert_eq!(
        none.result,
        ActionResult::Rejected(Rejection::PreconditionFailed),
        "no conversation"
    );

    // Alice's voice carries across the room; Dave's does not, so his farewell cannot be heard.
    assert!(accepted(&cafe.talk(alice, dave, t(20))));
    let far = cafe.farewell(dave, alice, Some("Bye"), t(30));
    assert_eq!(far.result, ActionResult::Rejected(Rejection::TooFarAway));
    let offer = cafe
        .affordance(dave, &EndConversation::ACTION_TYPE, alice)
        .expect("offered, out of reach");
    assert_eq!(
        offer.unavailable_reason(),
        Some(&Rejection::TooFarAway),
        "offer and dispatch agree"
    );

    let unreadable = ActionRecord::new::<EndConversation>(br#"{ "utterance": 7 }"#.to_vec());
    let malformed = cafe.request_record(alice, dave, unreadable, t(40));
    assert!(
        matches!(&malformed.result, ActionResult::Rejected(Rejection::System { code, .. }) if code.as_str() == "malformed-payload"),
        "{:?}",
        malformed.result
    );

    assert!(accepted(&cafe.farewell(alice, dave, None, t(50))));
    let parted = cafe.farewell(dave, alice, None, t(60));
    assert_eq!(
        parted.result,
        ActionResult::Rejected(Rejection::PreconditionFailed),
        "while parted"
    );

    let refused = |text: &str| {
        Section::<ConversationSystem>::deserialize(&mut serde_json::Deserializer::from_str(text))
            .map_err(|error| error.to_string())
            .and_then(|section| {
                interactions::resolve(&section, &serde_json::from_str(CLASSES).expect("classes"))
                    .map(|_| ())
                    .map_err(|refusal| format!("{refusal:?}"))
            })
            .is_err()
    };
    assert!(refused(
        r#"{ "parameters": [ { "longest_minutes": 1441 } ] }"#
    ));
    assert!(!refused(
        r#"{ "parameters": [ { "longest_minutes": 1440 } ] }"#
    ));
    assert!(
        refused(r#"{ "rules": [ { "action": "end-conversation", "effect": "forbid" } ] }"#),
        "taking leave is never forbidden"
    );
}

/// D-CC-3: a schema-1 `conversation-ended`, which has no `how`, decodes as a silence, so a reader of an
/// old journal never fails. The schema-1 payload is a farewell's payload as this world records it, with
/// `how` removed: exactly the fields schema 1 had.
#[test]
fn a_schema_1_conversation_ended_decodes_as_silence() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "closings-schema-1"));
    let mut cafe = Cafe::configured(&scratch, None);
    let (alice, bob) = (cafe.alice, cafe.bob);
    assert!(accepted(&cafe.talk(alice, bob, t(0))));
    let bye = cafe.farewell(bob, alice, None, t(5));
    assert_eq!(
        types(&bye.events),
        ["conversation-ended"],
        "no words, no spoke"
    );
    assert_eq!(bye.events[0].payload().schema_version().get(), 2);
    let mut v1: serde_json::Map<String, Value> =
        serde_json::from_slice(bye.events[0].payload().payload()).expect("an object");
    assert_eq!(
        v1.remove("how"),
        Some(serde_json::json!({ "farewell": { "by": person(bob) } }))
    );
    let end: ConversationEnded = serde_json::from_value(Value::Object(v1)).expect("decodes");
    assert_eq!(end.how(), Closing::Silence);
    assert_eq!(end.lines(), 1);
}

/// ARC-429: each of two people is told of their own conversations that run, with whom, and when the latest line of each
/// ends, whoever says it. Nobody is told of another's. A parted pair, or one whose silence has passed the gap, is not
/// told. Nothing of it is stored, so a save is what it was and opens again. Mutants: the record told of others; a
/// parted pair listed; the beginning of the line, or the last line I heard, in place of the end of the latest.
#[test]
fn each_is_told_of_their_own_running_conversations_and_nothing_is_stored() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "conversation-running"));
    let mut cafe = Cafe::configured(&scratch, None);
    let (alice, bob, carol) = (cafe.alice, cafe.bob, cafe.carol);
    let long = "we hauled the nets in before dawn and there was not one herring in them";
    let say = |cafe: &mut Cafe, from, to, said: &str, at| {
        assert!(accepted(&cafe.request(
            from,
            to,
            &Talk::new(words(said)),
            t(at)
        )));
    };

    say(&mut cafe, alice, bob, "thanks", 10);
    assert_eq!(cafe.told_running(bob, bob), [(alice, 11)]);
    assert_eq!(
        cafe.told_running(alice, alice),
        [],
        "nobody has said anything to her yet: she has no such record"
    );
    say(&mut cafe, bob, alice, long, 20);
    // 15 words at 193 a minute, 4.7 s: until 25. The latest line, for the one who says it and the one who hears it.
    assert_eq!(cafe.told_running(alice, alice), [(bob, 25)]);
    assert_eq!(cafe.told_running(bob, bob), [(alice, 25)]);
    say(&mut cafe, carol, alice, "thanks", 22);
    assert_eq!(cafe.told_running(alice, alice), [(bob, 25), (carol, 23)]);
    for (observer, subject) in [(carol, alice), (bob, alice), (alice, bob)] {
        assert_eq!(cafe.told_running(observer, subject), [], "not their own");
    }

    let stored = serde_json::to_string(&cafe.world.world().snapshot().expect("a snapshot"))
        .expect("encodes");
    // A snapshot holds a component's payload as the list of its bytes.
    let holds = |word: &str| {
        let bytes = serde_json::to_string(word.as_bytes()).expect("encodes");
        stored.contains(bytes.trim_matches(['[', ']']))
    };
    assert!(holds("\"heard\""), "the history is stored: {stored}");
    assert!(!holds("\"conversations\""), "{stored}");
    let mut cafe = cafe.restarted(&scratch);
    assert_eq!(cafe.told_running(alice, alice), [(bob, 25), (carol, 23)]);

    assert!(accepted(&cafe.farewell(carol, alice, None, t(30))));
    assert_eq!(cafe.told_running(alice, alice), [(bob, 25)], "parted");
    let _ = cafe.advance(t(25 + GAP));
    assert_eq!(cafe.told_running(alice, alice), [(bob, 25)], "still runs");
    let _ = cafe.advance(t(25 + GAP + 1));
    assert_eq!(
        cafe.told_running(alice, alice),
        [],
        "the silence has passed"
    );
}
