//! How this pack words its money facts and its offers for one observer (`docs/DECISIONS.md` `ARC-396`; PR FR-1
//! C4 and C6). Amounts are `amount` references in the world's money (`currency::MONEY`), formatted by the reader
//! from the `units` record this pack discloses.
//!
//! ```text
//! money-transferred   I paid {0} to {1}.  /  {0} paid me {1}.  /  {0} paid {1} to {2}.
//!                     an organization counterpart is left out: I paid {0}.  /  I was paid {0}.
//! sold                I bought {0} for {1} at {2}.  /  I sold {0} to {1} for {2}.  /  {0} bought {1} for {2} at {3}.
//!                     a person's own goods: "from {seller}" instead of "at {shop}"
//! listed              I put {0} on sale for {1} at {2}.  /  {0} put {1} on sale …  /  {0} went on sale for {1} at {2}.
//! price-set           I changed the price of {0} from {1} to {2} at {3}.  /  …  /  The price of {0} changed from …
//! withdrawn           I took {0} off sale at {1}.  /  {0} took {1} off sale …  /  {0} was taken off sale at {1}.
//! wage-unpaid         My employer could not pay me {0} for my shift.  /  {0} was not paid {1} for a shift.
//! deduction-unpaid    I could not pay the {0} deducted from my pay.   /  {0} could not pay the {1} deducted.
//! goods-seen          On sale here: {0} for {1}, {2} for {3}.  /  … and 4 more kinds.  /  Nothing is on sale here.
//!                     as many kinds as one line holds; nothing to whoever keeps the shop, who is told of none
//! buy (offer)         buy one {0} for {1} here  /  buy one {0} for {1} from {2}
//! ```
//!
//! A counterpart person is a reference named by the reader. An organization counterpart is left out of the
//! sentence until Organizations have names a person can learn (FR-3, Q-FR-6): "to someone" would add nothing. `wage-unpaid` and `deduction-unpaid` say "my employer" because their payloads say whose employer it
//! is. For the same reason a shop's sale and its prices are "at" the shop's place, never "from" its operator.
//! `price-set` states the ask: while a happening adjusts the shop's prices, a buyer pays another number.
//! Facts only (I-FR-8).

use mineworld_contracts::{
    Affordance, EntityId, EntityRole, EntityType, EventEnvelope, EventRecord, ItemId,
    MAX_WORDING_BYTES, PlaceId, Wording, WordingRef,
};
use mineworld_kernel::WorldRead;
use mineworld_sdk::wording::words;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::action::Buy;
use crate::component::Shop;
use crate::currency::MONEY;
use crate::event::{
    DeductionUnpaid, GoodsSeen, Listed, MoneyTransferred, PriceSet, Sold, WageUnpaid, Withdrawn,
};
use crate::shelf::OnSale;

pub(crate) fn decode<E: mineworld_contracts::Event + DeserializeOwned>(
    record: &EventRecord,
) -> Option<E> {
    serde_json::from_slice(record.payload_for::<E>().ok()?).ok()
}

pub(crate) fn money(amount: u64) -> WordingRef {
    WordingRef::Amount {
        value: i64::try_from(amount).unwrap_or(i64::MAX),
        unit: MONEY.to_owned(),
    }
}

