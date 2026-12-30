//! The `knows:` section of a person's file, which this pack owns (`ARC-31`, `ARC-400`): whom this person
//! already knows when the world begins, and how well.
//!
//! ```yaml
//! knows:
//!   - { person: daniel-lopez, level: close }
//!   - { person: ana-lopez,    level: friend }
//!   - { person: old-rival,    familiarity: 700, regard: -200 }
//! ```
//!
//! Directed, as `knows` is: a file states what its own person holds about others, so nobody authors
//! another person's mind and a one-sided tie stays possible.

use std::collections::BTreeSet;

use mineworld_authoring::{AuthoredSection, ContentKind, Reference, SectionName, Seeding};
use mineworld_contracts::{EntityId, EntityKey, EntityType, PersonId, Rejection};
use mineworld_kernel::Emission;
use serde::Deserialize;
use serde::de::{DeserializeSeed, Deserializer, Error, SeqAccess, Visitor};

use crate::component::{FAMILIARITY, REGARD};
use crate::event::AcquaintanceAuthored;
use crate::level::Level;
use crate::system::{RelationshipsSystem, code};

/// One person the file's person already knows, as decoded: whom, and the values the tie starts at.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(try_from = "RawTie")]
#[schemars(with = "RawTie")]
pub struct AuthoredTie {
    person: EntityKey,
    familiarity: i32,
    regard: i32,
}

impl AuthoredTie {
    /// Whom the file's person knows.
    pub const fn person(&self) -> &EntityKey {
        &self.person
    }

    /// How well, `0..=1000`.
    pub const fn familiarity(&self) -> i32 {
        self.familiarity
    }

    /// What the file's person thinks of them, `-1000..=1000`.
    pub const fn regard(&self) -> i32 {
        self.regard
    }
}

/// The fields as written: `person`, then either `level` alone or `familiarity` and `regard` together.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct RawTie {
    /// Whom this person already knows: a person key, never their own. The other person's file states the
    /// other direction, if there is one.
    #[schemars(with = "mineworld_authoring::schema::Key")]
    person: EntityKey,
    /// How the tie reads: `close`, `friend`, `friendly` or `acquaintance`. It starts at the lowest values
    /// that read as that level: familiarity / regard 900/600, 600/300, 300/100 and 0/0. These are this
    /// pack's own scale, not measured quantities. Give either this or both numbers.
    #[serde(default)]
    level: Option<Level>,
    /// How well this person knows the other, 0 to 1000. Given together with `regard`, instead of `level`.
    #[serde(default)]
    #[schemars(range(min = 0, max = 1000))]
    familiarity: Option<i32>,
    /// What this person thinks of the other, -1000 to 1000. Given together with `familiarity`.
    #[serde(default)]
    #[schemars(range(min = -1000, max = 1000))]
    regard: Option<i32>,
}

impl TryFrom<RawTie> for AuthoredTie {
    type Error = String;

    fn try_from(raw: RawTie) -> Result<Self, String> {
        let person = raw.person;
        let (familiarity, regard) = match (raw.level, raw.familiarity, raw.regard) {
            (Some(level), None, None) => level.lowest(),
            (None, Some(familiarity), Some(regard)) => (familiarity, regard),
            (Some(_), _, _) => {
                return Err(format!(
                    "'{person}' is given a level and a number: write either `level`, or `familiarity` and \
                     `regard`"
                ));
            }
            (None, None, None) => {
                return Err(format!(
                    "'{person}' needs a `level`, or `familiarity` and `regard`"
                ));
            }
            (None, _, _) => {
                return Err(format!(
                    "'{person}' is given only one of `familiarity` and `regard`: write both"
                ));
            }
        };
        within("familiarity", familiarity, FAMILIARITY)?;
        within("regard", regard, REGARD)?;
        Ok(Self {
            person,
            familiarity,
            regard,
        })
    }
}

fn within(field: &str, value: i32, (least, most): (i32, i32)) -> Result<(), String> {
    if (least..=most).contains(&value) {
        Ok(())
    } else {
        Err(format!("`{field}` is {value}, outside {least} to {most}"))
    }
}

