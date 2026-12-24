//! A small town composed from the real packs — presence, movement, inventory, economy, home and
//! messages — with homes authored in its own sections (the default worlds have none yet, HOME-b). The
//! configurations and sections are decoded and seeded exactly as the World Pack loader does it:
//! configurations first, then each entity's sections (`ARC-61`).
//!
//! ```text
//! street    the street every home opens onto (passages flats, cottage, farm ↔ street)
//! flats     home of ana and ben (housemates)
//! cottage   home of cy
//! farm      home of dee           a postal area of its own when `postal_areas` says so
//! vic       a visitor, no home
//! post-office   an Organization: the postage payee
//! everybody starts in the street, at instant 0 (day 0, midnight)
//! ```
//!
//! A town runs in memory, or in a real SQLite save it can be stopped and resumed from (`ARC-25`).

#![allow(dead_code)]

use std::collections::BTreeMap;

use mineworld_authoring::{
    Attached, AuthoredSection, ConfigurationContext, EntityClasses, PackConfiguration, Seeding,
};
use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, EntityId, EntityKey, EntityType,
    Event, EventEnvelope, Location, Observation, OrganizationId, PersonId, PlaceId, Rejection,
    RejectionCode, WorldTime,
};
use mineworld_conversation::{ConversationSystem, Talk, Utterance};
use mineworld_economy::{AuthoredEconomy, EconomyConfiguration, EconomySystem};
use mineworld_home::{AuthoredHome, HomeSystem};
use mineworld_inventory::InventorySystem;
use mineworld_item::ItemSystem;
use mineworld_kernel::{Emission, KernelError, World};
use mineworld_messages::{
    LetterBody, MessageId, MessagesConfiguration, MessagesSystem, ReadMessage, SendMessage,
};
use mineworld_movement::{Move, MovementSystem, passage};
use mineworld_persistence::{
    Creation, Durability, PersistenceBackend, PersistentWorld, SqliteBackend,
};
use mineworld_presence::{PerceptionProvider, PresenceSystem, arrival};
use mineworld_relationships::RelationshipsSystem;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub const MINUTE: i64 = 60;
pub const HOUR: i64 = 3_600;
pub const DAY: i64 = 86_400;

pub const PLACES: [&str; 4] = ["street", "flats", "cottage", "farm"];
pub const PEOPLE: [&str; 5] = ["ana", "ben", "cy", "dee", "vic"];
pub const HOMES: [(&str, &str); 4] = [
    ("ana", "flats"),
    ("ben", "flats"),
    ("cy", "cottage"),
    ("dee", "farm"),
];

/// `configure/economy.yaml`: a currency named USD, two decimals.
pub const CURRENCY: &str = "{ currency: { name: USD, symbol: $, exponent: 2, symbol_at: before } }";

/// The default letter rules: an empty file, every key at the design's default.
pub const DEFAULTS: &str = "{}";

/// The farm is its own postal area; the rest of the town is another.
pub const TWO_AREAS: &str = "postal_areas: { town: [street, flats, cottage], country: [farm] }\n";

/// Postage at the cited US$0.82, paid to the post office.
pub const POSTAGE: &str =
    "letter: { postage: { amount: \"0.82\", currency: USD } }\npostage_payee: post-office\n";

pub fn t(seconds: i64) -> WorldTime {
    WorldTime::from_seconds(seconds)
}

pub fn key(name: &str) -> EntityKey {
    EntityKey::new(name).expect("a key")
}

pub fn text(words: &str) -> LetterBody {
    LetterBody::new(words)
}

pub fn code(name: &'static str) -> Rejection {
    Rejection::System {
        code: RejectionCode::from_static(name),
        detail: None,
    }
}

/// How a town is assembled.
#[derive(Clone)]
pub struct Recipe {
    /// `configure/messages.yaml`, or none (messages unconfigured).
    pub messages: Option<String>,
    /// Whether messages is installed at all.
    pub with_messages: bool,
    /// Whether home is installed (and the homes authored).
    pub with_home: bool,
    /// Whether economy (with inventory) is installed, with its currency configured.
    pub with_economy: bool,
    /// Whether conversation and relationships are installed, so people come to know each other.
    pub with_social: bool,
    /// Opening balances, in minor units, by holder key.
    pub wallets: Vec<(&'static str, u64)>,
}

impl Default for Recipe {
    fn default() -> Self {
        Self {
            messages: Some(DEFAULTS.to_owned()),
            with_messages: true,
            with_home: true,
            with_economy: true,
            with_social: false,
            wallets: Vec::new(),
        }
    }
}

impl Recipe {
    pub fn messages(yaml: &str) -> Self {
        Self {
            messages: Some(yaml.to_owned()),
            ..Self::default()
        }
    }

