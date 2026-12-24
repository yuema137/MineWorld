//! What a fact teaches somebody who perceived it: the seam a pack declares its **lessons** through
//! (`docs/DECISIONS.md` `ARC-405`; `person-memory.md` §§3.2, 3.3).
//!
//! A pack knows what its own facts mean. Whoever saw bread sold at the mart learned what bread costs
//! there, and only the pack that owns prices can say so. So each owner implements [`LessonProvider`],
//! the installed set lists the implementations on this pack's extension line (`ARC-62`), and the one
//! system that keeps what people remember reads them through [`registered_lessons`]. Neither side
//! names the other, and a new kind of knowledge is a slot in the pack that owns it.
//!
//! ```text
//! slot       <system id>.<slug>    what one lesson is an answer to: economy.price-at
//! lesson     (subject, slot, key) = value, and how the learner came to it
//! ```
//!
//! A provider is asked about a fact and a learner **already known to have perceived it**
//! ([`crate::audience::admits`]), so it cannot teach somebody who was not there. It says what was
//! perceived, never that something is so: "bread cost 2.67" stays true after the price has changed.

use std::borrow::Cow;
use std::sync::OnceLock;

use mineworld_contracts::{EntityId, EventEnvelope, EventTypeId, SystemId, Wording};
use mineworld_kernel::WorldRead;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

/// The longest slot id, in bytes.
const SLOT_MAX: usize = 96;

/// A slot's name, `<system id>.<slug>`: both parts lowercase `a-z`, `0-9` and `-`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SlotId(Cow<'static, str>);

impl SlotId {
    /// A slot known when the program is written; a malformed one does not compile in a `const`.
    ///
    /// # Panics
    ///
    /// When `name` is not of a slot's form.
    pub const fn from_static(name: &'static str) -> Self {
        assert!(
            well_formed(name),
            "a slot is <system>.<slug>, each a-z, 0-9 and -"
        );
        Self(Cow::Borrowed(name))
    }

    /// A slot read at run time.
    ///
    /// # Errors
    ///
    /// The refusal, worded, when `name` is not of a slot's form.
    pub fn new(name: &str) -> Result<Self, String> {
        if well_formed(name) {
            Ok(Self(Cow::Owned(name.to_owned())))
        } else {
            Err(format!(
                "'{name}' is not a slot: <system>.<slug>, each lowercase a-z, 0-9 and '-', at most \
                 {SLOT_MAX} bytes"
            ))
        }
    }

    /// The name's text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The part before the dot: the system that owns the slot.
    pub fn namespace(&self) -> &str {
        self.0
            .split_once('.')
            .map_or("", |(namespace, _)| namespace)
    }
}

const fn well_formed(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > SLOT_MAX {
        return false;
    }
    let mut dot = None;
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'.' {
            if dot.is_some() {
                return false;
            }
            dot = Some(index);
        } else if !(byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-') {
            return false;
        }
        index += 1;
    }
    match dot {
        Some(at) => at > 0 && at + 1 < bytes.len(),
        None => false,
    }
}

impl core::fmt::Display for SlotId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for SlotId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SlotId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Self::new(&name).map_err(serde::de::Error::custom)
    }
}

/// What a slot's owner says about it once, for every row it will ever hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotDeclaration {
    slot: SlotId,
    lasting: bool,
    public: bool,
    newest_only: bool,
}

impl SlotDeclaration {
    /// An ordinary slot: held as long as ordinary things are, taught by facts not everybody hears.
    pub const fn ordinary(slot: SlotId) -> Self {
        Self {
            slot,
            lasting: false,
            public: false,
            newest_only: false,
        }
    }

    /// Held longer than ordinary things, and given up last when there is no room: a vote, a fine.
    #[must_use]
    pub const fn lasting(mut self) -> Self {
        self.lasting = true;
        self
    }

    /// Taught by `Public` facts too. Without it a `Public` fact teaches nothing here: every such fact
    /// would write a row for every person of the world.
    #[must_use]
    pub const fn from_public_facts(mut self) -> Self {
        self.public = true;
        self
    }

    /// In a short list of what a person knows, only the newest row of this slot is worth showing: what
    /// they last ate, not everything they ever ate. The rows themselves are kept like any others.
    #[must_use]
    pub const fn newest_only(mut self) -> Self {
        self.newest_only = true;
        self
    }

    /// The slot.
    pub const fn slot(&self) -> &SlotId {
        &self.slot
    }

