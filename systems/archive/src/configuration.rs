//! `configure/archive.yaml`, decoded by this pack's own types (`ARC-61`, `ARC-410`): which records the
//! world keeps, where, and what each heading lists. Deserializing is validating.
//!
//! ```yaml
//! collections:                            # 1 … 16, in the order they are offered
//!   town-records:
//!     title: Town records                 # 1 … 40 bytes
//!     kept_at: [cafe]                     # 1 … 8 Places
//!     search_minutes: 2                   # 0 … 60, default 2
//!     reading_words_per_minute: 238       # 50 … 1000, default 238
//!     results: 5                          # 1 … 10, default 5
//!     keep_entries: 1000                  # 1 … 5000 per heading, default 1000
//!     keep_versions: 8                    # 1 … 8 of one entry, default 8
//!     headings:                           # 1 … 8, in the order they are offered
//!       rules: { title: Rules, files: [governance.provisions] }
//! ```
//!
//! A topic is one some filer of the build declares; the world must enable that filer's pack.

use core::fmt;
use std::marker::PhantomData;

use mineworld_archive_filing::{Topic, registered_filers};
use mineworld_authoring::{ConfigurationContext, PackConfiguration, Reference, Seeding};
use mineworld_contracts::{
    EntityKey, EntityType, Event, EventTypeId, PlaceId, Rejection, SystemId,
};
use mineworld_kernel::Emission;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::event::ArchiveConfigured;
use crate::ids::{CollectionId, HeadingId};
use crate::shelf::{Collection, Heading};
use crate::system::ArchiveSystem;

const COLLECTIONS_MAX: usize = 16;
const PLACES_MAX: usize = 8;
const HEADINGS_MAX: usize = 8;
const TITLE_MAX_BYTES: usize = 40;

/// Minutes spent finding the papers. An assumption, not a cited value.
const SEARCH_MINUTES: u32 = 2;
/// Words a minute: silent reading of English prose by adults (Brysbaert 2019,
/// <https://doi.org/10.1016/j.jml.2019.104047>).
const READING_WORDS_PER_MINUTE: u32 = 238;
/// Entries read in one look-up. An assumption.
const RESULTS: u32 = 5;
/// Entries kept under one heading. An assumption: a small town's records number in the hundreds.
const KEEP_ENTRIES: u32 = 1_000;
/// Versions kept of one entry, the current one included. An assumption.
const KEEP_VERSIONS: u32 = 8;

/// The world's records, as its author wrote them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveConfiguration {
    collections: Vec<(CollectionId, RawCollection)>,
}

/// A YAML mapping kept in the order it is written, which is the order things are offered in.
#[derive(Debug, Clone, PartialEq, Eq)]
struct InOrder<K, V>(Vec<(K, V)>);

impl<'de, K: Deserialize<'de> + PartialEq + fmt::Display, V: Deserialize<'de>> Deserialize<'de>
    for InOrder<K, V>
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Entries<K, V>(PhantomData<(K, V)>);
        impl<'de, K: Deserialize<'de> + PartialEq + fmt::Display, V: Deserialize<'de>> Visitor<'de>
            for Entries<K, V>
        {
            type Value = InOrder<K, V>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping of ids")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut entries: Vec<(K, V)> = Vec::new();
                while let Some((key, value)) = map.next_entry::<K, V>()? {
                    if entries.iter().any(|(held, _)| *held == key) {
                        return Err(serde::de::Error::custom(format!(
                            "'{key}' is written twice"
                        )));
                    }
                    entries.push((key, value));
                }
                Ok(InOrder(entries))
            }
        }
        deserializer.deserialize_map(Entries(PhantomData))
    }
}

/// `configure/archive.yaml` as written.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(example = example())]
struct RawConfiguration {
    /// The world's collections, 1 to 16, each keyed by its id, in the order they are offered.
    #[schemars(with = "std::collections::BTreeMap<String, RawCollection>")]
    collections: InOrder<CollectionId, RawCollection>,
}

/// One collection of records as written.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct RawCollection {
    /// What people call it, 1 to 40 bytes. Two collections at one Place may not share a title.
    title: String,
    /// The Places it is kept at, 1 to 8. It can be looked up there and nowhere else.
    #[schemars(with = "Vec<mineworld_authoring::schema::Key>")]
    kept_at: Vec<EntityKey>,
    /// World minutes a person spends finding the papers, before reading.
    #[serde(default = "search_minutes")]
    #[schemars(range(min = 0, max = 60))]
    search_minutes: u32,
    /// How many words a minute are read. The default is silent reading of English prose by adults.
    #[serde(default = "reading_words_per_minute")]
    #[schemars(range(min = 50, max = 1000))]
    reading_words_per_minute: u32,
    /// The most entries read in one look-up: the ones filed last.
    #[serde(default = "results")]
    #[schemars(range(min = 1, max = 10))]
    results: u32,
    /// The most entries kept under one heading. Beyond it the one filed longest ago leaves.
    #[serde(default = "keep_entries")]
    #[schemars(range(min = 1, max = 5000))]
    keep_entries: u32,
    /// The most versions kept of one entry, the current one included.
    #[serde(default = "keep_versions")]
    #[schemars(range(min = 1, max = 8))]
    keep_versions: u32,
    /// Its headings, 1 to 8, each keyed by its id, in the order they are offered.
    #[schemars(with = "std::collections::BTreeMap<String, RawHeading>")]
    headings: InOrder<HeadingId, RawHeading>,
}

