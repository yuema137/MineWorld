//! Perception: turning a world into one observer's view of it.
//!
//! This is the `INV-13` boundary in executable form. A controller is never handed the world; it is
//! handed an [`Observation`], which is a value listing what was exposed — and this function is what
//! decides the list. Everything it does is therefore a judgement about *what one person may know*,
//! and the judgements are written down here rather than left implicit:
//!
//! ```text
//! entities     the place you are in, and everybody this pack knows to be in it
//! self         where you are, so a controller can decide to move before deciding to act
//! components   what each pack says this observer may know about each of them — asked, never assumed;
//!              and what the observer can do at the places of their own ([`crate::uses`])
//! relations    the present-in edges this pack wrote, for the entities you perceive
//! affordances  what you may attempt, each with the server's verdict (ENGINEERING_RULES §8)
//! events       nothing — see below
//! ```
//!
//! # Why this is a function and not a method on the system
//!
//! Perception is a read. A [`System`](mineworld_kernel::System) is asked four things — install,
//! validate, resolve, react — and none of them is "produce an observation", because an observation
//! changes nothing and belongs to no instant of dispatch. It takes the whole
//! [`World`] rather than a [`WorldRead`] for one reason, and it is the load-bearing one: the
//! affordance answer depends on whether the world still *provides* an action, which is the system
//! registry's answer, not the state's.
//!
//! # What is deliberately not here
//!
//! **Events.** [`Observation::with_events`] exists and this function leaves it empty. Deciding which
//! recorded facts a person learned of means keeping a per-observer position in the log and honouring
//! [`Visibility`](mineworld_contracts::Visibility) over time; that is a perception system's job
//! (S10) and the transport's (S11), and a first cut here would be a second implementation to delete.
//! The events a world emits are visible to whoever dispatched, and the slice this pack belongs to
//! needs no more.
//!
//! **A component this function chose.** A perceived entity carries the component records the packs
//! *asked* for, through [`PerceptionProvider::discloses`], and not one this file selected. Exposing
//! *some* component because it happens to exist is how an observation quietly becomes a window onto
//! everything, and this crate could not make the judgement honestly in any case: it does not know
//! what another pack's state means, who may read it, or how it is encoded. So it asks the owner, per
//! observer and per subject — and then bounds the answer, because *what* may be known is the pack's
//! judgement while *whom a record may be about* is not ([`disclosed`]).

use std::collections::BTreeMap;

use mineworld_contracts::{
    ActionTypeId, Affordance, ComponentRecord, ComponentTypeId, EntityId, Location, Observation,
    PerceivedEntity, Rejection, Relation, SpatialRequirement, WorldTime,
};
use mineworld_kernel::{World, WorldRead};
use serde_json::Value;

use crate::component::Presence;
use crate::interaction::{Offer, PerceptionProvider};
use crate::system::present_in;
use crate::uses::place_uses;

/// What `observer` perceives of `world` at `at`, and what it may attempt.
///
/// Total: an observer this world never allocated, or one this pack knows no location for, perceives
/// nothing and is told so — an empty observation is a legitimate view of a world, and it is the safe
/// answer, because everything exposed has to be added deliberately.
///
/// `providers` are the packs that may contribute to an observation, in the order a world composed
/// them. An offer from a pack whose action is not currently provided by an *enabled* system is
/// dropped, and that check is the kernel's route map rather than a list kept here: disabling a pack
/// removes its affordances from every observation in the world, with no edit to this file (`AC-2`).
/// A disabled pack is likewise not asked what it discloses, because a world does not compose it.
///
/// The payload type is [`Value`] rather than the contract's opaque `Vec<u8>` default. An observation
/// is *read* — by a controller, or by a client with no Rust types at all — while a log is replayed,
/// and `spike/FINDINGS.md` F8.2 measured what a byte payload reaches a client as. That is a
/// serialization choice, not a transport one: no simulation semantics depend on it (`INV-14`), and
/// every pack in this workspace already encodes its own payloads the same way.
pub fn observe(
    world: &World,
    observer: EntityId,
    at: WorldTime,
    providers: &[&dyn PerceptionProvider],
) -> Observation<Value> {
    let read = world.read();
    let here = read.component::<Presence>(observer).map(Presence::location);
    let present = present_with(&read, here);

    let observation = Observation::new(observer, at);
    let observation = match here {
        Some(location) => observation.at_location(location),
        None => observation,
    };
    observation
        .perceiving(perceived(world, &read, here, &present, observer, providers))
        .relating(edges(&read, &present))
        .offering(affordances(
            world, &read, observer, here, &present, providers,
        ))
}

