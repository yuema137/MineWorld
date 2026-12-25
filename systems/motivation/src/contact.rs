//! Which facts open and close contact, and whom each concerns (`pr-mt1-traits-social.md` D-MT1-3, red-team
//! C2): declared as data, checked at load against the owners' own field names, reduced generically.
//!
//! ```text
//! contact_from   open:  [ { fact, persons: [<field>, …], episode: pair | activity } ]
//!                close: [ … ]
//! persons        payload fields holding one PersonId or a list of them: the persons the fact concerns
//! episode        pair      the other persons the same fact names (a conversation, keyed by the partner)
//!                activity  the fact's `activity` process id (a group activity)
//! load check     every fact must be one of the contact facts whose owners' types this pack reads, and
//!                every path one of that type's serde fields (F-MT1-1: no owner publishes a generated
//!                fact schema yet; the field names come from the owners' own `Deserialize` declarations
//!                through [`fields_of`], never typed in here)
//! reduction      the payload decoded as JSON, the declared paths read; a fact never touches a Person
//!                its paths do not name (M-B)
//! ```

use std::collections::BTreeSet;
use std::fmt;

use mineworld_contracts::{EntityId, Event, EventTypeId, PersonId, ProcessId};
use mineworld_conversation::{ConversationEnded, ConversationStarted};
use mineworld_group_activity::{
    GroupActivityEnded, GroupActivityStarted, JoinedGroupActivity, LeftGroupActivity,
};
use mineworld_sdk::interactions::ParameterBound;
use serde::de::{self, Deserialize, Deserializer, Visitor};
use serde::{Serialize, forward_to_deserialize_any};
use serde_json::Value;

/// How a contact fact keys its episode.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Episode {
    /// By the other persons the same fact names: a conversation.
    Pair,
    /// By the fact's `activity` process id: a group activity.
    Activity,
}

/// One fact that opens or closes contact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContactFact {
    /// The fact type.
    pub fact: String,
    /// The payload fields that name the persons it concerns.
    pub persons: Vec<String>,
    /// How its episode is keyed.
    pub episode: Episode,
}

/// The facts that open and close contact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContactFrom {
    /// Facts that open an episode.
    pub open: Vec<ContactFact>,
    /// Facts that close one.
    pub close: Vec<ContactFact>,
}

fn entry(fact: EventTypeId, persons: &[&str], episode: Episode) -> ContactFact {
    ContactFact {
        fact: fact.as_str().to_owned(),
        persons: persons.iter().map(|path| (*path).to_owned()).collect(),
        episode,
    }
}

impl Default for ContactFrom {
    /// Today's conversation and group-activity facts, with today's field names.
    fn default() -> Self {
        Self {
            open: vec![
                entry(
                    ConversationStarted::EVENT_TYPE,
                    &["speaker", "listener"],
                    Episode::Pair,
                ),
                entry(
                    GroupActivityStarted::EVENT_TYPE,
                    &["members"],
                    Episode::Activity,
                ),
                entry(
                    JoinedGroupActivity::EVENT_TYPE,
                    &["person"],
                    Episode::Activity,
                ),
            ],
            close: vec![
                entry(
                    ConversationEnded::EVENT_TYPE,
                    &["speaker", "listener"],
                    Episode::Pair,
                ),
                entry(
                    GroupActivityEnded::EVENT_TYPE,
                    &["members"],
                    Episode::Activity,
                ),
                entry(
                    LeftGroupActivity::EVENT_TYPE,
                    &["person"],
                    Episode::Activity,
                ),
            ],
        }
    }
}

impl fmt::Display for ContactFrom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} open, {} close", self.open.len(), self.close.len())
    }
}

/// The most entries on each side.
const SIDE_LIMIT: usize = 16;

/// The bound of [`ContactFrom`]: at most 16 entries a side, each with 1 … 8 paths. Whether each fact and
/// path exists is the owner check of `interactions.rs` ([`unknown`]), so the refusal names them.
pub struct ShapedContactFrom;

impl ParameterBound<ContactFrom> for ShapedContactFrom {
    fn admits(&self, value: &ContactFrom) -> bool {
        [&value.open, &value.close].iter().all(|side| {
            side.len() <= SIDE_LIMIT
                && side
                    .iter()
                    .all(|entry| (1..=8).contains(&entry.persons.len()))
        })
    }

    fn describe(&self) -> String {
        "at most 16 facts to open and 16 to close, each naming 1 … 8 person fields".to_owned()
    }
}

/// The field names of a type deriving `Deserialize` as a struct, read from its own declaration.
fn fields_of<'de, T: Deserialize<'de>>() -> &'static [&'static str] {
    let mut probe = Probe(&[]);
    let _ = T::deserialize(&mut probe);
    probe.0
}

/// Every contact fact this pack can read the fields of: its type id and its owner's field names.
fn known() -> [(EventTypeId, &'static [&'static str]); 6] {
    [
        (
            ConversationStarted::EVENT_TYPE,
            fields_of::<ConversationStarted>(),
        ),
        (
            ConversationEnded::EVENT_TYPE,
            fields_of::<ConversationEnded>(),
        ),
        (
            GroupActivityStarted::EVENT_TYPE,
            fields_of::<GroupActivityStarted>(),
        ),
        (
            GroupActivityEnded::EVENT_TYPE,
            fields_of::<GroupActivityEnded>(),
        ),
        (
            JoinedGroupActivity::EVENT_TYPE,
            fields_of::<JoinedGroupActivity>(),
        ),
        (
            LeftGroupActivity::EVENT_TYPE,
            fields_of::<LeftGroupActivity>(),
        ),
    ]
}

