//! What another pack has closed for a person for a while: the seam through which a state this pack does not know
//! narrows what somebody learns, and what they take part in (`DECISIONS.md` `ARC-408`, `ARC-413`).
//!
//! Some states of a person cut them off from what goes on around them. This pack owns the audience rule
//! ([`crate::audience`]) and must not learn the name of every such state, so the pack that owns the state says when it
//! begins and ends through [`ClosesPeople`], and this pack knows only that something is closed.
//!
//! ```text
//! Closed          what can be closed: a person's senses, or their taking part
//! ClosesPeople    a pack's answer, twice: read from a running world, and read from each fact in log order
//! the catalog     the build's answers, registered once per process (ARC-39, ARC-62)
//! takes_part      whether somebody takes part in what goes on where they are, now; or why not
//! ```
//!
//! # Two readings that must agree
//!
//! A live server starts from a running world and asks [`ClosesPeople::closed_in`]; a resumed stream and an export of a
//! save see facts only and ask [`ClosesPeople::change`] for each. Both give the same answer after every fact, or two
//! readers of one history would disagree about who learned what. So everything a pack's answer depends on is written in
//! the facts that begin and end its state.
//!
//! # A limit for readers inside the simulation
//!
//! A pack that judges a fact while it is being handled takes its [`Whereabouts`](crate::audience::Whereabouts) from the
//! world at that moment. A kind of fact that such a reader judges must therefore not itself close or open anybody:
//! otherwise the answer would depend on which pack handles the fact first.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use mineworld_contracts::{EntityId, EventEnvelope, EventTypeId, RejectionCode, SystemId};
use mineworld_kernel::WorldRead;

/// What a pack may close for a person for a while.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Closed {
    /// They learn only of facts they are a participant or a subject of.
    Senses,
    /// They do not take part in what goes on where they are.
    TakingPart,
}

/// What one fact closes or opens for one person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedChange {
    person: EntityId,
    what: Closed,
    why: Option<RejectionCode>,
}

impl ClosedChange {
    /// `what` is closed for `person` from this fact on, because of `why`.
    pub const fn closes(person: EntityId, what: Closed, why: RejectionCode) -> Self {
        Self {
            person,
            what,
            why: Some(why),
        }
    }

    /// `what` is open again for `person` from this fact on, as far as this pack is concerned.
    pub const fn opens(person: EntityId, what: Closed) -> Self {
        Self {
            person,
            what,
            why: None,
        }
    }

    /// Whom it is about.
    pub const fn person(&self) -> EntityId {
        self.person
    }

    /// What is closed or opened.
    pub const fn what(&self) -> Closed {
        self.what
    }

    /// Why it is closed; [`None`] when this fact opens it.
    pub const fn why(&self) -> Option<&RejectionCode> {
        self.why.as_ref()
    }
}

/// A pack that closes something for people. Pure: its answers depend on the arguments alone.
///
/// Where the pack's own state is absent it answers with nothing, so a world that does not enable the pack is
/// untouched. The pack's `System::install` calls [`require_closers`] first, so a host that never registered the catalog
/// fails by name instead of running with the rule silently missing.
pub trait ClosesPeople: Send + Sync {
    /// The pack that answers.
    fn closed_by(&self) -> SystemId;

    /// What the pack has closed in `world` now, for whom and why: the seed of a fold that starts in a running world.
    fn closed_in(&self, world: &WorldRead<'_>) -> Vec<(EntityId, Closed, RejectionCode)>;

    /// What `fact` closes or opens. Usually nothing.
    fn change(&self, fact: &EventEnvelope) -> Vec<ClosedChange>;

    /// Every kind of fact for which [`change`](Self::change) can answer: what a System that must react to it subscribes
    /// to. A kind left out is a change that such a System never hears of.
    fn kinds(&self) -> Vec<EventTypeId>;

    /// One of the pack's reasons as the person would say it, in the past and without a full stop: "I was asleep".
    /// [`None`] for a code that is not the pack's own.
    fn words(&self, reason: &RejectionCode) -> Option<&'static str>;
}

/// The build's answers, sorted by id: written once per process, by [`register_closers`].
static CATALOG: OnceLock<Vec<Box<dyn ClosesPeople>>> = OnceLock::new();

fn ids(closers: &[Box<dyn ClosesPeople>]) -> Vec<SystemId> {
    closers.iter().map(|closer| closer.closed_by()).collect()
}

/// Registers the packs that close something for people: once per process, before any world is assembled or read
/// (`ARC-62`). The list is sorted by system; the same list again does nothing.
///
/// # Panics
///
/// When the list names one system twice, or a different list was registered before. Each is a defect of the build,
/// found before any world runs (`ARC-39` item 5).
pub fn register_closers(mut closers: Vec<Box<dyn ClosesPeople>>) {
    closers.sort_by_key(|closer| closer.closed_by());
    let offered = ids(&closers);
    if let Some(pair) = offered.windows(2).find(|pair| pair[0] == pair[1]) {
        panic!(
            "register_closers was given two answers for '{}': a build has one per system (DECISIONS.md ARC-62)",
            pair[0]
        );
    }
    let mut pending = Some(closers);
    let registered = CATALOG.get_or_init(|| pending.take().unwrap_or_default());
    if pending.is_none() {
        return;
    }
    let current = ids(registered);
    assert!(
        current == offered,
        "register_closers was called with {offered:?}, but this process already registered {current:?}: one build has \
         one catalog of them (DECISIONS.md ARC-62)"
    );
}

/// The registered answers, by system; none until something registers.
pub fn registered_closers() -> &'static [Box<dyn ClosesPeople>] {
    CATALOG.get().map_or(&[], Vec::as_slice)
}

