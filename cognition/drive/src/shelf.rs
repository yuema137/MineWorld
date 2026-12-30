//! The shops that have nothing for me, as far as I know (`ARC-424`; `pr-drive-remembers-shops.md` §4.4).
//!
//! ```text
//! 1  I remember my last look at its shelf, whole: as many rows of that look as it counted
//! 2  since that look it has not opened, and its sign has announced no goods
//! 3  nothing I saw then both nourishes me and costs no more than I have
//! ```
//!
//! All three, or the shop is not among them: whoever does not know goes and looks. It reads my own memory, my own purse and
//! signs everybody can read, and never what a shop has now.
//!
//! [`since`] is the one place of this crate that reads the instant. Its answer turns only with a fact I perceive or at an
//! instant `economy` publishes as an occasion, so a consult between two changes still returns what the last one did.

use std::collections::{BTreeMap, BTreeSet};

use mineworld_contracts::{EntityId, EntityType, ItemId, Observation, PlaceId, WorldTime};
use mineworld_schedule::{DAY, TimeOfDay};
use serde::Deserialize;
use serde_json::Value;

use crate::view::record;

/// `recollection`'s record of what I perceived, and the two slots `economy` teaches from a look at a shelf.
const RECOLLECTION: &str = "recollection";
const LOOKED_AT: &str = "economy.looked-at";
const ON_SALE_AT: &str = "economy.on-sale-at";
/// `economy`'s record of my purse.
const WALLET: &str = "wallet";

/// What a shop's sign says about when to look again.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct Sign {
    #[serde(default)]
    hours: Vec<Opening>,
    #[serde(default)]
    goods_at: Vec<TimeOfDay>,
}

#[derive(Debug, Deserialize)]
struct Opening {
    from: TimeOfDay,
    until: TimeOfDay,
}

impl Sign {
    /// The times of day at which there may be something new: it opens, or goods arrive. An interval that begins where
    /// another ends opens nothing.
    fn reasons(&self) -> impl Iterator<Item = i64> + '_ {
        let opens = self
            .hours
            .iter()
            .map(|opening| opening.from)
            .filter(|from| self.hours.iter().all(|other| other.until != *from));
        opens
            .chain(self.goods_at.iter().copied())
            .map(TimeOfDay::seconds)
    }
}

#[derive(Deserialize)]
struct Remembered {
    rows: Vec<Row>,
}

/// The part of a remembered row this reads. The value stays as its owner wrote it until the slot is known.
#[derive(Deserialize)]
struct Row {
    subject: Value,
    slot: String,
    #[serde(default)]
    key: Value,
    value: Value,
    last_at: WorldTime,
    /// The first and the newest fact that taught it.
    cites: [Value; 2],
}

/// The Entity a remembered row is about, when it is about one.
fn entity(referent: &Value) -> Option<EntityId> {
    serde_json::from_value(referent.get("entity")?.clone()).ok()
}

#[derive(Deserialize)]
struct Wallet {
    balance: u64,
}

/// See the module. `signs` holds every shop that has a sign; a world without them has nothing to remember.
pub(crate) fn nothing_for_me(
    observation: &Observation<Value>,
    signs: &BTreeMap<PlaceId, Sign>,
    nourishes: impl Fn(ItemId) -> bool,
) -> BTreeSet<PlaceId> {
    if signs.is_empty() {
        return BTreeSet::new();
    }
    let rows =
        record::<Remembered>(observation, RECOLLECTION).map_or_else(Vec::new, |mine| mine.rows);
    let purse = record::<Wallet>(observation, WALLET).map_or(0, |mine| mine.balance);
    signs
        .iter()
        .filter(|(place, sign)| {
            let shop = Some(place.entity_id());
            let Some(look) = rows
                .iter()
                .find(|row| row.slot == LOOKED_AT && entity(&row.subject) == shop)
            else {
                return false;
            };
            let seen: Vec<&Row> = rows
                .iter()
                .filter(|row| row.slot == ON_SALE_AT && entity(&row.key) == shop)
                .filter(|row| row.cites[1] == look.cites[1])
                .collect();
            let whole = look.value.as_u64() == u64::try_from(seen.len()).ok();
            let for_me = |row: &&Row| {
                let kind =
                    entity(&row.subject).and_then(|id| ItemId::new(id, EntityType::Item).ok());
                kind.is_some_and(&nourishes)
                    && row.value.as_u64().is_some_and(|price| price <= purse)
            };
            whole && !since(observation, look.last_at, sign) && !seen.iter().any(for_me)
        })
        .map(|(place, _)| *place)
        .collect()
}

/// Whether one of the times on `sign` has come since `then`, and up to now.
fn since(observation: &Observation<Value>, then: WorldTime, sign: &Sign) -> bool {
    let now = observation.at().seconds();
    sign.reasons()
        .any(|time| (now - time).div_euclid(DAY) > (then.seconds() - time).div_euclid(DAY))
}
