//! The run-time half: the configured fact, the component it becomes on every Place, and the three
//! lookups a pack makes (`ARC-63` items 6 … 8, `ARC-65`).
//!
//! With no component on the place — the world configures nothing for the pack — every lookup returns
//! the compiled default and reads nothing else, which is what keeps an unconfigured world
//! byte-identical (IL-I1).

use std::collections::BTreeSet;
use std::marker::PhantomData;

use mineworld_authoring::EntityClasses;
use mineworld_contracts::{
    ActionTypeId, Component, ComponentSchemaVersion, ComponentTypeId, EntityId, EntityType, Event,
    EventEnvelope, EventSchemaVersion, EventTypeId, PlaceId, Rejection, SystemId, Visibility,
};
use mineworld_kernel::{
    Declarations, KernelError, OwnedBy, SystemDeclaration, SystemIdentity, WorldRead, WorldView,
};
use serde::{Deserialize, Serialize};

use super::InteractionSection;
use super::condition::Condition;
use super::decl::{Audience, Effect, Role};
use super::resolve::Resolution;
use super::selector::{RoleSubjects, Roles};

/// `<pack>-interactions-configured`: a configured section, resolved, stated once at genesis
/// (`SystemInternal`, no subjects). Its payload is the pack's own encoding of [`Resolved`]; this type
/// only names the event.
#[derive(Debug, Serialize, Deserialize)]
#[serde(bound = "")]
pub struct SectionConfigured<S> {
    #[serde(skip)]
    _pack: PhantomData<fn() -> S>,
}

impl<S: InteractionSection> Event for SectionConfigured<S> {
    const EVENT_TYPE: EventTypeId = S::CONFIGURED;
    const OWNER: SystemId = <S as SystemIdentity>::ID;
    const SCHEMA_VERSION: EventSchemaVersion = S::CONFIGURED_SCHEMA_VERSION;
}

/// `<pack>-interactions`: what a configured section says at one Place — the base and that place's
/// region, with the classes they are decided by. Owned by the section's pack, written only by its
/// reduction of [`SectionConfigured`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(bound = "")]
pub struct Interactions<S: InteractionSection> {
    classes: EntityClasses,
    base: Resolution<S>,
    region: Option<Resolution<S>>,
}

impl<S: InteractionSection> Component for Interactions<S> {
    const COMPONENT_TYPE: ComponentTypeId = S::COMPONENT;
    const OWNER: SystemId = <S as SystemIdentity>::ID;
    const SCHEMA_VERSION: ComponentSchemaVersion = S::COMPONENT_SCHEMA_VERSION;
}

impl<S: InteractionSection> OwnedBy<S> for Interactions<S> {}

impl<S: InteractionSection> Interactions<S> {
    /// The resolution that applies here.
    fn here(&self) -> &Resolution<S> {
        self.region.as_ref().unwrap_or(&self.base)
    }
}

/// Adds the section's component, configured fact and its subscription to a pack's declaration.
pub fn declare<S: InteractionSection>(declaration: SystemDeclaration) -> SystemDeclaration {
    declaration
        .owning::<Interactions<S>>()
        // Stated once at genesis, SystemInternal: nobody perceives a world's configuration (`ARC-61` item 8,
        // `ARC-396`).
        .emitting_internal::<SectionConfigured<S>>()
        .subscribing_to::<SectionConfigured<S>>()
}

/// Installs the section's component table; a pack's `install` calls it.
///
/// # Errors
///
/// The kernel's refusal.
pub fn install<S: InteractionSection>(tables: &mut Declarations<'_, S>) -> Result<(), KernelError> {
    tables.component::<Interactions<S>>()
}

