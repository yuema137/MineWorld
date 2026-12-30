//! The `needs` record: what the holder alone is told about their own needs (SD-Nb-6, `INV-13`; schema 2,
//! `ARC-370`; schema 3, `ARC-375`: a kind's entry carries `portions` when it is eaten in two or more).
//!
//! A disclosed view of owned state, never the stored [`Needs`] raw: the current levels at the
//! observation's instant, the pack's words for them, whether the person sleeps (as sleep's facts said),
//! the rates and restorers in force, and how much each kind the person carries would nourish them —
//! so a controller, a prompt and a HUD read the same numbers and words and never read an item file or
//! hard-code a rate (F-Nb-4). The thresholds are not disclosed: the words are.
//!
//! In the food-energy model `hunger` is the normalized deficit of the reserve, each kind's `hunger` its
//! motivation score, and `food_energy` carries the kcal a reader shows — computed here, never by a
//! reader.
//!
//! The hunger word and the `felt` entry read the felt hunger (`src/felt_hunger.rs`); `hunger` stays the
//! level. Under `hunger_feeling: meal-swells` the record adds `felt_hunger`; under `level` the two are one
//! number and the record is unchanged (`ARC-401`). A usual meal time, or a swell to come, is told to nobody.

use mineworld_contracts::{ComponentRecord, EntityId, EntityType, ItemId};
use mineworld_inventory::Holdings;
use mineworld_kernel::WorldRead;
use serde::Serialize;
use serde_json::Value;

use crate::codec;
use crate::component::{Hunger, Needs, Nourishment};
use crate::feeling::HungerFeeling;
use crate::felt::{Felt, felt};
use crate::felt_hunger::felt_hunger;
use crate::food_energy::{BAR_MAXIMUM, Reading, Serving, UNIT};
use crate::interactions::{
    HungerModel, NeedsParameters, Restore, TirednessModel, parameters, rates,
};
use crate::level::{HungerWord, Mode, TirednessWord, band};
use crate::portion::portions;
use crate::three_process::{self, SleepinessWord};
use crate::waking::awake_since;

/// The need a food-energy reserve stands for, by the identifier readers already know.
const RESERVE_REPLACES: &str = "hunger";

/// The disclosed record.
#[derive(Debug, Serialize)]
struct Disclosed {
    hunger_model: HungerModel,
    hunger: u16,
    /// How much of it I feel, under `meal-swells` only.
    #[serde(skip_serializing_if = "Option::is_none")]
    felt_hunger: Option<u16>,
    tiredness: u16,
    words: Words,
    asleep: bool,
    rates: DisclosedRates,
    restore: Restore,
    nourishment: Vec<Nourishing>,
    /// How much one of every food kind of this world would nourish me, in `ItemId` order: what a
    /// person knows about food they do not carry, so a controller can tell an apple from a coffee
    /// before buying it and a shop worth walking to from one that is not (S35 N-h R3, F-Nh-2).
    kinds: Vec<Nourishing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    food_energy: Option<FoodEnergy>,
    /// `three-process` only (absent in `linear`, so a linear record is unchanged, I-PS1-1).
    #[serde(skip_serializing_if = "Option::is_none")]
    tiredness_model: Option<TirednessModel>,
    /// How sleepy I feel: `three-process` and awake only (KSS rates waking states, D-PS1-2).
    #[serde(skip_serializing_if = "Option::is_none")]
    sleepiness: Option<Sleepiness>,
    /// Every need I feel, with the server's words per locale (D-PS1-3, `src/felt.rs`): the one list
    /// every reader shows, in both models.
    felt: Vec<Felt>,
}

/// One word per need I feel. In `three-process`, sleepiness replaces tiredness: one row, never two
/// (D-PS1-2, N3); asleep, neither.
#[derive(Debug, Serialize)]
struct Words {
    hunger: HungerWord,
    #[serde(skip_serializing_if = "Option::is_none")]
    tiredness: Option<TirednessWord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sleepiness: Option<SleepinessWord>,
}

/// Felt sleepiness on the standard Karolinska Sleepiness Scale, in tenths (10 … 90), and its word.
#[derive(Debug, Serialize)]
struct Sleepiness {
    kss_tenths: u16,
    /// The same without sleep inertia: how sleepy I am apart from having just woken, from which a controller
    /// reads "ready for bed" (`ARC-419`). A present state, never a prediction. The word stays the felt one's.
    settled_kss_tenths: u16,
    word: SleepinessWord,
}

/// The rates in force; hunger's only in the unitless model, tiredness's only in the linear one.
#[derive(Debug, Serialize)]
struct DisclosedRates {
    #[serde(skip_serializing_if = "Option::is_none")]
    hunger_per_hour: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hunger_asleep_per_hour: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tiredness_per_hour: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rest_per_hour: Option<u16>,
}

#[derive(Debug, Serialize)]
struct Nourishing {
    item: ItemId,
    /// The hunger one lowers, or a food-energy kind's motivation score.
    hunger: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    energy_kcal: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    serving: Option<Serving>,
    /// How many portions one unit is eaten in, only when two or more (`ARC-375`, schema 3): so a
    /// reader can say "a loaf feeds 3 meals" without computing it.
    #[serde(skip_serializing_if = "Option::is_none")]
    portions: Option<u32>,
}

#[derive(Debug, Serialize)]
struct FoodEnergy {
    unit: &'static str,
    available_kcal: u32,
    capacity_kcal: u32,
    use_kcal_per_world_day: u32,
    bar: Bar,
    replaces_need: &'static str,
}

#[derive(Debug, Serialize)]
struct Bar {
    value: u16,
    maximum: u16,
}

