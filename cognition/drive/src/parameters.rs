//! `drive`'s parameter block, checked where the decision list wrote it (`docs/MODULE_SPEC.md` §5.1).

use core::fmt;

use mineworld_contracts::Tag;
use mineworld_decision::{Lattice, ModelParameters};
use mineworld_group_activity::ActivityKind;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{Error as DeError, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use crate::motive::{Motive, PerMotive};
use crate::serves::{Entry, Open, Own, WalkTo, refused};

/// The most entries one motive's list may hold.
const ENTRIES_AT_MOST: usize = 16;
/// The largest margin: no motive has more bands to be ahead by.
const MARGIN_AT_MOST: u8 = 3;

/// The parameters of one `drive` model.
#[derive(Debug, Clone, Default, PartialEq, Serialize, JsonSchema)]
#[schemars(extend("required" = Vec::<&str>::new()))]
pub struct DriveParameters {
    /// How it chooses.
    pub choice: Choice,
    /// When a host asks it.
    pub consult: Cadence,
}

/// How `drive` chooses.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[schemars(extend("required" = Vec::<&str>::new()))]
pub struct Choice {
    /// The band, counted from 0, from which each motive is acted on.
    pub act_from: PerMotive<u8>,
    /// Which motive comes first when two are in the same band: every motive once.
    pub precedence: Vec<Motive>,
    /// How many bands stronger another motive must be to interrupt what the person is doing, 0 … 3.
    #[schemars(range(min = 0, max = 3))]
    pub keep_margin_bands: u8,
    /// What becomes of an invitation the person holds and is not going to take.
    pub unwanted_invitations: Unwanted,
    /// What serves each motive, in the order tried.
    pub serves: PerMotive<Vec<Entry>>,
}

/// What a person does about an invitation they are not going to take: they do not want company now, or they do
/// and something more pressing has them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Unwanted {
    /// They say no, once nothing else is to be done.
    Decline,
    /// They leave it unanswered until it lapses.
    Ignore,
}

/// When a host asks `drive`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(extend("required" = Vec::<&str>::new()))]
pub struct Cadence {
    /// `on`: also on the host's fixed rhythm. `off`: only when something it perceives changes.
    #[schemars(schema_with = "switch_schema")]
    #[serde(serialize_with = "switch")]
    pub lattice: Lattice,
}

fn switch_schema(_: &mut SchemaGenerator) -> Schema {
    schemars::json_schema!({ "type": "string", "enum": ["on", "off"] })
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde's signature")]
fn switch<S: serde::Serializer>(lattice: &Lattice, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(match lattice {
        Lattice::On => "on",
        Lattice::Off => "off",
    })
}

impl Default for Cadence {
    fn default() -> Self {
        Self {
            lattice: Lattice::Off,
        }
    }
}

impl Default for Choice {
    fn default() -> Self {
        let offered = |act: &str| Entry::Offered(act.to_owned());
        let home = |stay| {
            Entry::WalkTo(WalkTo {
                home: Some(Own::Own),
                stay,
                ..WalkTo::default()
            })
        };
        let tags = |names: &[&str]| {
            names
                .iter()
                .map(|name| Tag::new(*name).expect("a default tag is one"))
                .collect()
        };
        Self {
            act_from: PerMotive {
                company: 1,
                solitude: 1,
                food: 2,
                sleep: 1,
            },
            precedence: vec![
                Motive::Sleep,
                Motive::Food,
                Motive::Solitude,
                Motive::Company,
            ],
            keep_margin_bands: 1,
            unwanted_invitations: Unwanted::Decline,
            serves: PerMotive {
                company: vec![
                    offered("accept-invitation"),
                    offered("join-group-activity"),
                    Entry::Invite(ActivityKind::new("coffee").expect("a default kind is one")),
                    Entry::Approach,
                    Entry::WalkTo(WalkTo {
                        tags: tags(&["cafe", "park"]),
                        shop: Some(Open::Open),
                        stay: true,
                        ..WalkTo::default()
                    }),
                ],
                solitude: vec![
                    offered("leave-group-activity"),
                    offered("end-conversation"),
                    home(false),
                ],
                food: vec![
                    offered("eat"),
                    offered("drink"),
                    Entry::Buy,
                    Entry::MakeRoom,
                    Entry::WalkTo(WalkTo {
                        // The words a town uses: a café, and `shop` for a place that sells (`MODULE_SPEC.md`, `shop_tags`).
                        tags: tags(&["cafe", "shop"]),
                        shop: Some(Open::Open),
                        ..WalkTo::default()
                    }),
                ],
                sleep: vec![offered("sleep-until"), home(true)],
            },
        }
    }
}

impl ModelParameters for DriveParameters {
    fn decode<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(Block)
    }
}

/// A block whose keys each replace a default.
struct Block;

impl<'de> Visitor<'de> for Block {
    type Value = DriveParameters;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a mapping of drive parameters (choice, consult)")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<DriveParameters, A::Error> {
        let mut parameters = DriveParameters::default();
        let mut seen = Seen::default();
        while let Some(key) = map.next_key::<String>()? {
            seen.once::<A::Error>(&key)?;
            match key.as_str() {
                "choice" => parameters.choice = map.next_value()?,
                "consult" => parameters.consult = map.next_value()?,
                _ => return Err(A::Error::unknown_field(&key, &["choice", "consult"])),
            }
        }
        Ok(parameters)
    }
}