/// Reduces the pack's configured fact into its component on every Place; `Ok(false)` for any other
/// fact. A pack's `react` calls it first.
///
/// # Errors
///
/// The kernel's refusal, or a payload the pack's own codec cannot read.
pub fn reduce<S: InteractionSection>(
    world: &mut WorldView<'_, S>,
    event: &EventEnvelope,
) -> Result<bool, KernelError> {
    if *event.event_type() != S::CONFIGURED {
        return Ok(false);
    }
    let resolved = S::decode(event.payload().payload()).map_err(|_| {
        KernelError::Contract(mineworld_contracts::ContractError::EventTypeMismatch {
            expected: S::CONFIGURED,
            actual: event.event_type().clone(),
        })
    })?;
    let places: Vec<(EntityId, mineworld_contracts::EntityKey)> = world
        .read()
        .entities()
        .filter(|entity| entity.entity_type() == EntityType::Place)
        .map(|entity| (entity.id(), entity.key().clone()))
        .collect();
    for (place, key) in places {
        let region = resolved
            .regions
            .iter()
            .find(|(region, _)| *region == key)
            .map(|(_, resolution)| resolution.clone());
        world.insert(
            place,
            Interactions::<S> {
                classes: resolved.classes.clone(),
                base: resolved.base.clone(),
                region,
            },
        )?;
    }
    Ok(true)
}

/// The type and tags of every entity filling a role, the `place` role filled by `at` when unset.
fn subjects<'w>(read: &WorldRead<'w>, roles: &Roles, at: Option<PlaceId>) -> RoleSubjects<'w> {
    let mut subjects = RoleSubjects::none();
    for role in Role::ALL {
        let entity = roles.get(role).or_else(|| {
            (role == Role::Place)
                .then(|| at.map(PlaceId::entity_id))
                .flatten()
        });
        if let Some(record) = entity.and_then(|entity| read.entity(entity)) {
            subjects = subjects.with(role, record.entity_type(), record.tags());
        }
    }
    subjects
}

/// The section's component at `at`, or — without a place — on any Place (each holds the base).
fn configured<'w, S: InteractionSection>(
    read: &WorldRead<'w>,
    at: Option<PlaceId>,
) -> Option<(&'w Interactions<S>, bool)> {
    match at {
        Some(place) => read
            .component::<Interactions<S>>(place.entity_id())
            .map(|found| (found, true)),
        None => read
            .components::<Interactions<S>>()
            .next()
            .map(|(_, found)| (found, false)),
    }
}

/// Whether the world's list permits `action` for these roles at `at` (`ARC-63` item 8): `Ok`, or
/// `Err(PermissionDenied)`. With nothing configured, `Ok` without reading anything else.
///
/// # Errors
///
/// [`Rejection::PermissionDenied`] when forbidden.
pub fn permits<S: InteractionSection>(
    read: &WorldRead<'_>,
    at: PlaceId,
    action: &ActionTypeId,
    roles: &Roles,
) -> Result<(), Rejection> {
    permits_while::<S>(read, at, action, roles, &BTreeSet::new())
}

/// [`permits`] while the conditions `held` hold (`ARC-384`): a region's conditional rule decides only when
/// its condition is held. With nothing held, exactly [`permits`].
///
/// # Errors
///
/// [`Rejection::PermissionDenied`] when forbidden.
pub fn permits_while<S: InteractionSection>(
    read: &WorldRead<'_>,
    at: PlaceId,
    action: &ActionTypeId,
    roles: &Roles,
    held: &BTreeSet<Condition>,
) -> Result<(), Rejection> {
    let Some((found, _)) = configured::<S>(read, Some(at)) else {
        return Ok(());
    };
    if found.here().permits_while(
        &found.classes,
        action,
        &subjects(read, roles, Some(at)),
        held,
    ) {
        Ok(())
    } else {
        Err(Rejection::PermissionDenied)
    }
}

/// What the world's list says about an action at a place, before any default of the pack's own: the
/// answer [`ruling`] returns, so a pack can tell "a rule said so" from "nothing said so" (`ARC-63` item 8,
/// note of 2026-10-18).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ruling {
    /// The world configures nothing for the pack.
    Unconfigured,
    /// A rule matched: `true` permits. The most specific matching rules decide; a `forbid` among
    /// equals wins.
    Rule(bool),
    /// No rule matched: the section's resolved `default`, `true` (permit) when the world did not say.
    Default(bool),
}

