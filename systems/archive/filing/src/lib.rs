//! How a pack's own facts come into a world's records: the seam between `archive`, which keeps entries
//! people can look up, and the packs whose facts the entries are about (`docs/DECISIONS.md` `ARC-411`).
//!
//! A pack knows what its facts mean and how to say them, so it words them itself. It implements
//! [`Filer`], and the installed set lists the implementation on this crate's extension line (`ARC-62`).
//! The archive asks the registered filers and knows no domain; a filer knows no collection, heading or
//! place. Neither names the other.
//!
//! ```text
//! topic    <system id>.<slug>    what a heading may list: governance.ballots
//! key      the owner's name for one subject under it: ballot/1
//! filing   topic, key, and what is on record now; the same key again is a new version of one entry
//! ```
//!
//! # What reaches a filer
//!
//! The archive checks a fact **before** it asks: it was stated by the filer's own pack, and it is
//! `Public`, or it is `SystemInternal` and its kind is on [`Filer::for_the_record`]. A fact for a place,
//! for participants or for named people never gets here.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::borrow::Cow;
use std::sync::OnceLock;

use mineworld_contracts::{
    EntityId, EventEnvelope, EventTypeId, OrganizationId, SystemId, WordingRef,
};
use mineworld_kernel::WorldRead;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The most bytes an entry's text may have: what a wording holds, less the frame and a title that is
/// quoted with it.
pub const TEXT_MAX_BYTES: usize = 215;
/// The most values one text may refer to.
pub const VALUES_MAX: usize = 9;
/// The most bytes a filing's key may have.
pub const KEY_MAX_BYTES: usize = 96;
/// The most bytes a title's fixed words may have together: they are never shortened, names are.
pub const TITLE_WORDS_MAX_BYTES: usize = 40;
/// The most parts a title may have.
pub const TITLE_PARTS_MAX: usize = 8;

/// The longest topic, in bytes.
const TOPIC_MAX: usize = 96;

/// What a heading may list, `<system id>.<slug>`: both parts lowercase `a-z`, `0-9` and `-`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Topic(Cow<'static, str>);

impl Topic {
    /// A topic known when the program is written; a malformed one does not compile in a `const`.
    ///
    /// # Panics
    ///
    /// When `name` is not of a topic's form.
    pub const fn from_static(name: &'static str) -> Self {
        assert!(
            topic_formed(name),
            "a topic is <system>.<slug>, each a-z, 0-9 and -"
        );
        Self(Cow::Borrowed(name))
    }

    /// A topic read at run time.
    ///
    /// # Errors
    ///
    /// The refusal, worded, when `name` is not of a topic's form.
    pub fn new(name: &str) -> Result<Self, String> {
        if topic_formed(name) {
            Ok(Self(Cow::Owned(name.to_owned())))
        } else {
            Err(format!(
                "'{name}' is not a topic: <system>.<slug>, each lowercase a-z, 0-9 and '-', at most \
                 {TOPIC_MAX} bytes"
            ))
        }
    }

    /// The topic as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The part before the dot: the system whose facts are filed under it.
    pub fn namespace(&self) -> &str {
        self.0
            .split_once('.')
            .map_or("", |(namespace, _)| namespace)
    }
}

const fn topic_formed(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > TOPIC_MAX {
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

impl core::fmt::Display for Topic {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Topic {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Topic {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Self::new(&name).map_err(serde::de::Error::custom)
    }
}

/// The owner's stable name for one subject under a topic, such as `ballot/1`: never shown to anybody.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct FilingKey(String);

impl FilingKey {
    /// The key, if `text` is one.
    ///
    /// # Errors
    ///
    /// The refusal, worded, when `text` is empty, over [`KEY_MAX_BYTES`], or holds a control character.
    pub fn new(text: impl Into<String>) -> Result<Self, String> {
        let text = text.into();
        if text.is_empty() || text.len() > KEY_MAX_BYTES || text.chars().any(char::is_control) {
            return Err(format!(
                "{text:?} is not a filing's key: 1 to {KEY_MAX_BYTES} bytes on one line"
            ));
        }
        Ok(Self(text))
    }

    /// The key as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Display for FilingKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for FilingKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

/// One piece of an entry's title. A title that is too long loses the end of its longest
/// [`Quoted`](Self::Quoted) or [`Name`](Self::Name) piece; the fixed words stay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TitlePart {
    /// The filing pack's own words, such as `": opening hours"`.
    Words(String),
    /// A title somebody gave the subject, such as a provision's.
    Quoted(String),
    /// The name of a Place or an Organization, printed as it is called when the entry is filed.
    Name(EntityId),
}

/// What is on record under a key from now on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Statement {
    /// The title, in pieces.
    pub title: Vec<TitlePart>,
    /// One line of at most [`TEXT_MAX_BYTES`]; `{0}`, `{1}`, … refer to `values`.
    pub text: String,
    /// Amounts, instants and durations. Never an entity: only a title holds names.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<WordingRef>,
    /// The organization whose position it is, when it is one's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<OrganizationId>,
}

/// What a filing does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Filed {
    /// This is on record now.
    Current(Statement),
    /// What was on record no longer holds. The archive keeps its words and says so.
    Withdrawn,
}

/// One thing a fact leaves in the records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filing {
    /// What it is filed under.
    pub topic: Topic,
    /// Which subject. The same key again is a new version, not a second entry.
    pub key: FilingKey,
    /// What is on record.
    pub filed: Filed,
}

