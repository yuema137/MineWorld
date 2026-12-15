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
use mineworld_kernel::World;
use mineworld_presence::audience::{Whereabouts, admits};
use mineworld_server::{FactReader, Perception, PerceptionContext, wire_fact};

use super::frames::WireFact;

/// The fold, and each external seat's undelivered facts, by roster index.
pub struct Hearing {
    whereabouts: Whereabouts,
    seats: BTreeMap<usize, Heard>,
    through: Option<EventId>,
}

struct Heard {
    observer: EntityId,
    /// In the wire form, worded when they were recorded (`ARC-396`), as the server words a fact it learns.
    facts: Vec<WireFact>,
}

/// `fact` as `reader` is told it.
fn written(fact: &EventEnvelope, reader: FactReader<'_>) -> Result<WireFact, String> {
    wire_fact(fact, reader)
        .map(|(event, _)| event)
        .map_err(|error| {
            format!(
                "[mineworld] fact {} cannot be written: {error}",
                fact.id().raw()
            )
        })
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
    /// every fact it perceived). Called once, before the first step. `live` is given only by a run that has just
    /// begun the world, whose save holds nothing but the genesis it recorded and whose world is the world right after
    /// it — the world as it was at those facts — so they are worded as live facts are (`ARC-396`'s history rule,
    /// the PR ledger's D-14). Without it the facts are history and go unworded, as the server's backfill and
    /// `mineworld perceived` leave them.
    ///
    /// # Errors
    ///
    /// A fact the server's encoder cannot write — impossible for an envelope the contract built, so a defect.
    pub fn catch_up(
        &mut self,
        facts: impl Iterator<Item = EventEnvelope>,
        cursors: &BTreeMap<usize, Option<EventId>>,
        live: Option<(&World, &dyn Perception)>,
    ) -> Result<(), String> {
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
                    let told = match live {
                        Some((world, perception)) => {
                            let context =
                                PerceptionContext::new(world, heard.observer, world.now(), &[]);
                            written(
                                &fact,
                                FactReader::Live {
                                    context: &context,
                                    perception,
                                },
                            )?
                        }
                        None => written(&fact, FactReader::History)?,
                    };
                    heard.facts.push(told);
                }
            }
        }
        Ok(())
    }

    /// Folds facts the run just recorded (an advance's or a dispatch's), in log order, each worded for each seat
    /// that perceives it against `world` as it stands now — the moment the server's `learn` words it (I-FR-3).
    ///
    /// # Errors
    ///
    /// A fact the server's encoder cannot write — impossible for an envelope the contract built, so a defect.
    pub fn record(
        &mut self,
        facts: &[EventEnvelope],
        world: &World,
        perception: &dyn Perception,
    ) -> Result<(), String> {
        for fact in facts {
            self.whereabouts.apply(fact);
            self.through = Some(fact.id());
            for heard in self.seats.values_mut() {
                if admits(&self.whereabouts, fact, heard.observer) {
                    let context = PerceptionContext::new(world, heard.observer, fact.at(), &[]);
                    let reader = FactReader::Live {
                        context: &context,
                        perception,
                    };
                    heard.facts.push(written(fact, reader)?);
                }
            }
        }
        Ok(())
    }

    /// Seat `k`'s undelivered facts, in the wire form, and its cursor; the seat then has none undelivered.
    pub fn take(&mut self, k: usize) -> (Vec<WireFact>, Option<EventId>) {
        let facts = self
            .seats
            .get_mut(&k)
            .map(|heard| std::mem::take(&mut heard.facts))
            .unwrap_or_default();
        (facts, self.through)
    }
}
