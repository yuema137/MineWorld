//! What a motive's `serves` list may hold, decoded where the decision list wrote it.
//!
//! ```yaml
//! - eat                                    # an act the world offers complete
//! - { pick-up: { nourishes: true } }       # take food that lies here
//! - { buy: { nourishes: true } }
//! - make-room                              # my hands are full, so I can take no food: put a thing down
//! - { invite: { kind: coffee } }
//! - approach                               # walk up to somebody here I would have to come nearer to invite
//! - { walk-to: { home: own } }
//! - { walk-to: { tags: [cafe, park], shop: open, stay: true } }
//! ```

use core::fmt;

use mineworld_contracts::Tag;
use mineworld_group_activity::ActivityKind;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{Error as DeError, MapAccess, Unexpected, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The act audit (`docs/decisions/ARC-398.md`): every act `drive` may submit, and what an accepted one
/// changes in the actor's own Observation. An act that changed nothing there would be chosen again at the
/// next consult, for ever.
pub const EFFECTS: [(&str, &str); 13] = [
    ("accept-invitation", "participation"),
    ("decline-invitation", "invitations"),
    ("join-group-activity", "participation"),
    ("leave-group-activity", "participation"),
    ("invite", "sent-invitations"),
    ("walk-to", "walking"),
    ("end-conversation", "the end-conversation offer"),
    ("eat", "holdings"),
    ("drink", "holdings"),
    ("pick-up", "holdings"),
    ("buy", "holdings"),
    ("put-down", "holdings"),
    ("sleep-until", "asleep"),
];

/// Taking what lies in the place I am in.
pub(crate) const PICK_UP: &str = "pick-up";
/// The act `make-room` submits.
const PUT_DOWN: &str = "put-down";

/// Acts this build has that the audit names no effect for, or that nothing here could complete.
const UNAUDITED: [&str; 4] = ["move", "sleep", "talk", "wake"];

/// The most tags one `walk-to` may list.
const TAGS_AT_MOST: usize = 8;

/// How a list writes [`Entry::Approach`]. Not an act of its own: it is submitted as `walk-to` a person.
const APPROACH: &str = "approach";
/// How a list writes [`Entry::MakeRoom`]. It is submitted as `put-down`.
const MAKE_ROOM: &str = "make-room";

/// One entry of a motive's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// An act the world offers complete, by its action type.
    Offered(String),
    /// Take something that lies here and nourishes me. Whose it is, the world does not say.
    PickUp,
    /// Buy something here that nourishes me.
    Buy,
    /// Put down something that does not nourish me, when my hands are full: I could take no food at any shop, nor any
    /// that lies here.
    MakeRoom,
    /// Ask somebody here to do this with me.
    Invite(ActivityKind),
    /// Walk up to somebody here whom I could invite if I stood nearer. Nothing is decided about them by it:
    /// once there I choose again.
    Approach,
    /// Walk to a place the filters match.
    WalkTo(WalkTo),
}

impl Entry {
    /// The action type it submits.
    pub fn act(&self) -> &str {
        match self {
            Self::Offered(act) => act,
            Self::PickUp => PICK_UP,
            Self::Buy => "buy",
            Self::MakeRoom => PUT_DOWN,
            Self::Invite(_) => "invite",
            Self::Approach | Self::WalkTo(_) => "walk-to",
        }
    }
}

/// `walk-to`'s filters. A place matches when every one that is written holds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WalkTo {
    /// `own`: my own home, as `home` tells me.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home: Option<Own>,
    /// The place has one of these tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(with = "Vec<String>")]
    pub tags: Vec<Tag>,
    /// `open`: where the place is a shop, its posted hours say it is open now. Written alone, the place must
    /// be a shop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shop: Option<Open>,
    /// `true`: being at a place that matches serves the motive too, so I stay there and look no further along
    /// the list. Not a filter: it says what to do on arrival, and needs one of the others beside it.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub stay: bool,
}

/// `home`'s one value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Own {
    /// My own home.
    Own,
}

/// `shop`'s one value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Open {
    /// Open now.
    Open,
}

/// The filter of `buy` and `pick-up`: `nourishes: true` is required, so a list never takes what it cannot use.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FoodFilter {
    nourishes: bool,
}

/// `invite`'s filter.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct InviteFilter {
    kind: ActivityKind,
}

/// A refusal at the value being decoded. `invalid_value`, because a YAML decoder gives that one the line and
/// column it stands on and leaves a custom message without them.
pub(crate) fn refused<E: DeError>(said: &str, expected: &str) -> E {
    E::invalid_value(Unexpected::Other(said), &expected)
}

/// Whether `act` may be written, or the refusal by name.
fn audited<E: DeError>(act: &str) -> Result<(), E> {
    if EFFECTS.iter().any(|(known, _)| *known == act) {
        return Ok(());
    }
    let said = if UNAUDITED.contains(&act) {
        format!(
            "UnperceivedEffect: the act audit names no change '{act}' makes in the actor's own observation"
        )
    } else {
        format!("UnknownAct: '{act}'")
    };
    Err(refused(&said, &format!("one of {}", names())))
}

fn names() -> String {
    let acts = EFFECTS.map(|(act, _)| act);
    let written = acts.into_iter().filter(|act| *act != PUT_DOWN);
    written
        .chain([APPROACH, MAKE_ROOM])
        .collect::<Vec<_>>()
        .join(", ")
}

