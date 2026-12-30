//! An island with a harbour office whose pack files whatever a test says, and may break every rule.
//!
//! ```text
//! office    states `logged` to whoever the test says; `sealed`, internal; `stamped`, internal and for the
//!           record; and files what each payload holds. Its filer also lists `ferried`
//! ferry     another pack: states `ferried`, for everybody, with a filing in the same form; carries people over
//! places    pier, loft (named, to sleep in), cave (no name)      keeper (named) and mate are on the pier
//! ```
//!
//! A test process has one catalog of filers (`ARC-62`), so the files that use this one do not use the real
//! owners'. The filer counts how often it is asked, by subject.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::sync::Mutex;

use mineworld_archive::{ArchiveSystem, CollectionId, Entry, HeadingId, LookUp, on_record};
use mineworld_archive_filing::{
    Filer, Filing, FilingKey, Statement, TitlePart, Topic, register_filers,
};
use mineworld_authoring::{AuthoredConfiguration, ConfigurationContext, Seeding};
use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, ActionTypeId, EntityId, EntityKey,
    EntityType, Event, EventEnvelope, EventSchemaVersion, EventTypeId, LocalPosition, Location,
    Millimetres, Observation, PersonId, PlaceId, Rejection, SystemId, Tag, Tags, Visibility,
    WorldTime,
};
use mineworld_kernel::{
    Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, World,
    WorldRead, WorldView,
};
use mineworld_naming::{Forms, Name, Named, NamingSystem, PlaceNamed};
use mineworld_presence::{Arrived, PerceptionProvider, PresenceSystem, arrival, observe};
use mineworld_sdk::SystemPack;
use mineworld_sleep::{Sleep, SleepSystem};
use serde::{Deserialize, Serialize};

pub const TIDES: Topic = Topic::from_static("office.tides");
pub const WRECKS: Topic = Topic::from_static("office.wrecks");
/// Declared by its pack, and listed by no heading of any world here.
pub const LAMPS: Topic = Topic::from_static("office.lamps");
pub const UNDECLARED: Topic = Topic::from_static("office.smuggling");

/// How often the filer was asked about each subject, in this process.
static ASKED: Mutex<BTreeMap<String, u32>> = Mutex::new(BTreeMap::new());

pub fn asked(subject: &str) -> u32 {
    ASKED
        .lock()
        .expect("unpoisoned")
        .get(subject)
        .copied()
        .unwrap_or(0)
}

macro_rules! stated {
    ($Event:ident, $id:literal, $Owner:ty) => {
        #[derive(Clone, Serialize, Deserialize)]
        pub struct $Event(pub Vec<Filing>);

        impl Event for $Event {
            const EVENT_TYPE: EventTypeId = EventTypeId::from_static($id);
            const OWNER: SystemId = <$Owner>::ID;
            const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
        }
    };
}

stated!(Logged, "logged", Office);
stated!(Sealed, "sealed", Office);
stated!(Stamped, "stamped", Office);
stated!(Ferried, "ferried", Ferry);

/// Which fact an act states, and to whom.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum By {
    Everybody,
    Room,
    Named,
    Taking,
    Sealed,
    ForTheRecord,
    Ferry,
}

#[derive(Serialize, Deserialize)]
struct Log(By, Vec<Filing>);

impl Action for Log {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("log");
    const OWNER: SystemId = Office::ID;
}

/// Carries the actor to a Place, or to another spot of the one they are in.
#[derive(Serialize, Deserialize)]
struct Carry(Location);

impl Action for Carry {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("carry");
    const OWNER: SystemId = Ferry::ID;
}

#[derive(Serialize, Deserialize)]
struct Land(Vec<Filing>);

impl Action for Land {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("land");
    const OWNER: SystemId = Ferry::ID;
}

pub struct Office;

impl SystemIdentity for Office {
    const ID: SystemId = SystemId::from_static("office");
}

fn stated<E: Event + Serialize>(fact: &E, visibility: Visibility) -> Emission {
    Emission::new::<E>(serde_json::to_vec(fact).expect("encodes"), visibility)
}

fn payload<A: Action + for<'de> Deserialize<'de>>(intent: &ActionIntent) -> A {
    let bytes = intent.payload().payload_for::<A>().expect("its type");
    serde_json::from_slice(bytes).expect("decodes")
}

