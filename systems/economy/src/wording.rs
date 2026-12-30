//! How this pack words its money facts and its offers for one observer (`docs/DECISIONS.md` `ARC-396`; PR FR-1
//! C4 and C6). Amounts are `amount` references in the world's money (`currency::MONEY`), formatted by the reader
//! from the `units` record this pack discloses.
//!
//! ```text
//! money-transferred   I paid {0} to {1}.  /  {0} paid me {1}.  /  {0} paid {1} to {2}.
//!                     an organization counterpart is left out: I paid {0}.  /  I was paid {0}.
//! wage-unpaid         My employer could not pay me {0} for my shift.  /  {0} was not paid {1} for a shift.
//! deduction-unpaid    I could not pay the {0} deducted from my pay.   /  {0} could not pay the {1} deducted.
//! own-state           My money: {0}.
//! buy (offer)         buy one {0} for {1} here  /  buy one {0} for {1} from {2}
//! ```
//!
//! A counterpart person is a reference named by the reader. An organization counterpart is left out of the
//! sentence until Organizations have names a person can learn (FR-3, Q-FR-6): "to someone" would add nothing. `wage-unpaid` and `deduction-unpaid` say "my employer" because their payloads say whose employer it
//! is. Facts only (I-FR-8).

use mineworld_contracts::{
    Affordance, EntityId, EntityRole, EntityType, EventEnvelope, EventRecord, Wording, WordingRef,
};
use mineworld_kernel::WorldRead;
use mineworld_sdk::wording::words;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::action::Buy;
use crate::currency::MONEY;
use crate::event::{DeductionUnpaid, MoneyTransferred, WageUnpaid};

fn decode<E: mineworld_contracts::Event + DeserializeOwned>(record: &EventRecord) -> Option<E> {
    serde_json::from_slice(record.payload_for::<E>().ok()?).ok()
}

fn money(amount: u64) -> WordingRef {
    WordingRef::Amount {
        value: i64::try_from(amount).unwrap_or(i64::MAX),
        unit: MONEY.to_owned(),
    }
}

/// What a person is told of their own money.
pub(crate) fn my_money(balance: u64) -> Option<Wording> {
    words("My money: {0}.", vec![money(balance)])
}

/// A payer or payee as a reference, typed by what the world says it is; `None` for an organization, which a
/// person cannot learn the name of yet (FR-3).
fn party(world: &WorldRead<'_>, id: EntityId) -> Option<WordingRef> {
    let role = match world.entity(id).map(|entity| entity.entity_type()) {
        Some(EntityType::Organization) => return None,
        Some(EntityType::Place) => EntityRole::Place,
        Some(EntityType::Item) => EntityRole::Item,
        Some(EntityType::Person) | None => EntityRole::Person,
    };
    Some(WordingRef::Entity { id, role })
}

fn person(id: EntityId) -> WordingRef {
    WordingRef::Entity {
        id,
        role: EntityRole::Person,
    }
}

/// This pack's wording of `fact` for `observer`, or `None` for a kind it does not word yet (FR-2 words the rest).
pub(crate) fn fact(
    fact: &EventEnvelope,
    observer: EntityId,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    let record = fact.payload();
    match fact.event_type().as_str() {
        "money-transferred" => {
            let moved: MoneyTransferred = decode(record)?;
            let amount = money(moved.amount());
            let (from, to) = (party(world, moved.from()), party(world, moved.to()));
            match (moved.from() == observer, moved.to() == observer, from, to) {
                (true, _, _, Some(to)) => words("I paid {0} to {1}.", vec![amount, to]),
                (true, _, _, None) => words("I paid {0}.", vec![amount]),
                (_, true, Some(from), _) => words("{0} paid me {1}.", vec![from, amount]),
                (_, true, None, _) => words("I was paid {0}.", vec![amount]),
                (_, _, Some(from), Some(to)) => {
                    words("{0} paid {1} to {2}.", vec![from, amount, to])
                }
                (_, _, Some(from), None) => words("{0} paid {1}.", vec![from, amount]),
                (_, _, None, Some(to)) => words("{0} was paid {1}.", vec![to, amount]),
                (_, _, None, None) => words("{0} changed hands.", vec![amount]),
            }
        }
        "wage-unpaid" => {
            let unpaid: WageUnpaid = decode(record)?;
            let employee = unpaid.employee().entity_id();
            if employee == observer {
                words(
                    "My employer could not pay me {0} for my shift.",
                    vec![money(unpaid.amount())],
                )
            } else {
                words(
                    "{0} was not paid {1} for a shift.",
                    vec![person(employee), money(unpaid.amount())],
                )
            }
        }
        "deduction-unpaid" => {
            let unpaid: DeductionUnpaid = decode(record)?;
            let employee = unpaid.employee().entity_id();
            if employee == observer {
                words(
                    "I could not pay the {0} deducted from my pay.",
                    vec![money(unpaid.amount())],
                )
            } else {
                words(
                    "{0} could not pay the {1} deducted from their pay.",
                    vec![person(employee), money(unpaid.amount())],
                )
            }
        }
        _ => None,
    }
}