impl<'de> Deserialize<'de> for Entry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(EntryVisitor)
    }
}

struct EntryVisitor;

impl<'de> Visitor<'de> for EntryVisitor {
    type Value = Entry;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an act, or a mapping of one act to its filters")
    }

    fn visit_str<E: DeError>(self, act: &str) -> Result<Entry, E> {
        if act == APPROACH {
            return Ok(Entry::Approach);
        }
        if act == MAKE_ROOM {
            return Ok(Entry::MakeRoom);
        }
        audited::<E>(act)?;
        match act {
            "invite" => Err(refused(
                "KindMissing: 'invite' does not say what to",
                "{ invite: { kind: <what> } }",
            )),
            "buy" => Err(refused(
                "FilterMissing: 'buy' does not say what",
                "{ buy: { nourishes: true } }",
            )),
            PICK_UP => Err(refused(
                "FilterMissing: 'pick-up' does not say what",
                "{ pick-up: { nourishes: true } }",
            )),
            PUT_DOWN => Err(refused(
                "FilterMissing: 'put-down' does not say what",
                MAKE_ROOM,
            )),
            "walk-to" => Err(refused(
                "FilterMissing: 'walk-to' does not say where",
                "{ walk-to: { … } } with home, tags or shop",
            )),
            _ => Ok(Entry::Offered(act.to_owned())),
        }
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Entry, A::Error> {
        let Some(act) = map.next_key::<String>()? else {
            return Err(refused("an empty mapping", "one act"));
        };
        audited::<A::Error>(&act)?;
        let entry = match act.as_str() {
            "invite" => Entry::Invite(map.next_value::<InviteFilter>()?.kind),
            "buy" | PICK_UP => {
                if !map.next_value::<FoodFilter>()?.nourishes {
                    return Err(refused("nourishes: false", "nourishes: true"));
                }
                if act == PICK_UP {
                    Entry::PickUp
                } else {
                    Entry::Buy
                }
            }
            "walk-to" => {
                let filters = map.next_value::<WalkTo>()?;
                let nowhere = WalkTo {
                    stay: filters.stay,
                    ..WalkTo::default()
                };
                if filters == nowhere {
                    return Err(refused(
                        "FilterMissing: 'walk-to' does not say where",
                        "home, tags or shop",
                    ));
                }
                if filters.tags.len() > TAGS_AT_MOST {
                    return Err(refused("too many tags", "at most 8 tags"));
                }
                Entry::WalkTo(filters)
            }
            _ => {
                return Err(refused(
                    &format!("FilterNotApplicable: '{act}' takes no filter"),
                    "the act alone",
                ));
            }
        };
        if let Some(second) = map.next_key::<String>()? {
            return Err(refused(
                &format!("a second act, '{second}'"),
                "one act per entry",
            ));
        }
        Ok(entry)
    }
}

impl Serialize for Entry {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Offered(act) => return serializer.serialize_str(act),
            Self::Approach => return serializer.serialize_str(APPROACH),
            Self::MakeRoom => return serializer.serialize_str(MAKE_ROOM),
            _ => {}
        }
        let mut map = serializer.serialize_map(Some(1))?;
        match self {
            Self::Offered(_) | Self::Approach | Self::MakeRoom => {}
            Self::PickUp => map.serialize_entry(PICK_UP, &FoodFilter { nourishes: true })?,
            Self::Buy => map.serialize_entry("buy", &FoodFilter { nourishes: true })?,
            Self::Invite(kind) => {
                map.serialize_entry("invite", &InviteFilter { kind: kind.clone() })?;
            }
            Self::WalkTo(filters) => map.serialize_entry("walk-to", filters)?,
        }
        map.end()
    }
}

impl JsonSchema for Entry {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "DriveEntry".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let complete: Vec<&str> = EFFECTS
            .iter()
            .map(|(act, _)| *act)
            .filter(|act| !matches!(*act, "invite" | "buy" | "walk-to" | PICK_UP | PUT_DOWN))
            .chain([APPROACH, MAKE_ROOM])
            .collect();
        let walk = <WalkTo as JsonSchema>::json_schema(generator);
        schemars::json_schema!({
            "description": "One thing that serves the motive: an act the world offers complete, `approach` (walk up to somebody here to invite them), `make-room` (put down something that does not nourish me, when my hands are full), `{ pick-up: { nourishes: true } }`, `{ buy: { nourishes: true } }`, `{ invite: { kind } }` or `{ walk-to: { home, tags, shop, stay } }`.",
            "anyOf": [
                { "type": "string", "enum": complete },
                { "type": "object", "properties": {
                    "pick-up": {
                        "description": "Take a kind that lies here and nourishes me: `{ nourishes: true }`.",
                        "type": "object",
                        "properties": { "nourishes": {
                            "description": "Always `true`: only what nourishes me.", "type": "boolean"
                        } }
                    },
                    "buy": {
                        "description": "Buy a kind sold here that nourishes me: `{ nourishes: true }`.",
                        "type": "object",
                        "properties": { "nourishes": {
                            "description": "Always `true`: only what nourishes me.", "type": "boolean"
                        } }
                    },
                    "invite": {
                        "description": "Ask somebody here to do something with me.",
                        "type": "object",
                        "properties": { "kind": {
                            "description": "What to do, such as `coffee`: lowercase letters, digits and `-`.",
                            "type": "string"
                        } }
                    },
                    "walk-to": walk
                } }
            ]
        })
    }
}
