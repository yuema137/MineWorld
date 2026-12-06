//! A person seller never sells an opened unit (`ARC-375`; FE-d §3.3, D-E2's person-seller part), over
//! the hand-built store through presence's real `observe` and the kernel's real dispatch.
//!
//! Grace carries two loaves and asks 260 for bread. A test-only `nibbler` uses one portion of a loaf
//! through inventory's checked constructor, as consumption would for a kind bigger than a meal. With one
//! loaf opened and one whole she sells the whole one; with only the opened one her ask shows
//! unavailable, a `buy` is refused `out-of-stock` with nothing moving, and she may not list it anew.

mod support;

use mineworld_contracts::{
    Action, ActionIntent, ActionResult, ActionTypeId, EntityId, ItemId, Rejection, RejectionCode,
    SystemId,
};
use mineworld_economy::code::OUT_OF_STOCK;
use mineworld_inventory::{InventorySystem, PortionUsed, Portions};
use mineworld_kernel::{
    Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, WorldRead,
    WorldView,
};
use mineworld_presence::PerceptionProvider;
use serde::{Deserialize, Serialize};
use support::{GENESIS, SHOP, STOCK, Town};

fn code(code: RejectionCode) -> Rejection {
    Rejection::System { code, detail: None }
}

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

/// Whether `observer` sees `seller`'s ask for `item` as available now.
fn ask_available(town: &Town, observer: &str, seller: EntityId, item: ItemId) -> Option<bool> {
    let seen = town.observation(observer, GENESIS);
    let record = seen
        .entity(seller)?
        .components()
        .iter()
        .find(|record| record.component_type().as_str() == "asks")?
        .payload()
        .clone();
    record["asks"]
        .as_array()?
        .iter()
        .find(|line| line["item"] == serde_json::json!(item))
        .and_then(|line| line["available"].as_bool())
}

#[test]
fn a_person_seller_sells_whole_units_and_never_her_opened_one() {
    let mut town = Town::begun_plus(SHOP, STOCK, |world| {
        world.install(Nibbler).expect("after inventory");
    });
    let (bread, grace) = (town.item("bread"), town.id("grace"));
    let nibbled = town
        .request("grace", None, &Nibble { item: bread, of: 3 }, 1)
        .expect("answers");
    assert!(matches!(nibbled.result(), ActionResult::Accepted { .. }));
    assert_eq!(town.holdings("grace"), [("bread".to_owned(), 2)]);
    assert_eq!(
        ask_available(&town, "alice", grace, bread),
        Some(true),
        "one whole loaf"
    );

    let sold = town
        .buy_at("alice", Some("grace"), "bread", 260, 2)
        .expect("answers");
    assert!(
        matches!(sold.result(), ActionResult::Accepted { .. }),
        "{:?}",
        sold.result()
    );
    assert_eq!(
        town.holdings("grace"),
        [("bread".to_owned(), 1)],
        "the opened loaf stayed"
    );

    assert_eq!(
        ask_available(&town, "alice", grace, bread),
        Some(false),
        "only the opened loaf: not advertised"
    );
    let before = town.state();
    let refused = town
        .buy_at("alice", Some("grace"), "bread", 260, 3)
        .expect("answers");
    assert_eq!(
        *refused.result(),
        ActionResult::Rejected(code(OUT_OF_STOCK))
    );
    assert_eq!(town.state(), before, "nothing moved");
}