/// The first fact or path `value` names that its owner does not declare: `(fact, path)`, the path empty
/// for an unknown fact; `activity` is checked for an activity-keyed entry.
pub fn unknown(value: &ContactFrom) -> Option<(String, String)> {
    let known = known();
    for entry in value.open.iter().chain(&value.close) {
        let Some((_, fields)) = known.iter().find(|(id, _)| id.as_str() == entry.fact) else {
            return Some((entry.fact.clone(), String::new()));
        };
        let activity = (entry.episode == Episode::Activity).then_some("activity");
        for path in entry.persons.iter().map(String::as_str).chain(activity) {
            if !fields.contains(&path) {
                return Some((entry.fact.clone(), path.to_owned()));
            }
        }
    }
    None
}

/// What one contact fact does to one Person it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// Opens a conversation with these partners.
    OpenPair(Vec<EntityId>),
    /// Closes the conversation with these partners.
    ClosePair(Vec<EntityId>),
    /// Joins this activity.
    OpenActivity(ProcessId),
    /// Leaves this activity.
    CloseActivity(ProcessId),
}

/// The persons a payload names at `paths`, in order, without repeats.
fn persons(payload: &Value, paths: &[String]) -> Vec<EntityId> {
    let mut named = Vec::new();
    for path in paths {
        let Some(found) = payload.get(path) else {
            continue;
        };
        let values: Vec<&Value> = match found {
            Value::Array(items) => items.iter().collect(),
            single => vec![single],
        };
        for value in values {
            if let Ok(person) = serde_json::from_value::<PersonId>(value.clone()) {
                let entity = person.entity_id();
                if !named.contains(&entity) {
                    named.push(entity);
                }
            }
        }
    }
    named
}

/// Each Person `payload` concerns and what the fact `kind` does to them, under `contact_from`; empty
/// when the fact is not a contact fact or names nobody.
pub fn changes(
    contact_from: &ContactFrom,
    kind: &EventTypeId,
    payload: &[u8],
) -> Vec<(EntityId, Change)> {
    let open = contact_from
        .open
        .iter()
        .find(|entry| entry.fact == kind.as_str());
    let close = contact_from
        .close
        .iter()
        .find(|entry| entry.fact == kind.as_str());
    let Some((entry, opens)) = open.map(|e| (e, true)).or(close.map(|e| (e, false))) else {
        return Vec::new();
    };
    let Ok(payload) = serde_json::from_slice::<Value>(payload) else {
        return Vec::new();
    };
    let named = persons(&payload, &entry.persons);
    match entry.episode {
        Episode::Pair => named
            .iter()
            .map(|person| {
                let partners: Vec<EntityId> = named
                    .iter()
                    .copied()
                    .filter(|other| other != person)
                    .collect();
                let change = if opens {
                    Change::OpenPair(partners)
                } else {
                    Change::ClosePair(partners)
                };
                (*person, change)
            })
            .collect(),
        Episode::Activity => {
            let Some(activity) = payload
                .get("activity")
                .and_then(|value| serde_json::from_value::<ProcessId>(value.clone()).ok())
            else {
                return Vec::new();
            };
            named
                .into_iter()
                .map(|person| {
                    let change = if opens {
                        Change::OpenActivity(activity)
                    } else {
                        Change::CloseActivity(activity)
                    };
                    (person, change)
                })
                .collect()
        }
    }
}

/// Every fact type a `contact_from` names, to subscribe to.
pub fn facts(contact_from: &ContactFrom) -> BTreeSet<String> {
    contact_from
        .open
        .iter()
        .chain(&contact_from.close)
        .map(|entry| entry.fact.clone())
        .collect()
}

/// A deserializer that answers only one question: the field names a struct declares.
struct Probe(&'static [&'static str]);

/// The probe's one outcome.
#[derive(Debug)]
struct Probed;

impl fmt::Display for Probed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("probed")
    }
}

impl std::error::Error for Probed {}

impl de::Error for Probed {
    fn custom<T: fmt::Display>(_: T) -> Self {
        Self
    }
}

impl<'de> Deserializer<'de> for &mut Probe {
    type Error = Probed;

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Probed> {
        Err(Probed)
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        fields: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Probed> {
        self.0 = fields;
        Err(Probed)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option
        unit unit_struct newtype_struct seq tuple tuple_struct map enum identifier ignored_any
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The owners' field names are read from their declarations, and the defaults name only those.
    #[test]
    fn the_defaults_name_the_owners_fields() {
        assert_eq!(
            fields_of::<ConversationStarted>(),
            &["speaker", "listener"][..]
        );
        assert!(fields_of::<GroupActivityStarted>().contains(&"members"));
        assert!(fields_of::<JoinedGroupActivity>().contains(&"person"));
        assert_eq!(unknown(&ContactFrom::default()), None);
        let mut wrong = ContactFrom::default();
        wrong.open[0].persons = vec!["talker".to_owned()];
        assert_eq!(
            unknown(&wrong),
            Some(("conversation-started".to_owned(), "talker".to_owned()))
        );
        wrong.open[0].fact = "hugged".to_owned();
        assert_eq!(unknown(&wrong), Some(("hugged".to_owned(), String::new())));
    }
}
