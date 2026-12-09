//! What each external seat perceived since its last `through`: presence's audience rule folded over every fact
//! the run records, in log order (`ARC-43`; `pr-ma-3-world-day-budgets.md` §4.3).
//!
//! The same judgement the server's `perceived` stream and `mineworld perceived` make — [`Whereabouts`] advanced
//! fact by fact, [`admits`] asked right after each — kept as one running fold instead of a fresh
//! [`perceived_by`](mineworld_presence::audience::perceived_by) per step, which would read the whole log every 30
//! world seconds. The fold starts at the save's first fact ([`Hearing::catch_up`]), so on a resume it delivers what
//! the memory home has not yet absorbed (the facts after its cursor), exactly as a `join` with `since` does.

use std::collections::BTreeMap;

use mineworld_contracts::{EntityId, EventEnvelope, EventId};
use mineworld_presence::audience::{Whereabouts, admits};
use mineworld_server::wire_fact;

use super::frames::WireFact;

/// The fold, and each external seat's undelivered facts, by roster index.
pub struct Hearing {
    whereabouts: Whereabouts,
    seats: BTreeMap<usize, Heard>,
    through: Option<EventId>,
}

struct Heard {
    observer: EntityId,
    facts: Vec<EventEnvelope>,
}

impl Hearing {
    /// The fold before any fact, for the external seats `observers` (roster index, entity).
    pub fn new(observers: impl IntoIterator<Item = (usize, EntityId)>) -> Self {
        Self {
            whereabouts: Whereabouts::new(),
            seats: observers
                .into_iter()
                .map(|(k, observer)| {
                    (
                        k,
                        Heard {
                            observer,
                            facts: Vec::new(),
                        },
                    )
                })
                .collect(),
            through: None,
        }
    }

    /// Folds the save's log from its first fact, keeping for each seat the facts after its home's cursor (`None`:
    /// every fact it perceived). Called once, before the first step.
    pub fn catch_up(
        &mut self,
        facts: impl Iterator<Item = EventEnvelope>,
        cursors: &BTreeMap<usize, Option<EventId>>,
    ) {
        for fact in facts {
            self.whereabouts.apply(&fact);
            self.through = Some(fact.id());
            for (k, heard) in &mut self.seats {
                let after = cursors
                    .get(k)
                    .copied()
                    .flatten()
                    .is_none_or(|cursor| fact.id() > cursor);
                if after && admits(&self.whereabouts, &fact, heard.observer) {
                    heard.facts.push(fact.clone());
                }
            }
        }
    }

    /// Folds facts the run just recorded (an advance's or a dispatch's), in log order.
    pub fn record(&mut self, facts: &[EventEnvelope]) {
        for fact in facts {
            self.whereabouts.apply(fact);
            self.through = Some(fact.id());
            for heard in self.seats.values_mut() {
                if admits(&self.whereabouts, fact, heard.observer) {
                    heard.facts.push(fact.clone());
                }
            }
        }
    }

    /// Seat `k`'s undelivered facts, in the wire form, and its cursor; the seat then has none undelivered.
    ///
    /// # Errors
    ///
    /// A fact the server's encoder cannot write — impossible for an envelope the contract built, so a defect.
    pub fn take(&mut self, k: usize) -> Result<(Vec<WireFact>, Option<EventId>), String> {
        let facts = self
            .seats
            .get_mut(&k)
            .map(|heard| std::mem::take(&mut heard.facts))
            .unwrap_or_default();
        let wire = facts
            .iter()
            .map(|fact| {
                wire_fact(fact).map(|(event, _)| event).map_err(|error| {
                    format!(
                        "[mineworld] fact {} cannot be written: {error}",
                        fact.id().raw()
                    )
                })
            })
            .collect::<Result<_, _>>()?;
        Ok((wire, self.through))
    }
}
