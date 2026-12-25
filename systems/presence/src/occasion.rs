//! The **host-only scheduling channel** (`DECISIONS.md` `ARC-398`; `ENGINEERING_RULES.md` §23 E-4): how an
//! owner tells a host when something it owns changes for a Person with time alone.
//!
//! E-4 rules that a Person thinks when their own world changes: a fact they perceive, one of their own felt
//! states crossing a band, one of their own Processes ending or Commitments coming due. A fact reaches the
//! host by itself. A band crossing, a shop opening or an invitation expiring does not: nothing is recorded at
//! that instant, so only the owner can say when it is. This trait is where it says so.
//!
//! It sits beside [`PerceptionProvider`](crate::PerceptionProvider) and deliberately not on it: whatever a
//! perception provider returns becomes an Observation, and the instant a band will cross is a prediction no
//! Person can perceive (E-9). A separate trait keeps the instant out of every Observation by construction —
//! one wrong call site on a shared trait would disclose it.
//!
//! ```text
//! owner          answers   the next instant something it owns could change for this Person (a lower bound)
//! host           takes     the minimum over the providers the world installs, and consults the seat there
//! nobody else    sees it   no record, Observation, render, label, prompt, journal row or report line
//! ```

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_kernel::WorldRead;

/// What a System Pack says about when its state changes for a Person with time alone.
///
/// Implemented by the pack's own system type, exactly as [`PerceptionProvider`](crate::PerceptionProvider)
/// is, and built the same way by the installed set (`Capability::occasion_provider`). Handed a
/// [`WorldRead`] and nothing else: answering may read any state and write none.
pub trait OccasionProvider {
    /// A **lower bound** on the next instant strictly after `after` at which something this pack owns, and
    /// that `person` could perceive or be offered, changes with time alone (no new fact): no such change
    /// happens in `(after, returned)`.
    ///
    /// Earlier than the change is harmless — the host consults, the seat sees the same state, and the host
    /// asks again. **Later than a change is a defect**: a seat would see the change first on some other
    /// occasion, at an instant chosen by the host's cadence. An owner that searches within a horizon returns
    /// the horizon when it finds nothing inside it.
    ///
    /// A change is a word, a band, a record or an offer appearing, disappearing or becoming available. A
    /// continuous quantity stated as a number moves almost every second and is not one: its owner
    /// publishes the crossing of its word or band.
    ///
    /// `None`: never, absent new facts — including for a Person the pack holds nothing about.
    ///
    /// **Host-only.** The answer is never put into a component record, an Observation, a disclosure, a
    /// render, a label, a prompt, an MCP tool result, a journal row or a run-report line.
    fn next_occasion(
        &self,
        world: &WorldRead<'_>,
        person: EntityId,
        after: WorldTime,
    ) -> Option<WorldTime>;
}

/// The earliest answer of `providers` for `person` after `after`: what a host schedules the seat's next
/// channel consult at. `None` when no provider expects a change.
pub fn next_occasion(
    providers: &[&dyn OccasionProvider],
    world: &WorldRead<'_>,
    person: EntityId,
    after: WorldTime,
) -> Option<WorldTime> {
    providers
        .iter()
        .filter_map(|provider| provider.next_occasion(world, person, after))
        .min()
}
