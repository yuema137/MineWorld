//! CC-d — a line takes speaking time, and its speaker holds the floor until it ends
//! (`.structured-coding/plans/research-use/pr-cc-d-speaking-time.md` §4, §5 c2 (i)–(x); `ARC-393`).
//!
//! ```text
//! (i)    spoke.until = at + max(1 s, ceil(units ÷ rate))
//! (ii)   the speaker's next line: Busy at until − 1, accepted at until
//! (iii)  a line to the speaker is Busy; a line to their listener is not
//! (iv)   silence counts from until: gap continues, gap + 1 begins anew
//! (v)    a wordless farewell mid-line is accepted and ends the conversation at until
//! (v-b)  a farewell with words, by or to a speaker, is Busy; otherwise it takes its time
//! (v-c)  a pending farewell after the conversation has ended states nothing
//! (v-d)  the length closing defers once to a line of this conversation, never to another's
//! (v-e)  speaking is disclosed at until − 1 and gone at until; the talk offer follows it
//! (viii) save, resume and replay are identical across a pending farewell and a floor clearing
//! (x)    bad rates are refused at assembly, and a rate cannot be scoped
//! ```
//!
//! Every test runs in a real SQLite save through `PersistentWorld`; the clock is advanced before each
//! request, as a headless run and a server both do.

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, EntityId, EntityKey, EntityType,
    Event, EventEnvelope, LocalPosition, Location, Millimetres, PersonId, PlaceId, Rejection, Tag,
    Tags, Visibility, WorldTime,
};
use mineworld_conversation::{
    CONVERSATION_GAP, Closing, ConversationEnded, ConversationSystem, EndConversation, Spoke, Talk,
    Utterance,
};
use mineworld_kernel::{Emission, World};
use mineworld_persistence::{
    Creation, Durability, PersistenceBackend, PersistentWorld, SqliteBackend,
};
use mineworld_presence::{PerceptionProvider, PresenceSystem, arrival};
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use serde::Deserialize;

const INSTANCE: u128 = 0x5eed_0000_0000_0000_0000_0000_00cc_000d;
const GENESIS: WorldTime = WorldTime::from_seconds(3_600);
const GAP: i64 = CONVERSATION_GAP.seconds();
const CLASSES: &str = r#"[ { "class": "staff", "of": "person", "tag": "staff" } ]"#;

/// One word: the 1 s minimum.
const SHORT: &str = "thanks";
/// Nine words: 9 × 60 ÷ 193 = 2.8 s, so 3 s.
const THREE: &str = "I think we should go to the market today";
/// Twenty-two words: 6.8 s, so 7 s.
const SEVEN: &str = "I was going to tell you about the garden and the bees and the long \
                     summer we had when we were young";

const fn t(seconds: i64) -> WorldTime {
    WorldTime::from_seconds(GENESIS.seconds() + seconds)
}

struct Scratch(mineworld_test_support::Scratch);

fn compose() -> World {
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence installs");
    world
        .install(ConversationSystem)
        .expect("conversation installs");
    world
}

fn configuration(section: &str) -> Result<Emission, String> {
    let section: Section<ConversationSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(section))
            .map_err(|error| error.to_string())?;
    let resolved =
        interactions::resolve(&section, &serde_json::from_str(CLASSES).expect("classes"))
            .map_err(|refusal| format!("{refusal:?}"))?;
    Ok(Emission::new::<SectionConfigured<ConversationSystem>>(
        <ConversationSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    ))
}

struct Step {
    due: Vec<EventEnvelope>,
    result: ActionResult,
    events: Vec<EventEnvelope>,
}

/// A café: Alice, Bob and Carol within a metre of each other.
struct Cafe {
    world: PersistentWorld,
    alice: EntityId,
    bob: EntityId,
    carol: EntityId,
    next: u64,
}

