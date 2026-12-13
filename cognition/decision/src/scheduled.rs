//! The decision list's `scheduled:` section: acts a seat performs at set world instants, through the
//! world's own offers and judgement (`docs/MODULE_SPEC.md` §4.1; `pr-scheduled-acts.md` §4.1).
//!
//! ```text
//! the pass     each seat entry's keys (seat, acts) by serde; each act's generic keys (day, at, act,
//!              window_minutes) kept with their positions, its other keys gathered as the act's own
//!              fields, each key's position kept
//! the checks   the seat a seat of the roster, once; day, at and window_minutes within bounds; the act
//!              installed and its fields decoded by its adapter; window_minutes below the adapter's
//!              bound; no two acts of one seat at one instant; no two acts of one seat on one
//!              exclusive key (a notice's topic) whose windows [P, P + W] overlap
//! ```
//!
//! The section is read generically: what an act is, and what its fields mean, is its adapter's
//! (`ActAdapter`, installed in `cognition/installed`). What cannot be judged here — an undeclared topic,
//! a seat that may not publish, an instant before the world begins — is the world's to judge when the act
//! fires, or a warning in `mineworld decisions`.

use core::fmt;
use std::collections::BTreeMap;

use mineworld_contracts::{EntityKey, SimDuration, WorldTime};
use serde::Deserialize;
use serde::de::{Deserializer, MapAccess, Visitor};
use serde_json::{Map, Value};
use serde_saphyr::Spanned;

use crate::act::Act;
use crate::format::{Position, Untagged};
use crate::models::Catalog;
use crate::read::{Checker, DecisionsError};

/// A world day, in seconds: `day` is `world_at // DAY` (Q-SA-1).
pub const DAY_SECONDS: i64 = 86_400;

/// The shortest firing window, in minutes.
pub const WINDOW_MIN: u32 = 15;

/// The longest firing window, in minutes: a day.
pub const WINDOW_MAX: u32 = 1_440;

/// The window when an act writes none, in minutes.
pub const WINDOW_DEFAULT: u32 = 60;

/// The keys every act has, whatever its adapter.
pub(crate) const ACT_KEYS: &[&str] = &["day", "at", "act", "window_minutes"];

/// The keys of a `scheduled:` entry, which the schema test holds equal to the schema's.
#[cfg(test)]
pub(crate) const SEAT_KEYS: &[&str] = &["seat", "acts"];

/// One scheduled act, checked: its instant, its window and the decoded act.
#[derive(Debug, Clone, PartialEq)]
pub struct ScheduledEntry {
    /// The absolute world day, `world_at // 86 400`.
    pub day: u32,
    /// The minute of that day, 0 … 1 439 (`at:` as `HH:MM`).
    pub minute: u16,
    /// The firing window, in minutes.
    pub window_minutes: u32,
    /// The act.
    pub act: Act,
    /// Where the act was written.
    pub at: Position,
}

impl ScheduledEntry {
    /// The act's instant `P = day·86 400 + minute·60`.
    pub fn instant(&self) -> WorldTime {
        WorldTime::from_seconds(i64::from(self.day) * DAY_SECONDS + i64::from(self.minute) * 60)
    }

    /// The window `W`, in seconds.
    pub fn window(&self) -> SimDuration {
        SimDuration::from_seconds(i64::from(self.window_minutes) * 60)
    }

    /// Whether `t` lies in the act's firing window `[P, P + W]`, both edges included.
    pub fn covers(&self, t: WorldTime) -> bool {
        let start = self.instant().seconds();
        let seconds = t.seconds();
        start <= seconds && seconds <= start + self.window().seconds()
    }

    /// `at:` as written, `HH:MM`.
    pub fn clock(&self) -> String {
        format!("{:02}:{:02}", self.minute / 60, self.minute % 60)
    }

    /// The window overlaps `other`'s: the two closed intervals share an instant.
    fn overlaps(&self, other: &Self) -> bool {
        let (a, b) = (self.instant().seconds(), other.instant().seconds());
        a <= b + other.window().seconds() && b <= a + self.window().seconds()
    }
}

