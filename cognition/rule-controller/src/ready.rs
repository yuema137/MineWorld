//! "Ready for bed", read alike by `rule` and `motivated` from what a person's own body tells them
//! (`pr-ready-for-bed.md` D2; `ARC-419`).
//!
//! `needs` has more than one model of tiredness, and the same number of `tiredness` means something else in
//! each. A body that knows how sleepy its person is apart from having just woken discloses it as
//! `sleepiness.settled_kss_tenths`; then that number and [`ReadyForBed`] decide. Where it is not disclosed, the
//! controller's own level of `tiredness` decides, as it always did. The reader asks for the number and never for
//! the name of a model, so another model that discloses it is served without an edit.

use core::fmt;

use schemars::JsonSchema;
use serde::de::{Error as DeError, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use crate::needs::Felt;

/// The keys of a `ready_for_bed` block.
const KEYS: &[&str] = &["from_kss_tenths", "before", "past_points_per_tenth"];

/// The most entries `before` may list.
const MAX_BEFORE: usize = 8;

/// The most tenths a KSS can lie under a level: the scale runs from 1.0 to 9.0.
const SCALE_TENTHS: u16 = 80;

/// One point of the evening before bed: so many tenths under the level are so many points under "ready".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Before {
    /// Tenths of a KSS under `from_kss_tenths`, 1 … 80.
    #[schemars(range(min = 1, max = 80))]
    pub tenths: u16,
    /// Points under "ready", 1 … 1 000; 60 are an hour of an ordinary evening.
    #[schemars(range(min = 1, max = 1_000))]
    pub points: u16,
}

/// When a person is ready for bed, where their body discloses `settled_kss_tenths`. Every key may be omitted
/// and keeps its default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(extend("required" = Vec::<&str>::new()))]
pub struct ReadyForBed {
    /// The sleepiness, without the inertia of a recent waking, from which a person is ready for bed: tenths
    /// of the Karolinska Sleepiness Scale, 10 … 90. The default, 56, is the published level of falling asleep,
    /// `S + C + U` = 8.38, on that scale (Ingre et al. 2014, *PLOS ONE* 9:e108679). A person sent to bed far under
    /// it lies down before their body would fall asleep; a world whose bodies refuse that would refuse them.
    #[schemars(range(min = 10, max = 90))]
    pub from_kss_tenths: u16,
    /// The hours before bed: points under "ready" for tenths under the level, straight lines between them.
    /// Both numbers rise from entry to entry; nothing falls below the last. By default 100 points an hour and
    /// 40 minutes before bed on an ordinary evening, and 300 five hours before.
    #[schemars(length(min = 1, max = 8))]
    pub before: Vec<Before>,
    /// Points for each tenth above the level, 0 … 100. The default, 9, goes on as the last stretch before the
    /// level rose.
    #[schemars(range(min = 0, max = 100))]
    pub past_points_per_tenth: u16,
}

impl Default for ReadyForBed {
    fn default() -> Self {
        Self {
            from_kss_tenths: 56,
            before: vec![
                Before {
                    tenths: 11,
                    points: 100,
                },
                Before {
                    tenths: 22,
                    points: 300,
                },
            ],
            past_points_per_tenth: 9,
        }
    }
}

impl ReadyForBed {
    /// Whether this is the default block: it is then left out of a decision list's canonical encoding, so a list
    /// that does not set it digests as before.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// The points past "ready" at a settled KSS: 0 at the level, below it less, above it more.
    fn points(&self, settled_kss_tenths: u16) -> i64 {
        let past = i64::from(settled_kss_tenths) - i64::from(self.from_kss_tenths);
        if past >= 0 {
            return past * i64::from(self.past_points_per_tenth);
        }
        let under = -past;
        let (mut tenths, mut points) = (0, 0);
        for next in &self.before {
            let (next_tenths, next_points) = (i64::from(next.tenths), i64::from(next.points));
            if under <= next_tenths {
                // Rounded up, away from "ready": a tenth under the level is never at it.
                let share = (under - tenths) * (next_points - points);
                let length = next_tenths - tenths;
                return -(points + (share + length - 1).div_euclid(length));
            }
            (tenths, points) = (next_tenths, next_points);
        }
        -points
    }
}

