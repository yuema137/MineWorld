//! The installable system: what it hears, who learns from a fact, and what it discloses.

use mineworld_contracts::{
    ComponentRecord, EntityId, EntityType, EventEnvelope, EventTypeId, LifecycleState, PersonId,
    Rejection, RejectionCode, SystemId, Visibility, Wording,
};
use mineworld_kernel::{
    Declarations, Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion,
    WorldRead, WorldView,
};
use mineworld_presence::PerceptionProvider;
use mineworld_presence::audience::{Whereabouts, admits};
use mineworld_presence::lesson::{
    Lesson, LessonProvider, Referent, SlotDeclaration, declared_slot, registered_lessons,
    require_lessons,
};
use mineworld_sdk::SystemPack;
use mineworld_sdk::interactions as section;
use serde::Serialize;
use serde_json::Value;

use crate::codec;
use crate::component::{Recollection, Row};
use crate::event::RecollectionDropped;
use crate::interactions::{is_lasting, parameters};

/// The most lessons one fact may teach one person.
pub const LESSONS_MAX: usize = 64;
/// The most bytes a lesson's value may have, encoded.
pub const VALUE_MAX_BYTES: usize = 64;
/// The most bytes either part of a [`Referent::Named`] may have.
pub const NAMED_MAX_BYTES: usize = 64;

/// A provider taught a slot it does not declare.
pub const SLOT_UNDECLARED: RejectionCode =
    RejectionCode::from_static("recollection-slot-undeclared");
/// A provider taught more than [`LESSONS_MAX`] lessons, or one place twice.
pub const LESSONS_REFUSED: RejectionCode =
    RejectionCode::from_static("recollection-lessons-refused");
/// A lesson's value or reference is over its bound, or its value holds a fraction.
pub const LESSON_UNBOUNDED: RejectionCode =
    RejectionCode::from_static("recollection-lesson-unbounded");

/// What each Person perceived, and when.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RecollectionSystem;

impl SystemIdentity for RecollectionSystem {
    const ID: SystemId = SystemId::from_static("recollection");
}

/// Nothing biographical: a memory of an event is not another event in a life. Its section is
/// `configure/recollection.yaml`.
impl SystemPack for RecollectionSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    mineworld_sdk::interactions!();
}

/// Every kind of fact some registered provider teaches from.
fn taught_kinds() -> Vec<EventTypeId> {
    registered_lessons()
        .iter()
        .flat_map(|provider| provider.taught_by())
        .collect()
}

impl System for RecollectionSystem {
    const VERSION: SystemVersion = SystemVersion::new(1);

    /// Depends on presence, whose record of where people are decides who perceived a fact. Hears what
    /// the build's providers teach from (`ARC-62`, K-1): a pack added later that teaches a new kind
    /// changes this declaration, so an older save of a world with this pack is refused by name.
    fn declaration(&self) -> SystemDeclaration {
        section::declare::<Self>(
            SystemDeclaration::of::<Self>()
                .depending_on([mineworld_presence::PresenceSystem::ID])
                .owning::<Recollection>()
                .emitting_internal::<RecollectionDropped>()
                .subscribing_to_kinds(taught_kinds()),
        )
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        require_lessons(&Self::ID);
        section::install::<Self>(tables)?;
        tables.component::<Recollection>()
    }

    /// For every Person who perceived the fact: what is over leaves, what the fact taught comes in, and
    /// what no longer fits is dropped, in that order. Nobody who did not perceive it is touched.
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        if section::reduce(world, event)? {
            return Ok(Vec::new());
        }
        let teachers: Vec<&dyn LessonProvider> = registered_lessons()
            .iter()
            .map(AsRef::as_ref)
            .filter(|provider: &&dyn LessonProvider| {
                provider.taught_by().contains(event.event_type())
            })
            .collect();
        if teachers.is_empty() {
            return Ok(Vec::new());
        }
        let mut emissions = Vec::new();
        for learner in perceivers(&world.read(), event) {
            let read = world.read();
            let lessons = lessons(&read, &teachers, event, learner.entity_id())?;
            let Some((state, dropped)) = remember(&read, event, learner.entity_id(), lessons)
            else {
                continue;
            };
            world.insert(learner.entity_id(), state)?;
            emissions.extend(dropped.iter().map(|row| forgotten(learner, row)));
        }
        Ok(emissions)
    }
}

