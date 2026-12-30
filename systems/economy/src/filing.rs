//! What this pack leaves in a world's records (`docs/DECISIONS.md` `ARC-411`): when each shop sells.
//!
//! ```text
//! economy.shop-hours   hours/<place>/<operator>   "North Pier: opening hours"   It sells every day from 06:00 to 23:00.
//! ```

use mineworld_archive_filing::{Filer, Filing, FilingKey, Statement, TitlePart, Topic};
use mineworld_contracts::{Event, EventEnvelope, EventTypeId, SystemId};
use mineworld_kernel::{SystemIdentity, WorldRead};

use crate::event::ShopOpened;
use crate::hours::Hours;
use crate::system::EconomySystem;
use crate::wording::decode;

/// When each shop sells.
pub const SHOP_HOURS: Topic = Topic::from_static("economy.shop-hours");

impl Filer for EconomySystem {
    fn system(&self) -> SystemId {
        Self::ID
    }

    fn topics(&self) -> Vec<Topic> {
        vec![SHOP_HOURS]
    }

    fn kinds(&self) -> Vec<EventTypeId> {
        vec![ShopOpened::EVENT_TYPE]
    }

    fn file(&self, fact: &EventEnvelope, _: &WorldRead<'_>) -> Vec<Filing> {
        decode::<ShopOpened>(fact.payload())
            .and_then(|opened| hours_of(&opened))
            .into_iter()
            .collect()
    }
}

fn hours_of(opened: &ShopOpened) -> Option<Filing> {
    let (place, operator) = (opened.place().entity_id(), opened.operator());
    let key = format!("hours/{}/{}", place.raw(), operator.entity_id().raw());
    let statement = Statement {
        title: vec![
            TitlePart::Name(place),
            TitlePart::Words(": opening hours".to_owned()),
        ],
        text: format!("It {}.", Hours::words(opened.hours())),
        values: Vec::new(),
        by: Some(operator),
    };
    Some(Filing::current(
        SHOP_HOURS,
        FilingKey::new(key).ok()?,
        statement,
    ))
}
