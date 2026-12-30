//! `V`: the part of an Observation the choice reads (`pr-mt2-drive-occasions.md` D-MT2-10).
//!
//! It holds bands, places, people and offers, and **no instant and no continuous quantity**: two
//! Observations of one state of the world, taken at different instants, give equal views. That is what makes
//! a consult between two changes return what the last one did (premise P2 of `ARC-398`).

use std::collections::{BTreeMap, BTreeSet};

use mineworld_contracts::{
    Action, Affordance, Component, EntityId, ItemId, Observation, PerceivedEntity, PlaceId,
    Rejection, Tag,
};
use mineworld_conversation::EndConversation;
use mineworld_group_activity::{Invite, Participation, SentInvitations};
use mineworld_movement::{Barred, Destination, DisclosedBarred, Ways};
use mineworld_rule_controller::needs::{i_sleep, own, sleeping};
use mineworld_rule_controller::read::{destination_tags, disclosed, doorways, heading};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::choice::ACCEPT;
use crate::motive::{Motive, PerMotive};
use crate::parameters::TakesCompany;
use crate::serves::PICK_UP;

/// `motivation`'s record of my urges, by its component type.
const MOTIVES: &str = "motives";
/// `economy`'s list of the world's shops and their signs. This crate names no market crate (`ARC-35`).
const SHOP_STOCK: &str = "shop-stock";
/// `inventory`'s record of what I hold.
const HOLDINGS: &str = "holdings";
/// Why I can take nothing: my hands are full.
const CANNOT_CARRY: &str = "cannot-carry";
/// `home`'s record of where I live.
const HOME: &str = "home";

/// One offer the world says is possible now.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Offered {
    /// Its action type.
    pub act: String,
    /// Whom or what it is offered against.
    pub target: Option<EntityId>,
    /// The kind it names, for `eat`, `drink`, `buy`, `pick-up` and `put-down`.
    pub item: Option<ItemId>,
    /// Whether the world stated its whole payload.
    pub complete: bool,
}

/// What the choice reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct View {
    /// Whether I am asleep.
    pub asleep: bool,
    /// The band of each motive I have.
    pub bands: PerMotive<Option<u8>>,
    /// Whether I take part in an activity.
    pub taking_part: bool,
    /// Whether I am in a conversation: somebody I could end one with.
    pub conversing: bool,
    /// Where my walk goes, when I walk to a place.
    pub heading: Option<PlaceId>,
    /// Whom I am walking up to.
    pub approaching: Option<EntityId>,
    /// Whom I have invited: `true` while they have not answered, `false` when they declined.
    pub asked: BTreeMap<EntityId, bool>,
    /// What I am offered and may do now, in a fixed order.
    pub offers: BTreeSet<Offered>,
    /// Where I am.
    pub here: Option<PlaceId>,
    /// Where I live.
    pub home: Option<PlaceId>,
    /// Every place I can walk to, as far as I know: not one that is barred to me (`ARC-432`).
    pub reachable: BTreeSet<PlaceId>,
    /// The tags of each place whose tags I am told: where I am, and every place I can walk to.
    pub tags: BTreeMap<PlaceId, BTreeSet<Tag>>,
    /// Every shop, and whether its posted hours say it is open.
    pub shops: BTreeMap<PlaceId, bool>,
    /// The people here who sleep.
    pub sleeping: BTreeSet<EntityId>,
    /// The people here whom only the distance keeps me from inviting, and whom I can walk up to as far as I know.
    pub out_of_reach: BTreeSet<EntityId>,
    /// The kinds that nourish me, each with how much hunger one of it takes away.
    pub nourishing: BTreeMap<ItemId, u16>,
    /// How many of each kind I hold.
    pub held: BTreeMap<ItemId, u32>,
    /// Whether something that nourishes me lies here, whether or not I have a hand free for it.
    pub food_lies_here: bool,
    /// Whether I can carry no more. No shop could sell me anything, and I know it wherever I am. What a shop or its
    /// prices refuse me is not kept: the next one may differ.
    pub hands_full: bool,
    /// Whether I am awake, hold an invitation, and my wish for company is strong enough to take it (`takes_company_from`).
    /// A yes or no and never the wish itself, which moves while nothing happens. It is false for everybody else, so that it
    /// cannot turn between two changes: whoever is awake and holds an invitation answers it at the next occasion.
    pub company_is_welcome: bool,
}

/// The part of the `motives` record the choice reads: the band. How strong a wish is is read in one place only
/// (`company_is_welcome`).
#[derive(Deserialize)]
struct Motives {
    motives: Vec<Urge>,
}

