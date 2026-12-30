//! The installable system: what it declares, the facts it reduces, and what it discloses.

use mineworld_contracts::{
    Causation, ComponentRecord, EntityId, EntityType, Event, EventEnvelope, EventTypeId,
    LifecycleState, PersonId, Rejection, RejectionCode, SystemId, Visibility, WorldTime,
};
use mineworld_inventory::{ItemsConsumed, PortionUsed};
use mineworld_kernel::{
    Declarations, Emission, KernelError, Process, ProcessStart, System, SystemDeclaration,
    SystemIdentity, SystemVersion, WorldRead, WorldView,
};
use mineworld_needs_facts::{OvercomeBySleep, SleptEnough};
use mineworld_presence::PerceptionProvider;
use mineworld_sdk::SystemPack;
use mineworld_sdk::interactions;
use mineworld_sleep::{FellAsleep, Woke, WokeReason};
use serde_json::Value;

use crate::codec;
use crate::component::{Hunger, Needs, Nourishment};
use crate::disclose::disclosed;
use crate::event::{NeedsAssigned, NourishmentAssigned, StartingHunger, UsualMealsGiven};
use crate::food_energy::Reserve;
use crate::interactions::{HungerModel, NeedsParameters, base_parameters, parameters, rates};
use crate::level::{Level, Mode};
use crate::portion::portion_fed;
use crate::usual_meals::UsualMeals;
use crate::waking::awake_since;
use crate::watch::{
    OvercomeWatch, WatchState, Watched, has_watch, next_due, rested_at, slept_enough,
    waking_rested, watching,
};

/// An authored form of the other hunger model than the world's (`ARC-370`).
pub const MODEL_MISMATCH: RejectionCode = RejectionCode::from_static("needs-model-mismatch");

/// An initial reserve above the person's daily use, which is the reserve's capacity (`ARC-370`).
pub const INITIAL_ENERGY_OUT_OF_RANGE: RejectionCode =
    RejectionCode::from_static("needs-initial-energy-out-of-range");

/// A `portion-used` this pack cannot fold: its `of` is not how this world divides the kind (`ARC-375`).
pub const PORTION_COUNT_DIFFERS: RejectionCode =
    RejectionCode::from_static("needs-portion-count-differs");

/// Usual meal times given to somebody without a kcal reserve: no `needs:`, or a unitless world (`ARC-401`).
pub const NO_RESERVE: RejectionCode = RejectionCode::from_static("needs-usual-meals-no-reserve");

/// Hunger and tiredness.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NeedsSystem;

impl SystemIdentity for NeedsSystem {
    const ID: SystemId = SystemId::from_static("needs");
}

/// What the build needs to know about this pack beyond [`System`] (`DECISIONS.md` `ARC-33`): the
/// `needs:` section it owns (`ARC-31`) and its section of the World's Interaction List (`ARC-63`),
/// which is its configuration. No fact is biographical.
impl SystemPack for NeedsSystem {
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    mineworld_sdk::owns_section!();
    mineworld_sdk::interactions!();
}

impl System for NeedsSystem {
    /// 2 since food energy (`ARC-370`): every component and fact of this pack changed shape. 3 since food
    /// is eaten by the portion (`ARC-375`): `meal_kcal`, and inventory's `portion-used` heard. 4 since
    /// `tiredness_model` (PS-1, Q-PS-12): the resolved section it owns changed encoding. 5 since
    /// `hunger_feeling` (`ARC-401`): the same, and under `meal-swells` [`Needs`] keeps usual meal times.
    /// 6 since `usual-meals-given`: one more fact emitted and heard. 7 since `rested` (`ARC-428`): with it the same
    /// log means other wakings.
    const VERSION: SystemVersion = SystemVersion::new(7);

    /// Depends on nothing in the registry: it hears inventory's `items-consumed` and sleep's
    /// `fell-asleep` and `woke` through their published types (`ARC-28`). Decay is lazy; the one
    /// Process, the overcome watch, exists only where the world sets an overcome limit (PS-1) or `rested`
    /// (`ARC-428`).
    fn declaration(&self) -> SystemDeclaration {
        interactions::declare::<Self>(
            SystemDeclaration::of::<Self>()
                .owning::<Needs>()
                .owning::<Nourishment>()
                .emitting::<NeedsAssigned>()
                .emitting_internal::<NourishmentAssigned>()
                .emitting_internal::<UsualMealsGiven>()
                .subscribing_to::<NeedsAssigned>()
                .subscribing_to::<NourishmentAssigned>()
                .subscribing_to::<UsualMealsGiven>()
                .subscribing_to::<ItemsConsumed>()
                .subscribing_to::<PortionUsed>()
                .subscribing_to::<FellAsleep>()
                .subscribing_to::<Woke>()
                .owning::<Watched>()
                .emitting::<OvercomeBySleep>()
                .emitting_internal::<SleptEnough>(),
        )
    }

