//! What a pack may and may not teach, with a provider that breaks every rule (T-2, T-6, T-7).
//!
//! `Teller` states a `told` fact whose payload says what it teaches, to whoever the test says. It is this
//! process's whole catalog of lessons, so it stands in a test file of its own (`ARC-62`: one build, one
//! catalog).

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionTypeId, EntityId, EntityKey, EntityType,
    Event, EventEnvelope, EventSchemaVersion, EventTypeId, Location, PersonId, PlaceId, Rejection,
    RejectionCode, SystemId, Visibility, Wording, WorldTime,
};
use mineworld_kernel::{
    Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, World,
    WorldRead, WorldView,
};
use mineworld_presence::lesson::{
    Lesson, LessonProvider, LessonSource, LessonValue, Referent, SlotDeclaration, SlotId,
    register_lessons,
};
use mineworld_presence::{PerceptionProvider, PresenceSystem, arrival};
use mineworld_recollection::{
    LESSON_UNBOUNDED, LESSONS_REFUSED, RecollectionDropped, RecollectionSystem, Row,
    SLOT_UNDECLARED, rows_of,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const DAY: i64 = 86_400;
const SEEN: SlotId = SlotId::from_static("teller.seen");
const KEPT: SlotId = SlotId::from_static("teller.kept");
const DECREED: SlotId = SlotId::from_static("teller.decreed");
const UNDECLARED: SlotId = SlotId::from_static("teller.undeclared");

struct Teller;

impl SystemIdentity for Teller {
    const ID: SystemId = SystemId::from_static("teller");
}

/// What a `told` fact teaches everybody it reaches.
#[derive(Clone, Serialize, Deserialize)]
struct Told {
    slot: SlotId,
    /// One lesson each, about a thing of this name.
    about: Vec<String>,
    value: Value,
    audience: Audience,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
enum Audience {
    Room,
    Everybody,
    Nobody,
}

impl Event for Told {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("told");
    const OWNER: SystemId = Teller::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

#[derive(Clone, Serialize, Deserialize)]
struct Tell(Told);

impl Action for Tell {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("tell");
    const OWNER: SystemId = Teller::ID;
}

impl System for Teller {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .providing::<Tell>()
            .emitting::<Told>()
    }

    fn validate(&self, _: &WorldRead<'_>, _: &ActionIntent) -> Result<(), Rejection> {
        Ok(())
    }

    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let bytes = intent.payload().payload_for::<Tell>().expect("a tell");
        let Tell(told) = serde_json::from_slice(bytes).expect("decodes");
        let read = world.read();
        let room = mineworld_presence::audience::Whereabouts::from_world(&read)
            .place_of(intent.actor())
            .expect("the teller is somewhere");
        let visibility = match told.audience {
            Audience::Room => Visibility::Place(room),
            Audience::Everybody => Visibility::Public,
            Audience::Nobody => Visibility::SystemInternal,
        };
        Ok(vec![Emission::new::<Told>(
            serde_json::to_vec(&told).expect("encodes"),
            visibility,
        )])
    }
}

impl LessonProvider for Teller {
    fn lessons_of(&self) -> SystemId {
        Self::ID
    }

    fn slots(&self) -> Vec<SlotDeclaration> {
        vec![
            SlotDeclaration::ordinary(SEEN),
            SlotDeclaration::ordinary(KEPT).lasting(),
            SlotDeclaration::ordinary(DECREED).from_public_facts(),
        ]
    }

    fn taught_by(&self) -> Vec<EventTypeId> {
        vec![Told::EVENT_TYPE]
    }

    fn teaches(&self, _: &WorldRead<'_>, fact: &EventEnvelope, _: EntityId) -> Vec<Lesson> {
        let bytes = fact.payload().payload_for::<Told>().expect("a told");
        let told: Told = serde_json::from_slice(bytes).expect("decodes");
        told.about
            .iter()
            .map(|id| Lesson {
                subject: Referent::named("thing", id),
                slot: told.slot.clone(),
                key: None,
                value: LessonValue::of(&told.value),
                source: LessonSource::Witnessed,
            })
            .collect()
    }

    fn words_lesson(&self, _: &WorldRead<'_>, _: EntityId, _: &Lesson) -> Option<Wording> {
        None
    }
}

/// Ann (who tells) and Ben in the hall, Carl in the yard.
struct Hall {
    world: World,
    ann: EntityId,
    ben: EntityId,
    carl: EntityId,
    next: u64,
}

fn hall() -> Hall {
    register_lessons(vec![Box::new(Teller)]);
    let mut world = World::new();
    world.install(PresenceSystem).expect("installs");
    world.install(Teller).expect("installs");
    world.install(RecollectionSystem).expect("installs");
    let mut create = |name: &str, kind: EntityType| {
        world
            .create_entity(EntityKey::new(name).expect("a key"), kind)
            .expect("created")
    };
    let (hall, yard) = (
        create("hall", EntityType::Place),
        create("yard", EntityType::Place),
    );
    let people = ["ann", "ben", "carl"].map(|name| create(name, EntityType::Person));
    let arrivals = people
        .iter()
        .zip([hall, hall, yard])
        .map(|(person, place)| {
            arrival(
                &world.read(),
                PersonId::new(*person, EntityType::Person).expect("a person"),
                Location::in_place(PlaceId::new(place, EntityType::Place).expect("a place")),
            )
            .expect("admitted")
        })
        .collect();
    world.genesis(WorldTime::EPOCH, arrivals).expect("begins");
    let [ann, ben, carl] = people;
    Hall {
        world,
        ann,
        ben,
        carl,
        next: 1,
    }
}

impl Hall {
    fn tells(&mut self, told: Told, at: i64) -> Result<Vec<EventEnvelope>, KernelError> {
        let at = WorldTime::from_seconds(at);
        let _ = self.world.advance_to(at)?;
        let intent = ActionIntent::new(
            ActionId::from_raw(self.next),
            self.ann,
            ActionRecord::new::<Tell>(serde_json::to_vec(&Tell(told)).expect("encodes")),
            at,
        );
        self.next += 1;
        Ok(self.world.dispatch(&intent, at)?.events().to_vec())
    }

    fn rows(&self, person: EntityId) -> Vec<Row> {
        rows_of(&self.world.read(), person).to_vec()
    }
}

fn told(slot: &SlotId, about: &[&str], value: Value, audience: Audience) -> Told {
    Told {
        slot: slot.clone(),
        about: about.iter().map(|id| (*id).to_owned()).collect(),
        value,
        audience,
    }
}

/// T-2: a row exists only for whoever perceived the fact. Mutant: the audience rule is skipped.
#[test]
fn a_secret_reaches_only_who_perceived_it() {
    let mut hall = hall();
    let secret = json!("the safe is under the stairs");
    hall.tells(told(&SEEN, &["safe"], secret.clone(), Audience::Room), 60)
        .expect("told");
    for present in [hall.ann, hall.ben] {
        assert_eq!(hall.rows(present)[0].value(), &LessonValue::of(&secret));
    }
    assert!(hall.rows(hall.carl).is_empty(), "he was in the yard");
    let read = hall.world.read();
    assert!(
        RecollectionSystem
            .discloses(&read, hall.carl, hall.ben)
            .is_empty()
    );

    hall.tells(told(&SEEN, &["ghost"], json!(1), Audience::Nobody), 120)
        .expect("told");
    assert_eq!(hall.rows(hall.ann).len(), 1, "nobody perceived it");
}

/// D3: a `Public` fact teaches only the slots that say so.
#[test]
fn what_everybody_hears_teaches_only_slots_that_ask_for_it() {
    let mut hall = hall();
    hall.tells(told(&SEEN, &["price"], json!(1), Audience::Everybody), 60)
        .expect("told");
    assert!(hall.rows(hall.ann).is_empty());
    hall.tells(
        told(&DECREED, &["rule"], json!(true), Audience::Everybody),
        61,
    )
    .expect("told");
    for person in [hall.ann, hall.ben, hall.carl] {
        assert_eq!(hall.rows(person).len(), 1);
    }
}

/// T-6: two hundred things seen never push out what is lasting; each that goes is stated, to nobody.
#[test]
fn what_no_longer_fits_goes_and_is_stated_to_nobody() {
    let mut hall = hall();
    hall.tells(told(&KEPT, &["vote"], json!("yes"), Audience::Room), 60)
        .expect("told");
    let mut dropped = Vec::new();
    for thing in 0..200 {
        let id = format!("thing-{thing:03}");
        let facts = hall
            .tells(
                told(&SEEN, &[&id], json!(thing), Audience::Room),
                120 + thing,
            )
            .expect("told");
        dropped.extend(
            facts
                .into_iter()
                .filter(|fact| *fact.event_type() == RecollectionDropped::EVENT_TYPE),
        );
    }
    let rows = hall.rows(hall.ben);
    assert_eq!(rows.len(), 128);
    assert!(rows.iter().any(|row| *row.slot() == KEPT));
    assert_eq!(dropped.len(), 2 * 73, "Ann's and Ben's, 201 rows for 128");
    for fact in &dropped {
        assert_eq!(*fact.visibility(), Visibility::SystemInternal);
    }
    let first: RecollectionDropped = serde_json::from_slice(
        dropped[0]
            .payload()
            .payload_for::<RecollectionDropped>()
            .expect("its type"),
    )
    .expect("decodes");
    assert_eq!(first.subject(), &Referent::named("thing", "thing-000"));
    assert_eq!(*first.slot(), SEEN);
}

/// T-7: each broken bound refuses the fact by name, and nothing is kept.
#[test]
fn a_provider_that_breaks_its_bounds_is_refused_by_name() {
    let many: Vec<String> = (0..10_000).map(|n| n.to_string()).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let long = "x".repeat(65);
    let cases: [(Told, RejectionCode, &str); 7] = [
        (
            told(&UNDECLARED, &["a"], json!(1), Audience::Room),
            SLOT_UNDECLARED,
            "teller.undeclared",
        ),
        (
            told(&SEEN, &["a"], json!("x".repeat(4_096)), Audience::Room),
            LESSON_UNBOUNDED,
            "4098 bytes",
        ),
        (
            told(&SEEN, &["a"], json!({ "price": 2.67 }), Audience::Room),
            LESSON_UNBOUNDED,
            "fraction",
        ),
        (
            told(&SEEN, &[&long], json!(1), Audience::Room),
            LESSON_UNBOUNDED,
            "a name",
        ),
        (
            told(&SEEN, &[""], json!(1), Audience::Room),
            LESSON_UNBOUNDED,
            "a name",
        ),
        (
            told(&SEEN, &many, json!(1), Audience::Room),
            LESSONS_REFUSED,
            "10000 lessons",
        ),
        (
            told(&SEEN, &["a", "a"], json!(1), Audience::Room),
            LESSONS_REFUSED,
            "twice",
        ),
    ];
    for (told, code, says) in cases {
        let mut hall = hall();
        let refusal = hall.tells(told, 60).expect_err("refused");
        let KernelError::FactRefusedByOwner {
            system,
            event_type,
            reason:
                Rejection::System {
                    code: given,
                    detail: Some(detail),
                },
        } = refusal
        else {
            panic!("refused otherwise: {refusal:?}");
        };
        assert_eq!(
            (system, event_type, given),
            (RecollectionSystem::ID, Told::EVENT_TYPE, code)
        );
        assert!(
            detail.contains("'teller'") && detail.contains(says),
            "{detail}"
        );
        assert!(hall.rows(hall.ann).is_empty());
    }
}

/// A value of exactly the most bytes is kept.
#[test]
fn the_bound_itself_is_allowed() {
    let mut hall = hall();
    let most = json!("x".repeat(62));
    hall.tells(told(&SEEN, &["a"], most, Audience::Room), DAY)
        .expect("64 bytes with its quotes");
    assert_eq!(hall.rows(hall.ann).len(), 1);
}