/// Points past "ready for bed", 0 or more is ready: from the settled sleepiness and `ready` where the body
/// discloses it, else `tiredness` less the controller's own `linear_level`.
pub fn past_ready(felt: &Felt, ready: &ReadyForBed, linear_level: i64) -> i64 {
    match felt.settled_kss_tenths() {
        Some(settled) => ready.points(settled),
        None => i64::from(felt.tiredness) - linear_level,
    }
}

/// The sentence for settings a decision list set that the holder of `felt` is not driven by (D3): `by_sleepiness`
/// are read only where the body discloses `settled_kss_tenths`, `by_tiredness` only where it does not. Each is a
/// setting's name and whether it differs from its default. [`None`] when nothing set goes unread.
///
/// Somebody asleep is told no sleepiness, so for the sentence alone the disclosed name of the tiredness model
/// counts too; no decision reads it.
pub fn unread(
    felt: &Felt,
    by_sleepiness: &[(&str, bool)],
    by_tiredness: &[(&str, bool)],
) -> Option<String> {
    let idle = if felt.settled_kss_tenths().is_some() || felt.tiredness_model.is_some() {
        by_tiredness
    } else {
        by_sleepiness
    };
    let set: Vec<&str> = idle
        .iter()
        .filter(|(_, set)| *set)
        .map(|(name, _)| *name)
        .collect();
    let model = felt.tiredness_model.as_deref().unwrap_or("linear");
    (!set.is_empty()).then(|| {
        format!(
            "{} not read in this world, whose tiredness model is '{model}'",
            set.join(", ")
        )
    })
}

impl<'de> Deserialize<'de> for ReadyForBed {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(Fields)
    }
}

struct Fields;

impl<'de> Visitor<'de> for Fields {
    type Value = ReadyForBed;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "a ready_for_bed block ({})", KEYS.join(", "))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<ReadyForBed, A::Error> {
        let mut ready = ReadyForBed::default();
        let mut seen: Vec<String> = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            if seen.contains(&key) {
                return Err(A::Error::custom(format!("'{key}' is written twice")));
            }
            match key.as_str() {
                "from_kss_tenths" => {
                    ready.from_kss_tenths = within(&key, map.next_value()?, 10, 90)?;
                }
                "before" => ready.before = rising(map.next_value()?)?,
                "past_points_per_tenth" => {
                    ready.past_points_per_tenth = within(&key, map.next_value()?, 0, 100)?;
                }
                _ => return Err(A::Error::unknown_field(&key, KEYS)),
            }
            seen.push(key);
        }
        Ok(ready)
    }
}

/// A value inside `low ..= high`, or a refusal naming the bound.
fn within<E: DeError>(key: &str, value: i64, low: i64, high: i64) -> Result<u16, E> {
    if value < low || value > high {
        return Err(E::custom(format!("'{key}' is {low} … {high}, not {value}")));
    }
    u16::try_from(value).map_err(E::custom)
}

/// `before` as written, when it has one to [`MAX_BEFORE`] entries within their bounds and rises in both numbers.
fn rising<E: DeError>(before: Vec<Before>) -> Result<Vec<Before>, E> {
    if before.is_empty() || before.len() > MAX_BEFORE {
        return Err(E::custom(format!(
            "'before' lists 1 … {MAX_BEFORE} entries, not {}",
            before.len()
        )));
    }
    let (mut tenths, mut points) = (0, 0);
    for (index, entry) in before.iter().enumerate() {
        within::<E>("tenths", entry.tenths.into(), 1, SCALE_TENTHS.into())?;
        within::<E>("points", entry.points.into(), 1, 1_000)?;
        if entry.tenths <= tenths || entry.points <= points {
            return Err(E::custom(format!(
                "'before' rises in tenths and in points; entry {index} ({}, {}) does not",
                entry.tenths, entry.points
            )));
        }
        (tenths, points) = (entry.tenths, entry.points);
    }
    Ok(before)
}