    fn install(&self, tables: &mut Declarations<'_, Self>) -> Result<(), KernelError> {
        interactions::install::<Self>(tables)?;
        tables.component::<Needs>()?;
        tables.component::<Nourishment>()?;
        tables.component::<Watched>()
    }

    /// The only writes of this pack's state (SD-Nb-6); each folds first, at the fact's instant:
    ///
    /// - `needs-assigned` inserts [`Needs`] at the fact's instant, awake; `nourishment-assigned`
    ///   inserts [`Nourishment`] on the item kind. Each is first checked against the world's hunger
    ///   model and, for a reserve, the person's daily use: at genesis a contradiction is the author's
    ///   ([`KernelError::InvalidGenesisContent`]), otherwise a stating system's
    ///   ([`KernelError::FactRefusedByOwner`]);
    /// - `usual-meals-given` sets the usual meal times of a person with a reserve; of anybody else it is
    ///   refused as above ([`NO_RESERVE`]);
    /// - `items-consumed` by a person with needs, when `eating` restores hunger: a unitless person's
    ///   hunger falls by the kind's `hunger` × count; a reserve rises by its `energy_kcal` × count,
    ///   capped. A kind with none, or with 0, writes nothing. Under `meal-swells` the act also teaches the
    ///   person's usual meal times (`src/usual_meals.rs`), as `portion-used` does;
    /// - `portion-used` (`ARC-375`) by a food-energy person: the reserve rises by portion `j = of −
    ///   left`'s kcal, capped; an `of` that is not the kind's portion count is refused
    ///   ([`PORTION_COUNT_DIFFERS`]);
    /// - `fell-asleep` and `woke` bring the needs to the instant and turn their mode; where the world
    ///   sets an overcome limit or `rested`, `needs-assigned` also starts the person's overcome watch, and
    ///   `fell-asleep` and `woke` set when it is next due (`src/watch.rs`).
    ///
    /// A fact about anybody without [`Needs`] writes nothing. States nothing: only the watch's
    /// [`wake`](System::wake) states `overcome-by-sleep` and `slept-enough`.
    fn react(
        &self,
        world: &mut WorldView<'_, Self>,
        event: &EventEnvelope,
    ) -> Result<Vec<Emission>, KernelError> {
        if interactions::reduce(world, event)? {
            return Ok(Vec::new());
        }
        let kind = event.event_type();
        let at = event.at();
        if *kind == NeedsAssigned::EVENT_TYPE {
            let assigned: NeedsAssigned = codec::event_payload(event.payload())?;
            let person = assigned.person().entity_id();
            let hunger = starting(&world.read(), event, person, assigned.hunger())?;
            let three = parameters(&world.read(), person).tiredness_model
                == crate::interactions::TirednessModel::ThreeProcess;
            world.insert(
                person,
                Needs::assigned(hunger, assigned.tiredness(), at, three),
            )?;
            watch_from(world, person, at)?;
        } else if *kind == NourishmentAssigned::EVENT_TYPE {
            let assigned: NourishmentAssigned = codec::event_payload(event.payload())?;
            let item = assigned.item().entity_id();
            agrees(&world.read(), event, item, assigned.nourishment())?;
            world.insert(item, assigned.nourishment().clone())?;
        } else if *kind == UsualMealsGiven::EVENT_TYPE {
            let given: UsualMealsGiven = codec::event_payload(event.payload())?;
            let needs = accustomed(&world.read(), event, &given)?;
            world.insert(given.person().entity_id(), needs)?;
        } else if *kind == ItemsConsumed::EVENT_TYPE {
            let consumed: ItemsConsumed = codec::event_payload(event.payload())?;
            if let Some(needs) = fed(&world.read(), &consumed, at)? {
                world.insert(consumed.holder(), needs)?;
            }
        } else if *kind == PortionUsed::EVENT_TYPE {
            let used: PortionUsed = codec::event_payload(event.payload())?;
            if let Some(needs) = fed_portion(&world.read(), &used, at)? {
                world.insert(used.holder(), needs)?;
            }
        } else if *kind == FellAsleep::EVENT_TYPE {
            let fell: FellAsleep = codec::event_payload(event.payload())?;
            let person = fell.person().entity_id();
            turn(world, person, Mode::Asleep, at)?;
            let read = world.read();
            let watched = read.component::<Watched>(person).copied();
            let needs = read.component::<Needs>(person).copied();
            if let (Some(watched), Some(needs)) = (watched, needs) {
                // Asleep, sleepiness is not rated: the watch waits until they have slept enough, or for the waking.
                let due = next_due(&needs, at, at, &parameters(&read, person));
                world.reschedule_process::<OvercomeWatch>(watched.process(), due)?;
            }
        } else if *kind == Woke::EVENT_TYPE {
            let woke: Woke = codec::event_payload(event.payload())?;
            let person = woke.person().entity_id();
            turn(world, person, Mode::Awake, at)?;
            rearm_after_waking(world, person, woke.reason(), at)?;
        }
        Ok(Vec::new())
    }

