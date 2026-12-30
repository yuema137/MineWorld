//! The installable system: what it declares, how it decides a meal, and what it offers.

use mineworld_contracts::{
    ActionIntent, EntityId, EntityType, Event, EventTypeId, ItemId, PersonId, Rejection, SystemId,
};
use mineworld_inventory::{InventorySystem, ItemsConsumed, PortionUsed, Portions};
use mineworld_kernel::{
    Emission, KernelError, Process, System, SystemDeclaration, SystemIdentity, SystemVersion,
    WorldRead, WorldView,
};
use mineworld_presence::{Offer, OwnLine, PerceptionProvider};
use mineworld_sdk::SystemPack;

use crate::action::{Drink, Eat};
use crate::codec::read_meal;
use crate::meal::{MealEnded, finish, partake, tasting};
use crate::offer::{category, living_person, meals};

/// Eating and drinking what one carries.
#[derive(Default)]
pub struct ConsumptionSystem;

impl SystemIdentity for ConsumptionSystem {
    const ID: SystemId = SystemId::from_static("consumption");
}

/// Nothing biographical and no section: what the build needs to know about this pack beyond
/// [`System`] is nothing (`DECISIONS.md` `ARC-33`). Meals are thousands of facts that would bury a
/// biography (step-10 QS-49).
impl SystemPack for ConsumptionSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();

    /// `eat` and `drink`, worded by the item kind (FR-1 C6, G-28, `ARC-396`): `eat one {0}`, `drink one {0}`.
    fn word_offer(
        &self,
        offer: &mineworld_contracts::Affordance<serde_json::Value>,
        _observer: EntityId,
        _world: &WorldRead<'_>,
    ) -> Option<mineworld_contracts::Wording> {
        use mineworld_contracts::WordingRef;
        use mineworld_sdk::wording::words;

        let payload = offer.payload()?.clone();
        let kind = |item: mineworld_contracts::ItemId| {
            WordingRef::Kind(item.entity_id().raw().to_string())
        };
        match offer.action_type().as_str() {
            "eat" => {
                let eat: crate::action::Eat = serde_json::from_value(payload).ok()?;
                words("eat one {0}", vec![kind(eat.item())])
            }
            "drink" => {
                let drink: crate::action::Drink = serde_json::from_value(payload).ok()?;
                words("drink one {0}", vec![kind(drink.item())])
            }
            _ => None,
        }
    }
}

/// A refusal of inventory's, reached at resolve. Validation asked the same rule a moment earlier, so
/// reaching it is a defect, reported as the owner's refusal rather than recorded.
fn refused(event_type: EventTypeId, reason: Rejection) -> KernelError {
    KernelError::FactRefusedByOwner {
        system: InventorySystem::ID,
        event_type,
        reason,
    }
}

/// One bite of `item`: the whole unit when it is eaten in one portion, else one portion of `of`
/// (`ARC-375`). Decided from needs' published [`mineworld_needs::portions`], which is one when needs is
/// not installed, the world is unitless, or the kind has no nourishment.
enum Bite {
    Whole,
    Portion(Portions),
}

fn bite(world: &WorldRead<'_>, item: ItemId) -> Bite {
    let of = mineworld_needs::portions(world, item);
    if of == Portions::ONE {
        Bite::Whole
    } else {
        Bite::Portion(of)
    }
}

impl System for ConsumptionSystem {
    /// 2 since food is eaten by the portion (`ARC-375`): it also states `portion-used`. 3 since a meal
    /// is a `meal` Process ending in `meal-ended` (`action-duration` D-AD-2).
    const VERSION: SystemVersion = SystemVersion::new(3);

    /// Depends on inventory, whose facts it states (`ARC-26`). Owns no component; states its own
    /// `meal-ended`.
    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([InventorySystem::ID])
            .providing::<Eat>()
            .providing::<Drink>()
            .emitting::<ItemsConsumed>()
            .emitting::<PortionUsed>()
            .emitting::<MealEnded>()
    }

    /// Whether this meal may happen, in order:
    ///
    /// 1. the payload is an `eat` or a `drink`;
    /// 2. the actor is a living Person and there is no target — `NoSupportedInteraction` otherwise;
    /// 3. the kind's category is the one the action needs: food is eaten, drink drunk, goods neither —
    ///    `NoSupportedInteraction` otherwise;
    /// 4. inventory's own rule for the bite resolve will state: [`mineworld_inventory::admit_consumption`]
    ///    of one intact unit when the kind is eaten whole, [`mineworld_inventory::admit_portion`] when
    ///    it is eaten by the portion.
    fn validate(&self, world: &WorldRead<'_>, intent: &ActionIntent) -> Result<(), Rejection> {
        let (item, wants) = read_meal(intent)?;
        let eater = intent.actor();
        if !living_person(world, eater) || intent.target().is_some() {
            return Err(Rejection::NoSupportedInteraction);
        }
        if category(world, item) != Some(wants) {
            return Err(Rejection::NoSupportedInteraction);
        }
        match bite(world, item) {
            Bite::Whole => mineworld_inventory::admit_consumption(world, eater, item, 1),
            Bite::Portion(of) => {
                mineworld_inventory::admit_portion(world, eater, item, of).map(|_| ())
            }
        }
    }

    /// States exactly one of inventory's facts through its checked constructor — `items-consumed` of one
    /// unit, or `portion-used` of one portion — and nothing else now. The act starts the eater's
    /// `meal` Process, or adds to and extends the one they are at (`src/meal.rs`).
    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let (item, category) =
            read_meal(intent).map_err(|reason| refused(ItemsConsumed::EVENT_TYPE, reason))?;
        let read = world.read();
        let fact = match bite(&read, item) {
            Bite::Whole => mineworld_inventory::consume(&read, intent.actor(), item, 1)
                .map_err(|reason| refused(ItemsConsumed::EVENT_TYPE, reason))?,
            Bite::Portion(of) => mineworld_inventory::use_portion(&read, intent.actor(), item, of)
                .map_err(|reason| refused(PortionUsed::EVENT_TYPE, reason))?,
        };
        let eater = PersonId::new(intent.actor(), EntityType::Person)?;
        partake(world, eater, item, category)?;
        Ok(vec![fact])
    }

    /// The meal's end: the Process ends, and `meal-ended` is stated to the eater alone.
    fn wake(
        &self,
        world: &mut WorldView<'_, Self>,
        process: &Process,
    ) -> Result<Vec<Emission>, KernelError> {
        finish(world, process)
    }
}

impl PerceptionProvider for ConsumptionSystem {
    /// One complete eat or drink per edible or drinkable kind the observer carries (`src/offer.rs`).
    /// Discloses nothing: holdings are inventory's to disclose.
    fn offers(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        target: Option<EntityId>,
    ) -> Vec<Offer> {
        meals(world, observer, target)
    }

    /// What a person is eating or drinking, while the meal lasts (`src/meal.rs`).
    fn own_state(&self, world: &WorldRead<'_>, person: EntityId) -> Vec<OwnLine> {
        tasting(world, person).into_iter().collect()
    }
}