/// The keys read so far: a repeated one is refused.
#[derive(Default)]
struct Seen(Vec<String>);

impl Seen {
    fn once<E: DeError>(&mut self, key: &str) -> Result<(), E> {
        if self.0.iter().any(|seen| seen == key) {
            return Err(E::custom(format!("'{key}' is written twice")));
        }
        self.0.push(key.to_owned());
        Ok(())
    }
}

impl<'de> Deserialize<'de> for Cadence {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "lowercase")]
        enum Switch {
            On,
            Off,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Written {
            lattice: Switch,
        }
        let written = Written::deserialize(deserializer)?;
        Ok(Self {
            lattice: match written.lattice {
                Switch::On => Lattice::On,
                Switch::Off => Lattice::Off,
            },
        })
    }
}

impl<'de> Deserialize<'de> for Choice {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(ChoiceBlock)
    }
}

struct ChoiceBlock;

impl<'de> Visitor<'de> for ChoiceBlock {
    type Value = Choice;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "a mapping (act_from, precedence, keep_margin_bands, unwanted_invitations, serves)",
        )
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Choice, A::Error> {
        const KEYS: &[&str] = &[
            "act_from",
            "precedence",
            "keep_margin_bands",
            "unwanted_invitations",
            "serves",
        ];
        let mut choice = Choice::default();
        let mut seen = Seen::default();
        while let Some(key) = map.next_key::<String>()? {
            seen.once::<A::Error>(&key)?;
            match key.as_str() {
                "act_from" => map.next_value_seed(Each(&mut choice.act_from))?,
                "serves" => map.next_value_seed(Each(&mut choice.serves))?,
                "precedence" => choice.precedence = map.next_value::<Precedence>()?.0,
                "keep_margin_bands" => {
                    choice.keep_margin_bands = map.next_value::<Margin>()?.0;
                }
                "unwanted_invitations" => choice.unwanted_invitations = map.next_value()?,
                _ => return Err(A::Error::unknown_field(&key, KEYS)),
            }
        }
        Ok(choice)
    }
}

/// A motive's value as it is written, checked for that motive while the decoder stands on it.
trait Written<'de>: Sized {
    fn next<A: MapAccess<'de>>(motive: Motive, map: &mut A) -> Result<Self, A::Error>;
}

impl<'de> Written<'de> for u8 {
    fn next<A: MapAccess<'de>>(motive: Motive, map: &mut A) -> Result<Self, A::Error> {
        let band = map.next_value::<Self>()?;
        if band < motive.bands() {
            return Ok(band);
        }
        Err(refused(
            &format!("ActFromOutOfRange: {} has no band {band}", motive.slug()),
            &format!("0 … {}", motive.bands() - 1),
        ))
    }
}

impl<'de> Written<'de> for Vec<Entry> {
    fn next<A: MapAccess<'de>>(_: Motive, map: &mut A) -> Result<Self, A::Error> {
        let entries = map.next_value::<Self>()?;
        if entries.len() <= ENTRIES_AT_MOST {
            return Ok(entries);
        }
        Err(refused("too many entries", "at most 16 entries"))
    }
}

/// A map from motives to values, each replacing the default for that motive alone.
struct Each<'a, T>(&'a mut PerMotive<T>);

impl<'de, T: Written<'de>> serde::de::DeserializeSeed<'de> for Each<'_, T> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de, T: Written<'de>> Visitor<'de> for Each<'_, T> {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a mapping from motives (company, solitude, food, sleep)")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        let mut seen = Seen::default();
        while let Some(key) = map.next_key::<String>()? {
            seen.once::<A::Error>(&key)?;
            let motive = known::<A::Error>(&key)?;
            *self.0.of_mut(motive) = T::next(motive, &mut map)?;
        }
        Ok(())
    }
}

/// The motive `slug` names, or `UnknownMotive`.
fn known<E: DeError>(slug: &str) -> Result<Motive, E> {
    Motive::named(slug).ok_or_else(|| {
        refused(
            &format!("UnknownMotive: '{slug}'"),
            "company, solitude, food or sleep",
        )
    })
}

struct Margin(u8);

impl<'de> Deserialize<'de> for Margin {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let margin = u8::deserialize(deserializer)?;
        if margin > MARGIN_AT_MOST {
            return Err(refused("a margin past every band", "0 … 3"));
        }
        Ok(Self(margin))
    }
}

struct Precedence(Vec<Motive>);

impl<'de> Deserialize<'de> for Precedence {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let slugs = Vec::<String>::deserialize(deserializer)?;
        let mut order = Vec::with_capacity(slugs.len());
        for slug in &slugs {
            let motive = known::<D::Error>(slug)?;
            if order.contains(&motive) {
                return Err(refused("a motive written twice", "every motive once"));
            }
            order.push(motive);
        }
        if order.len() != Motive::ALL.len() {
            return Err(refused("a motive left out", "every motive once"));
        }
        Ok(Self(order))
    }
}