/// What the world's list says about `action` for these roles at `at`, read from the same component with
/// the same precedence as [`permits`]: `permits` is `Ok` exactly when this is `Unconfigured`,
/// `Rule(true)` or `Default(true)`. With nothing configured, [`Ruling::Unconfigured`] without reading
/// anything else.
pub fn ruling<S: InteractionSection>(
    read: &WorldRead<'_>,
    at: PlaceId,
    action: &ActionTypeId,
    roles: &Roles,
) -> Ruling {
    ruling_while::<S>(read, at, action, roles, &BTreeSet::new())
}

/// [`ruling`] while the conditions `held` hold (`ARC-384`). With nothing held, exactly [`ruling`].
pub fn ruling_while<S: InteractionSection>(
    read: &WorldRead<'_>,
    at: PlaceId,
    action: &ActionTypeId,
    roles: &Roles,
    held: &BTreeSet<Condition>,
) -> Ruling {
    let Some((found, _)) = configured::<S>(read, Some(at)) else {
        return Ruling::Unconfigured;
    };
    let here = found.here();
    match here.rule_effect_while(
        &found.classes,
        action,
        &subjects(read, roles, Some(at)),
        held,
    ) {
        Some(effect) => Ruling::Rule(effect == Effect::Permit),
        None => Ruling::Default(here.default == Effect::Permit),
    }
}

/// The pack's parameters for these roles at `at`. With nothing configured, the compiled defaults.
/// Conditional entries are ignored: [`parameters_while`] with no condition holding.
pub fn parameters<S: InteractionSection>(
    read: &WorldRead<'_>,
    at: PlaceId,
    roles: &Roles,
) -> S::Parameters {
    parameters_while::<S>(read, at, roles, &BTreeSet::new())
}

/// The pack's parameters for these roles at `at` while the conditions `held` hold (`ARC-380`): a
/// conditional entry applies only when its condition is in `held`, after the unconditional entries of
/// its specificity. With nothing configured, the compiled defaults; with nothing held, exactly
/// [`parameters`].
pub fn parameters_while<S: InteractionSection>(
    read: &WorldRead<'_>,
    at: PlaceId,
    roles: &Roles,
    held: &BTreeSet<Condition>,
) -> S::Parameters {
    match configured::<S>(read, Some(at)) {
        None => S::Parameters::default(),
        Some((found, _)) => {
            found
                .here()
                .parameters_while(&found.classes, &subjects(read, roles, Some(at)), held)
        }
    }
}

/// Every condition the world's configured section of `S` names (`ARC-380`, `ARC-384`), read from every
/// Place's component: the base, and each place's region, since a region's rules carry conditions of their own
/// and only that place's component holds them. None when nothing is configured or the world has no place.
pub fn conditions<S: InteractionSection>(read: &WorldRead<'_>) -> BTreeSet<Condition> {
    read.components::<Interactions<S>>()
        .flat_map(|(_, found)| core::iter::once(&found.base).chain(found.region.as_ref()))
        .flat_map(|resolution| {
            let parameters = resolution
                .conditional
                .iter()
                .filter_map(|entry| entry.condition.clone());
            let rules = resolution
                .rules
                .iter()
                .filter_map(|rule| rule.condition.clone());
            parameters.chain(rules).collect::<Vec<_>>()
        })
        .collect()
}

/// The pack's parameters for these roles with no place: the base resolution, the place role unfilled
/// (`ARC-63` note of 2026-10-13). With nothing configured, the compiled defaults, reading nothing else.
///
/// Correct for exactly the fields [`InteractionSection::FIELD_ROLES`] keeps from being scoped by a
/// place or set in a region — a decision about a pair or a person, not about where it happens. `roles`
/// should not fill [`Role::Place`].
pub fn parameters_unplaced<S: InteractionSection>(
    read: &WorldRead<'_>,
    roles: &Roles,
) -> S::Parameters {
    parameters_unplaced_while::<S>(read, roles, &BTreeSet::new())
}

