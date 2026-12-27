//! A café with Alice and Bob a metre apart, composed from the real packs and driven by real actions.
//!
//! Relationships is never driven directly — it provides no action. Everything it does here it does
//! because conversation or group-activity stated a fact.

#![allow(dead_code)]

pub mod crowd;

use std::collections::BTreeMap;

use mineworld_authoring::{AuthoredSection, Seeding};
use mineworld_contracts::Visibility;
use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, EntityId, EntityKey, EntityType,
    EventEnvelope, LocalPosition, Location, Millimetres, Observation, PersonId, PlaceId, Rejection,
    SystemId, Tag, Tags, WorldTime,
};
use mineworld_conversation::{ConversationSystem, Talk, Utterance};
use mineworld_group_activity::{
    AcceptInvitation, ActivityKind, DeclineInvitation, GroupActivitySystem, Invite,
    LeaveGroupActivity,
};
use mineworld_kernel::{Emission, KernelError, SystemIdentity, World};
use mineworld_movement::MovementSystem;
use mineworld_presence::{PerceptionProvider, PresenceSystem, arrival};
use mineworld_relationships::{Acquaintances, RelationshipValues, RelationshipsSystem, knows};
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use serde::{Deserialize, Serialize};

pub const GENESIS: WorldTime = WorldTime::from_seconds(3_600);

/// Which of the social packs a test world installs besides presence and relationships.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Packs {
    pub conversation: bool,
    pub group_activity: bool,
}

pub const ALL: Packs = Packs {
    conversation: true,
    group_activity: true,
};

pub struct Cafe {
    pub world: World,
    pub providers: Vec<Box<dyn PerceptionProvider>>,
    pub cafe: PlaceId,
    pub alice: EntityId,
    pub bob: EntityId,
    /// Everybody else a test added, by key.
    pub others: BTreeMap<String, EntityId>,
    clock: i64,
    next_action: u64,
}

fn record<A: Action + Serialize>(action: &A) -> ActionRecord {
    ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes"))
}

/// The genesis fact a configured `configure/relationships.yaml` becomes, built as the loader does it:
/// the section decoded by its owner's type (here from JSON, which the crate already depends on),
/// resolved against `classes`, encoded by the pack.
pub fn configured(section: &str, classes: &str) -> Emission {
    let section: Section<RelationshipsSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(section))
            .expect("the test's section decodes");
    let classes = serde_json::from_str(classes).expect("the test's classes decode");
    let resolved = interactions::resolve(&section, &classes).expect("resolves");
    Emission::new::<SectionConfigured<RelationshipsSystem>>(
        <RelationshipsSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    )
}

/// The genesis facts `holder`'s `knows:` section becomes.
///
/// # Errors
///
/// What the section's owner refused.
pub fn seeded(world: &World, holder: &str, yaml: &str) -> Result<Vec<Emission>, Rejection> {
    let authored = serde_saphyr::from_str(yaml).expect("the test's section decodes");
    let read = world.read();
    let keys: BTreeMap<EntityKey, EntityId> = read
        .entities()
        .map(|entity| (entity.key().clone(), entity.id()))
        .collect();
    let holder = keys[&EntityKey::new(holder).expect("key")];
    RelationshipsSystem::seed(&Seeding::new(&read, &keys), holder, &authored)
}

impl Cafe {
    pub fn new(packs: Packs) -> Self {
        Self::with_section(packs, None)
    }

    /// A café whose world configures relationships' section (a JSON rendering of
    /// `configure/relationships.yaml`), with no classes.
    pub fn configured(packs: Packs, section: &str) -> Self {
        Self::with_section(packs, Some(configured(section, "[]")))
    }

    fn with_section(packs: Packs, section: Option<Emission>) -> Self {
        Self::begin(packs, section, &[], &[]).expect("begins")
    }