    /// The overcome watch falls due (D-PS1-4): a living Person, awake, whose raw KSS is at the world's
    /// limit now is overcome — `overcome-by-sleep`, to them alone — and the watch is re-armed after the
    /// refractory in case nothing puts them to sleep (`sleep`'s `fell-asleep` sets it anew). Asleep and slept
    /// enough (`ARC-428`), `slept-enough` is stated, and the watch waits for `sleep`'s `woke`. Otherwise it
    /// predicts again. A watch whose person has no needs, or is no longer a living Person, ends.
    fn wake(
        &self,
        world: &mut WorldView<'_, Self>,
        process: &Process,
    ) -> Result<Vec<Emission>, KernelError> {
        let state: WatchState = codec::state(process.state_for::<OvercomeWatch>()?).ok_or(
            KernelError::ProcessNotRunning {
                process: process.id(),
            },
        )?;
        let id = process.id();
        let person = state.person().entity_id();
        let read = world.read();
        let now = read.at();
        let found = parameters(&read, person);
        let needs = read.component::<Needs>(person).copied();
        let (Some(needs), true, true) = (needs, has_watch(&found), living_person(&read, person))
        else {
            world.end_process::<OvercomeWatch>(id)?;
            return Ok(Vec::new());
        };
        if waking_rested(&found).is_some_and(|rested| slept_enough(&needs, now, &rested, &found)) {
            world.reschedule_process::<OvercomeWatch>(id, None)?;
            return Ok(vec![
                Emission::new::<SleptEnough>(
                    codec::encode(&SleptEnough::new(state.person())),
                    Visibility::SystemInternal,
                )
                .about(vec![person])
                .with_participants(vec![person]),
            ]);
        }
        let Some(kss) = watching(&found).and_then(|limit| {
            needs
                .overcome_kss_tenths(now, &found)
                .filter(|kss| *kss >= limit)
        }) else {
            let due = next_due(&needs, now, now, &found);
            world.reschedule_process::<OvercomeWatch>(id, due)?;
            return Ok(Vec::new());
        };
        let awake_since = awake_since(&world.read(), person, &needs).unwrap_or(now);
        let rested = rested_at(&needs, now, found.overcome_wake_tiredness, &found);
        let overcome = OvercomeBySleep::new(state.person(), kss, awake_since, rested);
        let refractory = refractory_end(now, &found);
        world.set_process_state::<OvercomeWatch>(
            id,
            codec::encode(&WatchState::new(state.person(), true)),
        )?;
        world.reschedule_process::<OvercomeWatch>(id, Some(refractory))?;
        Ok(vec![
            Emission::new::<OvercomeBySleep>(
                codec::encode(&overcome),
                Visibility::Entities([person].into_iter().collect()),
            )
            .about(vec![person])
            .with_participants(vec![person]),
        ])
    }
}

/// Whether `entity` is a living Person: the only one a watch overcomes.
fn living_person(read: &WorldRead<'_>, entity: EntityId) -> bool {
    read.entity(entity).is_some_and(|record| {
        record.entity_type() == EntityType::Person
            && record.lifecycle() != LifecycleState::Destroyed
    })
}