impl System for Office {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .providing::<Log>()
            .emitting::<Logged>()
            .emitting_internal::<Sealed>()
            .emitting_internal::<Stamped>()
    }

    fn validate(&self, _: &WorldRead<'_>, _: &ActionIntent) -> Result<(), Rejection> {
        Ok(())
    }

    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let Log(by, filings) = payload::<Log>(intent);
        let read = world.read();
        let who = intent.actor();
        let room = mineworld_presence::audience::Whereabouts::from_world(&read)
            .place_of(who)
            .expect("the keeper is somewhere");
        let logged = |visibility| stated(&Logged(filings.clone()), visibility);
        Ok(vec![match by {
            By::Everybody => logged(Visibility::Public),
            By::Room => logged(Visibility::Place(room)),
            By::Named => logged(Visibility::Entities([who].into())),
            By::Taking => logged(Visibility::Participants).with_participants(vec![who]),
            By::Sealed => stated(&Sealed(filings.clone()), Visibility::SystemInternal),
            By::ForTheRecord => stated(&Stamped(filings.clone()), Visibility::SystemInternal),
            By::Ferry => unreachable!("the ferry states its own"),
        }])
    }
}

pub struct Ferry;

impl SystemIdentity for Ferry {
    const ID: SystemId = SystemId::from_static("ferry");
}

impl System for Ferry {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([PresenceSystem::ID])
            .providing::<Land>()
            .providing::<Carry>()
            .emitting::<Ferried>()
            .emitting::<Arrived>()
    }

    fn validate(&self, _: &WorldRead<'_>, _: &ActionIntent) -> Result<(), Rejection> {
        Ok(())
    }

    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        if *intent.action_type() == Carry::ACTION_TYPE {
            let Carry(to) = payload(intent);
            let who = PersonId::new(intent.actor(), EntityType::Person)?;
            return Ok(vec![arrival(&world.read(), who, to).expect("admitted")]);
        }
        let Land(filings) = payload(intent);
        Ok(vec![stated(&Ferried(filings), Visibility::Public)])
    }
}

impl Filer for Office {
    fn system(&self) -> SystemId {
        Self::ID
    }

    fn topics(&self) -> Vec<Topic> {
        vec![TIDES, WRECKS, LAMPS]
    }

    fn kinds(&self) -> Vec<EventTypeId> {
        vec![
            Logged::EVENT_TYPE,
            Sealed::EVENT_TYPE,
            Stamped::EVENT_TYPE,
            Ferried::EVENT_TYPE,
        ]
    }

    fn for_the_record(&self) -> Vec<EventTypeId> {
        vec![Stamped::EVENT_TYPE]
    }

    fn file(&self, fact: &EventEnvelope, _: &WorldRead<'_>) -> Vec<Filing> {
        let record = fact.payload();
        let bytes = record
            .payload_for::<Logged>()
            .or_else(|_| record.payload_for::<Sealed>())
            .or_else(|_| record.payload_for::<Stamped>())
            .or_else(|_| record.payload_for::<Ferried>())
            .expect("one of the four");
        let filings: Vec<Filing> = serde_json::from_slice(bytes).expect("decodes");
        for filing in &filings {
            let subject = filing.key.to_string();
            *ASKED
                .lock()
                .expect("unpoisoned")
                .entry(subject)
                .or_default() += 1;
        }
        filings
    }
}

/// Registers this file's one filer. Every test of a process says the same list.
pub fn filers() {
    register_filers(vec![Box::new(Office)]);
}

/// Two collections, one of them kept at two Places, with no default left as it is.
pub const LOGBOOKS: &str = r#"{ "collections": {
    "sea-log": { "title": "Sea log", "kept_at": ["pier", "loft"], "search_minutes": 1,
        "reading_words_per_minute": 100, "results": 2, "keep_versions": 2,
        "headings": {
            "waters": { "title": "Tides and shoals", "files": ["office.tides"] },
            "losses": { "title": "Lost ships", "files": ["office.wrecks"] } } },
    "salvage": { "title": "Salvage book", "kept_at": ["cave"], "keep_entries": 3,
        "headings": { "all": { "title": "Everything", "files": ["office.wrecks", "office.tides"] } } } } }"#;

pub fn configuration(section: &str) -> Result<std::sync::Arc<dyn AuthoredConfiguration>, String> {
    filers();
    ArchiveSystem::decode_configuration(&mut serde_json::Deserializer::from_str(section))
        .map_err(|error| error.to_string())
}

pub struct Island {
    pub world: World,
    pub pier: EntityId,
    pub loft: EntityId,
    pub cave: EntityId,
    pub keeper: EntityId,
    pub mate: EntityId,
    next: u64,
}