impl Filing {
    /// `statement` is on record under `key` from now on.
    pub const fn current(topic: Topic, key: FilingKey, statement: Statement) -> Self {
        Self {
            topic,
            key,
            filed: Filed::Current(statement),
        }
    }

    /// What was on record under `key` no longer holds.
    pub const fn withdrawn(topic: Topic, key: FilingKey) -> Self {
        Self {
            topic,
            key,
            filed: Filed::Withdrawn,
        }
    }
}

/// What a pack leaves in a world's records. Implemented by the pack's system type and listed on this
/// crate's extension line in `systems/installed` (`ARC-62`).
pub trait Filer: Send + Sync {
    /// The pack that files. It is handed only facts this pack itself stated.
    fn system(&self) -> SystemId;

    /// What a heading may list. Each lies in the pack's own namespace and is unique in the build.
    fn topics(&self) -> Vec<Topic>;

    /// The kinds of fact [`file`](Self::file) reads. The archive subscribes to exactly these.
    fn kinds(&self) -> Vec<EventTypeId>;

    /// Those of [`kinds`](Self::kinds) that are system-internal and stated for the record. None by
    /// default. A gate in `systems/installed` holds the build's whole list, so an addition is seen.
    fn for_the_record(&self) -> Vec<EventTypeId> {
        Vec::new()
    }

    /// What `fact` leaves in the records; usually nothing. Pure: reads its arguments, keeps nothing.
    ///
    /// The archive checks which facts are shown, and cannot check what is read from `world`. Everybody may read what
    /// is filed, so a filer takes from `world` only what is public as well, such as a title somebody gave a provision.
    fn file(&self, fact: &EventEnvelope, world: &WorldRead<'_>) -> Vec<Filing>;
}

/// The build's filers, sorted by system, written once per process.
static CATALOG: OnceLock<Vec<Box<dyn Filer>>> = OnceLock::new();

/// A filer as two registrations are compared: its system and its topics.
type Listed = Vec<(SystemId, Vec<Topic>)>;

fn listed(filers: &[Box<dyn Filer>]) -> Listed {
    filers
        .iter()
        .map(|filer| (filer.system(), filer.topics()))
        .collect()
}

/// Registers the build's filers: once per process, before any world is read (`ARC-62`). The list is
/// sorted by system; the same filers again do nothing.
///
/// # Panics
///
/// When two filers name one system, a topic is declared twice or outside its filer's namespace, a kind
/// for the record is not among the kinds read, or a different list was registered before. Each is a
/// defect of the build, found before any world runs.
pub fn register_filers(mut filers: Vec<Box<dyn Filer>>) {
    filers.sort_by_key(|filer| filer.system());
    let offered = listed(&filers);
    if let Some(pair) = offered.windows(2).find(|pair| pair[0].0 == pair[1].0) {
        panic!(
            "register_filers was given two filers for '{}': a build has one per system (DECISIONS.md \
             ARC-62)",
            pair[0].0
        );
    }
    for filer in &filers {
        let owner = filer.system();
        let topics = filer.topics();
        for (at, topic) in topics.iter().enumerate() {
            assert!(
                topic.namespace() == owner.as_str(),
                "'{owner}' files under '{topic}', which is not in its own namespace (DECISIONS.md ARC-411)"
            );
            assert!(
                !topics[..at].contains(topic),
                "'{owner}' declares the topic '{topic}' twice (DECISIONS.md ARC-411)"
            );
        }
        let kinds = filer.kinds();
        for kind in filer.for_the_record() {
            assert!(
                kinds.contains(&kind),
                "'{owner}' has '{kind}' for the record and does not read it (DECISIONS.md ARC-411)"
            );
        }
    }
    let mut pending = Some(filers);
    let registered = CATALOG.get_or_init(|| pending.take().unwrap_or_default());
    if pending.is_none() {
        return;
    }
    let current = listed(registered);
    assert!(
        current == offered,
        "register_filers was called with {offered:?}, but this process already registered {current:?}: \
         one build has one catalog of filers (DECISIONS.md ARC-62)"
    );
}

/// The registered filers, by system; none until something registers.
pub fn registered_filers() -> &'static [Box<dyn Filer>] {
    CATALOG.get().map_or(&[], Vec::as_slice)
}

/// Panics unless the build's filers were registered: what the keeper of the records calls first in its
/// `System::install`, so a host that forgot the catalog line fails loudly instead of a town whose
/// records stay empty.
///
/// # Panics
///
/// When nothing was registered. An empty list is a registered one.
pub fn require_filers(keeper: &SystemId) {
    assert!(
        CATALOG.get().is_some(),
        "the '{keeper}' system keeps what other packs file, but this process never registered the build's \
         filers: a host calls mineworld_archive_filing::register_filers before it installs that system, as \
         worldpack::compose does (DECISIONS.md ARC-62, ARC-411)"
    );
}