/// `now` plus the world's `overcome_refractory_minutes`.
fn refractory_end(now: WorldTime, found: &NeedsParameters) -> WorldTime {
    WorldTime::from_seconds(now.seconds() + i64::from(found.overcome_refractory_minutes) * 60)
}

/// Starts `person`'s overcome watch at `at`, in a world that sets `overcome_from_kss_tenths` or `rested`; nothing
/// otherwise (`ARC-284` amended by PS-1).
fn watch_from(
    world: &mut WorldView<'_, NeedsSystem>,
    person: EntityId,
    at: WorldTime,
) -> Result<(), KernelError> {
    let read = world.read();
    let found = parameters(&read, person);
    let (true, Some(needs)) = (has_watch(&found), read.component::<Needs>(person).copied()) else {
        return Ok(());
    };
    let Ok(who) = PersonId::new(person, EntityType::Person) else {
        return Ok(());
    };
    let mut start = ProcessStart::<OvercomeWatch>::new(codec::encode(&WatchState::new(who, false)))
        .with_participants(vec![person]);
    if let Some(due) = next_due(&needs, at, at, &found) {
        start = start.ending_at(due);
    }
    let process = world.start_process(start)?;
    world.insert(person, Watched::new(process))?;
    Ok(())
}

/// After `woke` (D-PS1-4): predict from now, or — when the sleep was an overcome one that ended before
/// its alarm and before they had slept enough — from the end of the refractory, so a person woken while still over the limit is overcome
/// again no sooner than `overcome_refractory_minutes` later (I-PS1-6).
fn rearm_after_waking(
    world: &mut WorldView<'_, NeedsSystem>,
    person: EntityId,
    reason: WokeReason,
    at: WorldTime,
) -> Result<(), KernelError> {
    let read = world.read();
    let Some(watched) = read.component::<Watched>(person).copied() else {
        return Ok(());
    };
    let Some(state) = read
        .process(watched.process())
        .and_then(|process| process.state_for::<OvercomeWatch>().ok())
        .and_then(codec::state::<WatchState>)
    else {
        return Ok(());
    };
    let found = parameters(&read, person);
    let Some(needs) = read.component::<Needs>(person).copied() else {
        return Ok(());
    };
    let slept_out = matches!(reason, WokeReason::Alarm | WokeReason::Rested);
    let from = if state.overcome() && !slept_out {
        refractory_end(at, &found)
    } else {
        at
    };
    let next = next_due(&needs, at, from, &found);
    world.set_process_state::<OvercomeWatch>(
        watched.process(),
        codec::encode(&WatchState::new(state.person(), false)),
    )?;
    world.reschedule_process::<OvercomeWatch>(watched.process(), next)?;
    Ok(())
}

/// A contradiction found reducing `event` about `subject`: the author's at genesis, a stating system's
/// otherwise.
fn contradiction(
    read: &WorldRead<'_>,
    event: &EventEnvelope,
    subject: EntityId,
    code: RejectionCode,
    field: &str,
    detail: String,
) -> KernelError {
    let key = read.entity(subject).map(|entity| entity.key().clone());
    match (event.caused_by(), key) {
        (Causation::WorldGenesis, Some(subject)) => KernelError::InvalidGenesisContent {
            system: NeedsSystem::ID,
            subject,
            code,
            field: field.into(),
            detail: detail.into(),
        },
        _ => refused(event.event_type(), code, detail),
    }
}

fn refused(event_type: &EventTypeId, code: RejectionCode, detail: String) -> KernelError {
    KernelError::FactRefusedByOwner {
        system: NeedsSystem::ID,
        event_type: event_type.clone(),
        reason: Rejection::System {
            code,
            detail: Some(detail),
        },
    }
}

fn mismatch(model: HungerModel, form: &str) -> String {
    format!("the world's hunger model is {model}; this is the {form} form")
}