fn installed() -> World {
    filers();
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence");
    world.install(NamingSystem).expect("naming");
    world.install(Office).expect("office");
    world.install(Ferry).expect("ferry");
    world.install(SleepSystem).expect("sleep");
    world.install(ArchiveSystem).expect("archive");
    world
}

/// The island begun with [`LOGBOOKS`], or without a configuration.
pub fn island(configured: bool) -> Island {
    island_at(if configured { Some(LOGBOOKS) } else { None }, &[], true)
}

/// The island begun with `section`, stated before or after `stamped`, filings stated for the record at
/// genesis; the names always come last.
pub fn island_at(section: Option<&str>, stamped: &[Filing], archive_first: bool) -> Island {
    crowded(section, stamped, archive_first, 0)
}

/// [`island_at`], with `visitors` more people on the pier.
pub fn crowded(
    section: Option<&str>,
    stamped: &[Filing],
    archive_first: bool,
    visitors: usize,
) -> Island {
    let mut world = installed();
    let mut create = |key: &str, kind, tag: &str| {
        let (key, tags) = (
            EntityKey::new(key).expect("a key"),
            Tags::new([Tag::new(tag).expect("a tag")]),
        );
        world
            .create_authored_entity(key, kind, tags, None)
            .expect("created")
    };
    let pier = create("pier", EntityType::Place, "residential");
    let loft = create("loft", EntityType::Place, "residential");
    let cave = create("cave", EntityType::Place, "dark");
    let keeper = create("keeper", EntityType::Person, "islander");
    let mate = create("mate", EntityType::Person, "islander");
    let visitors: Vec<EntityId> = (0..visitors)
        .map(|n| create(&format!("visitor-{n}"), EntityType::Person, "visitor"))
        .collect();
    let place = |entity| PlaceId::new(entity, EntityType::Place).expect("a place");
    let person = |entity| PersonId::new(entity, EntityType::Person).expect("a person");
    let name = |text: &str| Name::new(text).expect("a name");

    let mut facts = Vec::new();
    if let Some(section) = section {
        let held = configuration(section).expect("the section decodes");
        let read = world.read();
        let keys: BTreeMap<EntityKey, EntityId> = read
            .entities()
            .map(|entity| (entity.key().clone(), entity.id()))
            .collect();
        let (classes, attached) = (Default::default(), Default::default());
        let context = ConfigurationContext::new(&classes, &attached);
        facts.extend(
            held.seed(&Seeding::new(&read, &keys), &context)
                .expect("seeds"),
        );
    }
    if !stamped.is_empty() {
        facts.push(stated(
            &Stamped(stamped.to_vec()),
            Visibility::SystemInternal,
        ));
    }
    if !archive_first {
        facts.reverse();
    }
    for who in [keeper, mate].into_iter().chain(visitors) {
        let there = Location::in_place(place(pier));
        facts.push(arrival(&world.read(), person(who), there).expect("admitted"));
    }
    facts.push(Named::new(person(keeper), name("Solveig")).emission());
    facts.push(PlaceNamed::new(place(pier), name("North Pier"), Forms::new()).emission());
    facts.push(PlaceNamed::new(place(loft), name("Sail Loft"), Forms::new()).emission());
    world.genesis(WorldTime::EPOCH, facts).expect("begins");
    Island {
        world,
        pier,
        loft,
        cave,
        keeper,
        mate,
        next: 1,
    }
}

impl Island {
    /// The keeper has `filings` stated at `at`: the facts it caused, or what refused it.
    pub fn states(
        &mut self,
        by: By,
        filings: Vec<Filing>,
        at: i64,
    ) -> Result<Vec<EventEnvelope>, KernelError> {
        let record = match by {
            By::Ferry => record(&Land(filings)),
            by => record(&Log(by, filings)),
        };
        let (result, mut facts) = self.does(self.keeper, record, at)?;
        assert!(!matches!(result, ActionResult::Rejected(_)), "{result:?}");
        // What fell due on the way there is no answer to this request.
        facts.retain(|fact| fact.at() == WorldTime::from_seconds(at));
        Ok(facts)
    }

    /// `who` asks for `act` at `at`: the answer, and every fact since the last request.
    pub fn does(
        &mut self,
        who: EntityId,
        act: ActionRecord,
        at: i64,
    ) -> Result<(ActionResult, Vec<EventEnvelope>), KernelError> {
        let mut facts = self.passes(at)?;
        let at = WorldTime::from_seconds(at);
        let intent = ActionIntent::new(ActionId::from_raw(self.next), who, act, at);
        self.next += 1;
        let done = self.world.dispatch(&intent, at)?;
        facts.extend(done.events().iter().cloned());
        Ok((done.result().clone(), facts))
    }

