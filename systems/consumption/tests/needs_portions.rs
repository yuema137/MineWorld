//! Food eaten by the portion through the real owners (`ARC-375`; FE-d D-E1 on the synthetic `Portions`
//! world: food-energy's world with a 1 508 kcal loaf and hal at 500 kcal; meals of the default 600).
//!
//! Every expected number is a literal worked by hand: the loaf is ⌈1 508/600⌉ = 3 portions of
//! ⌊1 508/3⌋ = 502, ⌊3 016/3⌋ − 502 = 503 and 1 508 − 1 005 = 503 kcal, in the order eaten.

#[path = "needs_world/mod.rs"]
mod support;

use mineworld_contracts::{
    ActionId, ActionIntent, ActionRecord, Event, ItemId, Rejection, SystemId, Visibility,
};
use mineworld_inventory::{InventorySystem, ItemsConsumed, PortionUsed};
use mineworld_kernel::{
    Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, WorldRead,
    WorldView,
};
use mineworld_needs::{NeedsSystem, PORTION_COUNT_DIFFERS};
use mineworld_presence::PerceptionProvider;
use serde::{Deserialize, Serialize};
use support::{Kind, Town, accepted, assemble, facts_of};

fn available(town: &Town, who: &str) -> u64 {
    town.disclosed(who, who).expect("disclosed")["food_energy"]["available_kcal"]
        .as_u64()
        .expect("a number")
}

fn loaves(town: &Town, who: &str) -> u32 {
    town.world
        .read()
        .component::<mineworld_inventory::Holdings>(town.id(who))
        .map_or(0, |held| held.count(town.item("loaf")))
}

/// D-E1 through the owners: three eats of hal's loaf at one instant state one `portion-used` each, with
/// 2, 1 and 0 left, and raise the reserve 500 → 1 002 → 1 505 → 2 000 (8 kcal discarded at the cap);
/// the count stays 3 until the last portion takes the unit. The record says the loaf is 3 portions and
/// the water (0 kcal) nothing. ivy, without needs, eats the same portions and nothing of needs moves.
#[test]
fn d_e1_a_loaf_is_three_meals_in_one_order() {
    let mut town = Town::new(Kind::Portions);
    assert_eq!(available(&town, "hal"), 500);
    let mut seen = Vec::new();
    for _ in 0..3 {
        let before = town.log.len();
        assert!(accepted(&town.eat("hal", "loaf")));
        let facts = &town.log[before..];
        assert!(
            facts_of::<ItemsConsumed>(facts).is_empty(),
            "never both facts"
        );
        let used = facts_of::<PortionUsed>(facts);
        assert_eq!(used.len(), 1, "one fact per eat");
        seen.push((
            used[0].1.left(),
            available(&town, "hal"),
            loaves(&town, "hal"),
        ));
    }
    assert_eq!(seen, [(2, 1_002, 3), (1, 1_505, 3), (0, 2_000, 2)]);

    let record = town.disclosed("hal", "hal").expect("disclosed");
    let entry = |list: &str, item: &str| {
        record[list]
            .as_array()
            .expect("a list")
            .iter()
            .find(|entry| entry["item"] == serde_json::json!(town.item(item)))
            .expect("listed")
            .clone()
    };
    assert_eq!(entry("kinds", "loaf")["portions"], 3);
    assert_eq!(entry("nourishment", "loaf")["portions"], 3);
    assert!(
        entry("kinds", "water").get("portions").is_none(),
        "one portion: not said"
    );

    assert!(accepted(&town.eat("ivy", "loaf")));
    assert!(town.needs("ivy").is_none());
    assert_eq!(loaves(&town, "ivy"), 1, "ivy's loaf is opened, not gone");
}