/// Everybody this pack knows to be in the same place as the observer, in [`EntityId`] order —
/// including the observer, because "who is here" is a question with one answer and a special case
/// for oneself is a special case every reader has to remember.
///
/// Ordered by identity rather than by when anybody arrived: iteration order of the component store
/// is by key, so two runs of the same world produce the same list (`AC-12`).
fn present_with(read: &WorldRead<'_>, here: Option<Location>) -> Vec<EntityId> {
    let Some(here) = here else {
        return Vec::new();
    };
    read.components::<Presence>()
        .filter(|(_, presence)| presence.location().place() == here.place())
        .map(|(entity, _)| entity)
        .collect()
}

/// The entities the observation lists: the place itself, then everybody in it.
///
/// The place is included so that an observation is self-contained — a client that was told only
/// "you are in place 7" would have to ask somewhere else what place 7 is, and there is nowhere else
/// to ask. It carries no location of its own, because a place inside itself is nonsense
/// (`contracts/src/observation.rs`).
fn perceived(
    world: &World,
    read: &WorldRead<'_>,
    here: Option<Location>,
    present: &[EntityId],
    observer: EntityId,
    providers: &[&dyn PerceptionProvider],
) -> Vec<PerceivedEntity<Value>> {
    let mut entities = Vec::new();
    if let Some(here) = here
        && let Some(place) = read.entity(here.place().entity_id())
    {
        entities.push(
            PerceivedEntity::new(place.id(), place.entity_type())
                .with_tags(place.tags().clone())
                .with_components(disclosed(world, read, observer, place.id(), providers)),
        );
    }
    for &entity in present {
        let Some(record) = read.entity(entity) else {
            continue;
        };
        let mut components = disclosed(world, read, observer, entity, providers);
        if entity == observer {
            components.extend(place_uses(world, read, observer, providers));
        }
        let perceived = PerceivedEntity::new(record.id(), record.entity_type())
            .with_tags(record.tags().clone())
            .with_components(components);
        entities.push(match read.component::<Presence>(entity) {
            Some(presence) => perceived.at(presence.location()),
            None => perceived,
        });
    }
    entities
}

/// Everything every pack says this observer may know about this subject, in the order a world
/// composed the packs.
///
/// This function decides nothing about *what* may be known — that judgement is the owning pack's,
/// and it is the one thing this crate must not make. It asks, and then it enforces three things
/// about the answers, none of which involves knowing what any component is:
///
/// 1. it asks only about an entity the observation already lists, so a pack cannot be used to learn
///    about somebody the observer does not perceive;
/// 2. it drops a record that is not **about this subject**, whatever the pack said — see below;
/// 3. it drops a record whose owning system this world does not currently have — the same `AC-2`
///    route an offer takes, and decided by the kernel's declaration table rather than by a list kept
///    here.
///
/// # Why (2) is a filter and not a comment
///
/// Without it, a pack returning a record naming a *third party* would have that record attached to
/// the entity being asked about and sent to the client, and `INV-13` would rest on every present and
/// future provider choosing to be honest about the subject — which is the definition of convention,
/// and the opposite of what the invariant asks for. It matters more than a hypothetical because this
/// is extension surface: `ARC-8` makes a Tier 1 pack a WASM component, which is not code this
/// repository wrote.
///
/// A [`ComponentRecord`] carries the entity it is about, so the check costs one comparison and needs
/// no knowledge of the component. A pack that lies therefore discloses **nothing** — it fails closed,
/// which is the same direction every other absence in this module takes.
fn disclosed(
    world: &World,
    read: &WorldRead<'_>,
    observer: EntityId,
    subject: EntityId,
    providers: &[&dyn PerceptionProvider],
) -> Vec<ComponentRecord<Value>> {
    providers
        .iter()
        .flat_map(|provider| provider.discloses(read, observer, subject))
        .filter(|record| record.entity() == subject)
        .filter(|record| owned_by_an_enabled_system(world, record.component_type()))
        .collect()
}

/// Whether the pack that owns this component type is one this world still has.
///
/// The kernel answers: the declaration table says who owns the type, and the system registry says
/// whether that system is enabled. Disabling a pack therefore removes its state from every
/// observation in the world with no edit anywhere — and this function never learns what the component
/// is, exactly as [`affordances`] never learns what an action is.
pub(crate) fn owned_by_an_enabled_system(world: &World, component_type: &ComponentTypeId) -> bool {
    world
        .components()
        .declarations()
        .find(|declaration| declaration.component_type() == component_type)
        .is_some_and(|declaration| world.systems().is_enabled(declaration.owner()))
}

