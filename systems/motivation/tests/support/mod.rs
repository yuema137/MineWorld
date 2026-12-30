//! The pair world for the motivation pack's tests (`pr-mt1-traits-social.md` §1.2), composed from the real
//! packs — presence, conversation, group-activity, attributes, motivation and, where a test asks, governance
//! and needs — begun by genesis in a real SQLite save and driven by real requests.
//!
//! ```text
//! cafe   ivy  (traits-mbti.ei −0.800)   0 mm
//!        ed   (traits-mbti.ei +0.800)   900 mm
//!        bo   (no trait)                9 m: out of earshot, a bystander
//! genesis 07:00 on day 0; the binding of the pair world (`PAIR`): ei shortens the alone half-life and
//! lengthens the contact half-life, ±1 doubling at the poles
//! ```
//!
//! Nothing here is read from the pack under test: every number is a literal of this layout.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use mineworld_attributes::AttributesSystem;
use mineworld_attributes_model::declaration::AttributesFile;
use mineworld_attributes_model::facts::COMPOSED_SCHEMA;
use mineworld_attributes_model::{
    AttributeValue, AttributesComposed, Catalogue, DataFile, QualifiedId, ScaledInt, TraitsStated,
};
use mineworld_authoring::{DataDirectory, DataOrigin, DataSource};
use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, Component, EntityId, EntityKey,
    EntityType, EventEnvelope, LocalPosition, Location, Millimetres, PersonId, PlaceId, Visibility,
    WorldTime,
};
use mineworld_conversation::{ConversationSystem, Talk, Utterance};
use mineworld_governance::{GovernanceConfiguration, GovernanceConfigured, GovernanceSystem};
use mineworld_group_activity::GroupActivitySystem;
use mineworld_kernel::{Emission, World};
use mineworld_motivation::{Motivation, MotivationSystem};
use mineworld_needs::{NeedsAssigned, NeedsSystem};
use mineworld_persistence::{
    Creation, Durability, PersistenceBackend, PersistentWorld, SqliteBackend,
};
use mineworld_presence::{PerceptionProvider, PresenceSystem, arrival};
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use serde::Deserialize;
use serde_json::Value;

const INSTANCE: u128 = 0x5eed_0000_0000_0000_0000_0000_0077_0001;

/// When the pair world begins: 07:00 on day 0.
pub const GENESIS: WorldTime = WorldTime::from_seconds(7 * 3_600);

/// An hour.
pub const HOUR: i64 = 3_600;

/// World seconds after genesis.
pub const fn t(seconds: i64) -> WorldTime {
    WorldTime::from_seconds(GENESIS.seconds() + seconds)
}

/// The pair world's binding: `traits-mbti.ei` at ±1 halves or doubles each half-life.
pub const PAIR: &str = r#"{ "parameters": [ { "traits": [
    { "parameter": "alone_half_life", "attribute": "traits-mbti.ei", "quantity": { "exponent_per_unit": -1000 } },
    { "parameter": "contact_half_life", "attribute": "traits-mbti.ei", "quantity": { "exponent_per_unit": 1000 } }
] } ] }"#;

/// One test world's composition.
#[derive(Clone)]
pub struct Setup {
    /// `configure/motivation.yaml` as JSON; `None` leaves motivation out of the world entirely.
    pub section: Option<String>,
    /// Each person's stored traits: (person, attribute, value).
    pub traits: Vec<(&'static str, &'static str, AttributeValue)>,
    /// `configure/governance.yaml` as JSON, installing governance.
    pub governance: Option<String>,
    /// `needs`, installed with this section (JSON) and these people's starting hunger (the
    /// `needs-assigned` form, JSON) and tiredness.
    pub needs: Option<NeedsSetup>,
}

