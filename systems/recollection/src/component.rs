//! The state this pack owns: one Person's rows, and the rules that add to them and take them away.
//!
//! Everything here is a pure function of the rows, a lesson and the instant of the fact being reduced.
//! Nothing is read by the clock, so between two facts nothing changes: a decision made at any moment,
//! at any thinking rhythm, sees the same rows (E-4).

use std::collections::BTreeMap;

use mineworld_contracts::{EventId, WorldTime};
use mineworld_kernel::owned_component;
use mineworld_presence::lesson::{Lesson, LessonSource, LessonValue, Referent, SlotId};
use serde::{Deserialize, Serialize};

use crate::system::RecollectionSystem;

/// Seconds in a world day.
const DAY: i64 = 86_400;

/// The world day `at` lies in.
pub(crate) const fn day_of(at: WorldTime) -> i64 {
    at.seconds().div_euclid(DAY)
}

/// The value a row held before, and until when it was perceived: one step, no longer chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Before {
    value: LessonValue,
    last_at: WorldTime,
}

impl Before {
    /// The value.
    pub const fn value(&self) -> &LessonValue {
        &self.value
    }

    /// When it was last perceived.
    pub const fn last_at(&self) -> WorldTime {
        self.last_at
    }
}

/// One thing a Person perceived: `subject`'s `slot` (at `key`) was `value`, from `first_at` to `last_at`.
///
/// It says what was perceived and when, never how things are, so it cannot become false.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    subject: Referent,
    slot: SlotId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    key: Option<Referent>,
    value: LessonValue,
    source: LessonSource,
    first_at: WorldTime,
    last_at: WorldTime,
    /// On how many different world days this value was perceived.
    days: u16,
    /// The first and the newest fact; both hold the value.
    cites: [EventId; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    before: Option<Before>,
}

/// What a row is found by.
type Place<'a> = (&'a Referent, &'a SlotId, Option<&'a Referent>);

impl Row {
    fn learned(lesson: Lesson, fact: EventId, at: WorldTime) -> Self {
        Self {
            subject: lesson.subject,
            slot: lesson.slot,
            key: lesson.key,
            value: lesson.value,
            source: lesson.source,
            first_at: at,
            last_at: at,
            days: 1,
            cites: [fact, fact],
            before: None,
        }
    }

    fn place(&self) -> Place<'_> {
        (&self.subject, &self.slot, self.key.as_ref())
    }

    /// The same value again: a new day counts, a second look on one day does not.
    fn again(&mut self, source: LessonSource, fact: EventId, at: WorldTime) {
        if day_of(at) != day_of(self.last_at) {
            self.days = self.days.saturating_add(1);
        }
        self.source = source;
        self.last_at = at;
        self.cites[1] = fact;
    }

    /// Another value: the old one closes, and the days start again.
    fn changed(&mut self, lesson: Lesson, fact: EventId, at: WorldTime) {
        let before = Before {
            value: self.value.clone(),
            last_at: self.last_at,
        };
        *self = Self {
            before: Some(before),
            ..Self::learned(lesson, fact, at)
        };
    }

    /// The row as the lesson it came from, for its owner to word.
    pub(crate) fn lesson(&self) -> Lesson {
        Lesson {
            subject: self.subject.clone(),
            slot: self.slot.clone(),
            key: self.key.clone(),
            value: self.value.clone(),
            source: self.source,
        }
    }

    /// What it is about.
    pub const fn subject(&self) -> &Referent {
        &self.subject
    }

    /// Which question about it this answers.
    pub const fn slot(&self) -> &SlotId {
        &self.slot
    }

    /// The slot's key, when it has one.
    pub const fn key(&self) -> Option<&Referent> {
        self.key.as_ref()
    }

    /// The value perceived.
    pub const fn value(&self) -> &LessonValue {
        &self.value
    }

    /// How the holder came to it.
    pub const fn source(&self) -> LessonSource {
        self.source
    }

    /// When this value was first perceived.
    pub const fn first_at(&self) -> WorldTime {
        self.first_at
    }

    /// When it was last perceived.
    pub const fn last_at(&self) -> WorldTime {
        self.last_at
    }

    /// On how many different world days.
    pub const fn days(&self) -> u16 {
        self.days
    }

    /// The first and the newest fact, which both hold the value.
    pub const fn cites(&self) -> [EventId; 2] {
        self.cites
    }

    /// The value this one replaced.
    pub const fn before(&self) -> Option<&Before> {
        self.before.as_ref()
    }
}