// ---------------------------------------------------------------------------------------------------
// The pass.

/// One `scheduled:` entry as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawScheduledSeat {
    seat: Spanned<String>,
    #[serde(default)]
    acts: Vec<Spanned<RawAct>>,
}

/// One act as written: its generic keys with their positions, and its own fields gathered as JSON.
pub(crate) struct RawAct {
    day: Option<Spanned<u64>>,
    at: Option<Spanned<String>>,
    act: Option<Spanned<String>>,
    window_minutes: Option<Spanned<u64>>,
    fields: Map<String, Value>,
    /// Where each of the act's own keys was written. A key written twice never gets here: the YAML
    /// decoder refuses a duplicate mapping key itself, at its position.
    keys: BTreeMap<String, Position>,
}

impl<'de> Deserialize<'de> for RawAct {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(RawActVisitor)
    }
}

struct RawActVisitor;

impl<'de> Visitor<'de> for RawActVisitor {
    type Value = RawAct;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "a scheduled act: {} and the act's own fields",
            ACT_KEYS.join(", ")
        )
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RawAct, A::Error> {
        let mut raw = RawAct {
            day: None,
            at: None,
            act: None,
            window_minutes: None,
            fields: Map::new(),
            keys: BTreeMap::new(),
        };
        while let Some(key) = map.next_key::<Spanned<String>>()? {
            let at = Position::from(&key);
            match key.value.as_str() {
                "day" => raw.day = Some(map.next_value()?),
                "at" => raw.at = Some(map.next_value()?),
                "act" => raw.act = Some(map.next_value()?),
                "window_minutes" => raw.window_minutes = Some(map.next_value()?),
                _ => {
                    let value = map.next_value_seed(Untagged)?;
                    raw.keys.insert(key.value.clone(), at);
                    raw.fields.insert(key.value, value);
                }
            }
        }
        Ok(raw)
    }
}

// ---------------------------------------------------------------------------------------------------
// The checks.