/// The living Persons who perceived `fact`, by id: presence's one audience rule, asked while the fact is
/// being reduced. No taught fact moves anybody, so where people are now is where they were when it
/// happened (price-survey's `witnesses` rests on the same).
fn perceivers(world: &WorldRead<'_>, fact: &EventEnvelope) -> Vec<PersonId> {
    if matches!(fact.visibility(), Visibility::SystemInternal) {
        return Vec::new();
    }
    let whereabouts = Whereabouts::from_world(world);
    let mut found: Vec<PersonId> = world
        .entities()
        .filter(|entity| {
            entity.entity_type() == EntityType::Person
                && entity.lifecycle() != LifecycleState::Destroyed
                && admits(&whereabouts, fact, entity.id())
        })
        .filter_map(|entity| PersonId::new(entity.id(), EntityType::Person).ok())
        .collect();
    found.sort_by_key(|person| person.entity_id());
    found
}

/// What `fact` teaches `learner`, checked. A provider is another pack's code: one that breaks its bounds
/// is refused by name, and the fact with it, rather than writing what it likes into people's memory.
fn lessons(
    world: &WorldRead<'_>,
    teachers: &[&dyn LessonProvider],
    fact: &EventEnvelope,
    learner: EntityId,
) -> Result<Vec<Lesson>, KernelError> {
    let public = matches!(fact.visibility(), Visibility::Public);
    let mut kept: Vec<Lesson> = Vec::new();
    for teacher in teachers {
        let owner = teacher.lessons_of();
        let taught = teacher.teaches(world, fact, learner);
        if taught.is_empty() {
            continue;
        }
        if taught.len() > LESSONS_MAX {
            return Err(refused(
                fact,
                LESSONS_REFUSED,
                format!(
                    "'{owner}' taught {} lessons from one fact; {LESSONS_MAX} is the most",
                    taught.len()
                ),
            ));
        }
        let declared: Vec<SlotDeclaration> = teacher.slots();
        for lesson in taught {
            let Some(slot) = declared.iter().find(|slot| *slot.slot() == lesson.slot) else {
                return Err(refused(
                    fact,
                    SLOT_UNDECLARED,
                    format!(
                        "'{owner}' taught '{}', a slot it does not declare",
                        lesson.slot
                    ),
                ));
            };
            if let Some(broken) = unbounded(&lesson) {
                return Err(refused(
                    fact,
                    LESSON_UNBOUNDED,
                    format!("'{owner}' taught '{}' with {broken}", lesson.slot),
                ));
            }
            if public && !slot.learns_from_public() {
                continue;
            }
            if kept.iter().any(|other| {
                (&other.subject, &other.slot, &other.key)
                    == (&lesson.subject, &lesson.slot, &lesson.key)
            }) {
                return Err(refused(
                    fact,
                    LESSONS_REFUSED,
                    format!("'{owner}' taught '{}' of one subject twice", lesson.slot),
                ));
            }
            kept.push(lesson);
        }
    }
    if !kept.is_empty() {
        let off = parameters(world, learner).slots_off;
        kept.retain(|lesson| !off.0.contains(&lesson.slot));
    }
    Ok(kept)
}

/// What is wrong with a lesson's size or form, worded; [`None`] when nothing is.
fn unbounded(lesson: &Lesson) -> Option<String> {
    let size = codec::encode(lesson.value.encoded()).len();
    if size > VALUE_MAX_BYTES {
        return Some(format!(
            "a value of {size} bytes; {VALUE_MAX_BYTES} is the most"
        ));
    }
    if fractional(lesson.value.encoded()) {
        return Some("a value with a fraction; amounts are integers".to_owned());
    }
    let named = core::iter::once(&lesson.subject)
        .chain(lesson.key.as_ref())
        .any(|referent| match referent {
            Referent::Named { kind, id } => [kind, id]
                .into_iter()
                .any(|part| part.is_empty() || part.len() > NAMED_MAX_BYTES),
            Referent::Myself | Referent::Entity(_) => false,
        });
    named.then(|| format!("a name that is empty or over {NAMED_MAX_BYTES} bytes"))
}

