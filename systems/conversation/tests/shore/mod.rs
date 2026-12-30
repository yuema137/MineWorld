//! The shore: a small made-up world for whatever follows when people talk, fall silent and leave (MC-1). A cabin people
//! may sleep in, a jetty, and Ida, Jon and Kit; the real packs, and a system of this test that puts somebody elsewhere at
//! once. `relationships` and `motivation` use it too, each adding itself.

#![allow(dead_code)]

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, ActionTypeId, EntityId, EntityKey,
    EntityType, Event, EventEnvelope, EventId, LocalPosition, Location, Millimetres, PersonId,
    PlaceId, ProcessTypeId, SystemId, Tag, Tags, WorldTime,
};
use mineworld_conversation::{
    CONVERSATION_GAP, Closing, ConversationEnded, ConversationSystem, Spoke, Talk, Unanswered,
    Utterance,
};
use mineworld_kernel::{
    Emission, KernelError, Process, ProcessKind, ProcessStart, System, SystemDeclaration,
    SystemIdentity, SystemVersion, World, WorldRead, WorldView,
};
use mineworld_persistence::{Creation, Durability, PersistentWorld, SqliteBackend};
use mineworld_presence::{Arrived, PresenceSystem, arrival};
use mineworld_sleep::{Sleep, SleepSystem};
use mineworld_test_support::Scratch;
use serde::{Deserialize, Serialize};

/// When the shore begins.
pub const GENESIS: WorldTime = WorldTime::from_seconds(5 * 3_600);
/// The silence that ends a conversation, in seconds.
pub const GAP: i64 = CONVERSATION_GAP.seconds();
/// One word: a line of 1 s.
pub const SHORT: &str = "ahoy";
/// Twenty-two words: a line of 7 s.
pub const LONG: &str = "I was going to tell you about the garden and the bees and the long \
                    summer we had when we were young";

/// Seconds after the beginning.
pub const fn t(seconds: i64) -> WorldTime {
    WorldTime::from_seconds(GENESIS.seconds() + seconds)
}

/// To be in another place now, or `after` seconds under way: a system of this test, so that no walk stands
/// between a line and its end.
#[derive(Debug, Serialize, Deserialize)]
struct Row {
    to: PlaceId,
    after: i64,
}

/// A row under way: where to.
struct Crossing;

impl ProcessKind for Crossing {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("crossing");
    type Owner = Ferry;
}

impl Action for Row {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("row");
    const OWNER: SystemId = Ferry::ID;
}

struct Ferry;

impl SystemIdentity for Ferry {
    const ID: SystemId = SystemId::from_static("ferry");
}

impl System for Ferry {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([PresenceSystem::ID])
            .providing::<Row>()
            .emitting::<Arrived>()
    }

    fn validate(
        &self,
        _: &WorldRead<'_>,
        _: &ActionIntent,
    ) -> Result<(), mineworld_contracts::Rejection> {
        Ok(())
    }

    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let row: Row = serde_json::from_slice(intent.payload().payload()).expect("a Row");
        if row.after > 0 {
            let there = serde_json::to_vec(&row.to).expect("encodes");
            let at = WorldTime::from_seconds(world.at().seconds() + row.after);
            let crossing = ProcessStart::<Crossing>::new(there)
                .with_participants(vec![intent.actor()])
                .ending_at(at);
            world.start_process(crossing)?;
            return Ok(Vec::new());
        }
        Ok(vec![landed(&world.read(), intent.actor(), row.to)])
    }

    fn wake(
        &self,
        world: &mut WorldView<'_, Self>,
        process: &Process,
    ) -> Result<Vec<Emission>, KernelError> {
        let to = process.state_for::<Crossing>()?;
        let to = serde_json::from_slice(to).expect("a place");
        let landed = landed(&world.read(), process.participants()[0], to);
        world.end_process::<Crossing>(process.id())?;
        Ok(vec![landed])
    }
}

fn landed(world: &WorldRead<'_>, who: EntityId, to: PlaceId) -> Emission {
    let there = Location::in_place(to).with_local(LocalPosition::ORIGIN);
    arrival(world, person(who), there).expect("admitted")
}

fn compose(install: fn(&mut World)) -> World {
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence");
    world.install(ConversationSystem).expect("conversation");
    world.install(SleepSystem).expect("sleep");
    world.install(Ferry).expect("the test's ferry");
    install(&mut world);
    world
}

/// The shore: a cabin people may sleep in, a jetty, and Ida, Jon and Kit within two metres in the cabin.
pub struct Shore {
    pub world: PersistentWorld,
    pub cabin: PlaceId,
    pub jetty: PlaceId,
    pub ida: EntityId,
    pub jon: EntityId,
    pub kit: EntityId,
    next: u64,
    /// Every fact since genesis, in log order.
    pub log: Vec<EventEnvelope>,
    install: fn(&mut World),
}

impl Shore {
    pub fn new(scratch: &Scratch) -> Self {
        Self::with(scratch, |_| {}, Vec::new())
    }