    /// Time runs to `at`: what fell due.
    pub fn passes(&mut self, at: i64) -> Result<Vec<EventEnvelope>, KernelError> {
        let advanced = self.world.advance_to(WorldTime::from_seconds(at))?;
        Ok(advanced.into_events())
    }

    /// `who` looks up `heading` in `collection`.
    pub fn looks_up(
        &mut self,
        who: EntityId,
        (collection, heading): (&str, &str),
        at: i64,
    ) -> (ActionResult, Vec<EventEnvelope>) {
        let act = LookUp::new(
            CollectionId::new(collection).expect("an id"),
            HeadingId::new(heading).expect("an id"),
        );
        self.does(who, record(&act), at).expect("answers")
    }

    /// `who` is carried to `place`, to the spot `x` of it when one is named.
    pub fn carried(
        &mut self,
        who: EntityId,
        place: EntityId,
        x: Option<i32>,
        at: i64,
    ) -> Vec<EventEnvelope> {
        let mut to = Location::in_place(PlaceId::new(place, EntityType::Place).expect("a place"));
        if let Some(x) = x {
            to = to.with_local(LocalPosition::on_ground(
                Millimetres::new(x),
                Millimetres::new(0),
            ));
        }
        self.accepted(who, record(&Carry(to)), at)
    }

    /// `who` lies down to sleep where they are.
    pub fn sleeps(&mut self, who: EntityId, at: i64) -> Vec<EventEnvelope> {
        self.accepted(who, record(&Sleep::new(480)), at)
    }

    fn accepted(&mut self, who: EntityId, act: ActionRecord, at: i64) -> Vec<EventEnvelope> {
        let (result, facts) = self.does(who, act, at).expect("answers");
        assert!(!matches!(result, ActionResult::Rejected(_)), "{result:?}");
        facts
    }

    /// What `observer` perceives now, of this pack and the ones it stands on.
    pub fn observation(&self, observer: EntityId) -> Observation<serde_json::Value> {
        self.observation_by(observer, &[&PresenceSystem, &SleepSystem, &ArchiveSystem])
    }

    /// What `observer` perceives now, as far as `providers` tell.
    pub fn observation_by(
        &self,
        observer: EntityId,
        providers: &[&dyn PerceptionProvider],
    ) -> Observation<serde_json::Value> {
        observe(&self.world, observer, self.world.read().at(), providers)
    }

    /// Everything on record under `collection`/`heading`, newest first.
    pub fn held(&self, collection: &str, heading: &str) -> Vec<Entry> {
        self.newest(collection, heading, usize::MAX)
    }

    /// The `most` entries filed last under `collection`/`heading`, newest first.
    pub fn newest(&self, collection: &str, heading: &str, most: usize) -> Vec<Entry> {
        on_record(
            &self.world.read(),
            &CollectionId::new(collection).expect("an id"),
            &HeadingId::new(heading).expect("an id"),
            most,
        )
        .expect("the heading is kept")
    }

    /// The titles under `collection`/`heading`, newest first.
    pub fn titles(&self, collection: &str, heading: &str) -> Vec<String> {
        let entries = self.held(collection, heading);
        entries
            .iter()
            .map(|entry| entry.current().title.clone())
            .collect()
    }

    /// The same island saved and read back.
    pub fn restarted(self) -> Self {
        let snapshot = self.world.snapshot().expect("a snapshot");
        let mut world = installed();
        world.restore(snapshot).expect("restores");
        Self { world, ..self }
    }
}

pub fn key(text: &str) -> FilingKey {
    FilingKey::new(text).expect("a key")
}

pub fn words(text: &str) -> TitlePart {
    TitlePart::Words(text.to_owned())
}

pub fn statement(title: Vec<TitlePart>, text: &str) -> Statement {
    Statement {
        title,
        text: text.to_owned(),
        values: Vec::new(),
        by: None,
    }
}

/// `text` is on record under `subject`, whose title is `subject` itself.
pub fn on_tides(subject: &str, text: &str) -> Filing {
    Filing::current(TIDES, key(subject), statement(vec![words(subject)], text))
}

pub fn record<A: Action + Serialize>(act: &A) -> ActionRecord {
    ActionRecord::new::<A>(serde_json::to_vec(act).expect("encodes"))
}
