//! The installable system: what it declares, the facts it reduces, and what it discloses.
//!
//! Every write of the `motives` component folds the balance to the fact's instant first, under the
//! situation and rates in force before the fact, and keeps the bands felt at that instant (D-MT1-5, `ARC-419`):
//!
//! ```text
//! arrived                       a Person without a balance gets `start` at the instant, alone
//! contact_from open / close     each Person the declared paths name: folded, then the episode opened or
//!                               closed (a fact never touches a Person it does not name, M-B)
//! traits-stated, trait-changed  the Person folded, then the rates re-read through the binding
//! the configured section        every balance's rates re-read (the section may follow arrivals)
//! provision-enacted / repealed  for a provision the section names: every balance folded, the set changed,
//!                               the rates re-read (`src/provisions.rs`)
//! ```
//!
//! States no fact while running (I-MT1-2).

use mineworld_attributes_model::{AttributeValue, QualifiedId, TraitChanged, TraitsStated};
use mineworld_contracts::{
    ComponentRecord, EntityId, EntityType, Event, EventEnvelope, SystemId, WorldTime,
};
use mineworld_conversation::{ConversationEnded, ConversationStarted};
use mineworld_governance::{GovernanceConfigured, ProvisionEnacted, ProvisionRepealed};
use mineworld_group_activity::{
    GroupActivityEnded, GroupActivityStarted, JoinedGroupActivity, LeftGroupActivity,
};
use mineworld_kernel::{
    Declarations, Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion,
    WorldRead, WorldView,
};
use mineworld_presence::{Arrived, PerceptionProvider};
use mineworld_sdk::SystemPack;
use mineworld_sdk::interactions;
use serde_json::Value;

use crate::binding::Modulated;
use crate::codec;
use crate::component::{ACTIVITIES_LIMIT, CONVERSATIONS_LIMIT, ContactSet, Motivation, Rates};
use crate::contact::{Change, changes};
use crate::derived::felt_bands;
use crate::disclose::disclosed;
use crate::half_life::scaled;
use crate::interactions::{base_parameters, parameters};
use crate::provisions::{self, Answer};

/// Psychological needs and urges.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MotivationSystem;

impl SystemIdentity for MotivationSystem {
    const ID: SystemId = SystemId::from_static("motivation");
}

impl SystemPack for MotivationSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    mineworld_sdk::interactions!();
}

impl System for MotivationSystem {
    // 2 since `felt_margin` (`ARC-419`): the resolved section it owns changed encoding, and a balance keeps the
    // bands it was last folded with.
    const VERSION: SystemVersion = SystemVersion::new(2);

    /// Depends on nothing in the registry: it hears presence's, attributes', governance's and the contact
    /// facts' owners' facts through their published types (`ARC-28`). Nothing is scheduled: every value
    /// is computed when read (`ARC-86`).
    fn declaration(&self) -> SystemDeclaration {
        interactions::declare::<Self>(
            SystemDeclaration::of::<Self>()
                .owning::<Motivation>()
                .subscribing_to::<Arrived>()
                .subscribing_to::<TraitsStated>()
                .subscribing_to::<TraitChanged>()
                .subscribing_to::<ConversationStarted>()
                .subscribing_to::<ConversationEnded>()
                .subscribing_to::<GroupActivityStarted>()
                .subscribing_to::<GroupActivityEnded>()
                .subscribing_to::<JoinedGroupActivity>()
                .subscribing_to::<LeftGroupActivity>()
                .subscribing_to::<GovernanceConfigured>()
                .subscribing_to::<ProvisionEnacted>()
                .subscribing_to::<ProvisionRepealed>(),
        )
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        interactions::install::<Self>(tables)?;
        tables.component::<Motivation>()
    }

    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        let at = event.at();
        let configured = interactions::reduce(world, event)?;
        if configured {
            refold_all(world, at)?;
            forget_bands(world)?;
        }
        match provisions::react(world, event, configured)? {
            Answer::Done => return Ok(Vec::new()),
            Answer::Changes { provision, enacted } => {
                refold_all(world, at)?;
                provisions::apply(world, provision, enacted)?;
                refold_all(world, at)?;
                return Ok(Vec::new());
            }
            Answer::None => {}
        }
        let kind = event.event_type();
        if *kind == Arrived::EVENT_TYPE {
            let arrived: Arrived = codec::event_payload(event.payload())?;
            arrive(world, arrived.person().entity_id(), at)?;
        } else if *kind == TraitsStated::EVENT_TYPE {
            let stated: TraitsStated = codec::event_payload(event.payload())?;
            refold(world, stated.person.entity_id(), at, &stated.values)?;
        } else if *kind == TraitChanged::EVENT_TYPE {
            let changed: TraitChanged = codec::event_payload(event.payload())?;
            let overlay = [(changed.attribute.clone(), changed.to.clone())];
            refold(world, changed.person.entity_id(), at, &overlay)?;
        } else {
            let contact_from = base_parameters(&world.read()).contact_from;
            for (person, change) in changes(&contact_from, kind, event.payload().payload()) {
                contact(world, person, &change, at)?;
            }
        }
        Ok(Vec::new())
    }
}