/// The needs a test world gives its people.
#[derive(Clone)]
pub struct NeedsSetup {
    /// `configure/needs.yaml` as JSON.
    pub section: String,
    /// (person, starting hunger as `needs-assigned` writes it, starting tiredness).
    pub people: Vec<(&'static str, String, u16)>,
}

impl Setup {
    /// The pair world: Ivy −0.8, Ed +0.8, Bo with no trait, the `PAIR` binding.
    pub fn pair() -> Self {
        Self {
            section: Some(PAIR.to_owned()),
            traits: vec![
                ("ivy", "traits-mbti.ei", score(-800)),
                ("ed", "traits-mbti.ei", score(800)),
            ],
            governance: None,
            needs: None,
        }
    }
}

/// A score at scale 3.
pub fn score(thousandths: i64) -> AttributeValue {
    AttributeValue::Quantity(ScaledInt::new(thousandths, 3))
}

/// A third trait set, neither MBTI nor `core`: one narrow facet as a level, as an installable trait pack declares it.
const FACETS: &str = r#"format: 1
attributes:
  gregariousness:
    group: psychology
    facets: [decision, speech]
    prompt_rank: 500
    kind: { level: [very-low, low, average, high, very-high] }
    visibility: learnable
    mutability: fixed
    label: "Gregariousness"
    phrase: "scores {value} on Gregariousness"
    since: 1.0.0
"#;

/// The catalogue the tests' traits are declared in: traits-mbti's axes, person-attributes' psychology
/// (`core.extraversion`) and a facet pack of the tests' own (`trait-facets.gregariousness`), so that these tests need
/// no optional trait pack.
fn catalogue() -> Catalogue {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../entities");
    let files = [
        ("traits-mbti", "traits-mbti/attributes/mbti.yaml"),
        (
            "person-attributes",
            "person-attributes/attributes/psychology.yaml",
        ),
    ];
    let facets: AttributesFile = serde_saphyr::from_str(FACETS).expect("decodes");
    // T-8's fixture proposer, a System Pack that may propose changes to Ed's score.
    let proposer: AttributesFile =
        serde_saphyr::from_str("format: 1\nuses: { proposes: [traits-mbti.ei] }\n")
            .expect("decodes");
    let mut data: Vec<(DataOrigin, DataFile)> = vec![
        (
            DataOrigin {
                pack: "mt1-proposer".to_owned(),
                source: DataSource::SystemPack,
                directory: DataDirectory::from_static("attributes"),
                path: PathBuf::from("attributes/uses.yaml"),
            },
            DataFile::Attributes(proposer),
        ),
        (
            DataOrigin {
                pack: "trait-facets".to_owned(),
                source: DataSource::EntityPack,
                directory: DataDirectory::from_static("attributes"),
                path: PathBuf::from("attributes/facets.yaml"),
            },
            DataFile::Attributes(facets),
        ),
    ];
    data.extend(files.iter().map(|(pack, path)| {
        let text = std::fs::read_to_string(format!("{root}/{path}")).expect("readable");
        let file: AttributesFile = serde_saphyr::from_str(&text).expect("decodes");
        (
            DataOrigin {
                pack: (*pack).to_owned(),
                source: DataSource::EntityPack,
                directory: DataDirectory::from_static("attributes"),
                path: PathBuf::from(path),
            },
            DataFile::Attributes(file),
        )
    }));
    Catalogue::build(&data).expect("builds")
}

fn compose(setup: &Setup) -> World {
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence");
    world.install(ConversationSystem).expect("conversation");
    world.install(GroupActivitySystem).expect("group activity");
    world
        .install(AttributesSystem::default())
        .expect("attributes");
    if setup.governance.is_some() {
        world.install(GovernanceSystem).expect("governance");
    }
    if setup.needs.is_some() {
        world.install(NeedsSystem).expect("needs");
    }
    if setup.section.is_some() {
        world.install(MotivationSystem).expect("motivation");
    }
    world
}

/// needs' configured fact, built as the loader builds it.
fn needs_fact(json: &str) -> Emission {
    let section: Section<NeedsSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(json)).expect("decodes");
    let resolved = interactions::resolve(&section, &serde_json::from_str("[]").expect("classes"))
        .expect("resolves");
    Emission::new::<SectionConfigured<NeedsSystem>>(
        <NeedsSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    )
}