/// One heading as written.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct RawHeading {
    /// What people call it, 1 to 40 bytes, unlike the collection's other headings.
    title: String,
    /// The topics it lists, at least one, such as governance.ballots. A topic stands once in a
    /// collection.
    #[schemars(with = "Vec<String>")]
    files: Vec<Topic>,
}

const fn search_minutes() -> u32 {
    SEARCH_MINUTES
}
const fn reading_words_per_minute() -> u32 {
    READING_WORDS_PER_MINUTE
}
const fn results() -> u32 {
    RESULTS
}
const fn keep_entries() -> u32 {
    KEEP_ENTRIES
}
const fn keep_versions() -> u32 {
    KEEP_VERSIONS
}

/// The example the generated reference prints.
fn example() -> serde_json::Value {
    serde_json::json!({
        "collections": {
            "town-records": {
                "title": "Town records",
                "kept_at": ["cafe"],
                "headings": {
                    "rules": { "title": "Rules", "files": ["governance.provisions"] },
                    "ballots": { "title": "Ballots", "files": ["governance.ballots"] },
                }
            }
        }
    })
}

impl schemars::JsonSchema for ArchiveConfiguration {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("ArchiveConfiguration")
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        <RawConfiguration as schemars::JsonSchema>::json_schema(generator)
    }
}

impl<'de> Deserialize<'de> for ArchiveConfiguration {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawConfiguration::deserialize(deserializer)?;
        checked(raw.collections.0).map_err(serde::de::Error::custom)
    }
}

fn checked(
    collections: Vec<(CollectionId, RawCollection)>,
) -> Result<ArchiveConfiguration, String> {
    counted("collections", collections.len(), COLLECTIONS_MAX)?;
    for (id, collection) in &collections {
        check_collection(id, collection)?;
    }
    for (at, (id, collection)) in collections.iter().enumerate() {
        let twin = collections[..at].iter().find(|(_, other)| {
            other.title == collection.title
                && other
                    .kept_at
                    .iter()
                    .any(|place| collection.kept_at.contains(place))
        });
        if let Some((other, _)) = twin {
            return Err(format!(
                "collections.{id}.title is '{}', as collections.{other}'s at the same place: nobody there \
                 could tell them apart",
                collection.title
            ));
        }
    }
    Ok(ArchiveConfiguration { collections })
}

fn check_collection(id: &CollectionId, collection: &RawCollection) -> Result<(), String> {
    let at = format!("collections.{id}");
    titled(&format!("{at}.title"), &collection.title)?;
    counted(
        &format!("{at}.kept_at"),
        collection.kept_at.len(),
        PLACES_MAX,
    )?;
    if let Some(place) = repeated(&collection.kept_at) {
        return Err(format!("{at}.kept_at names '{place}' twice"));
    }
    for (field, value, low, high) in [
        ("search_minutes", collection.search_minutes, 0, 60),
        (
            "reading_words_per_minute",
            collection.reading_words_per_minute,
            50,
            1_000,
        ),
        ("results", collection.results, 1, 10),
        ("keep_entries", collection.keep_entries, 1, 5_000),
        ("keep_versions", collection.keep_versions, 1, 8),
    ] {
        if !(low..=high).contains(&value) {
            return Err(format!("{at}.{field} is {low} … {high}, not {value}"));
        }
    }
    let headings = &collection.headings.0;
    counted(&format!("{at}.headings"), headings.len(), HEADINGS_MAX)?;
    for (index, (heading, written)) in headings.iter().enumerate() {
        let at = format!("{at}.headings.{heading}");
        titled(&format!("{at}.title"), &written.title)?;
        if headings[..index]
            .iter()
            .any(|(_, other)| other.title == written.title)
        {
            return Err(format!(
                "{at}.title is '{}', as another heading's of the same collection",
                written.title
            ));
        }
        if written.files.is_empty() {
            return Err(format!(
                "{at}.files is empty: a heading lists at least one topic"
            ));
        }
        for topic in &written.files {
            known(&at, topic)?;
        }
    }
    let topics: Vec<&Topic> = headings
        .iter()
        .flat_map(|(_, heading)| &heading.files)
        .collect();
    match repeated(&topics) {
        Some(topic) => Err(format!(
            "{at} lists '{topic}' twice: a topic stands under one heading of a collection"
        )),
        None => Ok(()),
    }
}

