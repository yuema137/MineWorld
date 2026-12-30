//! A meal as a Process: the world time eating and drinking occupy (`action-duration` D-AD-2).
//!
//! The first `eat` or `drink` of a person not already at a meal starts one `meal` Process; every
//! later one during it adds its item and pushes the end out to that act's instant plus its length,
//! never pulling it in. When the Process falls due the pack ends it and states [`MealEnded`]. Each
//! act's effects — inventory's `items-consumed` or `portion-used`, and whatever needs folds from
//! them — stay at that act's instant; the Process records the activity's extent only.
//!
//! While it lasts the eater is told `I am drinking {0}.` ([`tasting`], `ARC-419`): the last thing they took, by the
//! verb of that thing, since one meal can hold bread and coffee. It is never a fact and never a memory.
//!
//! Nobody else is told: `meal-ended` goes to the eater alone, and nothing about a meal is disclosed
//! to others (`ARC-173`, Q-AD-4).

use mineworld_contracts::{
    EntityId, Event, EventSchemaVersion, EventTypeId, ItemId, PersonId, ProcessId, ProcessTypeId,
    SimDuration, SystemId, Visibility, WordingRef, WorldTime,
};
use mineworld_kernel::{
    Emission, KernelError, Process, ProcessKind, ProcessStart, SystemIdentity, WorldRead, WorldView,
};
use mineworld_presence::OwnLine;
use mineworld_sdk::wording::words;
use serde::{Deserialize, Serialize};

use crate::action::{DRUNK, Drink, EATEN, Eat};
use crate::codec::{encode, state};
use crate::offer::category;
use crate::system::ConsumptionSystem;

/// How long a meal lasts after something is eaten: twenty simulated minutes (Q-AD-3, a compiled
/// default; a section parameter when a world needs another value).
pub const MEAL_LENGTH: SimDuration = SimDuration::from_seconds(20 * 60);

/// How long a meal lasts after something is drunk: ten simulated minutes, so a drink alone is a
/// shorter meal than food (Q-AD-3).
pub const DRINK_LENGTH: SimDuration = SimDuration::from_seconds(10 * 60);

/// The kind of process a meal is, owned — as a type — by [`ConsumptionSystem`], so no other system
/// can extend or end one (`INV-7`).
pub struct MealProcess;

impl ProcessKind for MealProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("meal");
    type Owner = ConsumptionSystem;
}

/// This pack's state for one meal: who eats, and every item eaten or drunk in it, in the order of
/// the acts (an item twice when it was taken twice).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MealState {
    person: PersonId,
    items: Vec<ItemId>,
}

impl MealState {
    /// Who eats.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// What was eaten or drunk, in order.
    pub fn items(&self) -> &[ItemId] {
        &self.items
    }
}

/// `person`'s meal, begun at `started`, is over; `items` is what it was made of, in order. Stated at
/// the Process's end, caused by it, to the eater alone. Not biographical.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MealEnded {
    person: PersonId,
    items: Vec<ItemId>,
    started: WorldTime,
}

impl Event for MealEnded {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("meal-ended");
    const OWNER: SystemId = ConsumptionSystem::ID;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl MealEnded {
    /// Who ate.
    pub const fn person(&self) -> PersonId {
        self.person
    }

    /// What was eaten or drunk, in order.
    pub fn items(&self) -> &[ItemId] {
        &self.items
    }

    /// When the meal began: the instant of its first act.
    pub const fn started(&self) -> WorldTime {
        self.started
    }
}

/// How long one act keeps a meal going: [`MEAL_LENGTH`] for food, [`DRINK_LENGTH`] for a drink.
fn length_of(category: &str) -> SimDuration {
    if category == EATEN {
        MEAL_LENGTH
    } else {
        DRINK_LENGTH
    }
}

/// The meal `person` is at, if any: the one `meal` Process naming them.
pub fn meal_of<'a>(world: &WorldRead<'a>, person: PersonId) -> Option<&'a Process> {
    let who = person.entity_id();
    world.processes().find(|process| {
        *process.process_type() == MealProcess::PROCESS_TYPE && process.participants() == [who]
    })
}

/// What `person` is told they are eating or drinking now; none without a running meal.
pub(crate) fn tasting(world: &WorldRead<'_>, person: EntityId) -> Option<OwnLine> {
    let person = PersonId::new(person, world.entity(person)?.entity_type()).ok()?;
    let meal: MealState = state(meal_of(world, person)?.state_for::<MealProcess>().ok()?)?;
    let last = *meal.items().last()?;
    let kind = WordingRef::Kind(last.entity_id().raw().to_string());
    match category(world, last)? {
        EATEN => words("I am eating {0}.", vec![kind]).map(OwnLine::act::<Eat>),
        DRUNK => words("I am drinking {0}.", vec![kind]).map(OwnLine::act::<Drink>),
        _ => None,
    }
}

/// `person` eats or drinks `item`, of `category`, now: starts their meal, or adds to the one they
/// are at and extends it to now plus this act's length when that is later than its end.
pub(crate) fn partake(
    world: &mut WorldView<'_, ConsumptionSystem>,
    person: PersonId,
    item: ItemId,
    category: &str,
) -> Result<ProcessId, KernelError> {
    let until = WorldTime::from_seconds(world.at().seconds() + length_of(category).seconds());
    let running = match meal_of(&world.read(), person) {
        Some(meal) => Some((
            meal.id(),
            meal.expected_end(),
            state::<MealState>(meal.state_for::<MealProcess>()?),
        )),
        None => None,
    };
    match running {
        None => world.start_process(
            ProcessStart::<MealProcess>::new(encode(&MealState {
                person,
                items: vec![item],
            }))
            .with_participants(vec![person.entity_id()])
            .ending_at(until),
        ),
        Some((id, end, ongoing)) => {
            let mut meal = ongoing.ok_or(KernelError::ProcessNotRunning { process: id })?;
            meal.items.push(item);
            world.set_process_state::<MealProcess>(id, encode(&meal))?;
            if end.is_none_or(|end| end < until) {
                world.reschedule_process::<MealProcess>(id, Some(until))?;
            }
            Ok(id)
        }
    }
}

/// The meal's end: the Process ends, and `meal-ended` is stated to the eater alone.
pub(crate) fn finish(
    world: &mut WorldView<'_, ConsumptionSystem>,
    process: &Process,
) -> Result<Vec<Emission>, KernelError> {
    let meal: MealState =
        state(process.state_for::<MealProcess>()?).ok_or(KernelError::ProcessNotRunning {
            process: process.id(),
        })?;
    world.end_process::<MealProcess>(process.id())?;
    let who = meal.person.entity_id();
    let ended = MealEnded {
        person: meal.person,
        items: meal.items,
        started: process.started(),
    };
    Ok(vec![
        Emission::new::<MealEnded>(encode(&ended), Visibility::Participants)
            .about(vec![who])
            .with_participants(vec![who]),
    ])
}