/// The section's configured fact, built as the loader builds it.
pub fn section_fact(json: &str) -> Emission {
    let section: Section<MotivationSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(json)).expect("decodes");
    let resolved = interactions::resolve(&section, &serde_json::from_str("[]").expect("classes"))
        .expect("resolves");
    Emission::new::<SectionConfigured<MotivationSystem>>(
        <MotivationSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    )
}

/// The section's refusal at load, worded: while it is decoded, or when it is resolved.
pub fn section_refusal(json: &str) -> String {
    let section: Section<MotivationSystem> =
        match Section::deserialize(&mut serde_json::Deserializer::from_str(json)) {
            Ok(section) => section,
            Err(refused) => return refused.to_string(),
        };
    format!(
        "{:?}",
        interactions::resolve(&section, &serde_json::from_str("[]").expect("classes"))
            .expect_err("refused")
    )
}

/// The scratch directory a test's save lives in.
pub struct Scratch(pub mineworld_test_support::Scratch);

impl Scratch {
    /// A fresh one.
    pub fn new(name: impl AsRef<str>) -> Self {
        let name = name.as_ref();
        Self(mineworld_test_support::scratch!(empty name))
    }
}

fn open(scratch: &Scratch) -> Box<dyn PersistenceBackend> {
    Box::new(SqliteBackend::open(&scratch.0, Durability::ProcessCrash).expect("opens"))
}

/// The café world.
pub struct Cafe {
    pub world: PersistentWorld,
    pub people: BTreeMap<&'static str, EntityId>,
    pub cafe: PlaceId,
    pub setup: Setup,
    pub next: u64,
    /// Every fact recorded since genesis, in order (the log T-4 compares).
    pub log: Vec<EventEnvelope>,
}

impl Cafe {
    /// Begun at 07:00 with `setup`.
    pub fn begin(scratch: &Scratch, setup: Setup) -> Self {
        Self::begin_with(scratch, setup, |_| {})
    }

    /// Begun at 07:00 with `setup` and whatever `extra` installs.
    pub fn begin_with(scratch: &Scratch, setup: Setup, extra: impl FnOnce(&mut World)) -> Self {
        Self::begin_ordered(scratch, setup, extra, false)
    }

    /// Begun at 07:00 with `setup`, its section configured before anybody arrives, so that everybody's balance
    /// begins at the section's `start` and not at the default's.
    pub fn begin_configured(scratch: &Scratch, setup: Setup) -> Self {
        Self::begin_ordered(scratch, setup, |_| {}, true)
    }

