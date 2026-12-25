//! The `motives` record: what the holder alone is told about their own urges (`pr-mt1-traits-social.md`
//! D-MT1-5; E-3, E-9; I-MT1-5; `ARC-398` for `form` and `input`).
//!
//! ```json
//! { "motives": [ { "id": "company", "form": "owned", "intensity": 612, "band": 2, "bands": 3, "word": "lonely" },
//!                { "id": "food", "form": "derived", "input": "needs.hunger", "intensity": 140, … }, … ],
//!   "in_contact": false,
//!   "felt": [ { "state": "company", "word": "lonely", "band": 2, "bands": 3, "texts": { … } } ] }
//! ```
//!
//! `motives` is the decision record on the common scale, owned and derived alike, so a Controller that
//! decides from the Observation alone reads the urges without recomputing a curve (red team on #860, N4:
//! intended and labelled). `felt` is the perceived words, owned motives only: hunger is felt once, as
//! `needs`' word. Present states only: no other Person's motive, no rate, no threshold and no instant — in
//! particular never [`next_band_change`](crate::next_band_change) (C1). A perceiver who is not the holder
//! receives nothing from this pack.

use mineworld_contracts::{ComponentRecord, EntityId};
use mineworld_kernel::WorldRead;
use serde::Serialize;
use serde_json::Value;

use crate::codec;
use crate::component::Motivation;
use crate::derived::{UrgeId, on_grid, urges};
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
    form: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    input: Option<&'static str>,
    intensity: u16,
    band: u8,
    bands: u8,
    word: &'static str,
}

/// An urge's form and, for a derived one, the `needs` value it is read from.
fn form(id: UrgeId, three_process: bool) -> (&'static str, Option<&'static str>) {
    match id {
        UrgeId::Company | UrgeId::Solitude => ("owned", None),
        UrgeId::Food => ("derived", Some("needs.hunger")),
        UrgeId::Sleep if three_process => ("derived", Some("needs.kss")),
        UrgeId::Sleep => ("derived", Some("needs.tiredness")),
    }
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
    let three_process = on_grid(world, subject);
    let all = urges(world, subject, motivation, world.at(), &found);
    let record = Disclosed {
        motives: all
            .iter()
            .map(|urge| {
                let (form, input) = form(urge.id, three_process);
                Motive {
                    id: urge.id.slug(),
                    form,
                    input,
                    intensity: urge.intensity,
                    band: urge.band,
                    bands: bands(urge.id),
                    word: word(urge.id, urge.band),
                }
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