/// Panics unless `closer` is registered: what a pack that closes something calls first in its `System::install`.
///
/// # Panics
///
/// When nothing was registered, or the registered list does not name `closer`.
pub fn require_closers(closer: &SystemId) {
    assert!(
        registered_closers()
            .iter()
            .any(|registered| registered.closed_by() == *closer),
        "the '{closer}' system closes people's senses, but this process never registered it: a host calls \
         mineworld_presence::register_closers before it installs the pack, as worldpack::compose does (DECISIONS.md \
         ARC-408)"
    );
}

/// Whether `person`'s senses are open in `world` now: no pack has closed them.
///
/// For a pack that addresses the surroundings to each person by name. The audience rule cannot hold such a fact back,
/// because it is addressed to them; so the pack asks this first, and states nothing to somebody who could not notice.
pub fn senses_open(world: &WorldRead<'_>, person: EntityId) -> bool {
    !registered_closers().iter().any(|closer| {
        closer
            .closed_in(world)
            .iter()
            .any(|(who, what, _)| *who == person && *what == Closed::Senses)
    })
}

/// Whether somebody takes part in what goes on where they are: work, walking. Or every reason why not, sorted.
pub type TakesPart = Result<(), Vec<RejectionCode>>;

/// Whether `person` takes part in `world` now. Nothing closed means yes, so without a pack that closes it everybody does.
///
/// # Errors
///
/// The reasons of the packs that have closed it.
pub fn takes_part(world: &WorldRead<'_>, person: EntityId) -> TakesPart {
    answer(
        registered_closers()
            .iter()
            .flat_map(|closer| closed_now(closer.as_ref(), world, person)),
    )
}

/// Whose taking part `fact` changes, each person once.
pub fn taking_part_changed_by(fact: &EventEnvelope) -> BTreeSet<EntityId> {
    registered_closers()
        .iter()
        .flat_map(|closer| closer.change(fact))
        .filter(|change| change.what() == Closed::TakingPart)
        .map(|change| change.person())
        .collect()
}

/// Whether `person` takes part once `fact` has happened, for a System that is handling `fact` in `world`.
///
/// The pack whose fact it is may handle it later than the asking System, so its state in `world` may still be the one
/// before: a pack that `fact` changes for this person is asked through the fact, and every other through the world.
///
/// # Errors
///
/// The reasons of the packs that have it closed after `fact`.
pub fn takes_part_after(
    world: &WorldRead<'_>,
    fact: &EventEnvelope,
    person: EntityId,
) -> TakesPart {
    answer(registered_closers().iter().flat_map(|closer| {
        let told = closer
            .change(fact)
            .into_iter()
            .rfind(|change| change.person() == person && change.what() == Closed::TakingPart);
        match told {
            Some(change) => change.why().cloned().into_iter().collect(),
            None => closed_now(closer.as_ref(), world, person),
        }
    }))
}

/// Why `closer` has `person`'s taking part closed in `world`.
fn closed_now(
    closer: &dyn ClosesPeople,
    world: &WorldRead<'_>,
    person: EntityId,
) -> Vec<RejectionCode> {
    closer
        .closed_in(world)
        .into_iter()
        .filter(|(who, what, _)| *who == person && *what == Closed::TakingPart)
        .map(|(_, _, why)| why)
        .collect()
}

fn answer(reasons: impl Iterator<Item = RejectionCode>) -> TakesPart {
    let reasons: BTreeSet<RejectionCode> = reasons.collect();
    if reasons.is_empty() {
        Ok(())
    } else {
        Err(reasons.into_iter().collect())
    }
}

/// The kinds of fact that can close or open something for somebody: what a System that must react subscribes to with
/// `subscribing_to_kinds`. The set comes from the build, so a build with another such pack refuses its older saves.
pub fn closing_kinds() -> Vec<EventTypeId> {
    registered_closers()
        .iter()
        .flat_map(|closer| closer.kinds())
        .collect()
}

/// The words for `reason`, from the first registered pack that has them; [`None`] when no installed pack does.
pub fn closing_words(reason: &RejectionCode) -> Option<&'static str> {
    registered_closers()
        .iter()
        .find_map(|closer| closer.words(reason))
}