/// The rates in force for `person` now: the catalog's, after the provisions in force and the binding.
///
/// # Errors
///
/// An unreadable provisions record.
pub fn rates(read: &WorldRead<'_>, person: EntityId) -> Result<Rates, KernelError> {
    rates_with(read, person, &[])
}

/// [`rates`], with trait values a fact being reduced states read before the stored ones.
fn rates_with(
    read: &WorldRead<'_>,
    person: EntityId,
    overlay: &[(QualifiedId, AttributeValue)],
) -> Result<Rates, KernelError> {
    let found = parameters(read, person)?;
    let half_life = |minutes: u16, parameter| {
        let exponent = found.traits.exponent(read, person, parameter, overlay);
        let seconds = scaled(u64::from(minutes) * 60, exponent).max(1);
        u32::try_from(seconds).unwrap_or(u32::MAX)
    };
    Ok(Rates {
        alone_target: found.alone_target,
        alone_half_life: half_life(found.alone_half_life_minutes, Modulated::AloneHalfLife),
        contact_target: found.contact_target,
        contact_half_life: half_life(found.contact_half_life_minutes, Modulated::ContactHalfLife),
    })
}

/// Whether `entity` is a Person.
fn is_person(read: &WorldRead<'_>, entity: EntityId) -> bool {
    read.entity(entity)
        .is_some_and(|record| record.entity_type() == EntityType::Person)
}

/// A first arrival starts the balance at `start`, alone.
fn arrive(
    world: &mut WorldView<'_, MotivationSystem>,
    person: EntityId,
    at: WorldTime,
) -> Result<(), KernelError> {
    let read = world.read();
    if read.has_component::<Motivation>(person) || !is_person(&read, person) {
        return Ok(());
    }
    let start = parameters(&read, person)?.start;
    let rates = rates(&read, person)?;
    world.insert(person, Motivation::new(start, at, rates))?;
    Ok(())
}

/// `person`'s balance folded to `at` under the old rates, then given the rates in force now.
fn refold(
    world: &mut WorldView<'_, MotivationSystem>,
    person: EntityId,
    at: WorldTime,
    overlay: &[(QualifiedId, AttributeValue)],
) -> Result<(), KernelError> {
    let read = world.read();
    let Some(motivation) = read.component::<Motivation>(person) else {
        return Ok(());
    };
    let felt = felt_bands(motivation, at, &base_parameters(&read));
    let folded = motivation.folded(at, rates_with(&read, person, overlay)?, felt);
    world.insert(person, folded)?;
    Ok(())
}

/// Every balance refolded to `at`.
fn refold_all(
    world: &mut WorldView<'_, MotivationSystem>,
    at: WorldTime,
) -> Result<(), KernelError> {
    let people: Vec<EntityId> = world
        .read()
        .components::<Motivation>()
        .map(|(entity, _)| entity)
        .collect();
    for person in people {
        refold(world, person, at, &[])?;
    }
    Ok(())
}

/// Every balance without its kept bands: the section has just set the thresholds they are read with.
fn forget_bands(world: &mut WorldView<'_, MotivationSystem>) -> Result<(), KernelError> {
    let all: Vec<(EntityId, Motivation)> = world
        .read()
        .components::<Motivation>()
        .map(|(person, motivation)| (person, motivation.clone()))
        .collect();
    for (person, motivation) in all {
        world.insert(person, motivation.unfelt())?;
    }
    Ok(())
}

/// One contact change for one Person the fact names: folded under the old situation, then applied.
fn contact(
    world: &mut WorldView<'_, MotivationSystem>,
    person: EntityId,
    change: &Change,
    at: WorldTime,
) -> Result<(), KernelError> {
    let read = world.read();
    let Some(motivation) = read.component::<Motivation>(person) else {
        return Ok(());
    };
    let felt = felt_bands(motivation, at, &base_parameters(&read));
    let mut folded = motivation.folded(at, motivation.rates(), felt);
    apply(folded.contact_mut(), change);
    world.insert(person, folded)?;
    Ok(())
}

/// A change applied to a contact set, within its limits.
fn apply(set: &mut ContactSet, change: &Change) {
    match change {
        Change::OpenPair(partners) => {
            for partner in partners {
                if set.conversations.len() < CONVERSATIONS_LIMIT
                    || set.conversations.contains(partner)
                {
                    set.conversations.insert(*partner);
                } else {
                    set.ignored = set.ignored.saturating_add(1);
                }
            }
        }
        Change::ClosePair(partners) => {
            for partner in partners {
                set.conversations.remove(partner);
            }
        }
        Change::OpenActivity(activity) => {
            if set.activities.len() < ACTIVITIES_LIMIT || set.activities.contains(activity) {
                set.activities.insert(*activity);
            } else {
                set.ignored = set.ignored.saturating_add(1);
            }
        }
        Change::CloseActivity(activity) => {
            set.activities.remove(activity);
        }
    }
}

impl PerceptionProvider for MotivationSystem {
    /// The `motives` record, to its holder alone (`src/disclose.rs`).
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        disclosed(world, observer, subject)
    }
}
