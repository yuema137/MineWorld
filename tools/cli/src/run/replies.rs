//! Reply consults in `mineworld run` (`DECISIONS.md` `ARC-392`; `pr-research-parity.md` §5.2, D-RP-9).
//!
//! ```text
//! hear(facts)          every fact the world records, as it is recorded: for each in-process seat whose model
//!                      says the fact addresses its Person, a reply consult at reply_instant (max(h + 1, the
//!                      line's end), CC-d)
//! next_before(at, k)   the pending reply consults ordered before the loop's next consult (at, k): instant first,
//!                      then roster — time order, ties by roster (the ARC-341 amendment)
//! take(at, k)          a reply consult due at the loop's own (at, k) is merged into it: one consult
//! decided / elapsed    each seat's last deciding consult (lattice or reply): the next one's Consult::elapsed
//! resumed(...)         a resumed run's pending reply consults and last deciding consults, recomputed from the
//!                      pack, the pace and the fact log alone (N1)
//! ```
//!
//! Only seats `run` itself consults get reply consults: an external lockstep seat triggers on lines in its own
//! process (`ARC-383`, Q-MA3b-1), and a seat whose chain ends at `none` is never consulted.

use std::collections::BTreeSet;
use std::sync::Arc;

use mineworld_contracts::{EntityId, EventEnvelope, SimDuration};
use mineworld_decision::{SeatModel, reply_instant, reply_lookback};

/// Where a consult falls in `run`'s order: its instant, then its seat's roster index.
pub(super) type Position = (i64, usize);

/// The reply consults owed and each seat's last deciding consult.
pub(super) struct Replies {
    /// Each seat's Person and model when `run` consults it in-process; `None` otherwise.
    seats: Vec<Option<(EntityId, Arc<dyn SeatModel>)>>,
    /// Reply consults owed, in `run`'s order.
    pending: BTreeSet<Position>,
    /// Each seat's last deciding consult instant, if it has had one.
    decided: Vec<Option<i64>>,
}

impl Replies {
    /// For these seats, in roster order.
    pub(super) fn new(seats: Vec<Option<(EntityId, Arc<dyn SeatModel>)>>) -> Self {
        let decided = vec![None; seats.len()];
        Self {
            seats,
            pending: BTreeSet::new(),
            decided,
        }
    }

    /// Owes a reply consult to every seat a fact addresses, as the world records the facts.
    pub(super) fn hear(&mut self, facts: &[EventEnvelope]) {
        for fact in facts {
            for (k, seat) in self.seats.iter().enumerate() {
                if let Some((observer, model)) = seat
                    && let Some(at) = reply_instant(&**model, *observer, fact)
                {
                    self.pending.insert((at.seconds(), k));
                }
            }
        }
    }

    /// The first reply consult owed strictly before `position`, taken.
    pub(super) fn next_before(&mut self, position: Position) -> Option<Position> {
        let first = *self.pending.first()?;
        (first < position).then(|| {
            self.pending.remove(&first);
            first
        })
    }

    /// Whether a reply consult is owed exactly at `position`, taken: the loop's consult there is that one too.
    pub(super) fn take(&mut self, position: Position) -> bool {
        self.pending.remove(&position)
    }

    /// The world time since seat `k`'s last deciding consult, at `at`: one `pace` for its first.
    pub(super) fn elapsed(&self, k: usize, at: i64, pace: SimDuration) -> SimDuration {
        self.decided
            .get(k)
            .copied()
            .flatten()
            .map_or(pace, |last| SimDuration::from_seconds(at - last))
    }

    /// Seat `k` decided at `at`.
    pub(super) fn decided(&mut self, k: usize, at: i64) {
        if let Some(last) = self.decided.get_mut(k) {
            *last = Some(at);
        }
    }

    /// A resumed run's state at `start`, the position of its first consult, recomputed (N1): a reply consult
    /// is owed when a fact asks for it at or after `start`, and done when before; each seat's last deciding
    /// consult is the later of its last lattice instant before `start` and its last reply consult before it.
    ///
    /// `facts` is the save's log from [`Replies::look_back_from`] on. A consult that asked for nothing leaves no
    /// journal row, and none is needed: everything here is a function of the pack, the pace and the facts.
    pub(super) fn resumed(
        &mut self,
        facts: impl IntoIterator<Item = EventEnvelope>,
        start: Position,
        genesis: i64,
        pace: SimDuration,
    ) {
        for (k, last) in self.decided.iter_mut().enumerate() {
            if self.seats[k].is_none() {
                continue;
            }
            *last = last_lattice_before(start, genesis, k, pace.seconds());
        }
        for fact in facts {
            for (k, seat) in self.seats.iter().enumerate() {
                let Some((observer, model)) = seat else {
                    continue;
                };
                let Some(at) = reply_instant(&**model, *observer, &fact) else {
                    continue;
                };
                let position = (at.seconds(), k);
                if position >= start {
                    self.pending.insert(position);
                } else if self.decided[k].is_none_or(|last| last < at.seconds()) {
                    self.decided[k] = Some(at.seconds());
                }
            }
        }
    }

    /// The earliest instant a fact may have been recorded at and still bear on a resume at `start`: one pace
    /// (every seat's last lattice instant) and the reply look-back before it, which reads the world's longest
    /// line (`longest_line`, the conversation pack's `max_line_duration`, CC-d) and never a constant.
    pub(super) fn look_back_from(
        start: Position,
        pace: SimDuration,
        longest_line: SimDuration,
    ) -> i64 {
        start.0 - pace.seconds() - reply_lookback(longest_line).seconds()
    }
}

/// Seat `k`'s last lattice instant `genesis + k + m·pace` (m ≥ 0) ordered before `start`, if any.
fn last_lattice_before(start: Position, genesis: i64, k: usize, pace: i64) -> Option<i64> {
    let offset = genesis + i64::try_from(k).ok()?;
    let (at, seat) = start;
    // The lattice consult at `at` itself is before `start` only when this seat comes earlier in the roster.
    let bound = if k < seat { at } else { at - 1 };
    (bound >= offset).then(|| offset + (bound - offset) / pace * pace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_lattice_instant_before_a_position_respects_the_roster_at_a_shared_instant() {
        // Seat 2's lattice: 1 002, 1 902, …
        assert_eq!(last_lattice_before((1_002, 3), 1_000, 2, 900), Some(1_002));
        assert_eq!(last_lattice_before((1_002, 2), 1_000, 2, 900), None);
        assert_eq!(last_lattice_before((1_002, 1), 1_000, 2, 900), None);
        assert_eq!(last_lattice_before((1_903, 0), 1_000, 2, 900), Some(1_902));
        assert_eq!(last_lattice_before((1_902, 0), 1_000, 2, 900), Some(1_002));
    }

    /// CC-d c3 (M-12): a resume at any instant from a line's start to its end still reads the line, for every
    /// line the world allows — up to the slowest configured rates' 240 s — at a short pace. A constant look-back
    /// (31 s, say) loses the reply owed to a line longer than the pace plus that constant.
    #[test]
    fn the_look_back_reaches_every_line_whose_reply_is_still_owed() {
        let pace = SimDuration::from_seconds(60);
        for longest in [75, 240] {
            let longest_line = SimDuration::from_seconds(longest);
            for duration in 1..=longest {
                let said_at = 10_000;
                for start in (said_at + 1)..=(said_at + duration) {
                    assert!(
                        Replies::look_back_from((start, 0), pace, longest_line) <= said_at,
                        "a {duration} s line said at {said_at}, resumed at {start}, longest {longest}"
                    );
                }
            }
        }
    }
}
