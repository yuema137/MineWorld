//! Looking something up: the act, what it needs, how long it takes, and how it ends (`ARC-410`).
//!
//! ```text
//! look-up {collection, heading}   judged against the actor's Place; states `look-up-began`
//! look-up-began                   what will be read is taken from the shelf now, and starts `looking-up`
//! the Process's end               `looked-up`, then one `entry-read` for each entry, all to the reader alone
//! another Place, or asleep        `look-up-ended`, and nothing read
//! ```

use mineworld_contracts::{
    Action, ActionTypeId, Component, ComponentSchemaVersion, ComponentTypeId, EntityId, EntityType,
    LifecycleState, PersonId, PlaceId, ProcessId, ProcessTypeId, Rejection, RejectionCode,
    SimDuration, SystemId, WorldTime,
};
use mineworld_kernel::{
    Emission, KernelError, Process, ProcessKind, ProcessStart, SystemIdentity, WorldRead, WorldView,
};
use mineworld_presence::Presence;
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::event::{EntryRead, LookUpBegan, LookUpEnded, LookedUp, WhyEnded};
use crate::ids::{CollectionId, HeadingId};
use crate::shelf::{Collection, Heading, Register};
use crate::system::ArchiveSystem;
use crate::wording;

const MINUTE: i64 = 60;

/// The world keeps no collection of that id.
pub const UNKNOWN_COLLECTION: RejectionCode = RejectionCode::from_static("unknown-collection");
/// The collection has no heading of that id.
pub const UNKNOWN_HEADING: RejectionCode = RejectionCode::from_static("unknown-heading");

/// `look-up`: read what stands under one heading of a collection, where the collection is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LookUp {
    pub(crate) collection: CollectionId,
    pub(crate) heading: HeadingId,
}

impl LookUp {
    /// To look up `heading` in `collection`.
    pub const fn new(collection: CollectionId, heading: HeadingId) -> Self {
        Self {
            collection,
            heading,
        }
    }
}

impl Action for LookUp {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("look-up");
    const OWNER: SystemId = ArchiveSystem::ID;
}

/// `looking-up`, on a Person who is looking something up: in which collection, and the Process that ends it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookingUp {
    pub(crate) collection: CollectionId,
    process: ProcessId,
}

impl Component for LookingUp {
    const COMPONENT_TYPE: ComponentTypeId = ComponentTypeId::from_static("looking-up");
    const OWNER: SystemId = ArchiveSystem::ID;
    const SCHEMA_VERSION: ComponentSchemaVersion = ComponentSchemaVersion::new(1);
}

/// The kind of process a look-up is.
#[derive(Debug)]
pub struct LookUpProcess;

impl ProcessKind for LookUpProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("looking-up");
    type Owner = ArchiveSystem;
}

/// What the reader has in their hands from the first second on. A version filed later is not among it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Papers {
    place: PlaceId,
    summary: LookedUp,
    entries: Vec<EntryRead>,
}

/// Whether `entity` is a living Person.
pub(crate) fn living_person(world: &WorldRead<'_>, entity: EntityId) -> bool {
    world.entity(entity).is_some_and(|record| {
        record.entity_type() == EntityType::Person
            && record.lifecycle() != LifecycleState::Destroyed
    })
}

/// Where `entity` is.
pub(crate) fn located(world: &WorldRead<'_>, entity: EntityId) -> Option<PlaceId> {
    let presence = world.component::<Presence>(entity)?;
    Some(presence.location().place())
}

/// Whether `actor` may look that up now, and where: a living Person; a collection and a heading the world keeps;
/// at one of the Places it is kept at; and not in the middle of another look-up.
pub(crate) fn judged(
    world: &WorldRead<'_>,
    actor: EntityId,
    act: &LookUp,
) -> Result<PlaceId, Rejection> {
    if !living_person(world, actor) {
        return Err(Rejection::NoSupportedInteraction);
    }
    let unknown = |code, what: String| Rejection::System {
        code,
        detail: Some(what),
    };
    let register = Register::read(world).map(|(_, register)| register);
    let collection = register
        .as_ref()
        .and_then(|register| register.collection(&act.collection))
        .ok_or_else(|| unknown(UNKNOWN_COLLECTION, format!("'{}'", act.collection)))?;
    if collection.heading(&act.heading).is_none() {
        let what = format!("'{}' in '{}'", act.heading, act.collection);
        return Err(unknown(UNKNOWN_HEADING, what));
    }
    let here = located(world, actor).ok_or(Rejection::PreconditionFailed)?;
    if !collection.kept_at.contains(&here) {
        return Err(Rejection::TooFarAway);
    }
    if world.component::<LookingUp>(actor).is_some() {
        return Err(Rejection::Busy);
    }
    Ok(here)
}