/// What one Person perceived, sorted by subject, slot and key, each at most once.
///
/// Private to this crate: no other System reads what people remember (`docs/CORE_CONCEPTS.md` §4.6
/// rule 2). Tools read [`rows_of`](crate::rows_of); Controllers read the disclosure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Recollection {
    /// The world day the rows whose time was over last left.
    cleared_on: i64,
    rows: Vec<Row>,
}

impl Recollection {
    /// Nothing yet, at `at`.
    pub(crate) const fn beginning(at: WorldTime) -> Self {
        Self {
            cleared_on: day_of(at),
            rows: Vec::new(),
        }
    }

    pub(crate) fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// Whether `at` is on another world day than the last clearing.
    pub(crate) fn is_due(&self, at: WorldTime) -> bool {
        day_of(at) != self.cleared_on
    }

    /// On the first call of a new world day, lets go of every row whose time is over: `held` gives the
    /// days a row is held after it was last perceived.
    pub(crate) fn clear(&mut self, at: WorldTime, held: impl Fn(&Row) -> i64) {
        if !self.is_due(at) {
            return;
        }
        let today = day_of(at);
        self.cleared_on = today;
        self.rows
            .retain(|row| today - day_of(row.last_at) <= held(row));
    }

    /// Takes in one lesson of `fact`.
    pub(crate) fn learn(&mut self, lesson: Lesson, fact: EventId, at: WorldTime) {
        let place = (&lesson.subject, &lesson.slot, lesson.key.as_ref());
        match self.rows.binary_search_by(|row| row.place().cmp(&place)) {
            Ok(found) => {
                let row = &mut self.rows[found];
                if row.value == lesson.value {
                    row.again(lesson.source, fact, at);
                } else {
                    row.changed(lesson, fact, at);
                }
            }
            Err(free) => self.rows.insert(free, Row::learned(lesson, fact, at)),
        }
    }

    /// Lets rows go until at most `most` are left, and says which, in order.
    ///
    /// The slot that holds the most rows gives up its oldest: the most rows, then the first slot id;
    /// the oldest `last_at`, then the first by place. Slots `lasting` answers for give up a row only when
    /// no other slot has one, so a hundred prices never push out a vote.
    pub(crate) fn bound(&mut self, most: usize, lasting: impl Fn(&SlotId) -> bool) -> Vec<Row> {
        let mut dropped = Vec::new();
        while self.rows.len() > most {
            let Some(victim) = self.weakest(&lasting) else {
                break;
            };
            dropped.push(self.rows.remove(victim));
        }
        dropped
    }

    fn weakest(&self, lasting: &impl Fn(&SlotId) -> bool) -> Option<usize> {
        let mut counts: BTreeMap<&SlotId, usize> = BTreeMap::new();
        for row in &self.rows {
            *counts.entry(&row.slot).or_default() += 1;
        }
        let ordinary = counts.keys().any(|slot| !lasting(slot));
        let mut crowded: Option<(&SlotId, usize)> = None;
        for (slot, count) in counts {
            if ordinary && lasting(slot) {
                continue;
            }
            if crowded.is_none_or(|(_, most)| count > most) {
                crowded = Some((slot, count));
            }
        }
        let (slot, _) = crowded?;
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.slot == *slot)
            .min_by_key(|(index, row)| (row.last_at, *index))
            .map(|(index, _)| index)
    }
}

owned_component! {
    component = Recollection,
    owner = RecollectionSystem,
    component_type = "recollection",
    schema_version = 1,
}

#[cfg(test)]
mod tests;