fn fractional(value: &Value) -> bool {
    match value {
        Value::Number(number) => number.is_f64(),
        Value::Array(items) => items.iter().any(fractional),
        Value::Object(fields) => fields.values().any(fractional),
        Value::Null | Value::Bool(_) | Value::String(_) => false,
    }
}

/// `learner`'s rows after `fact`, and the rows that had to go for room; [`None`] when nothing changed.
fn remember(
    world: &WorldRead<'_>,
    fact: &EventEnvelope,
    learner: EntityId,
    lessons: Vec<Lesson>,
) -> Option<(Recollection, Vec<Row>)> {
    let held = world.component::<Recollection>(learner);
    if lessons.is_empty() && !held.is_some_and(|state| state.is_due(fact.at())) {
        return None;
    }
    let mut state = held
        .cloned()
        .unwrap_or_else(|| Recollection::beginning(fact.at()));
    let settings = parameters(world, learner);
    // First what is over leaves: a thing met again after its time is learned as new.
    state.clear(fact.at(), |row| settings.held(row));
    for lesson in lessons {
        state.learn(lesson, fact.id(), fact.at());
    }
    let dropped = state.bound(usize::from(settings.rows_max), is_lasting);
    Some((state, dropped))
}

/// `recollection-dropped`, to nobody.
fn forgotten(person: PersonId, row: &Row) -> Emission {
    Emission::new::<RecollectionDropped>(
        codec::encode(&RecollectionDropped::new(person, row)),
        Visibility::SystemInternal,
    )
}

fn refused(fact: &EventEnvelope, code: RejectionCode, detail: String) -> KernelError {
    KernelError::FactRefusedByOwner {
        system: RecollectionSystem::ID,
        event_type: fact.event_type().clone(),
        reason: Rejection::System {
            code,
            detail: Some(detail),
        },
    }
}

/// What `person` holds now, by subject, slot and key: for tools and tests, never for another System.
pub fn rows_of<'a>(world: &WorldRead<'a>, person: EntityId) -> &'a [Row] {
    world
        .component::<Recollection>(person)
        .map_or(&[], Recollection::rows)
}

/// `row` in its owner's words, as `holder` would say it (`ARC-396`).
pub fn worded(world: &WorldRead<'_>, holder: EntityId, row: &Row) -> Option<Wording> {
    registered_lessons()
        .iter()
        .find(|provider| provider.lessons_of().as_str() == row.slot().namespace())?
        .words_lesson(world, holder, &row.lesson())
}

/// A row as its holder is shown it: the row, what its owner says of its slot, and its owner's words.
#[derive(Serialize)]
struct Shown<'a> {
    #[serde(flatten)]
    row: &'a Row,
    lasting: bool,
    newest_only: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    wording: Option<Wording>,
}

#[derive(Serialize)]
struct Disclosed<'a> {
    rows: Vec<Shown<'a>>,
}

impl PerceptionProvider for RecollectionSystem {
    /// A person's rows, **to that person and nobody else** (`INV-13`), each with its owner's wording.
    /// Read off the state as it stands: the instant of the read changes nothing (E-4). Nothing before
    /// the first row.
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        if subject != observer {
            return Vec::new();
        }
        let rows = rows_of(world, observer);
        if rows.is_empty() {
            return Vec::new();
        }
        let shown = Disclosed {
            rows: rows
                .iter()
                .map(|row| {
                    let slot = declared_slot(row.slot());
                    Shown {
                        row,
                        lasting: slot.as_ref().is_some_and(SlotDeclaration::is_lasting),
                        newest_only: slot
                            .as_ref()
                            .is_some_and(SlotDeclaration::shows_newest_only),
                        wording: worded(world, observer, row),
                    }
                })
                .collect(),
        };
        vec![ComponentRecord::new::<Recollection>(
            observer,
            codec::to_value(&shown),
        )]
    }
}
