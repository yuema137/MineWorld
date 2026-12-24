//! The `motives` record: what the holder alone is told about their own urges (`pr-mt1-traits-social.md`
//! D-MT1-5; E-3, E-9; I-MT1-5).
//!
//! ```json
//! { "motives": [ { "id": "company", "intensity": 612, "band": 2, "bands": 3, "word": "lonely" }, … ],
//!   "in_contact": false,
//!   "felt": [ { "state": "company", "word": "lonely", "band": 2, "bands": 3, "texts": { … } } ] }
//! ```
//!
//! Present states only: no other Person's motive, no rate, no threshold and no instant — in particular
//! never [`next_band_change`](crate::next_band_change) (C1). A perceiver who is not the holder receives
//! nothing from this pack.

use mineworld_contracts::{ComponentRecord, EntityId};
use mineworld_kernel::WorldRead;
use serde::Serialize;
use serde_json::Value;

use crate::codec;
use crate::component::Motivation;
use crate::derived::urges;
use crate::felt::{Felt, bands, felt, word};
use crate::interactions::parameters;

#[derive(Debug, Serialize)]
struct Disclosed {
    motives: Vec<Motive>,
    in_contact: bool,
    felt: Vec<Felt>,
}

#[derive(Debug, Serialize)]
struct Motive {
    id: &'static str,
    intensity: u16,
    band: u8,
    bands: u8,
    word: &'static str,
}

/// `subject`'s `motives` record for `observer`: only when they are the same Person and that Person has
/// a balance.
pub(crate) fn disclosed(
    world: &WorldRead<'_>,
    observer: EntityId,
    subject: EntityId,
) -> Vec<ComponentRecord<Value>> {
    if observer != subject {
        return Vec::new();
    }
    let Some(motivation) = world.component::<Motivation>(subject) else {
        return Vec::new();
    };
    // An unreadable provisions record withholds the record rather than guessing the parameters.
    let Ok(found) = parameters(world, subject) else {
        return Vec::new();
    };
    let all = urges(world, subject, motivation, world.at(), &found);
    let record = Disclosed {
        motives: all
            .iter()
            .map(|urge| Motive {
                id: urge.id.slug(),
                intensity: urge.intensity,
                band: urge.band,
                bands: bands(urge.id),
                word: word(urge.id, urge.band),
            })
            .collect(),
        in_contact: motivation.contact().any(),
        felt: all
            .iter()
            .filter_map(|urge| felt(urge.id, urge.band))
            .collect(),
    };
    vec![ComponentRecord::new::<Motivation>(
        subject,
        codec::to_value(&record),
    )]
}
