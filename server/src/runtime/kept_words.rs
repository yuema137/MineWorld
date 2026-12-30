//! The words of the facts a person perceived lately, kept for a controller that comes back (`ARC-396`, #1091).
//!
//! A pack words a fact against the world as it stands right after it, so a history read back later cannot be
//! worded: that world is gone. The world thread was there, though. From the first join that asks for the
//! `perceived` stream, it keeps each fact's wording for that person, whoever drives the seat and whether a
//! connection exists or not, and a later backfill carries it.
//!
//! ```text
//! kept      in this process's memory only: never a fact, never in the save
//! bounded   the newest `HostConfig::words_kept` facts a person perceived, worded or not; an older one is read back unworded
//! ```
//!
//! The bound counts every fact, not every wording, so that from the oldest worded fact of a backfill to its
//! head there are at most that many. A client may hold back a worded fact until its first observation, which
//! comes after the backfill, and the Python SDK holds at most 4 096 facts meanwhile.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use mineworld_contracts::{EntityId, EventId, Wording};

/// Wordings by the fact they are of, for one backfill.
pub(crate) type Words = Arc<BTreeMap<EventId, Wording>>;

/// The kept wordings, by who perceived the fact.
pub(super) struct KeptWords {
    most: usize,
    people: BTreeMap<EntityId, VecDeque<(EventId, Option<Wording>)>>,
}

impl KeptWords {
    /// Keeps nobody's words yet, and later the newest `most` facts of each person followed.
    pub(super) const fn at_most(most: usize) -> Self {
        Self {
            most,
            people: BTreeMap::new(),
        }
    }

    /// Keeps `observer`'s words from now on.
    pub(super) fn follow(&mut self, observer: EntityId) {
        self.people.entry(observer).or_default();
    }

    /// Everybody whose words are kept.
    pub(super) fn followed(&self) -> Vec<EntityId> {
        self.people.keys().copied().collect()
    }

    /// Whether `fact` still has to be kept for `observer`: they are followed and it is newer than the last.
    pub(super) fn lacks(&self, observer: EntityId, fact: EventId) -> bool {
        self.people
            .get(&observer)
            .is_some_and(|facts| facts.back().is_none_or(|(last, _)| *last < fact))
    }

    /// Keeps the wording of `fact`, which `observer` perceived as it was recorded; the oldest beyond the bound
    /// is forgotten. Nothing for somebody who is not followed, or a fact already kept.
    pub(super) fn keep(&mut self, observer: EntityId, fact: EventId, wording: Option<Wording>) {
        if !self.lacks(observer, fact) {
            return;
        }
        if let Some(facts) = self.people.get_mut(&observer) {
            facts.push_back((fact, wording));
            if facts.len() > self.most {
                facts.pop_front();
            }
        }
    }

    /// What is kept for `observer` of the facts after `since`.
    pub(super) fn after(&self, observer: EntityId, since: Option<EventId>) -> Words {
        Arc::new(
            self.people
                .get(&observer)
                .into_iter()
                .flatten()
                .filter(|(fact, _)| since.is_none_or(|since| *fact > since))
                .filter_map(|(fact, wording)| wording.clone().map(|wording| (*fact, wording)))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bound counts unworded facts too, and one person's facts never push out another's.
    #[test]
    fn the_newest_facts_are_kept_worded_or_not_and_for_each_person_apart() {
        let (ada, ben) = (EntityId::from_raw(1), EntityId::from_raw(2));
        let words = || Wording::new("It rained.", vec![]).ok();
        const MOST: u64 = 7;
        let mut kept = KeptWords::at_most(7);
        kept.follow(ada);
        kept.keep(ada, EventId::from_raw(1), words());
        kept.keep(ben, EventId::from_raw(1), words());
        assert!(kept.after(ben, None).is_empty(), "ben is not followed");
        kept.follow(ben);
        kept.keep(ben, EventId::from_raw(2), words());
        for n in 2..=MOST {
            kept.keep(ada, EventId::from_raw(n), None);
        }
        assert_eq!(kept.after(ada, None).len(), 1, "exactly the bound");
        assert!(kept.after(ada, Some(EventId::from_raw(1))).is_empty());
        kept.keep(ada, EventId::from_raw(MOST + 1), words());
        let left: Vec<u64> = kept.after(ada, None).keys().map(|id| id.raw()).collect();
        assert_eq!(left, [MOST + 1]);
        assert_eq!(kept.after(ben, None).len(), 1);
    }
}
