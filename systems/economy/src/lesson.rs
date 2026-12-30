//! What this pack's facts teach whoever perceived them (`docs/DECISIONS.md` `ARC-405`): prices seen, what
//! I bought, and who paid me.
//!
//! ```text
//! economy.price-at     (kind, at the shop's place or the person selling) = the price of one, in minor units
//!                      from sold, to everybody who perceived it, and from price-set
//! economy.i-bought     (kind) = what I paid for one, and where or from whom, from sold, to the buyer
//! economy.i-was-paid   (payer) = the amount, from money-transferred, to whoever was paid
//! economy.looked-at    (shop) = how many kinds were on sale at this look, from goods-seen
//! economy.on-sale-at   (kind, shop) = the price of one, from goods-seen
//! ```
//!
//! While a happening has a shop's prices adjusted, `price-set` teaches nothing: it states the operator's
//! ask, and a buyer pays another number ([`Shop::adjustments`]). `listed` and `withdrawn` teach nothing
//! yet: what a shop has is the shop's goods, which `goods-seen` teaches where it is on (`ARC-420`).
//!
//! **One look, whole or not.** A kind that is gone states nothing, so its old row stays: "it was there once". A row belongs to
//! the last look when it was taught by the same fact as [`LOOKED_AT`]. Whoever holds fewer rows of that look than it counts
//! has forgotten one or was never told of it, and does not know that there was nothing else.
//! Neither slot has words yet: how such rows are shown to a reader is not decided (`person-memory.md` G-PM-8).

use mineworld_contracts::{
    EntityId, EntityRole, EntityType, Event, EventEnvelope, EventTypeId, SystemId, Wording,
    WordingRef,
};
use mineworld_kernel::{SystemIdentity, WorldRead};
use mineworld_presence::lesson::{
    Lesson, LessonProvider, LessonSource, LessonValue, Referent, SlotDeclaration, SlotId,
};
use mineworld_sdk::wording::words;

use crate::component::Shop;
use crate::event::{GoodsSeen, MoneyTransferred, PriceSet, Sold};
use crate::system::EconomySystem;
use crate::wording::{decode, money, party};

/// What one of a kind cost, at a shop or from a person.
pub const PRICE_AT: SlotId = SlotId::from_static("economy.price-at");
/// What I paid for one of a kind, and at which shop or to whom.
///
/// One row a kind: the last purchase. The seller is part of the value, so another shop, like another price,
/// is another value, and the row's days start again: bread bought on eight days, at two shops in turn, is
/// held as if bought on one. [`PRICE_AT`] has a row for each shop and keeps counting there.
pub const I_BOUGHT: SlotId = SlotId::from_static("economy.i-bought");
/// How many kinds were on sale the last time I looked at a shop's shelf, those not listed included. 0: nothing for me.
pub const LOOKED_AT: SlotId = SlotId::from_static("economy.looked-at");
/// What one of a kind cost where I saw it on sale.
pub const ON_SALE_AT: SlotId = SlotId::from_static("economy.on-sale-at");
/// What somebody paid me.
pub const I_WAS_PAID: SlotId = SlotId::from_static("economy.i-was-paid");

impl LessonProvider for EconomySystem {
    fn lessons_of(&self) -> SystemId {
        Self::ID
    }

    fn slots(&self) -> Vec<SlotDeclaration> {
        [PRICE_AT, I_BOUGHT, I_WAS_PAID, LOOKED_AT, ON_SALE_AT]
            .into_iter()
            .map(SlotDeclaration::ordinary)
            .collect()
    }

    fn taught_by(&self) -> Vec<EventTypeId> {
        vec![
            Sold::EVENT_TYPE,
            PriceSet::EVENT_TYPE,
            MoneyTransferred::EVENT_TYPE,
            GoodsSeen::EVENT_TYPE,
        ]
    }

    fn teaches(
        &self,
        world: &WorldRead<'_>,
        fact: &EventEnvelope,
        learner: EntityId,
    ) -> Vec<Lesson> {
        let kind = fact.event_type();
        if *kind == Sold::EVENT_TYPE {
            decode(fact.payload()).map_or_else(Vec::new, |sold| sale(world, &sold, learner))
        } else if *kind == PriceSet::EVENT_TYPE {
            decode(fact.payload())
                .and_then(|set| repriced(world, fact, &set, learner))
                .into_iter()
                .collect()
        } else if *kind == MoneyTransferred::EVENT_TYPE {
            decode(fact.payload())
                .and_then(|moved| paid(&moved, learner))
                .into_iter()
                .collect()
        } else if *kind == GoodsSeen::EVENT_TYPE {
            decode(fact.payload()).map_or_else(Vec::new, |seen| looked(&seen))
        } else {
            Vec::new()
        }
    }

