//! What a person can do at the places that are their own, wherever they are now (`DECISIONS.md` `ARC-417`).
//!
//! The knowledge has two owners: one pack knows that a place is mine, another what may be done there.
//!
//! ```text
//! the pack knows      which places are this person's own, and which component says so
//!                     what this person may do at a place, and the sentence that says it
//! perception knows    which packs the world has enabled, and that nobody else is told
//! ```
//!
//! Neither learns of the other, and this crate understands neither.

use std::collections::BTreeSet;

use mineworld_contracts::{
    Action, ActionTypeId, Component, ComponentRecord, ComponentTypeId, EntityId, PlaceId,
};
use mineworld_kernel::{World, WorldRead, owned_component};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::component::Presence;
use crate::interaction::PerceptionProvider;
use crate::observe::owned_by_an_enabled_system;
use crate::system::PresenceSystem;

/// The most places a person's [`PlaceUses`] lists: the lowest [`PlaceId`]s.
pub const DISCLOSED_PLACES: usize = 8;

/// The most uses it lists of one place: the first, in the order a world composed the packs.
pub const DISCLOSED_USES: usize = 4;

/// The most bytes one use's sentence has. A longer one, one of several lines and an empty one are left out,
/// never cut: a list of places has no room for them, and half a sentence says something else.
pub const USE_WORDS_BYTES: usize = 80;

/// A place a pack knows to be a person's own, and the component it read that from: when the owner of
/// that component is disabled, the place is no longer the person's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnPlace {
    place: PlaceId,
    by: ComponentTypeId,
}

impl OwnPlace {
    /// `place`, as `C` says it.
    pub fn by<C: Component>(place: PlaceId) -> Self {
        Self {
            place,
            by: C::COMPONENT_TYPE,
        }
    }
}

/// One thing a person can do at a place, in the words of the pack that provides it: a whole sentence in
/// the first person, `I can mend shoes there`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Use {
    words: String,
    by: Voucher,
}

/// What stands for a sentence of a pack, a [`Use`] or an [`OwnLine`](crate::OwnLine): it is told while this is
/// enabled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Voucher {
    Action(ActionTypeId),
    State(ComponentTypeId),
}

impl Voucher {
    pub(crate) fn act<A: Action>() -> Self {
        Self::Action(A::ACTION_TYPE)
    }

    pub(crate) fn state<C: Component>() -> Self {
        Self::State(C::COMPONENT_TYPE)
    }

    /// Whether the pack behind it is enabled in `world`: the provider of the action, or the owner of the
    /// component.
    pub(crate) fn stands(&self, world: &World) -> bool {
        match self {
            Self::Action(action) => world.systems().provider(action).is_some(),
            Self::State(component) => owned_by_an_enabled_system(world, component),
        }
    }
}

impl Use {
    /// What the action `A` makes possible there.
    pub fn act<A: Action>(words: impl Into<String>) -> Self {
        Self {
            words: words.into(),
            by: Voucher::act::<A>(),
        }
    }

    /// What is no act, as the component `C` says it.
    pub fn state<C: Component>(words: impl Into<String>) -> Self {
        Self {
            words: words.into(),
            by: Voucher::state::<C>(),
        }
    }

    /// The sentence.
    pub fn words(&self) -> &str {
        &self.words
    }
}

/// `place-uses`: what a person can do at each place of their own, disclosed to that person about themself
/// and never stored (`ARC-417`). Ascending by place, at most [`DISCLOSED_PLACES`] places with
/// [`DISCLOSED_USES`] uses each. Neither the place the person stands in, whose offers speak already, nor a
/// place without a use is listed. Not a permission: the act is still judged when it is attempted.
///
/// Presence does not declare it: what a system declares is compared when a save is opened, so a declaration
/// would refuse every save made before it, for a record that no save holds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PlaceUses(pub Vec<UsesOfPlace>);

owned_component! {
    component = PlaceUses,
    owner = PresenceSystem,
    component_type = "place-uses",
    schema_version = 1,
}

/// One place of a [`PlaceUses`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsesOfPlace {
    /// Where.
    pub place: PlaceId,
    /// What the person can do there, in the order a world composed the packs.
    pub uses: Vec<DisclosedUse>,
}

/// One use of a [`UsesOfPlace`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisclosedUse {
    /// The action it takes; none when it is no act.
    pub action: Option<ActionTypeId>,
    /// The pack's sentence.
    pub words: String,
}

/// The [`PlaceUses`] of `person`, if they have a place of their own elsewhere where they can do something.
pub(crate) fn place_uses(
    world: &World,
    read: &WorldRead<'_>,
    person: EntityId,
    providers: &[&dyn PerceptionProvider],
) -> Option<ComponentRecord<Value>> {
    let here = read
        .component::<Presence>(person)
        .map(|presence| presence.location().place());
    let own: BTreeSet<PlaceId> = providers
        .iter()
        .flat_map(|provider| provider.own_places(read, person))
        .filter(|own| owned_by_an_enabled_system(world, &own.by))
        .map(|own| own.place)
        .filter(|place| Some(*place) != here)
        .collect();
    let listed: Vec<UsesOfPlace> = own
        .into_iter()
        .filter_map(|place| {
            let uses: Vec<DisclosedUse> = providers
                .iter()
                .flat_map(|provider| provider.uses(read, person, place))
                .filter_map(|each| disclosed(world, each))
                .take(DISCLOSED_USES)
                .collect();
            (!uses.is_empty()).then_some(UsesOfPlace { place, uses })
        })
        .take(DISCLOSED_PLACES)
        .collect();
    if listed.is_empty() {
        return None;
    }
    let payload = serde_json::to_value(PlaceUses(listed)).ok()?;
    Some(ComponentRecord::new::<PlaceUses>(person, payload))
}

/// `each` as it is told, or nothing when what vouches for it is not enabled or its sentence does not fit.
fn disclosed(world: &World, each: Use) -> Option<DisclosedUse> {
    if each.words.trim().is_empty()
        || each.words.len() > USE_WORDS_BYTES
        || each.words.contains(char::is_control)
        || !each.by.stands(world)
    {
        return None;
    }
    let action = match each.by {
        Voucher::Action(action) => Some(action),
        Voucher::State(_) => None,
    };
    Some(DisclosedUse {
        action,
        words: each.words,
    })
}