impl Cafe {
    fn new(scratch: &Scratch, section: Option<&str>) -> Self {
        let mut world = compose();
        let cafe = world
            .create_entity(EntityKey::new("cafe").expect("a key"), EntityType::Place)
            .expect("created");
        let cafe = PlaceId::new(cafe, EntityType::Place).expect("a place");
        let mut facts: Vec<Emission> = section
            .map(|section| configuration(section).expect("configures"))
            .into_iter()
            .collect();
        let mut people = Vec::new();
        for (key, x) in [("alice", 0), ("bob", 900), ("carol", 1_800)] {
            let id = world
                .create_authored_entity(
                    EntityKey::new(key).expect("a key"),
                    EntityType::Person,
                    Tags::new([Tag::new("visitor").expect("a tag")]),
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
                pack: "speaking-test".to_owned(),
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

    fn request<A: Action + serde::Serialize>(
        &mut self,
        actor: EntityId,
        target: EntityId,
        action: &A,
        at: WorldTime,
    ) -> Step {
        let due = self.advance(at);
        let record = ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes"));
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

    fn say(&mut self, from: EntityId, to: EntityId, said: &str, at: WorldTime) -> Step {
        self.request(from, to, &Talk::new(words(said)), at)
    }

    fn farewell(&mut self, by: EntityId, to: EntityId, said: Option<&str>, at: WorldTime) -> Step {
        self.request(by, to, &EndConversation::new(said.map(words)), at)
    }

    /// `observer`'s `talk` offer against `target`, and the `speaking` records about `target` in
    /// `observer`'s observation, at the world's instant.
    fn seen(&self, observer: EntityId, target: EntityId) -> (bool, Vec<serde_json::Value>) {
        let providers: [&dyn PerceptionProvider; 2] = [&PresenceSystem, &ConversationSystem];
        let at = self.world.world().read().at();
        let observation = mineworld_presence::observe(self.world.world(), observer, at, &providers);
        let available = observation
            .affordances()
            .iter()
            .find(|offer| {
                offer.action_type() == &Talk::ACTION_TYPE && offer.target() == Some(target)
            })
            .expect("talk is offered")
            .is_available();
        let speaking = observation
            .entities()
            .iter()
            .flat_map(|entity| entity.components())
            .filter(|record| {
                record.entity() == target && record.component_type().as_str() == "speaking"
            })
            .map(|record| record.payload().clone())
            .collect();
        (available, speaking)
    }

    fn restarted(self, scratch: &Scratch) -> Self {
        let (alice, bob, carol, next) = (self.alice, self.bob, self.carol, self.next);
        drop(self);
        let backend = SqliteBackend::open(&scratch.0, Durability::ProcessCrash).expect("opens");
        let (world, _) =
            PersistentWorld::resume(Box::new(backend) as Box<dyn PersistenceBackend>, compose())
                .expect("resumes");
        Self {
            world,
            alice,
            bob,
            carol,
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

fn spoke(events: &[EventEnvelope]) -> Spoke {
    let event = events
        .iter()
        .find(|event| *event.event_type() == Spoke::EVENT_TYPE)
        .expect("a line");
    assert_eq!(event.payload().schema_version().get(), 2);
    serde_json::from_slice(event.payload().payload()).expect("decodes")
}

fn ends(events: &[EventEnvelope]) -> Vec<(WorldTime, ConversationEnded)> {
    events
        .iter()
        .filter(|event| *event.event_type() == ConversationEnded::EVENT_TYPE)
        .map(|event| {
            (
                event.at(),
                serde_json::from_slice(event.payload().payload()).expect("decodes"),
            )
        })
        .collect()
}

fn accepted(step: &Step) -> bool {
    matches!(step.result, ActionResult::Accepted { .. })
}

fn busy(step: &Step) -> bool {
    step.result == ActionResult::Rejected(Rejection::Busy) && step.events.is_empty()
}

fn closed(step: &Step) -> bool {
    matches!(&step.result, ActionResult::Rejected(Rejection::System { code, .. }) if code.as_str() == "conversation-closed")
}

/// (i), (ii), (vi): the duration is the formula's; the speaker's next line is Busy one second before
/// its end and accepted at exactly its end.
#[test]
fn a_line_lasts_its_speaking_time_and_the_speaker_holds_the_floor_until_it_ends() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "speaking-floor"));
    let mut cafe = Cafe::new(&scratch, None);
    let (alice, bob) = (cafe.alice, cafe.bob);
    let han = "中".repeat(160);
    for (said, at, lasts) in [
        (SHORT, 0, 1),
        (THREE, 10, 3),
        (SEVEN, 20, 7),
        (han.as_str(), 40, 43),
    ] {
        let step = cafe.say(alice, bob, said, t(at));
        assert!(accepted(&step), "{:?}", step.result);
        assert_eq!(spoke(&step.events).until(), t(at + lasts), "{said}");
        // M-8: Busy at until − 1, accepted at until.
        if lasts > 1 {
            assert!(busy(&cafe.say(alice, bob, SHORT, t(at + lasts - 1))));
        }
        let at_end = cafe.say(alice, bob, SHORT, t(at + lasts));
        assert!(accepted(&at_end), "at until: {:?}", at_end.result);
        // The extra one-second line has ended before the next vector.
        let _ = cafe.advance(t(at + lasts + 1));
    }
    let line_end = ends(&cafe.advance(t(200 + GAP)));
    assert_eq!(line_end.len(), 1);
    // (vi): the conversation's last line is the end of the last line said.
    assert_eq!(line_end[0].1.last_line_at(), t(84));
}

/// (iii): a line to somebody who is speaking is Busy; listening holds no floor.
#[test]
fn a_line_to_the_speaker_is_refused_and_a_line_to_their_listener_is_not() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "speaking-to"));
    let mut cafe = Cafe::new(&scratch, None);
    let (alice, bob, carol) = (cafe.alice, cafe.bob, cafe.carol);
    assert!(accepted(&cafe.say(alice, bob, THREE, t(0))));
    assert!(busy(&cafe.say(bob, alice, SHORT, t(1))), "to the speaker");
    assert!(busy(&cafe.say(carol, alice, SHORT, t(1))), "by anyone");
    let to_listener = cafe.say(carol, bob, SHORT, t(1));
    assert!(accepted(&to_listener), "{:?}", to_listener.result);
    // Bob now speaks to Carol until 2: a line to Bob is Busy then, whoever says it.
    assert!(busy(&cafe.say(carol, bob, SHORT, t(1))));
    assert!(accepted(&cafe.say(carol, bob, SHORT, t(2))));
}

/// (iv): silence is measured from the line's end.
#[test]
fn silence_counts_from_the_end_of_the_last_line() {
    for (name, after, continues) in [
        ("speaking-gap", GAP, true),
        ("speaking-gap-1", GAP + 1, false),
    ] {
        let scratch = Scratch(mineworld_test_support::scratch!(empty name));
        let mut cafe = Cafe::new(&scratch, None);
        let (alice, bob) = (cafe.alice, cafe.bob);
        assert!(accepted(&cafe.say(alice, bob, SEVEN, t(0))));
        // M-2: from the start (0), this would be a silence longer than the gap either way.
        let reply = cafe.say(bob, alice, SHORT, t(7 + after));
        assert!(accepted(&reply), "{name}");
        let started = types(&reply.events).contains(&"conversation-started");
        assert_eq!(started, !continues, "{name}: {:?}", types(&reply.events));
        if !continues {
            let silence = ends(&reply.due);
            assert_eq!(silence.len(), 1, "{name}");
            assert_eq!(silence[0].0, t(7 + GAP + 1));
            assert_eq!(silence[0].1.how(), Closing::Silence);
        }
    }
}

/// (v), (v-b): farewells and the floor.
#[test]
fn farewells_wait_for_the_leavers_line_and_a_last_line_obeys_the_floor() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "speaking-farewell"));
    let mut cafe = Cafe::new(&scratch, None);
    let (alice, bob) = (cafe.alice, cafe.bob);
    assert!(accepted(&cafe.say(alice, bob, SEVEN, t(0))));
    // (v-b): a last line by the speaker, or to them, is Busy (M-10).
    assert!(busy(&cafe.farewell(alice, bob, Some("Bye"), t(1))));
    assert!(busy(&cafe.farewell(bob, alice, Some("Bye"), t(1))));
    // (v): a wordless farewell mid-line is accepted (M-9), and takes effect at the line's end.
    let leave = cafe.farewell(alice, bob, None, t(2));
    assert!(accepted(&leave), "{:?}", leave.result);
    assert!(leave.events.is_empty(), "{:?}", types(&leave.events));
    assert!(
        ends(&cafe.advance(t(6))).is_empty(),
        "not before the line ends"
    );
    let at_end = ends(&cafe.advance(t(7)));
    assert_eq!(at_end.len(), 1);
    assert_eq!(at_end[0].0, t(7));
    assert_eq!(at_end[0].1.how(), Closing::Farewell { by: person(alice) });
    assert_eq!(at_end[0].1.last_line_at(), t(7));
    // Parted from the line's end.
    assert!(closed(&cafe.say(bob, alice, SHORT, t(7 + GAP))));
    assert!(accepted(&cafe.say(bob, alice, SHORT, t(7 + GAP + 1))));

    // (v-b), otherwise: a last line takes its time, and the farewell lands at its end.
    let bye = cafe.farewell(alice, bob, Some(THREE), t(400));
    assert!(accepted(&bye), "{:?}", bye.result);
    assert_eq!(types(&bye.events), ["spoke"]);
    assert_eq!(spoke(&bye.events).until(), t(403));
    let landed = ends(&cafe.advance(t(403)));
    assert_eq!(landed.len(), 1);
    assert_eq!(landed[0].1.how(), Closing::Farewell { by: person(alice) });
    assert_eq!(landed[0].1.last_line_at(), t(403));

    // The listener takes leave without words while the speaker is mid-line: at once.
    assert!(accepted(&cafe.say(alice, bob, SEVEN, t(800))));
    let listener_leaves = cafe.farewell(bob, alice, None, t(801));
    assert_eq!(types(&listener_leaves.events), ["conversation-ended"]);
    assert_eq!(
        ends(&listener_leaves.events)[0].1.how(),
        Closing::Farewell { by: person(bob) }
    );
    // Alice's line still ends at 807, and the parted Process clears her floor then.
    assert!(busy(&cafe.say(alice, cafe.carol, SHORT, t(806))));
    assert!(accepted(&cafe.say(alice, cafe.carol, SHORT, t(807))));
}