/// Unitless worlds and worlds without needs eat whole units exactly as before portions: one
/// `items-consumed`, never a `portion-used`.
#[test]
fn unitless_and_needless_worlds_eat_whole_units() {
    for mut town in [
        Town::new(Kind::FlatAndCafe),
        Town::without_needs(Kind::Portions),
    ] {
        let (who, item) = if town.kind == Kind::FlatAndCafe {
            ("ana", "soup")
        } else {
            ("hal", "loaf")
        };
        let before = town.log.len();
        assert!(accepted(&town.eat(who, item)));
        let facts = &town.log[before..];
        assert_eq!(facts_of::<ItemsConsumed>(facts).len(), 1);
        assert!(facts_of::<PortionUsed>(facts).is_empty());
    }
}

/// A test-only stater of a forged `portion-used`, past consumption: what reaches needs is exactly what
/// a careless stater would record.
#[derive(Default)]
struct Forger;

impl SystemIdentity for Forger {
    const ID: SystemId = SystemId::from_static("forger");
}

#[derive(Debug, Serialize, Deserialize)]
struct Forge {
    item: ItemId,
    of: u32,
    left: u32,
}

impl mineworld_contracts::Action for Forge {
    const ACTION_TYPE: mineworld_contracts::ActionTypeId =
        mineworld_contracts::ActionTypeId::from_static("forge");
    const OWNER: SystemId = Forger::ID;
}

impl System for Forger {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([InventorySystem::ID])
            .providing::<Forge>()
            .emitting::<PortionUsed>()
    }

    fn validate(&self, _: &WorldRead<'_>, _: &ActionIntent) -> Result<(), Rejection> {
        Ok(())
    }

    fn resolve(
        &self,
        _: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let forge: Forge = serde_json::from_slice(intent.payload().payload()).expect("a forge");
        let bytes = serde_json::to_vec(&serde_json::json!({
            "holder": intent.actor(),
            "item": forge.item,
            "of": forge.of,
            "left": forge.left,
        }))
        .expect("encodes");
        Ok(vec![
            Emission::new::<PortionUsed>(bytes, Visibility::Participants)
                .about(vec![intent.actor()])
                .with_participants(vec![intent.actor()]),
        ])
    }
}

impl PerceptionProvider for Forger {}

/// A `portion-used` whose `of` is not how this world divides the kind (4, not 3) is refused by needs
/// with `needs-portion-count-differs` — inventory alone would open a unit of 4 — and the honest
/// division of the same forged path is folded (the positive control).
#[test]
fn a_portion_of_the_wrong_division_is_refused_by_needs() {
    // An error out of dispatch is a system's bug and reduction is not transactional (`kernel`
    // dispatch.rs): the world that met it is not driven further, so the positive control runs in a
    // second, fresh world.
    let forged_town = || {
        let mut assembled = assemble(Kind::Portions, true);
        assembled.world.install(Forger).expect("after inventory");
        Town::from_assembled(Kind::Portions, assembled)
    };
    let mut town = forged_town();
    let item = town.item("loaf");
    let forge = |of, left| {
        ActionRecord::new::<Forge>(serde_json::to_vec(&Forge { item, of, left }).expect("encodes"))
    };
    let hal = town.id("hal");
    let when = town.now();
    let intent = ActionIntent::new(ActionId::from_raw(1), hal, forge(4, 3), when);
    match town.world.dispatch(&intent, when) {
        Err(KernelError::FactRefusedByOwner {
            system,
            event_type,
            reason: Rejection::System { code, .. },
        }) => {
            assert_eq!(system, NeedsSystem::ID);
            assert_eq!(event_type, PortionUsed::EVENT_TYPE);
            assert_eq!(code, PORTION_COUNT_DIFFERS);
        }
        other => panic!("needs must refuse the fold, got {other:?}"),
    }
    assert_eq!(available(&town, "hal"), 500, "needs folded nothing");
    let mut town = forged_town();
    let (result, _) = town.submit(hal, forge(3, 2));
    assert!(accepted(&result));
    assert_eq!(
        available(&town, "hal"),
        1_002,
        "the honest division folds 502"
    );
}