    /// A café that begins with `knows:` sections, each `(person key, the section's YAML)`, decoded and seeded
    /// as the World Pack loader does and stated after the configuration. `others` are further people in the
    /// café; everybody carries their own key as a tag, so a class can name one person.
    ///
    /// # Errors
    ///
    /// What genesis refused.
    pub fn begin(
        packs: Packs,
        section: Option<Emission>,
        others: &[&str],
        knows: &[(&str, &str)],
    ) -> Result<Self, KernelError> {
        Self::begun(packs, section.into_iter().collect(), others, knows)
    }

    fn begun(
        packs: Packs,
        stated: Vec<Emission>,
        others: &[&str],
        knows: &[(&str, &str)],
    ) -> Result<Self, KernelError> {
        let mut world = World::new();
        let mut providers: Vec<Box<dyn PerceptionProvider>> = Vec::new();
        world.install(PresenceSystem).expect("presence");
        providers.push(Box::new(PresenceSystem));
        world.install(MovementSystem).expect("movement");
        providers.push(Box::new(MovementSystem));
        if packs.conversation {
            world.install(ConversationSystem).expect("conversation");
            providers.push(Box::new(ConversationSystem));
        }
        if packs.group_activity {
            world.install(GroupActivitySystem).expect("group-activity");
            providers.push(Box::new(GroupActivitySystem));
        }
        world
            .install(RelationshipsSystem)
            .expect("relationships installs with no system dependency");
        providers.push(Box::new(RelationshipsSystem));

        let cafe = world
            .create_entity(EntityKey::new("cafe").expect("key"), EntityType::Place)
            .expect("created");
        let cafe = PlaceId::new(cafe, EntityType::Place).expect("a place");
        let mut person = |key: &str| {
            let tags = Tags::new([Tag::new(key).expect("a tag")]);
            let key = EntityKey::new(key).expect("key");
            world
                .create_authored_entity(key, EntityType::Person, tags, None)
                .expect("created")
        };
        let (alice, bob) = (person("alice"), person("bob"));
        let others: BTreeMap<String, EntityId> = others
            .iter()
            .map(|key| ((*key).to_owned(), person(key)))
            .collect();
        let mut facts = Vec::new();
        let spots = (3_000..).step_by(1_000);
        let everybody = [(alice, 1_000), (bob, 2_000)]
            .into_iter()
            .chain(others.values().copied().zip(spots));
        for (person, x) in everybody {
            let person = PersonId::new(person, EntityType::Person).expect("a person");
            let spot = Location::in_place(cafe).with_local(LocalPosition::on_ground(
                Millimetres::new(x),
                Millimetres::new(1_000),
            ));
            facts.push(arrival(&world.read(), person, spot).expect("admitted"));
        }
        facts.extend(stated);
        for (holder, yaml) in knows {
            facts.extend(seeded(&world, holder, yaml).expect("seeds"));
        }
        world.genesis(GENESIS, facts)?;
        Ok(Self {
            world,
            providers,
            cafe,
            alice,
            bob,
            others,
            clock: GENESIS.seconds(),
            next_action: 1,
        })
    }

    /// [`begin`](Self::begin) with genesis facts a test seeded itself, in a café that holds `carol` too.
    ///
    /// # Errors
    ///
    /// What genesis refused.
    pub fn begin_with(packs: Packs, facts: Vec<Emission>) -> Result<Self, KernelError> {
        Self::begun(packs, facts, &["carol"], &[])
    }

    /// The next instant: every request is a second after the last, so no request outruns a wake.
    fn tick(&mut self) -> WorldTime {
        self.clock += 1;
        WorldTime::from_seconds(self.clock)
    }

    /// The instant of the last request, or of the last [`pass`](Self::pass).
    pub fn now(&self) -> WorldTime {
        WorldTime::from_seconds(self.clock)
    }

    /// Lets `seconds` pass with no request, firing whatever falls due; the facts it caused.
    pub fn pass(&mut self, seconds: i64) -> Vec<EventEnvelope> {
        self.clock += seconds;
        self.world
            .advance_to(WorldTime::from_seconds(self.clock))
            .expect("advances")
            .into_events()
    }