/// The fact an admitted `look-up` states.
pub(crate) fn begun(world: &WorldRead<'_>, actor: EntityId, act: &LookUp) -> Option<Emission> {
    let here = judged(world, actor, act).ok()?;
    let reader = PersonId::new(actor, EntityType::Person).ok()?;
    let began = LookUpBegan {
        reader,
        place: here,
        collection: act.collection.clone(),
        heading: act.heading.clone(),
    };
    Some(began.emission())
}

/// Takes what will be read from the shelf, and starts the Process that ends when it is read.
pub(crate) fn start(
    world: &mut WorldView<'_, ArchiveSystem>,
    began: LookUpBegan,
) -> Result<(), KernelError> {
    let read = world.read();
    let Some((_, register)) = Register::read(&read) else {
        return Ok(());
    };
    let Some(collection) = register.collection(&began.collection) else {
        return Ok(());
    };
    let most = usize::try_from(collection.results).unwrap_or(usize::MAX);
    let (matched, entries) = register.shown(&read, &began.collection, &began.heading, most);
    let entries: Vec<EntryRead> = entries
        .into_iter()
        .map(|entry| EntryRead::of(&began, entry))
        .collect();
    let seconds = seconds_to_read(collection, &entries);
    let papers = Papers {
        place: began.place,
        summary: LookedUp {
            reader: began.reader,
            collection: began.collection.clone(),
            heading: began.heading,
            matched,
            shown: u32::try_from(entries.len()).unwrap_or(u32::MAX),
        },
        entries,
    };
    let end = later(read.at(), seconds);
    let reader = began.reader.entity_id();
    let process = world.start_process(
        ProcessStart::<LookUpProcess>::new(codec::encode(&papers))
            .with_participants(vec![reader])
            .at_place(began.place)
            .ending_at(end)
            .uninterruptible(),
    )?;
    world.insert(
        reader,
        LookingUp {
            collection: began.collection,
            process,
        },
    )
}

fn later(now: WorldTime, seconds: i64) -> WorldTime {
    WorldTime::from_seconds(
        now.seconds()
            .saturating_add(SimDuration::from_seconds(seconds).seconds()),
    )
}

/// The time to find the papers and to read the lines that will be shown: rounded up, at least a second.
fn seconds_to_read(collection: &Collection, entries: &[EntryRead]) -> i64 {
    let words: usize = entries
        .iter()
        .map(|entry| wording::line(entry).0.split_whitespace().count())
        .sum();
    let words = i64::try_from(words).unwrap_or(i64::MAX);
    let speed = i64::from(collection.reading_words_per_minute);
    let reading = words.saturating_mul(MINUTE).saturating_add(speed - 1) / speed;
    (i64::from(collection.search_minutes) * MINUTE + reading).max(1)
}

/// The end: everything is read, at one instant.
pub(crate) fn finish(
    world: &mut WorldView<'_, ArchiveSystem>,
    process: &Process,
) -> Result<Vec<Emission>, KernelError> {
    let papers = papers(process)?;
    world.end_process::<LookUpProcess>(process.id())?;
    let reader = papers.summary.reader.entity_id();
    world.remove::<LookingUp>(reader)?;
    if !living_person(&world.read(), reader) {
        return Ok(Vec::new());
    }
    let mut facts = vec![papers.summary.emission(papers.place)];
    facts.extend(
        papers
            .entries
            .iter()
            .map(|entry| entry.emission(papers.place)),
    );
    Ok(facts)
}

fn papers(process: &Process) -> Result<Papers, KernelError> {
    let state = process.state_for::<LookUpProcess>()?;
    Ok(serde_json::from_slice(state).expect("this pack wrote its look-up"))
}

/// `person` can read no further: nothing was read. `stays_at` is where they are now, when that is what counts:
/// whoever is still at the Place reads on.
pub(crate) fn broken_off(
    world: &mut WorldView<'_, ArchiveSystem>,
    person: EntityId,
    why: WhyEnded,
    stays_at: Option<PlaceId>,
) -> Result<Vec<Emission>, KernelError> {
    let read = world.read();
    let Some(looking) = read.component::<LookingUp>(person).cloned() else {
        return Ok(Vec::new());
    };
    let Some(process) = read.process(looking.process) else {
        return Ok(Vec::new());
    };
    let papers = papers(process)?;
    if stays_at == Some(papers.place) {
        return Ok(Vec::new());
    }
    world.end_process::<LookUpProcess>(looking.process)?;
    world.remove::<LookingUp>(person)?;
    let ended = LookUpEnded {
        reader: papers.summary.reader,
        collection: papers.summary.collection,
        heading: papers.summary.heading,
        reason: why,
    };
    Ok(vec![ended.emission(papers.place)])
}

impl Collection {
    pub(crate) fn heading(&self, id: &HeadingId) -> Option<&Heading> {
        self.headings.iter().find(|heading| heading.id == *id)
    }
}