/// This pack's wording of a `buy` offer (G-28): which kind, for how much, from whom.
pub(crate) fn offer(offer: &Affordance<Value>) -> Option<Wording> {
    match offer.action_type().as_str() {
        "buy" => {
            let buy: Buy = serde_json::from_value(offer.payload()?.clone()).ok()?;
            let kind = WordingRef::Kind(buy.item().entity_id().raw().to_string());
            match offer.target() {
                None => words("buy one {0} for {1} here", vec![kind, money(buy.price())]),
                Some(seller) => words(
                    "buy one {0} for {1} from {2}",
                    vec![kind, money(buy.price()), person(seller)],
                ),
            }
        }
        _ => None,
    }
}

/// One sample per worded kind, for the installed set's wording gate (I-FR-6): Ada (the actor), Ben (another
/// perceiver) and an employer, in a world with no state.
pub(crate) fn samples() -> Vec<mineworld_sdk::wording::WordingSample> {
    vec![
        sample(|ada, _, employer| {
            MoneyTransferred::new(ada.entity_id(), employer.entity_id(), 165)
        }),
        sample(|ada, _, employer| WageUnpaid::new(ada, employer, 1_200)),
        sample(|ada, _, employer| DeductionUnpaid::new(ada, employer, 165)),
    ]
}

/// A world with Ada, Ben and an employer; the fact `make(ada, ben, employer)`, to its participants.
fn sample<E: mineworld_contracts::Event + serde::Serialize>(
    make: impl FnOnce(
        mineworld_contracts::PersonId,
        mineworld_contracts::PersonId,
        mineworld_contracts::OrganizationId,
    ) -> E,
) -> mineworld_sdk::wording::WordingSample {
    use mineworld_contracts::{EntityKey, OrganizationId, PersonId, Visibility, WorldTime};

    let mut world = mineworld_kernel::World::new();
    let mut entity = |key: &str, kind: EntityType| {
        world
            .create_entity(EntityKey::new(key).expect("a key"), kind)
            .expect("an entity")
    };
    let (ada, ben) = (
        entity("ada", EntityType::Person),
        entity("ben", EntityType::Person),
    );
    let employer = entity("station-news", EntityType::Organization);
    let event = make(
        PersonId::new(ada, EntityType::Person).expect("a person"),
        PersonId::new(ben, EntityType::Person).expect("a person"),
        OrganizationId::new(employer, EntityType::Organization).expect("an organization"),
    );
    let fact = mineworld_sdk::wording::sample_fact::<E>(
        crate::codec::encode(&event),
        WorldTime::from_seconds(11 * 3_600 + 1_921),
        Visibility::Participants,
        vec![ada, ben],
        vec![ada, ben],
    );
    mineworld_sdk::wording::WordingSample {
        world,
        fact,
        actor: ada,
        other: ben,
        perspectives_differ: true,
    }
}

#[cfg(test)]
mod tests {
    use mineworld_contracts::{
        Affordance, EntityId, EntityType, ItemId, SpatialRequirement, WordingRef,
    };

    use crate::action::Buy;

    /// A-4 / M9 (G-28): a `buy` offer names the kind it buys and its price, by reference; the shop is "here".
    #[test]
    fn a_buy_offer_names_the_kind_and_the_price() {
        let newspaper = ItemId::new(EntityId::from_raw(60), EntityType::Item).expect("an item");
        let offer = Affordance::available(
            mineworld_contracts::ActionTypeId::from_static("buy"),
            None,
            SpatialRequirement::NONE,
        )
        .with_payload(serde_json::to_value(Buy::new(newspaper, 200)).expect("encodes"));
        let wording = super::offer(&offer).expect("worded");
        assert_eq!(wording.text(), "buy one {0} for {1} here");
        assert_eq!(
            wording.refs(),
            &[
                WordingRef::Kind("60".to_owned()),
                WordingRef::Amount {
                    value: 200,
                    unit: "money".to_owned()
                }
            ]
        );
    }
}