/// Whom this person already knows when the world begins, and how well: this person's side only.
///
/// ```yaml
/// knows:
///   - { person: daniel-lopez, level: close }
///   - { person: old-rival, familiarity: 700, regard: -200 }   # knows well, dislikes
/// ```
///
/// Each person is listed once. More entries than the world's `known_at_most` for this person, or a
/// person an unconditional `acquaint` rule forbids them to know, is refused when the world begins.
#[derive(Debug, Clone, PartialEq, Eq, schemars::JsonSchema)]
#[schemars(transparent, example = serde_json::json!([
    { "person": "daniel-lopez", "level": "close" },
    { "person": "old-rival", "familiarity": 700, "regard": -200 }
]))]
pub struct AuthoredKnows(Vec<AuthoredTie>);

impl AuthoredKnows {
    /// The entries, in the file's order.
    pub fn ties(&self) -> &[AuthoredTie] {
        &self.0
    }
}

/// Decoded entry by entry, so that a person listed twice is refused while the decoder still stands at the
/// second entry and keeps its line and column (the `EntityClasses` precedent).
impl<'de> Deserialize<'de> for AuthoredKnows {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Ties;

        impl<'de> Visitor<'de> for Ties {
            type Value = AuthoredKnows;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("a list of { person, level } or { person, familiarity, regard }")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut seen = BTreeSet::new();
                let mut ties = Vec::new();
                while let Some(tie) = seq.next_element_seed(NotYet(&seen))? {
                    seen.insert(tie.person.clone());
                    ties.push(tie);
                }
                Ok(AuthoredKnows(ties))
            }
        }

        deserializer.deserialize_seq(Ties)
    }
}

/// One entry, refused inside its own decoding when its person is already listed.
struct NotYet<'s>(&'s BTreeSet<EntityKey>);

impl<'de> DeserializeSeed<'de> for NotYet<'_> {
    type Value = AuthoredTie;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<AuthoredTie, D::Error> {
        let tie = AuthoredTie::deserialize(deserializer)?;
        if self.0.contains(&tie.person) {
            return Err(D::Error::custom(format!(
                "'{}' is listed twice",
                tie.person
            )));
        }
        Ok(tie)
    }
}

impl AuthoredSection for RelationshipsSystem {
    /// `knows: [{ person, level }]`.
    const SECTION: SectionName = SectionName::from_static("knows");
    const CARRIED_BY: &'static [ContentKind] = &[ContentKind::Person];

    type Authored = AuthoredKnows;

    /// Everybody listed is a Person; the loader refuses an undeclared key, or a key of another type, by
    /// name before a world exists.
    fn references(authored: &AuthoredKnows) -> Vec<Reference<'_>> {
        authored
            .0
            .iter()
            .map(|tie| Reference {
                key: &tie.person,
                entity_type: EntityType::Person,
            })
            .collect()
    }

    /// One `acquaintance-authored` per entry, in the file's order, about the person whose file it is.
    /// Refused here: a person listed in their own file. What needs the world's configuration — the cap and
    /// the `acquaint` rules — is asked by the reduction, since seeding sees no state.
    fn seed(
        seeding: &Seeding<'_, '_>,
        subject: EntityId,
        authored: &AuthoredKnows,
    ) -> Result<Vec<Emission>, Rejection> {
        let entity_type = seeding
            .world()
            .entity(subject)
            .map(|record| record.entity_type())
            .ok_or(Rejection::PreconditionFailed)?;
        let holder =
            PersonId::new(subject, entity_type).map_err(|_| Rejection::PreconditionFailed)?;
        authored
            .0
            .iter()
            .map(|tie| {
                let counterpart = seeding
                    .resolve(&tie.person, EntityType::Person)
                    .and_then(|id| PersonId::new(id, EntityType::Person).ok())
                    .ok_or(Rejection::PreconditionFailed)?;
                if counterpart == holder {
                    return Err(Rejection::System {
                        code: code::KNOWS_ONESELF,
                        detail: Some(format!("'{}' is this file's own person", tie.person)),
                    });
                }
                Ok(
                    AcquaintanceAuthored::new(holder, counterpart, tie.familiarity, tie.regard)
                        .emission(),
                )
            })
            .collect()
    }
}
