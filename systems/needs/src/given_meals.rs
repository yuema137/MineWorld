//! Usual meal times given to people at a world's beginning (`ARC-401` item 8; `pr-fn-felt-needs.md` §12.4).
//!
//! A world of a few days is over before a habit forms. A run may therefore begin with people who have some
//! already, learned in an earlier world or taken from a survey: a file names them, and genesis states one
//! `usual-meals-given` a person. The save holds the fact, so a replay needs no file. No world file can author
//! one, and nobody in the world is told.
//!
//! ```json
//! { "from": "where these times come from", "people": { "ada": [["07:30", 877], ["18:05:30", 640]], "bo": [] } }
//! ```
//!
//! A person is named by key, a time is a time of day, and a strength is per mille, from
//! [`FADED_BELOW`] to 1 000. An empty list says that the person has no habit.

use std::collections::BTreeMap;
use std::fmt;

use mineworld_contracts::{EntityKey, PersonId, Visibility};
use mineworld_kernel::{Emission, WorldRead};
use serde::Deserialize;
use serde::de::{self, Deserializer, MapAccess, Visitor};

use crate::codec;
use crate::event::UsualMealsGiven;
use crate::usual_meals::{FADED_BELOW, FULL_STRENGTH, MOST_TIMES, UsualTime};

/// The file: every person's usual meal times, by key.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GivenMeals {
    /// Where the times come from, for whoever reads the file.
    #[serde(default)]
    pub from: Option<String>,
    #[serde(deserialize_with = "each_once")]
    people: BTreeMap<EntityKey, Habits>,
}

/// The people of the file; one written twice is refused, not taken from the last entry.
fn each_once<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<EntityKey, Habits>, D::Error> {
    struct People;
    impl<'de> Visitor<'de> for People {
        type Value = BTreeMap<EntityKey, Habits>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("people by key, each with their usual meal times")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut people = BTreeMap::new();
            while let Some((key, habits)) = map.next_entry::<EntityKey, Habits>()? {
                if people.contains_key(&key) {
                    return Err(de::Error::custom(format!("{key} is named twice")));
                }
                people.insert(key, habits);
            }
            Ok(people)
        }
    }
    deserializer.deserialize_map(People)
}

/// One person's times, checked where they are written.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Vec<(String, u16)>")]
struct Habits(Vec<UsualTime>);

impl TryFrom<Vec<(String, u16)>> for Habits {
    type Error = String;

    fn try_from(written: Vec<(String, u16)>) -> Result<Self, String> {
        if written.len() > MOST_TIMES {
            return Err(format!(
                "{} usual meal times, but a person has at most {MOST_TIMES}",
                written.len()
            ));
        }
        let mut times: Vec<UsualTime> = Vec::with_capacity(written.len());
        for (clock, strength) in written {
            let second = second_of_day(&clock)
                .ok_or_else(|| format!("\"{clock}\" is not a time of day, hh:mm or hh:mm:ss"))?;
            let time = UsualTime::new(second, strength).ok_or_else(|| {
                format!("the strength {strength} is not {FADED_BELOW} … {FULL_STRENGTH}")
            })?;
            if times.iter().any(|other| other.second_of_day() == second) {
                return Err(format!("the time {clock} is given twice"));
            }
            times.push(time);
        }
        Ok(Self(times))
    }
}

/// `hh:mm` or `hh:mm:ss`, two digits each, as seconds after midnight.
fn second_of_day(clock: &str) -> Option<u32> {
    let parts: Vec<&str> = clock.split(':').collect();
    if !(2..=3).contains(&parts.len()) {
        return None;
    }
    let mut total = 0;
    for (part, (below, seconds)) in parts.iter().zip([(24, 3_600), (60, 60), (60, 1)]) {
        let digits = part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_digit());
        let value: u32 = part.parse().ok().filter(|value| digits && *value < below)?;
        total += value * seconds;
    }
    Some(total)
}

/// Why a file cannot be given to a world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GivenRefused {
    /// No entity of the world has this key.
    Unknown(EntityKey),
    /// The key is not a person's.
    NotAPerson(EntityKey),
}

impl fmt::Display for GivenRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(key) => write!(f, "this world has nobody named {key}"),
            Self::NotAPerson(key) => write!(f, "{key} is not a person"),
        }
    }
}

impl GivenMeals {
    /// Whether the file says anything about `person`, an empty list included.
    pub fn names(&self, person: &EntityKey) -> bool {
        self.people.contains_key(person)
    }

    /// One `usual-meals-given` a person, in key order: for the end of a new world's genesis, after each person's own
    /// `needs-assigned`, or to compare with what a save was begun with. `read` is that world. Whether the person
    /// has a reserve to be hungry with is checked when genesis is reduced (`src/system.rs`).
    pub fn facts(&self, read: &WorldRead<'_>) -> Result<Vec<Emission>, GivenRefused> {
        self.people
            .iter()
            .map(|(key, habits)| {
                let entity = read
                    .resolve_key(key)
                    .ok()
                    .and_then(|id| read.entity(id))
                    .ok_or_else(|| GivenRefused::Unknown(key.clone()))?;
                let person = PersonId::new(entity.id(), entity.entity_type())
                    .map_err(|_| GivenRefused::NotAPerson(key.clone()))?;
                Ok(Emission::new::<UsualMealsGiven>(
                    codec::encode(&UsualMealsGiven::new(person, habits.0.clone())),
                    Visibility::SystemInternal,
                ))
            })
            .collect()
    }
}