/// (v-c): a pending farewell whose conversation has already ended states nothing (M-15).
#[test]
fn a_pending_farewell_after_the_end_is_a_no_op() {
    // The other party took leave first.
    let scratch = Scratch(mineworld_test_support::scratch!(empty "speaking-pending-first"));
    let mut cafe = Cafe::new(&scratch, None);
    let (alice, bob, carol) = (cafe.alice, cafe.bob, cafe.carol);
    assert!(accepted(&cafe.say(alice, bob, SEVEN, t(0))));
    assert!(accepted(&cafe.farewell(alice, bob, None, t(1))));
    let first = cafe.farewell(bob, alice, None, t(2));
    assert_eq!(
        ends(&first.events)
            .iter()
            .map(|(_, end)| end.how())
            .collect::<Vec<_>>(),
        [Closing::Farewell { by: person(bob) }]
    );
    assert!(
        ends(&cafe.advance(t(GAP + 20))).is_empty(),
        "exactly one end"
    );

    // The length closing fired first: Alice's line is to Carol, so it does not defer Alice and Bob's.
    let scratch = Scratch(mineworld_test_support::scratch!(empty "speaking-pending-length"));
    let mut cafe = Cafe::new(
        &scratch,
        Some(r#"{ "parameters": [ { "longest_minutes": 1 } ] }"#),
    );
    assert!(accepted(&cafe.say(alice, bob, SHORT, t(0))));
    assert!(accepted(&cafe.say(alice, carol, SEVEN, t(55))));
    assert!(accepted(&cafe.farewell(alice, bob, None, t(56))));
    let pair = |events: &[EventEnvelope]| {
        ends(events)
            .into_iter()
            .filter(|(_, end)| end.listener() == person(bob))
            .collect::<Vec<_>>()
    };
    let length = pair(&cafe.advance(t(60)));
    assert_eq!(length.len(), 1);
    assert_eq!((length[0].0, length[0].1.how()), (t(60), Closing::Length));
    assert!(
        pair(&cafe.advance(t(GAP + 70))).is_empty(),
        "exactly one end"
    );
}

/// (v-d), (vii): the length wake defers once, to the end of a line of this conversation.
#[test]
fn the_length_closing_defers_once_to_a_line_in_flight() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "speaking-length"));
    let mut cafe = Cafe::new(
        &scratch,
        Some(r#"{ "parameters": [ { "longest_minutes": 1 } ] }"#),
    );
    let (alice, bob) = (cafe.alice, cafe.bob);
    assert!(accepted(&cafe.say(alice, bob, SHORT, t(0))));
    assert!(accepted(&cafe.say(bob, alice, SEVEN, t(57))));
    assert!(
        ends(&cafe.advance(t(63))).is_empty(),
        "deferred past closes_at"
    );
    let length = ends(&cafe.advance(t(64)));
    assert_eq!(length.len(), 1);
    assert_eq!((length[0].0, length[0].1.how()), (t(64), Closing::Length));
    assert_eq!(length[0].1.last_line_at(), t(64));
    // And then it is over: a new line begins a new conversation.
    let after = cafe.say(alice, bob, SHORT, t(64));
    assert!(types(&after.events).contains(&"conversation-started"));
}