/// A payer or payee as a reference, typed by what the world says it is; `None` for an organization, which a
/// person cannot learn the name of yet (FR-3).
pub(crate) fn party(world: &WorldRead<'_>, id: EntityId) -> Option<WordingRef> {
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

fn kind(item: ItemId) -> WordingRef {
    WordingRef::Kind(item.entity_id().raw().to_string())
}

fn at(place: PlaceId) -> WordingRef {
    WordingRef::Entity {
        id: place.entity_id(),
        role: EntityRole::Place,
    }
}

fn is(world: &WorldRead<'_>, id: EntityId, entity_type: EntityType) -> bool {
    world
        .entity(id)
        .is_some_and(|entity| entity.entity_type() == entity_type)
}

/// A sentence written with its references in place: [`Says::put`] adds one and gives its placeholder.
#[derive(Default)]
struct Says {
    refs: Vec<WordingRef>,
}

impl Says {
    fn put(&mut self, reference: WordingRef) -> String {
        self.refs.push(reference);
        format!("{{{}}}", self.refs.len() - 1)
    }

    fn done(self, text: String) -> Option<Wording> {
        words(text, self.refs)
    }
}

/// A sale, to the buyer, to a person who sold, and to anybody else who was there.
fn sold(sold: &Sold, observer: EntityId, world: &WorldRead<'_>) -> Option<Wording> {
    let mut says = Says::default();
    let (item, price) = (kind(sold.item()), money(sold.price()));
    if sold.seller() == observer {
        let (item, buyer) = (says.put(item), says.put(person(sold.buyer())));
        let price = says.put(price);
        return says.done(format!("I sold {item} to {buyer} for {price}."));
    }
    let buyer = if sold.buyer() == observer {
        "I".to_owned()
    } else {
        says.put(person(sold.buyer()))
    };
    let (item, price) = (says.put(item), says.put(price));
    let seller = if is(world, sold.seller(), EntityType::Person) {
        format!("from {}", says.put(person(sold.seller())))
    } else {
        format!("at {}", says.put(at(sold.place())))
    };
    says.done(format!("{buyer} bought {item} for {price} {seller}."))
}

/// Who changed an ask: the observer, somebody they saw do it, or nobody a person could see (a shop at genesis).
enum Asker {
    Me,
    Other(EntityId),
    Nobody,
}

impl Asker {
    /// The fact is about the seller and, where they are not the same, whoever acted for the shop.
    fn of(fact: &EventEnvelope, observer: EntityId, world: &WorldRead<'_>) -> Self {
        if fact.subjects().contains(&observer) {
            return Self::Me;
        }
        fact.subjects()
            .iter()
            .copied()
            .find(|id| is(world, *id, EntityType::Person))
            .map_or(Self::Nobody, Self::Other)
    }

    /// Who, as a sentence begins with them; `None` for nobody.
    fn said(self, says: &mut Says) -> Option<String> {
        match self {
            Self::Me => Some("I".to_owned()),
            Self::Other(id) => Some(says.put(person(id))),
            Self::Nobody => None,
        }
    }
}

/// " at {shop}" for a shop's ask; nothing for a person's own, which goes where they go.
fn at_shop(
    says: &mut Says,
    fact: &EventEnvelope,
    seller: EntityId,
    world: &WorldRead<'_>,
) -> String {
    match fact.place() {
        Some(place) if !is(world, seller, EntityType::Person) => {
            format!(" at {}", says.put(at(place)))
        }
        _ => String::new(),
    }
}

fn listed(
    fact: &EventEnvelope,
    listed: &Listed,
    observer: EntityId,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    let mut says = Says::default();
    let who = Asker::of(fact, observer, world).said(&mut says);
    let item = says.put(kind(listed.item()));
    let price = says.put(money(listed.price()));
    let shop = at_shop(&mut says, fact, listed.seller(), world);
    says.done(match who {
        Some(who) => format!("{who} put {item} on sale for {price}{shop}."),
        None => format!("{item} went on sale for {price}{shop}."),
    })
}

fn price_set(
    fact: &EventEnvelope,
    set: &PriceSet,
    observer: EntityId,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    let mut says = Says::default();
    let who = Asker::of(fact, observer, world).said(&mut says);
    let item = says.put(kind(set.item()));
    let (from, to) = (says.put(money(set.from())), says.put(money(set.to())));
    let shop = at_shop(&mut says, fact, set.seller(), world);
    says.done(match who {
        Some(who) => format!("{who} changed the price of {item} from {from} to {to}{shop}."),
        None => format!("The price of {item} changed from {from} to {to}{shop}."),
    })
}

fn withdrawn(
    fact: &EventEnvelope,
    withdrawn: &Withdrawn,
    observer: EntityId,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    let mut says = Says::default();
    let who = Asker::of(fact, observer, world).said(&mut says);
    let item = says.put(kind(withdrawn.item()));
    let shop = at_shop(&mut says, fact, withdrawn.seller(), world);
    says.done(match who {
        Some(who) => format!("{who} took {item} off sale{shop}."),
        None => format!("{item} was taken off sale{shop}."),
    })
}

/// A shelf in one sentence: as many kinds as it holds, and how many it leaves out.
fn goods_seen(seen: &GoodsSeen, observer: EntityId, world: &WorldRead<'_>) -> Option<Wording> {
    let kept = world
        .component::<Shop>(seen.place().entity_id())
        .is_some_and(|shop| shop.kept_by(observer));
    if kept {
        return None;
    }
    if seen.kinds() == 0 {
        return words("Nothing is on sale here.", Vec::new());
    }
    let left_out = |stated: usize| match seen.kinds() as usize - stated {
        0 => ".".to_owned(),
        1 => " and 1 more kind.".to_owned(),
        more => format!(" and {more} more kinds."),
    };
    let mut says = Says::default();
    let mut text = "On sale here:".to_owned();
    for (index, line) in seen.on_sale().iter().enumerate() {
        let comma = if index == 0 { "" } else { "," };
        let next = format!("{comma} {{{}}} for {{{}}}", 2 * index, 2 * index + 1);
        if text.len() + next.len() + left_out(index + 1).len() > MAX_WORDING_BYTES {
            return says.done(text + &left_out(index));
        }
        text.push_str(&next);
        says.put(kind(line.item()));
        says.put(money(line.price()));
    }
    let end = left_out(seen.on_sale().len());
    says.done(text + &end)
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
        "sold" => sold(&decode(record)?, observer, world),
        "listed" => listed(fact, &decode(record)?, observer, world),
        "price-set" => price_set(fact, &decode(record)?, observer, world),
        "withdrawn" => withdrawn(fact, &decode(record)?, observer, world),
        "goods-seen" => goods_seen(&decode(record)?, observer, world),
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

/// Samples of every worded kind, for the installed set's wording gate (I-FR-6): Ada (the actor), Ben (another
/// perceiver) and an employer, in a world with no state. A sale and an ask have one more each, where the sentence is
/// another for a person's own goods or for a shop nobody was seen to act for.
pub(crate) fn samples() -> Vec<mineworld_sdk::wording::WordingSample> {
    vec![
        sample(|ada, _, employer| {
            MoneyTransferred::new(ada.entity_id(), employer.entity_id(), 165)
        }),
        sample(|ada, _, employer| WageUnpaid::new(ada, employer, 1_200)),
        sample(|ada, _, employer| DeductionUnpaid::new(ada, employer, 165)),
        sample_of(|ada, _, employer, item, place| {
            Sold::new(employer.entity_id(), ada.entity_id(), item, 267, place)
        }),
        sample_of(|ada, ben, _, item, place| {
            Sold::new(ben.entity_id(), ada.entity_id(), item, 267, place)
        }),
        sample_of(|ada, _, _, item, _| Listed::new(ada.entity_id(), item, 267)),
        sample_by(By::Shop, |_, _, employer, item, _| {
            Listed::new(employer.entity_id(), item, 267)
        }),
        sample_of(|ada, _, _, item, _| PriceSet::new(ada.entity_id(), item, 267, 240)),
        sample_of(|ada, _, _, item, _| Withdrawn::new(ada.entity_id(), item)),
        sample_by(By::Shop, |_, _, _, item, place| {
            GoodsSeen::new(place, vec![OnSale::new(item, 267)], 4)
        }),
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
    sample_of(|ada, ben, employer, _, _| make(ada, ben, employer))
}

/// [`sample`] with a kind of thing and a shop's place as well.
fn sample_of<E: mineworld_contracts::Event + serde::Serialize>(
    make: impl FnOnce(
        mineworld_contracts::PersonId,
        mineworld_contracts::PersonId,
        mineworld_contracts::OrganizationId,
        ItemId,
        PlaceId,
    ) -> E,
) -> mineworld_sdk::wording::WordingSample {
    sample_by(By::Ada, make)
}

/// Whom a sample's fact is about.
enum By {
    /// Ada, who acted: the others read of her.
    Ada,
    /// The shop at its place, with nobody seen to act: everybody reads the same.
    Shop,
}

fn sample_by<E: mineworld_contracts::Event + serde::Serialize>(
    by: By,
    make: impl FnOnce(
        mineworld_contracts::PersonId,
        mineworld_contracts::PersonId,
        mineworld_contracts::OrganizationId,
        ItemId,
        PlaceId,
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
    let (bread, store) = (
        entity("bread", EntityType::Item),
        entity("store", EntityType::Place),
    );
    let event = make(
        PersonId::new(ada, EntityType::Person).expect("a person"),
        PersonId::new(ben, EntityType::Person).expect("a person"),
        OrganizationId::new(employer, EntityType::Organization).expect("an organization"),
        ItemId::new(bread, EntityType::Item).expect("an item"),
        PlaceId::new(store, EntityType::Place).expect("a place"),
    );
    let (subject, perspectives_differ) = match by {
        By::Ada => (ada, true),
        By::Shop => (employer, false),
    };
    let mut fact = mineworld_sdk::wording::sample_fact::<E>(
        crate::codec::encode(&event),
        WorldTime::from_seconds(11 * 3_600 + 1_921),
        Visibility::Participants,
        vec![subject],
        vec![ada, ben],
    );
    if let By::Shop = by {
        fact = fact.at_place(PlaceId::new(store, EntityType::Place).expect("a place"));
    }
    mineworld_sdk::wording::WordingSample {
        world,
        fact,
        actor: ada,
        other: ben,
        perspectives_differ,
    }
}

#[cfg(test)]
mod tests {
    use mineworld_contracts::{
        Affordance, EntityId, EntityRole, EntityType, EventEnvelope, ItemId, PlaceId,
        SpatialRequirement, WordingRef,
    };

    use crate::action::Buy;

    /// A shop's sale and asks are at the shop, a person's are theirs, and whoever acted is named: each fact as every kind
    /// of observer reads it.
    #[test]
    fn a_sale_and_an_ask_say_what_where_and_for_how_much() {
        use mineworld_contracts::{EntityKey, Event, Visibility, WorldTime};
        use serde::Serialize;

        use crate::event::{Listed, PriceSet, Sold, Withdrawn};

        let mut world = mineworld_kernel::World::new();
        let [ada, ben, cid, operator, store, bread] = [
            ("ada", EntityType::Person),
            ("ben", EntityType::Person),
            ("cid", EntityType::Person),
            ("operator", EntityType::Organization),
            ("store", EntityType::Place),
            ("bread", EntityType::Item),
        ]
        .map(|(key, kind)| {
            world
                .create_entity(EntityKey::new(key).expect("a key"), kind)
                .expect("an entity")
        });
        let named = [
            (ada, "ada", EntityRole::Person),
            (ben, "ben", EntityRole::Person),
            (store, "store", EntityRole::Place),
        ];
        let read = world.read();
        let item = ItemId::new(bread, EntityType::Item).expect("an item");
        let place = PlaceId::new(store, EntityType::Place).expect("a place");
        fn stated<E: Event + Serialize>(
            event: &E,
            subjects: Vec<EntityId>,
            place: PlaceId,
        ) -> EventEnvelope {
            mineworld_sdk::wording::sample_fact::<E>(
                crate::codec::encode(event),
                WorldTime::from_seconds(0),
                Visibility::Place(place),
                subjects,
                Vec::new(),
            )
            .at_place(place)
        }
        let shop = stated(
            &Sold::new(operator, ada, item, 267, place),
            vec![ada, operator],
            place,
        );
        let own = stated(
            &Sold::new(ben, ada, item, 267, place),
            vec![ada, ben],
            place,
        );
        let genesis = stated(&Listed::new(operator, item, 267), vec![operator], place);
        let kept = stated(
            &PriceSet::new(operator, item, 267, 240),
            vec![operator, ben],
            place,
        );
        let gone = stated(&Withdrawn::new(operator, item), vec![operator, ben], place);
        let mine = stated(&Listed::new(ben, item, 300), vec![ben], place);
        // Each line with its references written out, so that no two can change places.
        let read_out = |fact: &EventEnvelope, observer| {
            let wording = super::fact(fact, observer, &read).expect("worded");
            let mut text = wording.text().to_owned();
            for (n, reference) in wording.refs().iter().enumerate() {
                let said = match reference {
                    WordingRef::Entity { id, role } => {
                        let (_, key, expected) = named
                            .iter()
                            .find(|(known, ..)| known == id)
                            .expect("a known entity");
                        assert_eq!(role, expected, "{key}");
                        (*key).to_owned()
                    }
                    WordingRef::Kind(kind) => {
                        assert_eq!(*kind, bread.raw().to_string());
                        "bread".to_owned()
                    }
                    WordingRef::Amount { value, unit } => format!("{value} {unit}"),
                    other => panic!("a trade refers to {other:?}"),
                };
                text = text.replace(&format!("{{{n}}}"), &said);
            }
            text
        };
        for (fact, observer, expected) in [
            (&shop, ada, "I bought bread for 267 money at store."),
            (&shop, cid, "ada bought bread for 267 money at store."),
            (&own, ada, "I bought bread for 267 money from ben."),
            (&own, ben, "I sold bread to ada for 267 money."),
            (&own, cid, "ada bought bread for 267 money from ben."),
            (&genesis, cid, "bread went on sale for 267 money at store."),
            (
                &kept,
                ben,
                "I changed the price of bread from 267 money to 240 money at store.",
            ),
            (
                &kept,
                cid,
                "ben changed the price of bread from 267 money to 240 money at store.",
            ),
            (&gone, ben, "I took bread off sale at store."),
            (&gone, cid, "ben took bread off sale at store."),
            (&mine, ben, "I put bread on sale for 300 money."),
            (&mine, cid, "ben put bread on sale for 300 money."),
        ] {
            assert_eq!(read_out(fact, observer), expected);
        }
    }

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