#[derive(Deserialize)]
struct Urge {
    id: String,
    band: u8,
}

#[derive(Deserialize)]
struct Shops {
    shops: Vec<Shop>,
}

#[derive(Deserialize)]
struct Shop {
    place: PlaceId,
    /// Its sign. A record from before the sign lists only what is on sale, and reads as open.
    #[serde(default = "yes")]
    open: bool,
}

const fn yes() -> bool {
    true
}

#[derive(Deserialize)]
struct Holdings {
    held: Vec<Held>,
    /// The most I can carry, every kind together.
    #[serde(default)]
    capacity: Option<u32>,
}

impl Holdings {
    fn full(&self) -> bool {
        let carried: u32 = self.held.iter().map(|line| line.count).sum();
        self.capacity.is_some_and(|most| carried >= most)
    }
}

#[derive(Deserialize)]
struct Held {
    item: ItemId,
    count: u32,
}

#[derive(Deserialize)]
struct Home {
    place: PlaceId,
}

impl View {
    /// What `observation` tells its observer that the choice reads.
    pub fn of(observation: &Observation<Value>, takes_company: TakesCompany) -> Self {
        let me = observation.observer();
        let mine = observation.entity(me);
        let here = observation.self_location().map(|here| here.place());
        let ways = mine
            .and_then(disclosed::<Ways>)
            .map_or_else(Vec::new, |ways| ways.0);
        let mut reachable: BTreeSet<PlaceId> = ways.iter().map(|way| way.place).collect();
        let mut tags: BTreeMap<PlaceId, BTreeSet<Tag>> = ways
            .into_iter()
            .map(|way| (way.place, way.tags.into_iter().collect()))
            .collect();
        if let Some(here) = observation.self_location().copied() {
            let signs = destination_tags(observation, here).into_iter();
            tags.extend(signs.map(|(place, tags)| (place, tags.into_iter().collect())));
            if let Some(doors) = doorways(observation, here) {
                reachable.extend(doors.iter().map(|passage| passage.to()));
            }
            if let Some(place) = observation.entity(here.place().entity_id()) {
                tags.insert(here.place(), place.tags().iter().cloned().collect());
            }
        }
        let barred = barred(observation);
        reachable.retain(|place| !barred.places.contains(place));
        let walk = heading(observation);
        let here_too = |person: &EntityId| {
            let entity = observation.entity(*person);
            entity.is_some_and(|entity| entity.location().map(|at| at.place()) == here)
        };
        let nourishing: BTreeMap<ItemId, u16> = own(observation)
            .map(|felt| {
                felt.kinds
                    .iter()
                    .chain(&felt.nourishment)
                    .filter(|kind| kind.hunger > 0)
                    .map(|kind| (kind.item, kind.hunger))
                    .collect()
            })
            .unwrap_or_default();
        let holdings = record::<Holdings>(observation, HOLDINGS);
        let hands_full = holdings.as_ref().is_some_and(Holdings::full);
        Self {
            asleep: i_sleep(observation),
            company_is_welcome: company_is_welcome(observation, takes_company),
            bands: bands(observation),
            taking_part: mine.and_then(disclosed::<Participation>).is_some(),
            conversing: observation
                .affordances()
                .iter()
                .any(|offer| *offer.action_type() == EndConversation::ACTION_TYPE),
            heading: match walk {
                Some(Destination::Place(to)) => Some(to.place()),
                _ => None,
            },
            approaching: match walk {
                Some(Destination::Person(to)) => Some(to.entity_id()),
                _ => None,
            },
            asked: mine
                .and_then(disclosed::<SentInvitations>)
                .map(|asked| {
                    asked
                        .sent()
                        .iter()
                        .map(|sent| (sent.to().entity_id(), !sent.declined()))
                        .collect()
                })
                .unwrap_or_default(),
            offers: offers(observation),
            here,
            home: record::<Home>(observation, HOME).map(|home| home.place),
            reachable,
            tags,
            shops: record::<Shops>(observation, SHOP_STOCK)
                .map(|stock| {
                    stock
                        .shops
                        .into_iter()
                        .map(|shop| (shop.place, shop.open))
                        .collect()
                })
                .unwrap_or_default(),
            sleeping: observation
                .entities()
                .iter()
                .map(PerceivedEntity::id)
                .filter(|person| *person != me && sleeping(observation, *person))
                .collect(),
            out_of_reach: observation
                .affordances()
                .iter()
                .filter(|offer| {
                    *offer.action_type() == Invite::ACTION_TYPE
                        && offer.unavailable_reason() == Some(&Rejection::TooFarAway)
                })
                .filter_map(Affordance::target)
                .filter(here_too)
                .filter(|person| !barred.people.contains(person))
                .filter(|person| {
                    let theirs = observation
                        .entity(*person)
                        .and_then(disclosed::<Participation>);
                    theirs.is_none()
                })
                .collect(),
            held: holdings
                .map(|mine| {
                    mine.held
                        .into_iter()
                        .map(|line| (line.item, line.count))
                        .collect()
                })
                .unwrap_or_default(),
            food_lies_here: food_lies_here(observation, &nourishing),
            hands_full,
            nourishing,
        }
    }

