//! `My money: {0}.` (`DECISIONS.md` `ARC-421`): a person's own wallet, told to them alone.

mod support;

use mineworld_contracts::{ActionResult, Component, SystemId, WordingRef};
use mineworld_presence::OwnState;
use support::{SHOP, Town, t};

/// The amounts `who` is told are theirs, in minor units.
fn told(town: &Town, who: &str) -> Vec<i64> {
    let seen = town.observation(who, t(1));
    let mut amounts = Vec::new();
    for entity in seen.entities() {
        for record in entity.components() {
            if *record.component_type() != OwnState::COMPONENT_TYPE {
                continue;
            }
            assert_eq!(entity.id(), town.id(who), "told of oneself alone");
            let state: OwnState =
                serde_json::from_value(record.payload().clone()).expect("decodes");
            for line in state.0 {
                if line.words.text() == "My money: {0}." {
                    match line.words.refs() {
                        [WordingRef::Amount { value, unit }] if unit == "money" => {
                            amounts.push(*value);
                        }
                        other => panic!("an amount of the world's money, not {other:?}"),
                    }
                }
            }
        }
    }
    amounts
}

/// Alice's own money before and after she buys; the keeper of the shop reads his own and not the shop's 1 000
/// more, and an organization reads none.
#[test]
fn my_money_is_what_my_own_wallet_holds() {
    let mut town = Town::begun(SHOP);
    assert_eq!(told(&town, "alice"), [1_000]);
    assert_eq!(told(&town, "bob"), [150]);
    let done = town.buy("alice", "bread", 1).expect("answers");
    assert!(
        matches!(done.result(), ActionResult::Accepted { .. }),
        "{:?}",
        done.result()
    );
    assert_eq!(told(&town, "alice"), [700]);
    assert_eq!(told(&town, "bob"), [150], "hers is not his");
    assert_eq!(town.wallet("corner-store"), Some(1_300));
    assert_eq!(told(&town, "felix"), [1_000], "the keeper's own");
    assert_eq!(told(&town, "corner-store"), Vec::<i64>::new());
}

#[test]
fn without_economy_nobody_is_told_of_money() {
    let mut town = Town::begun(SHOP);
    town.world
        .disable(&SystemId::from_static("economy"))
        .expect("nobody needs it");
    assert_eq!(told(&town, "alice"), Vec::<i64>::new());
}