impl<C: Catalog> Checker<'_, C> {
    /// Every `scheduled:` entry, checked, by seat; each seat's acts in the order written.
    pub(crate) fn scheduled(
        &self,
        entries: &[Spanned<RawScheduledSeat>],
    ) -> Result<BTreeMap<EntityKey, Vec<ScheduledEntry>>, DecisionsError> {
        let mut section: BTreeMap<EntityKey, Vec<ScheduledEntry>> = BTreeMap::new();
        for (index, entry) in entries.iter().enumerate() {
            let place = format!("scheduled entry {}", index + 1);
            let seat = self.seat(&entry.value.seat, &place)?;
            if section.contains_key(&seat) {
                return self.refuse(
                    Position::from(entry),
                    format!("{place}: a second entry for seat '{seat}'"),
                );
            }
            let mut acts: Vec<ScheduledEntry> = Vec::with_capacity(entry.value.acts.len());
            for (number, act) in entry.value.acts.iter().enumerate() {
                let place = format!("{place} ({seat}), act {}", number + 1);
                let checked = self.act(act, &place)?;
                self.distinct(&acts, &checked, &place)?;
                acts.push(checked);
            }
            section.insert(seat, acts);
        }
        Ok(section)
    }

    fn act(
        &self,
        spanned: &Spanned<RawAct>,
        place: &str,
    ) -> Result<ScheduledEntry, DecisionsError> {
        let raw = &spanned.value;
        let whole = Position::from(spanned);
        let missing = |key: &str| format!("{place}: '{key}' is missing");
        let Some(day) = &raw.day else {
            return self.refuse(whole, missing("day"));
        };
        let Ok(day_value) = u32::try_from(day.value) else {
            return self.refuse(
                Position::from(day),
                format!("{place}: 'day' is 0 … {}, not {}", u32::MAX, day.value),
            );
        };
        let Some(at) = &raw.at else {
            return self.refuse(whole, missing("at"));
        };
        let Some(minute) = clock(&at.value) else {
            return self.refuse(
                Position::from(at),
                format!(
                    "{place}: 'at' is a time of day HH:MM, 00:00 … 23:59, not '{}'",
                    at.value
                ),
            );
        };
        let Some(name) = &raw.act else {
            return self.refuse(whole, missing("act"));
        };
        let window_minutes = match &raw.window_minutes {
            None => WINDOW_DEFAULT,
            Some(window) => match u32::try_from(window.value) {
                Ok(value) if (WINDOW_MIN..=WINDOW_MAX).contains(&value) => value,
                _ => {
                    return self.refuse(
                        Position::from(window),
                        format!(
                            "{place}: 'window_minutes' is {WINDOW_MIN} … {WINDOW_MAX}, not {}",
                            window.value
                        ),
                    );
                }
            },
        };
        let decoded = match C::decode_act(&name.value, &raw.fields) {
            None => {
                return self.refuse(
                    Position::from(name),
                    format!(
                        "{place}: '{}' is not an act this build installs; it installs: {}",
                        name.value,
                        C::listed_acts()
                    ),
                );
            }
            Some(Err(refusal)) => {
                let at = refusal
                    .field
                    .as_ref()
                    .and_then(|field| raw.keys.get(field))
                    .copied()
                    .unwrap_or(whole);
                return self.refuse(at, format!("{place}: {}", refusal.detail));
            }
            Some(Ok(decoded)) => decoded,
        };
        if let Some(below) = decoded.act().window_below()
            && window_minutes >= below
        {
            let at = raw.window_minutes.as_ref().map_or(whole, Position::from);
            return self.refuse(
                at,
                format!(
                    "{place}: 'window_minutes' ({window_minutes}) must be less than {below}, the act's \
                     validity in minutes, so a copy posted earlier in the window is still current at \
                     every later consult in it"
                ),
            );
        }
        Ok(ScheduledEntry {
            day: day_value,
            minute,
            window_minutes,
            act: decoded,
            at: whole,
        })
    }

    /// `checked` against the seat's earlier acts: not at one instant, and not overlapping an act with the
    /// same exclusive key.
    fn distinct(
        &self,
        earlier: &[ScheduledEntry],
        checked: &ScheduledEntry,
        place: &str,
    ) -> Result<(), DecisionsError> {
        for other in earlier {
            if other.instant() == checked.instant() {
                return self.refuse(
                    checked.at,
                    format!(
                        "{place}: another act of this seat (line {}) has the same instant, day {} {}",
                        other.at.line,
                        checked.day,
                        checked.clock()
                    ),
                );
            }
            let key = checked.act.act().exclusive_key();
            if key.is_some()
                && other.act.name() == checked.act.name()
                && other.act.act().exclusive_key() == key
                && other.overlaps(checked)
            {
                return self.refuse(
                    checked.at,
                    format!(
                        "{place}: its window overlaps that of another {} act of this seat on '{}' \
                         (line {}); the newer would supersede the older, and the two could alternate",
                        checked.act.name(),
                        key.unwrap_or_default(),
                        other.at.line
                    ),
                );
            }
        }
        Ok(())
    }
}

/// `HH:MM`, two digits each, as a minute of the day.
fn clock(text: &str) -> Option<u16> {
    let bytes = text.as_bytes();
    if bytes.len() != 5 || bytes[2] != b':' {
        return None;
    }
    let digits = |pair: &[u8]| -> Option<u16> {
        pair.iter().try_fold(0_u16, |value, byte| {
            byte.is_ascii_digit()
                .then(|| value * 10 + u16::from(byte - b'0'))
        })
    };
    let hours = digits(&bytes[0..2])?;
    let minutes = digits(&bytes[3..5])?;
    (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn a_clock_is_two_digits_a_colon_and_two_digits_within_a_day() {
        assert_eq!(clock("00:00"), Some(0));
        assert_eq!(clock("07:30"), Some(450));
        assert_eq!(clock("23:59"), Some(1_439));
        for refused in ["24:00", "7:30", "07:60", "07-30", "07:3a", "", "007:30"] {
            assert_eq!(clock(refused), None, "{refused}");
        }
    }
}