    /// The same shore with the packs `install` adds, begun with `stated` before anybody arrives.
    pub fn with(scratch: &Scratch, install: fn(&mut World), stated: Vec<Emission>) -> Self {
        let mut world = compose(install);
        let mut place = |key: &str, tag: &str| {
            let tags = Tags::new([Tag::new(tag).expect("a tag")]);
            let key = EntityKey::new(key).expect("a key");
            let id = world.create_authored_entity(key, EntityType::Place, tags, None);
            PlaceId::new(id.expect("created"), EntityType::Place).expect("a place")
        };
        let (cabin, jetty) = (place("cabin", "residential"), place("jetty", "outdoors"));
        let mut facts = stated;
        let mut people = Vec::new();
        for (key, x) in [("ida", 0), ("jon", 900), ("kit", 1_800)] {
            let key = EntityKey::new(key).expect("a key");
            let id = world
                .create_entity(key, EntityType::Person)
                .expect("created");
            let spot = LocalPosition::on_ground(Millimetres::new(x), Millimetres::ZERO);
            let here = Location::in_place(cabin).with_local(spot);
            facts.push(arrival(&world.read(), person(id), here).expect("admitted"));
            people.push(id);
        }
        let backend = SqliteBackend::create(scratch, Durability::ProcessCrash).expect("creates");
        let creation = Creation {
            instance: 0x5eed_0000_0000_0000_0000_0000_0000_3c01,
            pack: "shore-test".to_owned(),
            at: GENESIS,
            facts,
        };
        let (world, _) =
            PersistentWorld::create(Box::new(backend), world, creation).expect("a save");
        Self {
            world,
            cabin,
            jetty,
            ida: people[0],
            jon: people[1],
            kit: people[2],
            next: 1,
            log: Vec::new(),
            install,
        }
    }

    pub fn pass(&mut self, at: i64) {
        let facts = self.world.advance_to(t(at)).expect("advances");
        self.log.extend(facts.events().iter().cloned());
    }

    pub fn ask<A: Action + Serialize>(
        &mut self,
        actor: EntityId,
        target: Option<EntityId>,
        action: &A,
        at: i64,
    ) -> bool {
        self.pass(at);
        let record = ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes"));
        let intent = ActionIntent::new(ActionId::from_raw(self.next), actor, record, t(at));
        let intent = match target {
            Some(target) => intent.with_target(target),
            None => intent,
        };
        self.next += 1;
        let done = self.world.dispatch(&intent, t(at)).expect("dispatches");
        self.log.extend(done.events().iter().cloned());
        matches!(done.result(), ActionResult::Accepted { .. })
    }

    pub fn say(&mut self, from: EntityId, to: EntityId, said: &str, at: i64) {
        let line = Talk::new(Utterance::new(said).expect("a line"));
        assert!(self.ask(from, Some(to), &line, at), "said at {at}");
    }

    pub fn row(&mut self, who: EntityId, to: PlaceId, at: i64) {
        assert!(
            self.ask(who, None, &Row { to, after: 0 }, at),
            "rows at {at}"
        );
    }

    /// `who` sets out at `at` and is in `to` `after` seconds later, before whatever else is due then.
    pub fn set_out(&mut self, who: EntityId, to: PlaceId, at: i64, after: i64) {
        assert!(
            self.ask(who, None, &Row { to, after }, at),
            "sets out at {at}"
        );
    }

    pub fn sleep(&mut self, who: EntityId, at: i64) {
        assert!(self.ask(who, None, &Sleep::new(60), at), "asleep at {at}");
    }

    /// Every conversation's end so far: when, how, who was left unanswered.
    pub fn ends(&self) -> Vec<(i64, Closing, Option<Unanswered>)> {
        self.log
            .iter()
            .filter(|fact| *fact.event_type() == ConversationEnded::EVENT_TYPE)
            .map(|fact| {
                let end: ConversationEnded =
                    serde_json::from_slice(fact.payload().payload()).expect("decodes");
                let at = fact.at().seconds() - GENESIS.seconds();
                (at, end.how(), end.unanswered())
            })
            .collect()
    }

    /// The last line said so far.
    pub fn last_line(&self) -> EventId {
        let line = self
            .log
            .iter()
            .rfind(|fact| *fact.event_type() == Spoke::EVENT_TYPE);
        line.expect("a line").id()
    }

    pub fn reopened(self, scratch: &Scratch) -> Self {
        let Self {
            world,
            cabin,
            jetty,
            ida,
            jon,
            kit,
            next,
            log,
            install,
        } = self;
        drop(world);
        let backend = SqliteBackend::open(scratch, Durability::ProcessCrash).expect("opens");
        let (world, _) =
            PersistentWorld::resume(Box::new(backend), compose(install)).expect("resumes");
        Self {
            world,
            cabin,
            jetty,
            ida,
            jon,
            kit,
            next,
            log,
            install,
        }
    }
}

/// Somebody of the shore as a Person.
pub fn person(entity: EntityId) -> PersonId {
    PersonId::new(entity, EntityType::Person).expect("a person")
}

/// How a conversation ends that `by` left.
pub fn left(by: EntityId, walked_out: bool) -> Closing {
    Closing::Departed {
        by: person(by),
        walked_out,
    }
}