/// (v-e): `speaking` is disclosed exactly while the floor is held, and the offer follows (C1, M-14).
#[test]
fn speaking_is_disclosed_while_the_floor_is_held_and_the_offer_follows_it() {
    let scratch = Scratch(mineworld_test_support::scratch!(empty "speaking-disclosed"));
    let mut cafe = Cafe::new(&scratch, None);
    let (alice, bob, carol) = (cafe.alice, cafe.bob, cafe.carol);
    assert!(accepted(&cafe.say(alice, bob, THREE, t(0))));
    let _ = cafe.advance(t(2));
    let (available, speaking) = cafe.seen(carol, alice);
    assert!(!available, "talk to a speaker is unavailable");
    assert_eq!(speaking, [serde_json::json!({ "until": t(3) })]);
    let (available, _) = cafe.seen(alice, bob);
    assert!(!available, "a speaker's own talk is unavailable");
    let _ = cafe.advance(t(3));
    let (available, speaking) = cafe.seen(carol, alice);
    assert!(available, "available at until");
    assert!(
        speaking.is_empty(),
        "gone from the first observation at until"
    );
    assert!(cafe.seen(alice, bob).0);
}

/// (viii): save, resume and replay are identical across a pending farewell and a floor clearing.
///
/// The script: Alice's 7 s line (0–7); Bob's reply at 3, Busy; Alice's wordless leave at 4, pending
/// until 7; Carol to Bob at 5; Bob to Carol at 9 (3 s); Carol to Bob at 12; then 400 s pass. A
/// restart before each request gives the same answers and the same facts, byte for byte.
#[test]
fn speaking_time_survives_a_restart_identically() {
    type Record = Vec<(WorldTime, String, Vec<u8>)>;
    let run = |name: &str, restart: Option<usize>| -> Vec<(Record, ActionResult, Record)> {
        let scratch = Scratch(mineworld_test_support::scratch!(empty name));
        let mut cafe = Cafe::new(&scratch, None);
        let (alice, bob, carol) = (cafe.alice, cafe.bob, cafe.carol);
        let steps = [
            (alice, bob, Some(SEVEN), 0),
            (bob, alice, Some(SHORT), 3),
            (alice, bob, None, 4),
            (carol, bob, Some(SHORT), 5),
            (bob, carol, Some(THREE), 9),
            (carol, bob, Some(SHORT), 12),
        ];
        let facts = |events: &[EventEnvelope]| -> Record {
            events
                .iter()
                .map(|event| {
                    (
                        event.at(),
                        event.event_type().as_str().to_owned(),
                        event.payload().payload().clone(),
                    )
                })
                .collect()
        };
        let mut record = Vec::new();
        for (k, (from, to, said, at)) in steps.into_iter().enumerate() {
            if restart == Some(k) {
                cafe = cafe.restarted(&scratch);
            }
            let step = match said {
                Some(said) => cafe.say(from, to, said, t(at)),
                None => cafe.farewell(from, to, None, t(at)),
            };
            record.push((facts(&step.due), step.result, facts(&step.events)));
        }
        let rest = facts(&cafe.advance(t(400)));
        record.push((rest, ActionResult::Unavailable, Vec::new()));
        record
    };
    let whole = run("speaking-restart-whole", None);
    assert_eq!(whole[1].1, ActionResult::Rejected(Rejection::Busy));
    for k in 1..6 {
        let name = format!("speaking-restart-{k}");
        assert_eq!(run(&name, Some(k)), whole, "restarted before request {k}");
    }
}