    /// ```text
    /// price-at    I saw {0} for {1} at {2}.  /  I saw {0} for {1} from {2}.  /  I asked {1} for {0}.
    /// i-bought    I bought {0} for {1} at {2}.  /  I bought {0} for {1} from {2}.
    /// i-was-paid  {0} paid me {1}.  /  I was paid {0}.
    /// ```
    fn words_lesson(
        &self,
        world: &WorldRead<'_>,
        holder: EntityId,
        lesson: &Lesson,
    ) -> Option<Wording> {
        let subject = lesson.subject.entity()?;
        let kind = || WordingRef::Kind(subject.raw().to_string());
        let amount = || lesson.value.read().map(money);
        match lesson.slot.as_str() {
            "economy.price-at" => {
                let seller = lesson.key.as_ref()?.entity()?;
                if seller == holder {
                    return words("I asked {0} for {1}.", vec![amount()?, kind()]);
                }
                let (preposition, seller) = from(world, seller);
                words(
                    format!("I saw {{0}} for {{1}} {preposition} {{2}}."),
                    vec![kind(), amount()?, seller],
                )
            }
            "economy.i-bought" => {
                let (price, seller): Bought = lesson.value.read()?;
                let (preposition, seller) = from(world, seller);
                words(
                    format!("I bought {{0}} for {{1}} {preposition} {{2}}."),
                    vec![kind(), money(price), seller],
                )
            }
            "economy.i-was-paid" => match party(world, subject) {
                Some(payer) => words("{0} paid me {1}.", vec![payer, amount()?]),
                None => words("I was paid {0}.", vec![amount()?]),
            },
            _ => None,
        }
    }
}

/// What a purchase was: the price of one, and the shop's place or the person who sold it.
type Bought = (u64, EntityId);

/// Where something was on sale, as a sentence says it: at a shop's place, or from a person.
fn from(world: &WorldRead<'_>, seller: EntityId) -> (&'static str, WordingRef) {
    let (preposition, role) = if is(world, seller, EntityType::Place) {
        ("at", EntityRole::Place)
    } else {
        ("from", EntityRole::Person)
    };
    (preposition, WordingRef::Entity { id: seller, role })
}

fn is(world: &WorldRead<'_>, id: EntityId, kind: EntityType) -> bool {
    world
        .entity(id)
        .is_some_and(|entity| entity.entity_type() == kind)
}

fn price_at(
    item: EntityId,
    seller: EntityId,
    price: u64,
    learner: EntityId,
    mine: bool,
) -> Option<Lesson> {
    // What I ask is not a price I saw, unless I am the one who sets it.
    if seller == learner && !mine {
        return None;
    }
    Some(Lesson {
        subject: Referent::Entity(item),
        slot: PRICE_AT,
        key: Some(Referent::Entity(seller)),
        value: LessonValue::of(&price),
        source: if mine {
            LessonSource::Mine
        } else {
            LessonSource::Witnessed
        },
    })
}

/// A sale: the price, to everybody there; and to the buyer, that they bought it.
fn sale(world: &WorldRead<'_>, sold: &Sold, learner: EntityId) -> Vec<Lesson> {
    let item = sold.item().entity_id();
    let seller = if is(world, sold.seller(), EntityType::Organization) {
        sold.place().entity_id()
    } else {
        sold.seller()
    };
    let mut lessons: Vec<Lesson> = price_at(item, seller, sold.price(), learner, false)
        .into_iter()
        .collect();
    if sold.buyer() == learner {
        let bought: Bought = (sold.price(), seller);
        lessons.push(Lesson {
            subject: Referent::Entity(item),
            slot: I_BOUGHT,
            key: None,
            value: LessonValue::of(&bought),
            source: LessonSource::Mine,
        });
    }
    lessons
}

/// A new ask, unless the shop's prices are adjusted at the moment: then nobody pays that number.
fn repriced(
    world: &WorldRead<'_>,
    fact: &EventEnvelope,
    set: &PriceSet,
    learner: EntityId,
) -> Option<Lesson> {
    let seller = if is(world, set.seller(), EntityType::Organization) {
        let place = fact.place()?.entity_id();
        let shop = world.component::<Shop>(place)?;
        if !shop.adjustments().is_empty() {
            return None;
        }
        place
    } else {
        set.seller()
    };
    // The fact is about the seller and whoever set the price.
    let mine = fact.subjects().contains(&learner);
    price_at(set.item().entity_id(), seller, set.to(), learner, mine)
}

/// A look: how much there was, and each kind stated with its price.
fn looked(seen: &GoodsSeen) -> Vec<Lesson> {
    let shop = Referent::Entity(seen.place().entity_id());
    let look = Lesson {
        subject: shop.clone(),
        slot: LOOKED_AT,
        key: None,
        value: LessonValue::of(&seen.kinds()),
        source: LessonSource::Witnessed,
    };
    core::iter::once(look)
        .chain(seen.on_sale().iter().map(|kind| Lesson {
            subject: Referent::Entity(kind.item().entity_id()),
            slot: ON_SALE_AT,
            key: Some(shop.clone()),
            value: LessonValue::of(&kind.price()),
            source: LessonSource::Witnessed,
        }))
        .collect()
}

fn paid(moved: &MoneyTransferred, learner: EntityId) -> Option<Lesson> {
    (moved.to() == learner).then(|| Lesson {
        subject: Referent::Entity(moved.from()),
        slot: I_WAS_PAID,
        key: None,
        value: LessonValue::of(&moved.amount()),
        source: LessonSource::HappenedToMe,
    })
}
