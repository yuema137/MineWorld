//! What a person knows about their own state, in the words of the packs that own it (`DECISIONS.md` `ARC-421`):
//! `With me: Bread, Soup.`, `My money: {0}.`
//!
//! ```text
//! the pack knows      what is so, the sentence that says it, and which people it is about
//! perception knows    which packs the world has enabled, whom the person perceives, and that nobody else
//!                     is told
//! ```
//!
//! This crate understands no sentence. A reader fills in the names, and shows a sentence about other people
//! only to somebody who can do something with it.

use std::collections::BTreeSet;

use mineworld_contracts::{Action, Component, ComponentRecord, EntityId, Wording};
use mineworld_kernel::{World, WorldRead, owned_component};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::interaction::PerceptionProvider;
use crate::system::PresenceSystem;

/// The most sentences a person's [`OwnState`] has: the first, in the order a world composed the packs. A bound
/// against a faulty pack, not a choice of a world.
pub const OWN_LINES: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Voucher {
    Action(mineworld_contracts::ActionTypeId),
    State,
}

impl Voucher {
    fn act<A: Action>() -> Self {
        Self::Action(A::ACTION_TYPE)
    }
    fn state<C: Component>() -> Self {
        let _ = C::COMPONENT_TYPE;
        Self::State
    }
    /// No pack is disabled in the measured worlds.
    fn stands(&self, world: &World) -> bool {
        match self {
            Self::Action(action) => world.systems().provider(action).is_some(),
            Self::State => true,
        }
    }
}

/// One sentence a pack tells a person about their own state, in the first person: `My money: {0}.`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnLine {
    words: Wording,
    by: Voucher,
    about: Option<BTreeSet<EntityId>>,
}

impl OwnLine {
    /// What is so, as the component `C` says it.
    pub fn state<C: Component>(words: Wording) -> Self {
        Self {
            words,
            by: Voucher::state::<C>(),
            about: None,
        }
    }

    /// What is so because of the action `A`.
    pub fn act<A: Action>(words: Wording) -> Self {
        Self {
            words,
            by: Voucher::act::<A>(),
            about: None,
        }
    }

    /// That the sentence is about these people. Without it, it is about the person who is told.
    ///
    /// Perception leaves out everybody the person does not perceive, and the sentence with them when nobody is
    /// left, so a pack cannot tell of somebody who is not there.
    #[must_use]
    pub fn about(mut self, people: impl IntoIterator<Item = EntityId>) -> Self {
        self.about = Some(people.into_iter().collect());
        self
    }

    /// The sentence.
    pub const fn words(&self) -> &Wording {
        &self.words
    }
}

/// `own-state`: the [`OwnLine`]s of a person, disclosed to that person about themself and never stored
/// (`ARC-421`), in the order a world composed the packs, at most [`OWN_LINES`].
///
/// Presence does not declare it, for the reason ARC-417 gives: a declaration would refuse
/// every save made before it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OwnState(pub Vec<ToldLine>);

owned_component! {
    component = OwnState,
    owner = PresenceSystem,
    component_type = "own-state",
    schema_version = 1,
}

/// One sentence of an [`OwnState`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToldLine {
    /// The pack's sentence.
    pub words: Wording,
    /// The people it is about, ascending; empty, and left out, when it is about the person told.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub about: Vec<EntityId>,
}

/// The [`OwnState`] of `person`, who perceives `present`; nothing when no pack has a sentence.
pub(crate) fn own_state(
    world: &World,
    read: &WorldRead<'_>,
    person: EntityId,
    present: &[EntityId],
    providers: &[&dyn PerceptionProvider],
) -> Option<ComponentRecord<Value>> {
    let lines: Vec<ToldLine> = providers
        .iter()
        .flat_map(|provider| provider.own_state(read, person))
        .filter(|line| line.by.stands(world))
        .filter_map(|line| told(line, present))
        .take(OWN_LINES)
        .collect();
    if lines.is_empty() {
        return None;
    }
    let payload = serde_json::to_value(OwnState(lines)).ok()?;
    Some(ComponentRecord::new::<OwnState>(person, payload))
}

/// `line` as it is told, or nothing when it is about people of whom none is here.
fn told(line: OwnLine, present: &[EntityId]) -> Option<ToldLine> {
    let about = match line.about {
        None => Vec::new(),
        Some(people) => {
            let here: Vec<EntityId> = people
                .into_iter()
                .filter(|each| present.contains(each))
                .collect();
            if here.is_empty() {
                return None;
            }
            here
        }
    };
    Some(ToldLine {
        words: line.words,
        about,
    })
}