/// The hunger `person` starts with, checked against the world's model and their daily use.
fn starting(
    read: &WorldRead<'_>,
    event: &EventEnvelope,
    person: EntityId,
    hunger: StartingHunger,
) -> Result<Hunger, KernelError> {
    let found = parameters(read, person);
    let at = event.at();
    match (found.hunger_model, hunger) {
        (HungerModel::Unitless, StartingHunger::Unitless { hunger }) => {
            Ok(Hunger::Unitless(Level::new(hunger, at, Mode::Awake)))
        }
        (HungerModel::FoodEnergy, StartingHunger::FoodEnergy { initial_kcal }) => {
            if initial_kcal > found.energy_kcal_per_day {
                return Err(contradiction(
                    read,
                    event,
                    person,
                    INITIAL_ENERGY_OUT_OF_RANGE,
                    "food_energy.initial_kcal",
                    format!(
                        "{initial_kcal} kcal is above this person's daily use and capacity, {} kcal",
                        found.energy_kcal_per_day
                    ),
                ));
            }
            Ok(Hunger::FoodEnergy(Reserve::holding(initial_kcal, at)))
        }
        (model @ HungerModel::FoodEnergy, StartingHunger::Unitless { .. }) => Err(contradiction(
            read,
            event,
            person,
            MODEL_MISMATCH,
            "hunger",
            mismatch(model, "unitless (hunger, or `needs: {}`)"),
        )),
        (model @ HungerModel::Unitless, StartingHunger::FoodEnergy { .. }) => Err(contradiction(
            read,
            event,
            person,
            MODEL_MISMATCH,
            "food_energy.initial_kcal",
            mismatch(model, "food-energy"),
        )),
    }
}

/// The person's needs with the usual meal times they were given.
fn accustomed(
    read: &WorldRead<'_>,
    event: &EventEnvelope,
    given: &UsualMealsGiven,
) -> Result<Needs, KernelError> {
    let person = given.person().entity_id();
    let needs = read.component::<Needs>(person).copied();
    UsualMeals::given(given.times(), event.at())
        .and_then(|usual| needs?.with_usual_meals(usual))
        .ok_or_else(|| {
            contradiction(
                read,
                event,
                person,
                NO_RESERVE,
                "usual meal times",
                "usual meal times need a person whose hunger is a reserve of kcal".to_owned(),
            )
        })
}

/// Whether an item's nourishment is in the world's model.
fn agrees(
    read: &WorldRead<'_>,
    event: &EventEnvelope,
    item: EntityId,
    nourishment: &Nourishment,
) -> Result<(), KernelError> {
    let model = base_parameters(read).hunger_model;
    let field = match (model, nourishment) {
        (HungerModel::Unitless, Nourishment::Unitless { .. })
        | (HungerModel::FoodEnergy, Nourishment::FoodEnergy { .. }) => return Ok(()),
        (HungerModel::FoodEnergy, Nourishment::Unitless { .. }) => "nourishment.hunger",
        (HungerModel::Unitless, Nourishment::FoodEnergy { .. }) => "nourishment.energy_kcal",
    };
    let form = if field == "nourishment.hunger" {
        "unitless"
    } else {
        "food-energy"
    };
    Err(contradiction(
        read,
        event,
        item,
        MODEL_MISMATCH,
        field,
        mismatch(model, form),
    ))
}

/// The holder's needs after a meal, or [`None`] when the meal changes nothing: no needs, eating does
/// not restore hunger here, or the kind nourishes nothing (0, or no form of the holder's model).
fn fed(
    read: &WorldRead<'_>,
    consumed: &ItemsConsumed,
    at: WorldTime,
) -> Result<Option<Needs>, KernelError> {
    let holder = consumed.holder();
    let Some(needs) = read.component::<Needs>(holder) else {
        return Ok(None);
    };
    let found = parameters(read, holder);
    if !found.restore.eating() {
        return Ok(None);
    }
    let count = consumed.count();
    match read.component::<Nourishment>(consumed.item().entity_id()) {
        Some(Nourishment::Unitless { hunger }) if *hunger > 0 => {
            let by = u32::from(*hunger).saturating_mul(count);
            Ok(needs.fed(by, at, &rates(&found)))
        }
        // A unitless person meets no food-energy kind (genesis refuses the mix), and writes nothing if it
        // ever did; only a reserve read before its instant is the fault named here.
        Some(Nourishment::FoodEnergy { energy_kcal, .. })
            if *energy_kcal > 0 && matches!(needs.hunger(), Hunger::FoodEnergy(_)) =>
        {
            needs
                .energized(*energy_kcal, count, at, &found)
                .map(Some)
                .ok_or_else(|| backward(&ItemsConsumed::EVENT_TYPE))
        }
        _ => Ok(None),
    }
}

