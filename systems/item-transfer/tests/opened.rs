//! An opened unit stays with its holder (`ARC-375`; FE-d §3.3, D-E2's mover part, Q-FEd-3), over the
//! hand-built café through presence's real `observe` and the kernel's real dispatch.
//!
//! A test-only `nibbler` uses one portion of Alice's only coffee through inventory's checked constructor,
//! as consumption would for a kind bigger than a meal. Her give and put-down of that coffee are then
//! offered refused `inventory-unit-opened` and refused at dispatch with nothing written; her intact tea
//! still moves.

mod support;

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, ActionTypeId, ItemId, Rejection,
    SystemId,
};
use mineworld_inventory::{InventorySystem, PortionUsed, Portions, UNIT_OPENED};
use mineworld_item_transfer::PutDown;
use mineworld_kernel::{
    Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, WorldRead,
    WorldView,
};
use mineworld_presence::PerceptionProvider;
use serde::{Deserialize, Serialize};
use support::{HOLDINGS, Town, gives_to, t};

/// The test-only stater: one portion of `item`, a unit divided into `of`, used from the actor's hands.
#[derive(Default)]
struct Nibbler;

impl SystemIdentity for Nibbler {
    const ID: SystemId = SystemId::from_static("nibbler");
}

#[derive(Debug, Serialize, Deserialize)]
struct Nibble {
    item: ItemId,
    of: u32,
}

impl Action for Nibble {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("nibble");
    const OWNER: SystemId = Nibbler::ID;
}

fn read(intent: &ActionIntent) -> Nibble {
    serde_json::from_slice(intent.payload().payload()).expect("a nibble")
}

impl System for Nibbler {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([InventorySystem::ID])
            .providing::<Nibble>()
            .emitting::<PortionUsed>()
    }

    fn validate(&self, world: &WorldRead<'_>, intent: &ActionIntent) -> Result<(), Rejection> {
        let nibble = read(intent);
        let of = Portions::new(nibble.of).ok_or(Rejection::PreconditionFailed)?;
        mineworld_inventory::admit_portion(world, intent.actor(), nibble.item, of).map(|_| ())
    }

    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let nibble = read(intent);
        let of = Portions::new(nibble.of).expect("validated");
        let fact = mineworld_inventory::use_portion(&world.read(), intent.actor(), nibble.item, of)
            .expect("validated against the same rule");
        Ok(vec![fact])
    }
}

impl PerceptionProvider for Nibbler {}

fn dispatch(town: &mut Town, who: &str, record: ActionRecord, id: u64) -> ActionResult {
    let at = t(i64::try_from(id).expect("small"));
    let intent = ActionIntent::new(ActionId::from_raw(id), town.id(who), record, at);
    town.world
        .dispatch(&intent, at)
        .expect("dispatch answers")
        .result()
        .clone()
}

#[test]
fn an_opened_unit_is_offered_refused_and_never_given_or_put_down() {
    let mut town = Town::begun_plus(true, &HOLDINGS, |world| {
        world.install(Nibbler).expect("after inventory");
    });
    let (coffee, tea, bob) = (town.item("coffee"), town.item("tea"), town.id("bob"));
    let nibbled = dispatch(
        &mut town,
        "alice",
        ActionRecord::new::<Nibble>(
            serde_json::to_vec(&Nibble {
                item: coffee,
                of: 3,
            })
            .expect("encodes"),
        ),
        1,
    );
    assert!(
        matches!(nibbled, ActionResult::Accepted { .. }),
        "{nibbled:?}"
    );
    let opened = Rejection::System {
        code: UNIT_OPENED,
        detail: Some("an opened unit stays with its holder until it is used up".to_owned()),
    };

    let seen = town.observation("alice", t(2));
    let reason_for = |slug: &str, item: ItemId| {
        seen.affordances()
            .iter()
            .filter(|affordance| affordance.action_type().as_str() == slug)
            .filter(|affordance| slug != "give" || affordance.target() == Some(bob))
            .find(|affordance| {
                affordance
                    .payload()
                    .and_then(|payload| payload.get("item"))
                    .is_some_and(|value| *value == serde_json::json!(item))
            })
            .map(|affordance| affordance.unavailable_reason().cloned())
    };
    assert_eq!(gives_to(&seen, bob).len(), 2, "one give per kind held");
    assert_eq!(reason_for("give", coffee), Some(Some(opened.clone())));
    assert_eq!(reason_for("give", tea), Some(None), "the tea is intact");
    assert_eq!(reason_for("put-down", coffee), Some(Some(opened.clone())));

    let before = town.holdings("alice");
    assert_eq!(
        town.give("alice", Some("bob"), "coffee", 1, 3)
            .expect("answers")
            .result(),
        &ActionResult::Rejected(opened.clone())
    );
    let put =
        ActionRecord::new::<PutDown>(serde_json::to_vec(&PutDown::new(coffee)).expect("encodes"));
    assert_eq!(
        dispatch(&mut town, "alice", put, 4),
        ActionResult::Rejected(opened)
    );
    assert_eq!(town.holdings("alice"), before, "nothing moved");
    let given = town
        .give("alice", Some("bob"), "tea", 1, 5)
        .expect("answers");
    assert!(matches!(given.result(), ActionResult::Accepted { .. }));
}