/// `subject`'s `needs` record for `observer`: only when they are the same person and that person has
/// needs (and, for a reserve, the instant is not before it was stored — never the case in a world
/// whose time only moves forward).
pub(crate) fn disclosed(
    world: &WorldRead<'_>,
    observer: EntityId,
    subject: EntityId,
) -> Vec<ComponentRecord<Value>> {
    if observer != subject {
        return Vec::new();
    }
    let Some(needs) = world.component::<Needs>(subject) else {
        return Vec::new();
    };
    let found = parameters(world, subject);
    let daily = found.energy_kcal_per_day;
    // `None` only for an instant before the stored reserve, which a world whose time only moves forward
    // never asks for: withheld, never shown as a saturated value.
    let levels = needs.current(world.at(), &rates(&found), daily);
    let (Some((hunger, tiredness)), Some(felt)) = (levels, felt_hunger(needs, world.at(), &found))
    else {
        return Vec::new();
    };
    let now = Now {
        hunger,
        felt_hunger: felt,
        tiredness,
    };
    let reading = match needs.hunger() {
        Hunger::FoodEnergy(reserve) => reserve.reading(world.at(), daily),
        Hunger::Unitless(_) => None,
    };
    let record = view(world, subject, needs, now, reading, &found);
    vec![ComponentRecord::new::<Needs>(
        subject,
        codec::to_value(&record),
    )]
}

/// A person's numbers at the observation's instant.
#[derive(Clone, Copy)]
struct Now {
    hunger: u16,
    felt_hunger: u16,
    tiredness: u16,
}

fn nourishing(
    world: &WorldRead<'_>,
    item: ItemId,
    nourishment: &Nourishment,
    capacity: u32,
) -> Nourishing {
    let (energy_kcal, serving) = match nourishment {
        Nourishment::FoodEnergy {
            energy_kcal,
            serving,
        } => (Some(*energy_kcal), Some(serving.clone())),
        Nourishment::Unitless { .. } => (None, None),
    };
    let portions = portions(world, item).get();
    Nourishing {
        item,
        hunger: nourishment.motivation(capacity),
        energy_kcal,
        serving,
        portions: (portions >= 2).then_some(portions),
    }
}

fn view(
    world: &WorldRead<'_>,
    subject: EntityId,
    needs: &Needs,
    now: Now,
    reading: Option<Reading>,
    found: &NeedsParameters,
) -> Disclosed {
    let Now {
        hunger,
        felt_hunger,
        tiredness,
    } = now;
    let thresholds = found.thresholds.0;
    let capacity = found.energy_kcal_per_day;
    let unitless = matches!(needs.hunger(), Hunger::Unitless(_));
    let nourishment = world
        .component::<Holdings>(subject)
        .map(|holdings| {
            holdings
                .held()
                .iter()
                .filter_map(|held| {
                    world
                        .component::<Nourishment>(held.item().entity_id())
                        .map(|nourishment| nourishing(world, held.item(), nourishment, capacity))
                })
                .collect()
        })
        .unwrap_or_default();
    let linear = found.tiredness_model == TirednessModel::Linear;
    let sleepiness = awake_since(world, subject, needs)
        .and_then(|since| {
            Some((
                three_process::disclosed_kss(needs.raw_kss_tenths(world.at(), found, since)?),
                three_process::disclosed_kss(needs.overcome_kss_tenths(world.at(), found)?),
            ))
        })
        .map(|(kss_tenths, settled_kss_tenths)| Sleepiness {
            kss_tenths,
            settled_kss_tenths,
            word: SleepinessWord::of(kss_tenths, found.sleepiness_thresholds.0),
        });
    Disclosed {
        hunger_model: if unitless {
            HungerModel::Unitless
        } else {
            HungerModel::FoodEnergy
        },
        hunger,
        felt_hunger: (found.hunger_feeling == HungerFeeling::MealSwells).then_some(felt_hunger),
        tiredness,
        words: Words {
            hunger: HungerWord::of(felt_hunger, thresholds),
            tiredness: linear.then(|| TirednessWord::of(tiredness, thresholds)),
            sleepiness: sleepiness.as_ref().map(|felt| felt.word),
        },
        asleep: needs.mode() == Mode::Asleep,
        rates: DisclosedRates {
            hunger_per_hour: unitless.then_some(found.hunger_per_hour),
            hunger_asleep_per_hour: unitless.then_some(found.hunger_asleep_per_hour),
            tiredness_per_hour: linear.then_some(found.tiredness_per_hour),
            rest_per_hour: linear.then_some(found.rest_per_hour),
        },
        tiredness_model: (!linear).then_some(found.tiredness_model),
        felt: [
            felt("hunger", band(felt_hunger, thresholds)),
            if linear {
                felt("tiredness", band(tiredness, thresholds))
            } else {
                sleepiness.as_ref().and_then(|now| {
                    felt(
                        "sleepiness",
                        SleepinessWord::band(now.kss_tenths, found.sleepiness_thresholds.0),
                    )
                })
            },
        ]
        .into_iter()
        .flatten()
        .collect(),
        sleepiness,
        restore: found.restore.clone(),
        nourishment,
        kinds: world
            .components::<Nourishment>()
            .filter_map(|(entity, nourishment)| {
                let item = ItemId::new(entity, EntityType::Item).ok()?;
                Some(nourishing(world, item, nourishment, capacity))
            })
            .collect(),
        food_energy: reading.map(|reading| FoodEnergy {
            unit: UNIT,
            available_kcal: reading.available_kcal,
            capacity_kcal: reading.capacity_kcal,
            use_kcal_per_world_day: capacity,
            bar: Bar {
                value: reading.bar,
                maximum: BAR_MAXIMUM,
            },
            replaces_need: RESERVE_REPLACES,
        }),
    }
}