    pub fn submit(
        &mut self,
        actor: EntityId,
        target: Option<EntityId>,
        record: ActionRecord,
    ) -> (ActionResult, Vec<EventEnvelope>) {
        let when = self.tick();
        let _due = self.world.advance_to(when).expect("advances");
        let id = ActionId::from_raw(self.next_action);
        self.next_action += 1;
        let mut intent = ActionIntent::new(id, actor, record, when);
        if let Some(target) = target {
            intent = intent.with_target(target);
        }
        let dispatched = self.world.dispatch(&intent, when).expect("answers");
        (dispatched.result().clone(), dispatched.events().to_vec())
    }

    pub fn talk(&mut self, from: EntityId, to: EntityId) -> (ActionResult, Vec<EventEnvelope>) {
        let said = Utterance::new("Hello.").expect("an utterance");
        self.submit(from, Some(to), record(&Talk::new(said)))
    }

    pub fn invite(&mut self, from: EntityId, to: EntityId) -> (ActionResult, Vec<EventEnvelope>) {
        let kind = ActivityKind::new("coffee").expect("a kind");
        self.submit(from, Some(to), record(&Invite::new(kind)))
    }

    pub fn accept(
        &mut self,
        by: EntityId,
        inviter: EntityId,
    ) -> (ActionResult, Vec<EventEnvelope>) {
        self.submit(by, Some(inviter), record(&AcceptInvitation {}))
    }

    pub fn decline(
        &mut self,
        by: EntityId,
        inviter: EntityId,
    ) -> (ActionResult, Vec<EventEnvelope>) {
        self.submit(by, Some(inviter), record(&DeclineInvitation {}))
    }

    pub fn leave(&mut self, by: EntityId) -> (ActionResult, Vec<EventEnvelope>) {
        self.submit(by, None, record(&LeaveGroupActivity {}))
    }

    pub fn person(&self, entity: EntityId) -> PersonId {
        PersonId::new(entity, EntityType::Person).expect("a person")
    }

    /// What `holder` holds about `counterpart`.
    pub fn values(&self, holder: EntityId, counterpart: EntityId) -> Option<RelationshipValues> {
        self.world
            .read()
            .component::<Acquaintances>(holder)
            .and_then(|known| known.of(self.person(counterpart)).cloned())
    }

    /// Every `knows` edge, as (from, to).
    pub fn edges(&self) -> Vec<(EntityId, EntityId)> {
        self.world
            .read()
            .relations_of_type(&knows())
            .map(|edge| (edge.from(), edge.to()))
            .collect()
    }

    /// Every Acquaintances entry, as (holder, counterpart).
    pub fn entries(&self) -> Vec<(EntityId, EntityId)> {
        let mut entries: Vec<(EntityId, EntityId)> = self
            .world
            .read()
            .components::<Acquaintances>()
            .flat_map(|(holder, known)| {
                known
                    .known()
                    .iter()
                    .map(move |entry| (holder, entry.counterpart().entity_id()))
                    .collect::<Vec<_>>()
            })
            .collect();
        entries.sort();
        entries
    }

    pub fn observation(&self, observer: EntityId) -> Observation<serde_json::Value> {
        let providers: Vec<&dyn PerceptionProvider> =
            self.providers.iter().map(AsRef::as_ref).collect();
        mineworld_presence::observe(
            &self.world,
            observer,
            WorldTime::from_seconds(self.clock),
            &providers,
        )
    }

    pub fn disable(&mut self, system: &SystemId) {
        self.world.disable(system).expect("nothing depends on it");
    }

    pub fn enable(&mut self, system: &SystemId) {
        self.world.enable(system).expect("re-enabled");
    }
}

pub fn conversation_id() -> SystemId {
    ConversationSystem::ID
}

/// The facts of one type among `facts`.
pub fn of_type<'a>(facts: &'a [EventEnvelope], name: &str) -> Vec<&'a EventEnvelope> {
    facts
        .iter()
        .filter(|fact| fact.event_type().as_str() == name)
        .collect()
}