/// [`parameters_unplaced`] while the conditions `held` hold, as [`parameters_while`] reads them
/// (`ARC-380`). With nothing held, exactly [`parameters_unplaced`].
pub fn parameters_unplaced_while<S: InteractionSection>(
    read: &WorldRead<'_>,
    roles: &Roles,
    held: &BTreeSet<Condition>,
) -> S::Parameters {
    match configured::<S>(read, None) {
        None => S::Parameters::default(),
        Some((found, _)) => {
            found
                .base
                .parameters_while(&found.classes, &subjects(read, roles, None), held)
        }
    }
}

/// Whether the world's **unconditional** base rules permit `action` for these roles, asked with no place and
/// nothing in force (`ARC-400`): the counterpart of [`parameters_unplaced`]. With nothing configured, `Ok`,
/// the compiled default, reading nothing else.
///
/// Correct only for an action declared `regional: false`, whose rules no place scopes: a region's rules
/// and a rule whose condition would have to hold are not asked. `roles` should not fill [`Role::Place`].
///
/// # Errors
///
/// [`Rejection::PermissionDenied`] when forbidden.
pub fn permits_unplaced<S: InteractionSection>(
    read: &WorldRead<'_>,
    action: &ActionTypeId,
    roles: &Roles,
) -> Result<(), Rejection> {
    let Some((found, _)) = configured::<S>(read, None) else {
        return Ok(());
    };
    if found.base.permits_while(
        &found.classes,
        action,
        &subjects(read, roles, None),
        &BTreeSet::new(),
    ) {
        Ok(())
    } else {
        Err(Rejection::PermissionDenied)
    }
}

/// What a fact's owner states it with, as the world's list routes it (`ARC-65`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Consequence<K> {
    /// The audience, as a [`Visibility`]: the owner's default, or the list's narrowing of it.
    pub visibility: Visibility,
    /// Whether it enters a biography.
    pub biographical: bool,
    /// The pack's knobs.
    pub knobs: K,
}

/// The consequence of `fact` with these roles, at `at` when the fact has a place (without one, the
/// base). With nothing configured, `owner_default`, the compiled biographical flag, default knobs.
pub fn consequence<S: InteractionSection>(
    read: &WorldRead<'_>,
    at: Option<PlaceId>,
    fact: &EventTypeId,
    roles: &Roles,
    owner_default: Visibility,
) -> Consequence<S::Knobs> {
    let compiled = <S as crate::SystemPack>::BIOGRAPHICAL.contains(fact);
    let Some((found, at_place)) = configured::<S>(read, at) else {
        return Consequence {
            visibility: owner_default,
            biographical: compiled,
            knobs: S::Knobs::default(),
        };
    };
    let resolution = if at_place { found.here() } else { &found.base };
    let chosen = resolution.consequence(&found.classes, fact, &subjects(read, roles, at));
    Consequence {
        visibility: narrowed(chosen.audience, owner_default, at),
        biographical: chosen.biography.unwrap_or(compiled),
        knobs: chosen.knobs,
    }
}

/// The visibility an audience means. The section was refused at load if it widened its owner's
/// default, so this only narrows; an audience of a place with no place to name keeps the default.
fn narrowed(
    audience: Option<Audience>,
    owner_default: Visibility,
    at: Option<PlaceId>,
) -> Visibility {
    match audience {
        None => owner_default,
        Some(Audience::Public) => Visibility::Public,
        Some(Audience::Place) => match (&owner_default, at) {
            (Visibility::Place(place), _) => Visibility::Place(*place),
            (_, Some(place)) => Visibility::Place(place),
            (_, None) => owner_default,
        },
        Some(Audience::Participants) => Visibility::Participants,
    }
}