    /// Whether it is held longer.
    pub const fn is_lasting(&self) -> bool {
        self.lasting
    }

    /// Whether a short list shows only its newest row.
    pub const fn shows_newest_only(&self) -> bool {
        self.newest_only
    }

    /// Whether `Public` facts teach it.
    pub const fn learns_from_public(&self) -> bool {
        self.public
    }
}

/// What a lesson is about, or what its slot is keyed by: a typed reference, never a sentence.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Referent {
    /// The learner.
    Myself,
    /// A Person, Place, Item kind or Organization.
    Entity(EntityId),
    /// Something its owner numbers or names that is no Entity: ballot `1`, provision `lateness-fines`.
    Named {
        /// What kind of thing, as its owner calls it: `ballot`.
        kind: String,
        /// Which one.
        id: String,
    },
}

impl Referent {
    /// Something that is no Entity.
    pub fn named(kind: impl Into<String>, id: impl Into<String>) -> Self {
        Self::Named {
            kind: kind.into(),
            id: id.into(),
        }
    }

    /// The Entity, when it is one.
    pub const fn entity(&self) -> Option<EntityId> {
        match self {
            Self::Entity(entity) => Some(*entity),
            _ => None,
        }
    }
}

impl core::fmt::Display for Referent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Myself => f.write_str("myself"),
            Self::Entity(entity) => write!(f, "entity {}", entity.raw()),
            Self::Named { kind, id } => write!(f, "{kind} {id}"),
        }
    }
}

/// How the learner came to know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LessonSource {
    /// The learner did it.
    Mine,
    /// It was done to the learner.
    HappenedToMe,
    /// The learner saw or heard it happen to others, or to a thing.
    Witnessed,
    /// The learner read it: a notice, an archive entry.
    Read,
}

/// A lesson's value, encoded by the slot's owner and read back by nobody else.
///
/// The one erased payload of this seam, for [`ComponentRecord`](mineworld_contracts::ComponentRecord)'s
/// reason: whoever stores a value of every pack cannot name every pack's type. Compared as a value,
/// which is how a change is told from a repetition. Integers, strings, booleans, lists and maps; the
/// keeper refuses a fraction and anything over its size bound.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LessonValue(Value);

impl LessonValue {
    /// `value`, encoded.
    ///
    /// # Panics
    ///
    /// When `value` has no JSON form, which is a defect of its type (a map with keys that are not strings).
    pub fn of<T: Serialize>(value: &T) -> Self {
        Self(serde_json::to_value(value).expect("a lesson's value has a JSON form"))
    }

    /// The value as the owner's type, or [`None`] when it is not one.
    pub fn read<T: DeserializeOwned>(&self) -> Option<T> {
        serde_json::from_value(self.0.clone()).ok()
    }

    /// The encoded value.
    pub const fn encoded(&self) -> &Value {
        &self.0
    }
}

/// One thing a fact taught: `subject`'s `slot` (at `key`) was `value`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lesson {
    /// What it is about.
    pub subject: Referent,
    /// Which question about it this answers.
    pub slot: SlotId,
    /// For a slot with one value per something: the shop a price was seen at.
    pub key: Option<Referent>,
    /// The answer.
    pub value: LessonValue,
    /// How the learner came to it.
    pub source: LessonSource,
}

/// A pack's lessons. Implemented by the pack's system type and listed on presence's extension line in
/// `systems/installed` (`ARC-62`).
pub trait LessonProvider: Send + Sync {
    /// The pack: its slots' namespace.
    fn lessons_of(&self) -> SystemId;

    /// The slots it owns, each once.
    fn slots(&self) -> Vec<SlotDeclaration>;

    /// The kinds of fact [`teaches`](Self::teaches) reads. The keeper of what people remember
    /// subscribes to exactly these.
    fn taught_by(&self) -> Vec<EventTypeId>;

    /// What `fact` teaches `learner`, who perceived it. Usually nothing. Pure: reads its arguments,
    /// keeps nothing. No two lessons of one answer share subject, slot and key.
    ///
    /// `world` is the state while the fact is being reduced. A value comes from the fact; `world` only
    /// helps to say what the fact is about.
    fn teaches(
        &self,
        world: &WorldRead<'_>,
        fact: &EventEnvelope,
        learner: EntityId,
    ) -> Vec<Lesson>;