    fn begin_ordered(
        scratch: &Scratch,
        setup: Setup,
        extra: impl FnOnce(&mut World),
        section_first: bool,
    ) -> Self {
        let mut world = compose(&setup);
        extra(&mut world);
        let cafe = world
            .create_entity(EntityKey::new("cafe").expect("a key"), EntityType::Place)
            .expect("created");
        let cafe = PlaceId::new(cafe, EntityType::Place).expect("a place");
        let mut people = BTreeMap::new();
        let mut facts = Vec::new();
        let section = setup.section.as_deref().map(section_fact);
        if section_first {
            facts.extend(section.clone());
        }
        let composed = AttributesComposed {
            newcomers: None,
            schema: COMPOSED_SCHEMA,
            catalogue: catalogue().projection(),
            population: None,
            composition: None,
        };
        facts.push(Emission::new::<AttributesComposed>(
            serde_json::to_vec(&composed).expect("encodes"),
            Visibility::SystemInternal,
        ));
        if let Some(needs) = &setup.needs {
            facts.push(needs_fact(&needs.section));
        }
        if let Some(governance) = &setup.governance {
            let configuration: GovernanceConfiguration =
                serde_json::from_str(governance).expect("decodes");
            facts.push(Emission::new::<GovernanceConfigured>(
                serde_json::to_vec(&GovernanceConfigured::of(&configuration)).expect("encodes"),
                Visibility::SystemInternal,
            ));
        }
        for (key, x) in [("ivy", 0), ("ed", 900), ("bo", 9_000)] {
            let id = world
                .create_entity(EntityKey::new(key).expect("a key"), EntityType::Person)
                .expect("created");
            people.insert(key, id);
            let mut values: Vec<(QualifiedId, AttributeValue)> = setup
                .traits
                .iter()
                .filter(|(person, _, _)| *person == key)
                .map(|(_, attribute, value)| {
                    (QualifiedId::new(attribute).expect("an id"), value.clone())
                })
                .collect();
            values.sort_by(|a, b| a.0.cmp(&b.0));
            if !values.is_empty() {
                facts.push(Emission::new::<TraitsStated>(
                    serde_json::to_vec(&TraitsStated {
                        person: person(id),
                        values,
                    })
                    .expect("encodes"),
                    Visibility::SystemInternal,
                ));
            }
            let here = Location::in_place(cafe).with_local(LocalPosition::on_ground(
                Millimetres::new(x),
                Millimetres::ZERO,
            ));
            facts.push(arrival(&world.read(), person(id), here).expect("admitted"));
            let assigned = setup
                .needs
                .as_ref()
                .and_then(|needs| needs.people.iter().find(|(who, _, _)| *who == key).cloned());
            if let Some((_, hunger, tiredness)) = assigned {
                facts.push(needs_assigned(id, &hunger, tiredness));
            }
        }
        // A needs entry naming anybody else is a Person who never arrives anywhere: needs, and no `motives`
        // component (F-MT2-2). Created after Bo, so no other id moves.
        let unplaced: Vec<(&'static str, String, u16)> = setup
            .needs
            .iter()
            .flat_map(|needs| needs.people.iter().cloned())
            .filter(|(who, _, _)| !["ivy", "ed", "bo"].contains(who))
            .collect();
        for (key, hunger, tiredness) in unplaced {
            let id = world
                .create_entity(EntityKey::new(key).expect("a key"), EntityType::Person)
                .expect("created");
            people.insert(key, id);
            facts.push(needs_assigned(id, &hunger, tiredness));
        }
        if !section_first {
            facts.extend(section);
        }
        let backend = SqliteBackend::create(&scratch.0, Durability::ProcessCrash).expect("creates");
        let (world, recorded) = PersistentWorld::create(
            Box::new(backend),
            world,
            Creation {
                instance: INSTANCE,
                pack: "motivation-pair-test".to_owned(),
                at: GENESIS,
                facts,
            },
        )
        .expect("a save is created");
        // A snapshot at every revision, so a resume reads the stored `motives` components rather than
        // re-executing the journal (M-7: a component field that is not persisted must show).
        let world = world.snapshot_every(1);
        Self {
            world,
            people,
            cafe,
            setup,
            next: 1,
            log: recorded,
        }
    }

    /// The person called `key`.
    pub fn id(&self, key: &str) -> EntityId {
        self.people[key]
    }

    /// Advances to `at`, logging what fell due.
    pub fn advance(&mut self, at: WorldTime) {
        let due = self.world.advance_to(at).expect("advances");
        self.log.extend(due.events().iter().cloned());
    }

    /// Advances to `at`, then `actor` requests `action` (of `target`).
    pub fn request<A: Action + serde::Serialize>(
        &mut self,
        actor: &str,
        target: Option<&str>,
        action: &A,
        at: WorldTime,
    ) -> ActionResult {
        self.advance(at);
        let record = ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes"));
        let mut intent =
            ActionIntent::new(ActionId::from_raw(self.next), self.id(actor), record, at);
        if let Some(target) = target {
            intent = intent.with_target(self.id(target));
        }
        self.next += 1;
        let dispatched = self.world.dispatch(&intent, at).expect("dispatches");
        self.log.extend(dispatched.events().iter().cloned());
        dispatched.result().clone()
    }

    /// `speaker` says a line to `listener` at `at`.
    pub fn talk(&mut self, speaker: &str, listener: &str, at: WorldTime) {
        let talk = Talk::new(Utterance::new("hello").expect("words"));
        let result = self.request(speaker, Some(listener), &talk, at);
        assert!(
            matches!(result, ActionResult::Accepted { .. }),
            "{result:?}"
        );
    }

    /// The providers an observation asks.
    pub fn providers(&self) -> Vec<&'static dyn PerceptionProvider> {
        let mut providers: Vec<&'static dyn PerceptionProvider> =
            vec![&PresenceSystem, &ConversationSystem];
        if self.setup.needs.is_some() {
            providers.push(&NeedsSystem);
        }
        if self.setup.section.is_some() {
            providers.push(&MotivationSystem);
        }
        providers
    }