    /// Whether somebody I invited has not answered yet.
    pub fn waiting(&self) -> bool {
        self.asked.values().any(|unanswered| *unanswered)
    }
}

/// My own record `component`, decoded as `T`.
fn record<T: DeserializeOwned>(observation: &Observation<Value>, component: &str) -> Option<T> {
    let found = observation
        .entity(observation.observer())?
        .components()
        .iter()
        .find(|record| record.component_type().as_str() == component)?;
    serde_json::from_value(found.payload().clone()).ok()
}

/// Where and to whom I could not get, for as long as what stopped me is still there.
#[derive(Default)]
struct BarredToMe {
    places: BTreeSet<PlaceId>,
    people: BTreeSet<EntityId>,
}

fn barred(observation: &Observation<Value>) -> BarredToMe {
    let mut to_me = BarredToMe::default();
    let Some(barred) = record::<DisclosedBarred>(observation, Barred::COMPONENT_TYPE.as_str())
    else {
        return to_me;
    };
    for way in barred.ways() {
        match way.destination() {
            // Only the place as a whole: a spot in it that is shut says nothing about the rest.
            Destination::Place(to) if to.local().is_none() => {
                to_me.places.insert(to.place());
            }
            Destination::Person(to) => {
                to_me.people.insert(to.entity_id());
            }
            _ => {}
        }
    }
    to_me
}

fn bands(observation: &Observation<Value>) -> PerMotive<Option<u8>> {
    let mut bands = PerMotive::default();
    for urge in record::<Motives>(observation, MOTIVES).map_or_else(Vec::new, |found| found.motives)
    {
        if let Some(motive) = Motive::named(&urge.id) {
            *bands.of_mut(motive) = Some(urge.band);
        }
    }
    bands
}

/// Whether the observer is awake, holds an invitation, and wishes for company at least as much as `takes_company` says.
fn company_is_welcome(observation: &Observation<Value>, takes_company: TakesCompany) -> bool {
    #[derive(Deserialize)]
    struct Wishes {
        motives: Vec<Wish>,
    }
    #[derive(Deserialize)]
    struct Wish {
        id: String,
        #[serde(rename = "intensity")]
        points: u16,
    }
    let TakesCompany::From(least) = takes_company else {
        return false;
    };
    let invited = observation
        .affordances()
        .iter()
        .any(|offer| offer.is_available() && offer.action_type().as_str() == ACCEPT);
    invited
        && !i_sleep(observation)
        && record::<Wishes>(observation, MOTIVES).is_some_and(|found| {
            found
                .motives
                .iter()
                .any(|wish| wish.id == Motive::Company.slug() && wish.points >= least)
        })
}

fn offers(observation: &Observation<Value>) -> BTreeSet<Offered> {
    observation
        .affordances()
        .iter()
        .filter(|offer| offer.is_available())
        .map(|offer| Offered {
            act: offer.action_type().as_str().to_owned(),
            target: offer.target(),
            item: item_named(offer),
            complete: offer.payload().is_some(),
        })
        .collect()
}

/// Whether a `pick-up` of a kind in `nourishing` is offered, or refused only because my hands are full.
fn food_lies_here(observation: &Observation<Value>, nourishing: &BTreeMap<ItemId, u16>) -> bool {
    let within_reach = |offer: &&Affordance<Value>| {
        offer.is_available()
            || matches!(offer.unavailable_reason(),
                Some(Rejection::System { code, .. }) if code.as_str() == CANNOT_CARRY)
    };
    observation
        .affordances()
        .iter()
        .filter(|offer| offer.action_type().as_str() == PICK_UP)
        .filter(within_reach)
        .filter_map(item_named)
        .any(|item| nourishing.contains_key(&item))
}

/// The kind a complete offer names: `eat`, `drink`, `buy`, `pick-up` and `put-down` do.
pub(crate) fn item_named(offer: &Affordance<Value>) -> Option<ItemId> {
    serde_json::from_value(offer.payload()?.get("item")?.clone()).ok()
}