    /// The sentence for `lesson` as `holder` would say it (`ARC-396`): what was perceived, in the past
    /// tense, without its time. [`None`] leaves the row unworded.
    fn words_lesson(
        &self,
        world: &WorldRead<'_>,
        holder: EntityId,
        lesson: &Lesson,
    ) -> Option<Wording>;
}

/// The build's providers, sorted by system, written once per process.
static CATALOG: OnceLock<Vec<Box<dyn LessonProvider>>> = OnceLock::new();

fn slots_of(providers: &[Box<dyn LessonProvider>]) -> Vec<SlotId> {
    let mut slots: Vec<SlotId> = providers
        .iter()
        .flat_map(|provider| provider.slots())
        .map(|declared| declared.slot().clone())
        .collect();
    slots.sort();
    slots
}

fn ids(providers: &[Box<dyn LessonProvider>]) -> Vec<SystemId> {
    providers
        .iter()
        .map(|provider| provider.lessons_of())
        .collect()
}

/// Registers the build's lesson providers: once per process, before any world is read (`ARC-62`). The
/// list is sorted by system; the same providers again do nothing.
///
/// # Panics
///
/// When two providers name one system, a slot is declared twice or outside its owner's namespace, or a
/// different list was registered before. Each is a defect of the build, found before any world runs
/// (`ARC-39` item 5).
pub fn register_lessons(mut providers: Vec<Box<dyn LessonProvider>>) {
    providers.sort_by_key(|provider| provider.lessons_of());
    let offered = ids(&providers);
    if let Some(pair) = offered.windows(2).find(|pair| pair[0] == pair[1]) {
        panic!(
            "register_lessons was given two providers for '{}': a build has one per system \
             (DECISIONS.md ARC-62)",
            pair[0]
        );
    }
    for provider in &providers {
        let owner = provider.lessons_of();
        for declared in provider.slots() {
            assert!(
                declared.slot().namespace() == owner.as_str(),
                "'{owner}' declares the slot '{}', which is not in its own namespace (DECISIONS.md \
                 ARC-405)",
                declared.slot()
            );
        }
    }
    let slots = slots_of(&providers);
    if let Some(pair) = slots.windows(2).find(|pair| pair[0] == pair[1]) {
        panic!(
            "the slot '{}' is declared twice (DECISIONS.md ARC-405)",
            pair[0]
        );
    }
    let mut pending = Some(providers);
    let registered = CATALOG.get_or_init(|| pending.take().unwrap_or_default());
    if pending.is_none() {
        return;
    }
    let current = (ids(registered), slots_of(registered));
    assert!(
        current == (offered.clone(), slots.clone()),
        "register_lessons was called with {offered:?} and {slots:?}, but this process already \
         registered {current:?}: one build has one catalog of lessons (DECISIONS.md ARC-62)"
    );
}

/// The registered providers, by system; none until something registers.
pub fn registered_lessons() -> &'static [Box<dyn LessonProvider>] {
    CATALOG.get().map_or(&[], Vec::as_slice)
}

/// Panics unless the build's lessons were registered: what the keeper of people's memory calls first in
/// its `System::install`, so a host that forgot the catalog line fails loudly instead of a town where
/// nobody remembers anything.
///
/// # Panics
///
/// When nothing was registered. An empty list is a registered one.
pub fn require_lessons(keeper: &SystemId) {
    assert!(
        CATALOG.get().is_some(),
        "the '{keeper}' system keeps what people perceived, but this process never registered the \
         build's lessons: a host calls mineworld_presence::register_lessons before it installs that \
         system, as worldpack::compose does (DECISIONS.md ARC-62, ARC-405)"
    );
}

/// The declaration of `slot`, when a registered provider owns it.
pub fn declared_slot(slot: &SlotId) -> Option<SlotDeclaration> {
    registered_lessons()
        .iter()
        .find(|provider| provider.lessons_of().as_str() == slot.namespace())?
        .slots()
        .into_iter()
        .find(|declared| declared.slot() == slot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_has_an_owner_and_a_slug() {
        assert_eq!(
            SlotId::new("economy.price-at").expect("a slot").namespace(),
            "economy"
        );
        for bad in [
            "price-at",
            ".price",
            "economy.",
            "a.b.c",
            "Economy.price",
            "a b.c",
            "",
        ] {
            assert!(SlotId::new(bad).is_err(), "'{bad}' is no slot");
        }
        assert!(serde_json::from_str::<SlotId>("\"a.b.c\"").is_err());
    }
}