    /// The full observation `observer` gets now, serialised.
    pub fn observation(&self, observer: &str) -> Value {
        let world = self.world.world();
        let at = world.read().at();
        let observation =
            mineworld_presence::observe(world, self.id(observer), at, &self.providers());
        serde_json::to_value(&observation).expect("serialises")
    }

    /// The `motives` record `observer` is told about `subject`, now.
    pub fn motives(&self, observer: &str, subject: &str) -> Option<Value> {
        self.record(observer, subject, Motivation::COMPONENT_TYPE.as_str())
    }

    /// The record of `component` `observer` is told about `subject`, now.
    pub fn record(&self, observer: &str, subject: &str, component: &str) -> Option<Value> {
        let world = self.world.world();
        let at = world.read().at();
        let observation =
            mineworld_presence::observe(world, self.id(observer), at, &self.providers());
        let entity = observation.entity(self.id(subject))?;
        entity
            .components()
            .iter()
            .find(|record| record.component_type().as_str() == component)
            .map(|record| record.payload().clone())
    }

    /// `subject`'s own urge `id`'s intensity now.
    pub fn intensity(&self, subject: &str, id: &str) -> u64 {
        urge(&self.motives(subject, subject).expect("a record"), id)["intensity"]
            .as_u64()
            .expect("an intensity")
    }

    /// `subject`'s own urge `id`'s word now.
    pub fn word(&self, subject: &str, id: &str) -> String {
        urge(&self.motives(subject, subject).expect("a record"), id)["word"]
            .as_str()
            .expect("a word")
            .to_owned()
    }

    /// The published band-change instant for `subject`, now.
    pub fn next_change(&self, subject: &str) -> Option<WorldTime> {
        let world = self.world.world();
        let read = world.read();
        mineworld_motivation::next_band_change(&read, self.id(subject), read.at())
    }

    /// Drops the save and resumes it into a freshly composed world.
    pub fn restarted(self, scratch: &Scratch) -> Self {
        let Self {
            people,
            cafe,
            setup,
            next,
            log,
            world,
        } = self;
        drop(world);
        let (world, _) = PersistentWorld::resume(open(scratch), compose(&setup)).expect("resumes");
        let world = world.snapshot_every(1);
        Self {
            world,
            people,
            cafe,
            setup,
            next,
            log,
        }
    }
}

/// One urge's entry in a `motives` record.
pub fn urge<'a>(record: &'a Value, id: &str) -> &'a Value {
    record["motives"]
        .as_array()
        .expect("motives")
        .iter()
        .find(|entry| entry["id"] == id)
        .unwrap_or_else(|| panic!("no {id} in {record}"))
}

pub fn person(entity: EntityId) -> PersonId {
    PersonId::new(entity, EntityType::Person).expect("a person")
}

/// `needs-assigned` for `id`: `hunger` as the fact writes it (JSON), and a starting tiredness.
fn needs_assigned(id: EntityId, hunger: &str, tiredness: u16) -> Emission {
    let payload = format!(
        r#"{{ "person": {}, "hunger": {hunger}, "tiredness": {tiredness} }}"#,
        serde_json::to_string(&person(id)).expect("encodes")
    );
    let value: Value = serde_json::from_str(&payload).expect("a payload");
    Emission::new::<NeedsAssigned>(
        serde_json::to_vec(&value).expect("encodes"),
        Visibility::Entities([id].into_iter().collect()),
    )
    .about(vec![id])
    .with_participants(vec![id])
}