/// The edges this pack wrote about the entities the observer perceives.
///
/// Only this pack's own relation type, and only for perceived entities. Exposing every edge touching
/// them would hand out whoever employs them and whoever they are related to, which is a perception
/// judgement this pack has no standing to make — and `INV-13` is defeated by a perception system
/// that exposes every edge exactly as surely as by one that exposes every entity.
///
/// Already in edge order: the relation store is a `BTreeSet`, so this adds no sort of its own.
fn edges(read: &WorldRead<'_>, present: &[EntityId]) -> Vec<Relation> {
    let relation_type = present_in();
    read.relations_of_type(&relation_type)
        .filter(|relation| present.contains(&relation.from()))
        .cloned()
        .collect()
}

/// Every offer every provider makes, priced by the server.
///
/// Two filters, one evaluation and one restraint, and none of them knows what any action is:
///
/// 1. an action no enabled system provides is not offered at all — the route map decides, which is
///    the same `INV-10` answer dispatch would give the request;
/// 2. what remains is evaluated against the declared requirement by
///    [`SpatialRequirement::evaluate`], the one implementation every system shares, so that an
///    affordance and a dispatch of the same request cannot disagree;
/// 3. an act that a System refuses this person now is unavailable for that System's reason, as dispatch would answer;
/// 4. the verdict travels with its reason, because a client told only *no* can only grey something
///    out, while one told `TooFarAway` can say so.
fn affordances(
    world: &World,
    read: &WorldRead<'_>,
    observer: EntityId,
    here: Option<Location>,
    present: &[EntityId],
    providers: &[&dyn PerceptionProvider],
) -> Vec<Affordance<Value>> {
    // Asked once for each type of act: the answer depends on nothing else of an offer (`ARC-414`).
    let mut restrained: BTreeMap<ActionTypeId, Option<Rejection>> = BTreeMap::new();
    let targets = core::iter::once(None).chain(present.iter().copied().map(Some));
    let mut ranked = Vec::new();
    for target in targets {
        for provider in providers {
            for offer in provider.offers(read, observer, target) {
                if world.systems().provider(offer.action_type()).is_none() {
                    continue;
                }
                let restraint = restrained
                    .entry(offer.action_type().clone())
                    .or_insert_with_key(|action| {
                        world.restrained(observer, action).map(|(_, reason)| reason)
                    });
                ranked.push((
                    offer.category(),
                    verdict(read, here, target, &offer, restraint.as_ref()),
                ));
            }
        }
    }
    // Ordered by the category each pack declares for its action — social, then interaction, then
    // commerce — and never by action name. The sort is stable, so inside one category the order
    // above (target by target, then composition order) is kept, and replay stays comparable
    // (operator ruling 2026-10-20, `pr-s27-g-offer-order.md`).
    ranked.sort_by_key(|(category, _)| *category);
    ranked
        .into_iter()
        .map(|(_, affordance)| affordance)
        .collect()
}

/// The server's answer for one offer: available, or unavailable with the reason.
///
/// An observer this pack knows no location for can still be offered an action that requires nothing
/// of space — a message, a telephone call. Anything else is refused as
/// [`Rejection::PreconditionFailed`] rather than as `TooFarAway`, because no distance was ever
/// established: the world does not know where this person is.
fn verdict(
    read: &WorldRead<'_>,
    here: Option<Location>,
    target: Option<EntityId>,
    offer: &Offer,
    restraint: Option<&Rejection>,
) -> Affordance<Value> {
    let requirement = offer.requirement();
    let there = target
        .and_then(|target| read.component::<Presence>(target))
        .map(Presence::location);
    // As at dispatch: a System that restrains the person first, then the owning pack's own refusal (`ARC-34` note).
    let evaluated = match (restraint.or(offer.refusal()), here) {
        (Some(reason), _) => Err(reason.clone()),
        (None, Some(here)) => requirement.evaluate(&here, there.as_ref(), offer.target_available()),
        (None, None) if requirement == SpatialRequirement::NONE => Ok(()),
        (None, None) => Err(Rejection::PreconditionFailed),
    };
    let affordance = match evaluated {
        Ok(()) => Affordance::available(offer.action_type().clone(), target, requirement),
        Err(reason) => {
            Affordance::unavailable(offer.action_type().clone(), target, requirement, reason)
        }
    };
    // A complete offer's request travels whatever the verdict: a client shown an unavailable choice
    // can still show what it would be. What the payload means is the offering pack's, never this
    // function's (`ARC-34`).
    match offer.payload() {
        Some(payload) => affordance.with_payload(payload.clone()),
        None => affordance,
    }
}