fn repeated<T: PartialEq>(items: &[T]) -> Option<&T> {
    items
        .iter()
        .enumerate()
        .find(|(at, item)| items[..*at].contains(item))
        .map(|(_, item)| item)
}

fn counted(field: &str, count: usize, most: usize) -> Result<(), String> {
    if (1..=most).contains(&count) {
        Ok(())
    } else {
        Err(format!("{field} lists 1 to {most}, not {count}"))
    }
}

/// A title is said in sentences: one line, no brace, 1 to 40 bytes.
fn titled(field: &str, title: &str) -> Result<(), String> {
    let sayable = !title.trim().is_empty()
        && title.len() <= TITLE_MAX_BYTES
        && !title
            .chars()
            .any(|c| c.is_control() || matches!(c, '{' | '}'));
    if sayable {
        Ok(())
    } else {
        Err(format!(
            "{field} is 1 to {TITLE_MAX_BYTES} bytes on one line without braces, not {title:?}"
        ))
    }
}

/// Refuses a topic no filer of the build declares, naming the nearest one that is.
fn known(heading: &str, topic: &Topic) -> Result<(), String> {
    let topics: Vec<Topic> = registered_filers()
        .iter()
        .flat_map(|filer| filer.topics())
        .collect();
    if topics.contains(topic) {
        return Ok(());
    }
    let nearest = topics
        .iter()
        .min_by_key(|known| (distance(known.as_str(), topic.as_str()), (*known).clone()));
    Err(match nearest {
        Some(nearest) => format!(
            "{heading}.files names '{topic}', which no pack of this build files; the nearest is '{nearest}'"
        ),
        None => {
            format!("{heading}.files names '{topic}', but no pack of this build files anything")
        }
    })
}

/// How many single-character edits turn `a` into `b`.
fn distance(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, left) in a.bytes().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, right) in b.bytes().enumerate() {
            let substituted = diagonal + usize::from(left != right);
            diagonal = row[j + 1];
            row[j + 1] = substituted.min(diagonal + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

impl PackConfiguration for ArchiveSystem {
    type Configuration = ArchiveConfiguration;
    const FACTS: &'static [EventTypeId] = &[ArchiveConfigured::EVENT_TYPE];

    fn references(configuration: &ArchiveConfiguration) -> Vec<Reference<'_>> {
        configuration
            .collections
            .iter()
            .flat_map(|(_, collection)| &collection.kept_at)
            .map(|key| Reference {
                key,
                entity_type: EntityType::Place,
            })
            .collect()
    }

    /// The packs whose topics are listed: a heading of a pack the world does not enable stays empty.
    fn requires(configuration: &ArchiveConfiguration) -> Vec<SystemId> {
        let listed = |topic: &Topic| {
            configuration.collections.iter().any(|(_, collection)| {
                let mut headings = collection.headings.0.iter();
                headings.any(|(_, heading)| heading.files.contains(topic))
            })
        };
        registered_filers()
            .iter()
            .filter(|filer| filer.topics().iter().any(listed))
            .map(|filer| filer.system())
            .collect()
    }

    /// One `archive-configured`, SystemInternal, about nobody (`ARC-61` item 8).
    fn seed(
        seeding: &Seeding<'_, '_>,
        configuration: &ArchiveConfiguration,
        _: &ConfigurationContext<'_>,
    ) -> Result<Vec<Emission>, Rejection> {
        let mut collections = Vec::with_capacity(configuration.collections.len());
        for (id, written) in &configuration.collections {
            let mut kept_at = Vec::with_capacity(written.kept_at.len());
            for key in &written.kept_at {
                let place = seeding
                    .resolve(key, EntityType::Place)
                    .and_then(|entity| PlaceId::new(entity, EntityType::Place).ok())
                    .ok_or(Rejection::PreconditionFailed)?;
                kept_at.push(place);
            }
            collections.push(Collection {
                id: id.clone(),
                title: written.title.clone(),
                kept_at,
                search_minutes: written.search_minutes,
                reading_words_per_minute: written.reading_words_per_minute,
                results: written.results,
                keep_entries: written.keep_entries,
                keep_versions: written.keep_versions,
                headings: written
                    .headings
                    .0
                    .iter()
                    .map(|(id, heading)| Heading {
                        id: id.clone(),
                        title: heading.title.clone(),
                        files: heading.files.clone(),
                    })
                    .collect(),
            });
        }
        Ok(vec![ArchiveConfigured::new(collections).emission()])
    }
}