/// (x): the rates are bounded, and world-level only.
#[test]
fn speaking_rates_are_bounded_and_world_level() {
    for (section, refused) in [
        (r#"{ "parameters": [ { "words_per_minute": 59 } ] }"#, true),
        (
            r#"{ "parameters": [ { "words_per_minute": 600 } ] }"#,
            false,
        ),
        (r#"{ "parameters": [ { "han_per_minute": 901 } ] }"#, true),
        (r#"{ "parameters": [ { "morae_per_minute": 119 } ] }"#, true),
        (
            r#"{ "parameters": [ { "morae_per_minute": 1200 } ] }"#,
            false,
        ),
        (
            r#"{ "parameters": [ { "actor": "staff", "words_per_minute": 100 } ] }"#,
            true,
        ),
        (
            r#"{ "regions": { "library": { "parameters": [ { "words_per_minute": 100 } ] } } }"#,
            true,
        ),
    ] {
        assert_eq!(configuration(section).is_err(), refused, "{section}");
    }
    // A faster world says the same line in less time.
    let scratch = Scratch(mineworld_test_support::scratch!(empty "speaking-rates"));
    let mut cafe = Cafe::new(
        &scratch,
        Some(r#"{ "parameters": [ { "words_per_minute": 600 } ] }"#),
    );
    let step = cafe.say(cafe.alice, cafe.bob, SEVEN, t(0));
    // 22 words at 600 a minute: 2.2 s, so 3 s.
    assert_eq!(spoke(&step.events).until(), t(3));
}