/// The holder's needs after one portion (`ARC-375`), or [`None`] when it changes nothing: no needs,
/// eating does not restore hunger, the holder is not food-energy, or the portion is 0 kcal. A
/// `portion-used` whose `of` is not the kind's portion count cannot be folded: refused
/// [`PORTION_COUNT_DIFFERS`] — a stater's bug, since `meal_kcal` and every kind's kcal are fixed at
/// genesis.
fn fed_portion(
    read: &WorldRead<'_>,
    used: &PortionUsed,
    at: WorldTime,
) -> Result<Option<Needs>, KernelError> {
    let kcal = portion_fed(read, used).ok_or_else(|| {
        refused(
            &PortionUsed::EVENT_TYPE,
            PORTION_COUNT_DIFFERS,
            format!(
                "a portion of a unit divided into {} with {} left, not how this world divides the kind",
                used.of().get(),
                used.left()
            ),
        )
    })?;
    let holder = used.holder();
    let Some(needs) = read.component::<Needs>(holder) else {
        return Ok(None);
    };
    let found = parameters(read, holder);
    if !found.restore.eating() || kcal == 0 || !matches!(needs.hunger(), Hunger::FoodEnergy(_)) {
        return Ok(None);
    }
    needs
        .energized(kcal, 1, at, &found)
        .map(Some)
        .ok_or_else(|| backward(&PortionUsed::EVENT_TYPE))
}

/// A fact earlier than the reserve it would change: world time never runs backwards, so this is a bug.
fn backward(event_type: &EventTypeId) -> KernelError {
    refused(
        event_type,
        RejectionCode::from_static("needs-reserve-read-before-stored"),
        "a reserve was read before the instant it was stored at".to_owned(),
    )
}

/// `person`'s needs brought to `at` and turned to `mode`; nothing for a person without needs.
fn turn(
    world: &mut WorldView<'_, NeedsSystem>,
    person: EntityId,
    mode: Mode,
    at: WorldTime,
) -> Result<(), KernelError> {
    let read = world.read();
    let Some(needs) = read.component::<Needs>(person).copied() else {
        return Ok(());
    };
    let turned = needs.turned(mode, at, &rates(&parameters(&read, person)));
    world.insert(person, turned)?;
    Ok(())
}

impl PerceptionProvider for NeedsSystem {
    /// The `needs` record, to its holder alone (`src/disclose.rs`).
    fn discloses(
        &self,
        world: &WorldRead<'_>,
        observer: EntityId,
        subject: EntityId,
    ) -> Vec<ComponentRecord<Value>> {
        disclosed(world, observer, subject)
    }
}

#[cfg(test)]
mod tests {
    use mineworld_contracts::{
        ActionId, EntityKey, EntityType, EventEnvelope, EventId, EventRecord, Provenance,
        Visibility,
    };
    use mineworld_kernel::World;

    use super::*;

    /// The needs owner calls a contradiction the author's only when the fact was caused by genesis; the
    /// same contradiction in any other fact is a stating system's (`FactRefusedByOwner`), so a reduction
    /// after genesis is never reported as authored input (`ARC-370`, design §3.5).
    #[test]
    fn a_contradiction_is_the_authors_only_at_genesis() {
        let mut world = World::new();
        let ana = world
            .create_entity(EntityKey::new("ana").expect("a key"), EntityType::Person)
            .expect("created");
        let envelope = |caused_by| {
            EventEnvelope::new(
                EventId::from_raw(1),
                WorldTime::EPOCH,
                EventRecord::new::<NeedsAssigned>(Vec::new()),
                caused_by,
                Visibility::SystemInternal,
                Provenance::new(NeedsSystem::ID),
            )
        };
        let read = world.read();
        let at_genesis = contradiction(
            &read,
            &envelope(Causation::WorldGenesis),
            ana,
            MODEL_MISMATCH,
            "hunger",
            "detail".to_owned(),
        );
        assert!(matches!(
            at_genesis,
            KernelError::InvalidGenesisContent { ref subject, .. } if subject.as_str() == "ana"
        ));
        for caused_by in [
            Causation::Action(ActionId::from_raw(7)),
            Causation::Event(EventId::from_raw(3)),
        ] {
            assert!(matches!(
                contradiction(
                    &read,
                    &envelope(caused_by),
                    ana,
                    MODEL_MISMATCH,
                    "hunger",
                    "detail".to_owned()
                ),
                KernelError::FactRefusedByOwner { .. }
            ));
        }
    }
}