    pub fn with_wallets(mut self, wallets: &[(&'static str, u64)]) -> Self {
        self.wallets = wallets.to_vec();
        self
    }
}

/// The packs, installed in dependency order.
pub fn compose(recipe: &Recipe) -> World {
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence");
    world.install(MovementSystem).expect("movement");
    if recipe.with_economy {
        world.install(ItemSystem).expect("item");
        world.install(InventorySystem).expect("inventory");
        world.install(EconomySystem).expect("economy");
    }
    if recipe.with_social {
        world.install(ConversationSystem).expect("conversation");
        world.install(RelationshipsSystem).expect("relationships");
    }
    if recipe.with_home {
        world.install(HomeSystem).expect("home");
    }
    if recipe.with_messages {
        world
            .install(MessagesSystem)
            .expect("messages, depending on presence only");
    }
    world
}

/// The decoded `configure/messages.yaml`, or the decoder's refusal.
pub fn decode_messages(yaml: &str) -> Result<MessagesConfiguration, String> {
    serde_saphyr::from_str(yaml).map_err(|error| error.to_string())
}

/// The town's world with its entities created, and its genesis facts not yet stated.
pub fn assemble(recipe: &Recipe) -> (World, BTreeMap<EntityKey, EntityId>, Vec<Emission>) {
    let mut world = compose(recipe);
    let mut keys = BTreeMap::new();
    for name in PLACES {
        keys.insert(
            key(name),
            world
                .create_entity(key(name), EntityType::Place)
                .expect("a place"),
        );
    }
    for name in PEOPLE {
        keys.insert(
            key(name),
            world
                .create_entity(key(name), EntityType::Person)
                .expect("a person"),
        );
    }
    keys.insert(
        key("post-office"),
        world
            .create_entity(key("post-office"), EntityType::Organization)
            .expect("an organization"),
    );
    let place = |name: &str| PlaceId::new(keys[&key(name)], EntityType::Place).expect("a place");
    let mut facts: Vec<Emission> = ["flats", "cottage", "farm"]
        .into_iter()
        .map(|home| passage(place(home), None, place("street"), None))
        .collect();
    for name in PEOPLE {
        let person = PersonId::new(keys[&key(name)], EntityType::Person).expect("a person");
        facts.push(
            arrival(&world.read(), person, Location::in_place(place("street"))).expect("admitted"),
        );
    }
    let (classes, attached) = (EntityClasses::default(), Attached::none());
    let context = ConfigurationContext::new(&classes, &attached);
    {
        let read = world.read();
        let seeding = Seeding::new(&read, &keys);
        if recipe.with_economy {
            let economy: EconomyConfiguration = serde_saphyr::from_str(CURRENCY).expect("decodes");
            facts.extend(
                <EconomySystem as PackConfiguration>::seed(&seeding, &economy, &context)
                    .expect("seeded"),
            );
        }
        if recipe.with_messages
            && let Some(yaml) = &recipe.messages
        {
            let configuration = decode_messages(yaml).expect("the configuration decodes");
            facts.extend(
                <MessagesSystem as PackConfiguration>::seed(&seeding, &configuration, &context)
                    .expect("seeded"),
            );
        }
        if recipe.with_economy {
            for (holder, balance) in &recipe.wallets {
                let authored: AuthoredEconomy =
                    serde_saphyr::from_str(&format!("{{ wallet: {balance} }}")).expect("a section");
                facts.extend(
                    <EconomySystem as AuthoredSection>::seed(
                        &seeding,
                        keys[&key(holder)],
                        &authored,
                    )
                    .expect("seeded"),
                );
            }
        }
        if recipe.with_home {
            for (person, home) in HOMES {
                let authored: AuthoredHome =
                    serde_saphyr::from_str(&format!("{{ place: {home} }}")).expect("a section");
                facts.extend(
                    <HomeSystem as AuthoredSection>::seed(&seeding, keys[&key(person)], &authored)
                        .expect("seeded"),
                );
            }
        }
    }
    (world, keys, facts)
}

/// Every provider a run consults; a provider of a pack the world lacks is dropped by perception.
pub fn providers() -> [&'static dyn PerceptionProvider; 4] {
    [
        &PresenceSystem,
        &MovementSystem,
        &HomeSystem,
        &MessagesSystem,
    ]
}

/// Where the world lives.
pub enum Backing {
    Memory(World),
    Saved(PersistentWorld),
}

pub struct Town {
    pub recipe: Recipe,
    pub backing: Backing,
    pub keys: BTreeMap<EntityKey, EntityId>,
    /// Every fact so far, genesis first.
    pub log: Vec<EventEnvelope>,
    /// Every observation frame taken so far, as JSON text: the F1 body scan reads these.
    pub frames: Vec<String>,
    next: u64,
}

/// A save directory of a test's own, removed when the test ends (DEP-29).
pub struct Scratch(pub mineworld_test_support::Scratch);

impl Scratch {
    pub fn new(name: &str) -> Self {
        Self(mineworld_test_support::scratch!(empty name))
    }

    pub fn open(&self) -> Box<dyn PersistenceBackend> {
        Box::new(SqliteBackend::open(&self.0, Durability::ProcessCrash).expect("opens"))
    }
}

const INSTANCE: u128 = 0x5eed_0000_0000_0000_0000_0000_0000_0798;

impl Town {
    /// The town from `recipe`, begun in memory at instant 0, or genesis's refusal.
    pub fn try_begin(recipe: &Recipe) -> Result<Self, KernelError> {
        let (mut world, keys, facts) = assemble(recipe);
        let genesis = world.genesis(t(0), facts)?;
        Ok(Self {
            recipe: recipe.clone(),
            backing: Backing::Memory(world),
            keys,
            log: genesis,
            frames: Vec::new(),
            next: 1,
        })
    }

    pub fn begin(recipe: &Recipe) -> Self {
        Self::try_begin(recipe).expect("genesis")
    }

    /// The town from `recipe`, created into a real save in `scratch` at instant 0.
    pub fn saved(recipe: &Recipe, scratch: &Scratch) -> Self {
        let (world, keys, facts) = assemble(recipe);
        let backend = SqliteBackend::create(&scratch.0, Durability::ProcessCrash).expect("creates");
        let (persisted, genesis) = PersistentWorld::create(
            Box::new(backend),
            world,
            Creation {
                instance: INSTANCE,
                pack: "messages-test".to_owned(),
                at: t(0),
                facts,
            },
        )
        .expect("a save is created");
        Self {
            recipe: recipe.clone(),
            backing: Backing::Saved(persisted),
            keys,
            log: genesis,
            frames: Vec::new(),
            next: 1,
        }
    }

    /// Stops the saved world and resumes a freshly composed one from the file.
    pub fn restart(&mut self, scratch: &Scratch) {
        let Backing::Saved(_) = &self.backing else {
            panic!("only a saved town restarts");
        };
        self.backing = Backing::Memory(World::new());
        let (resumed, _) =
            PersistentWorld::resume(scratch.open(), compose(&self.recipe)).expect("resumes");
        self.backing = Backing::Saved(resumed);
    }

    pub fn world(&self) -> &World {
        match &self.backing {
            Backing::Memory(world) => world,
            Backing::Saved(saved) => saved.world(),
        }
    }

    pub fn world_mut(&mut self) -> &mut World {
        match &mut self.backing {
            Backing::Memory(world) => world,
            Backing::Saved(_) => panic!("a saved world is changed only through its journal"),
        }
    }

    pub fn id(&self, name: &str) -> EntityId {
        self.keys[&key(name)]
    }

    pub fn person(&self, name: &str) -> PersonId {
        PersonId::new(self.id(name), EntityType::Person).expect("a person")
    }

    pub fn place(&self, name: &str) -> PlaceId {
        PlaceId::new(self.id(name), EntityType::Place).expect("a place")
    }

    pub fn organization(&self, name: &str) -> OrganizationId {
        OrganizationId::new(self.id(name), EntityType::Organization).expect("an organization")
    }

    /// Dispatches `action` by `actor` at second `at`; the answer and its facts.
    pub fn act<A: Action + Serialize>(
        &mut self,
        actor: &str,
        action: &A,
        at: i64,
    ) -> (ActionResult, Vec<EventEnvelope>) {
        self.act_on(actor, None, action, at)
    }

    /// `actor` says `words` to `target` at second `at` (conversation's `talk`), once everything due by then has
    /// run: an earlier line's end is scheduled work (`ARC-393`).
    pub fn talk(&mut self, actor: &str, target: &str, words: &str, at: i64) {
        self.advance(at);
        let talk = Talk::new(Utterance::new(words).expect("an utterance"));
        let (result, _) = self.act_on(actor, Some(target), &talk, at);
        accepted(&result, "talk");
    }

    /// Dispatches `action` by `actor`, aimed at `target` if any, at second `at`.
    pub fn act_on<A: Action + Serialize>(
        &mut self,
        actor: &str,
        target: Option<&str>,
        action: &A,
        at: i64,
    ) -> (ActionResult, Vec<EventEnvelope>) {
        let record = ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes"));
        let mut intent =
            ActionIntent::new(ActionId::from_raw(self.next), self.id(actor), record, t(at));
        if let Some(target) = target {
            intent = intent.with_target(self.id(target));
        }
        self.next += 1;
        let (result, facts) = match &mut self.backing {
            Backing::Memory(world) => {
                let done = world.dispatch(&intent, t(at)).expect("dispatches");
                (done.result().clone(), done.events().to_vec())
            }
            Backing::Saved(saved) => {
                let done = saved.dispatch(&intent, t(at)).expect("dispatches");
                (done.result().clone(), done.events().to_vec())
            }
        };
        self.log.extend(facts.iter().cloned());
        (result, facts)
    }

    /// `actor` posts a letter to `to` saying `words` at second `at`.
    pub fn send(
        &mut self,
        actor: &str,
        to: &[&str],
        words: &str,
        at: i64,
    ) -> (ActionResult, Vec<EventEnvelope>) {
        let to = to.iter().map(|name| self.person(name)).collect();
        self.act(actor, &SendMessage::letter(to, text(words)), at)
    }

    pub fn read(
        &mut self,
        actor: &str,
        id: MessageId,
        at: i64,
    ) -> (ActionResult, Vec<EventEnvelope>) {
        self.act(actor, &ReadMessage::new(id), at)
    }

    /// `actor` walks into `place` (through the street's passages) at second `at`.
    pub fn walk(&mut self, actor: &str, place: &str, at: i64) {
        let to = Location::in_place(self.place(place));
        let (result, _) = self.act(actor, &Move::new(to), at);
        assert!(
            matches!(result, ActionResult::Accepted { .. }),
            "{actor} → {place}: {result:?}"
        );
    }

    /// The world advanced to second `at`, keeping any fact stated on the way.
    pub fn advance(&mut self, at: i64) -> Vec<EventEnvelope> {
        let facts = match &mut self.backing {
            Backing::Memory(world) => world.advance_to(t(at)).expect("advances").events().to_vec(),
            Backing::Saved(saved) => saved.advance_to(t(at)).expect("advances").events().to_vec(),
        };
        self.log.extend(facts.iter().cloned());
        facts
    }

    /// `observer`'s observation at second `at` (after advancing), kept for the body scan.
    pub fn observe(&mut self, observer: &str, at: i64) -> Observation<Value> {
        self.advance(at);
        let observation =
            mineworld_presence::observe(self.world(), self.id(observer), t(at), &providers());
        self.frames
            .push(serde_json::to_string(&observation).expect("encodes"));
        observation
    }

    /// Every component and relation, and the processes, as bytes.
    pub fn state(&self) -> Vec<u8> {
        let snapshot = self.world().snapshot().expect("a snapshot");
        serde_json::to_vec(&(
            &snapshot.components,
            &snapshot.relations,
            &snapshot.time.processes,
        ))
        .expect("encodes")
    }

    /// The facts of the log `name` perceived, by presence's audience rule (`ARC-43`).
    pub fn perceived(&self, name: &str) -> Vec<EventEnvelope> {
        mineworld_presence::audience::perceived_by(self.log.iter().cloned(), self.id(name), None)
            .collect()
    }

    /// A component of `entity`, read off the world.
    pub fn component<C: mineworld_contracts::Component + Clone + 'static>(
        &self,
        entity: EntityId,
    ) -> Option<C> {
        self.world().read().component::<C>(entity).cloned()
    }
}

/// The record of component type `kind` about `subject` in `observation`, decoded.
pub fn record<T: DeserializeOwned>(
    observation: &Observation<Value>,
    subject: EntityId,
    kind: &str,
) -> Option<T> {
    observation
        .entities()
        .iter()
        .filter(|entity| entity.id() == subject)
        .flat_map(|entity| entity.components())
        .find(|component| component.component_type().as_str() == kind)
        .map(|component| serde_json::from_value(component.payload().clone()).expect("decodes"))
}

/// Every record of component type `kind` in `observation`, about anybody.
pub fn records_of(observation: &Observation<Value>, kind: &str) -> usize {
    observation
        .entities()
        .iter()
        .flat_map(|entity| entity.components())
        .filter(|component| component.component_type().as_str() == kind)
        .count()
}

/// The facts of type `E` among `facts`, decoded.
pub fn of<E: Event + DeserializeOwned>(facts: &[EventEnvelope]) -> Vec<E> {
    facts
        .iter()
        .filter(|fact| *fact.event_type() == E::EVENT_TYPE)
        .map(|fact| {
            serde_json::from_slice(fact.payload().payload_for::<E>().expect("its type"))
                .expect("decodes")
        })
        .collect()
}

/// The event types of `facts`, in order.
pub fn kinds(facts: &[EventEnvelope]) -> Vec<&str> {
    facts
        .iter()
        .map(|fact| fact.event_type().as_str())
        .collect()
}

/// Asserts acceptance, naming what was asked.
pub fn accepted(result: &ActionResult, what: &str) {
    assert!(
        matches!(result, ActionResult::Accepted { .. }),
        "{what}: {result:?}"
    );
}
