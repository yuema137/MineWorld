//! How this pack words its facts, its offers and its refusals (`docs/DECISIONS.md` `ARC-396`).
//!
//! ```text
//! look-up-began   I began to look up Rules in Town records.
//! looked-up       I looked up Rules in Town records: 7 entries, 5 read.  /  …: nothing is filed there.
//! entry-read      "title", filed {n}: "text"  It has 2 earlier versions.
//!                 "title", withdrawn {n}. It said: "text"
//! look-up-ended   I left before I had read anything in Town records.
//! look-up (offer) look up Rules in Town records
//! ```
//!
//! An entry is quoted under its title and date, never stated as how the world is. The entry's own values keep
//! their numbers; the instant comes after them. Every one of these facts reaches the reader alone.

use mineworld_contracts::{
    Affordance, EventEnvelope, MAX_WORDING_BYTES, Rejection, Wording, WordingRef,
};
use mineworld_kernel::WorldRead;
use mineworld_sdk::wording::{RefusedRequest, words};

use crate::codec;
use crate::event::{EntryRead, LookUpBegan, LookUpEnded, LookedUp, WhyEnded};
use crate::ids::{CollectionId, HeadingId};
use crate::lookup::LookUp;
use crate::shelf::Register;
use crate::title;

/// `Rules in Town records`, and `Town records` alone; by their ids in a world that no longer has them.
pub(crate) fn titles(
    world: &WorldRead<'_>,
    collection: &CollectionId,
    heading: &HeadingId,
) -> (String, String) {
    let register = Register::read(world).map(|(_, register)| register);
    let kept = register
        .as_ref()
        .and_then(|register| register.collection(collection));
    let named = kept.map_or_else(|| collection.to_string(), |kept| kept.title.clone());
    let under = kept
        .and_then(|kept| kept.heading(heading))
        .map_or_else(|| heading.to_string(), |heading| heading.title.clone());
    (format!("{under} in {named}"), named)
}

fn counted(count: u32, one: &str, more: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { more })
}

/// The line one entry is read as, and its references. Never longer than a wording may be: only the title gives way.
pub(crate) fn line(entry: &EntryRead) -> (String, Vec<WordingRef>) {
    let said = &entry.said;
    let mut refs = said.values.clone();
    let at = refs.len();
    refs.push(WordingRef::Instant(said.filed_at));
    let rest = if said.withdrawn {
        format!("\", withdrawn {{{at}}}. It said: \"{}\"", said.text)
    } else {
        format!("\", filed {{{at}}}: \"{}\"", said.text)
    };
    let room = MAX_WORDING_BYTES.saturating_sub(rest.len() + 1);
    let mut text = format!("\"{}{rest}", title::shortened(&said.title, room));
    if entry.earlier() > 0 {
        let earlier = counted(entry.earlier(), "earlier version", "earlier versions");
        let more = format!(" It has {earlier}.");
        if text.len() + more.len() <= MAX_WORDING_BYTES {
            text.push_str(&more);
        }
    }
    (text, refs)
}

/// This pack's wording of `fact`, or `None` for one no Person perceives.
pub(crate) fn fact(fact: &EventEnvelope, world: &WorldRead<'_>) -> Option<Wording> {
    let record = fact.payload();
    match fact.event_type().as_str() {
        "look-up-began" => {
            let began: LookUpBegan = codec::event_payload(record).ok()?;
            let (what, _) = titles(world, &began.collection, &began.heading);
            words(format!("I began to look up {what}."), vec![])
        }
        "looked-up" => {
            let looked: LookedUp = codec::event_payload(record).ok()?;
            let (what, _) = titles(world, &looked.collection, &looked.heading);
            let found = if looked.matched == 0 {
                "nothing is filed there".to_owned()
            } else {
                let matched = counted(looked.matched, "entry", "entries");
                format!("{matched}, {} read", looked.shown)
            };
            words(format!("I looked up {what}: {found}."), vec![])
        }
        "entry-read" => {
            let (text, refs) = line(&codec::event_payload(record).ok()?);
            words(text, refs)
        }
        "look-up-ended" => {
            let ended: LookUpEnded = codec::event_payload(record).ok()?;
            let (_, collection) = titles(world, &ended.collection, &ended.heading);
            let how = match ended.reason {
                WhyEnded::Left => "left",
                WhyEnded::FellAsleep => "fell asleep",
            };
            words(
                format!("I {how} before I had read anything in {collection}."),
                vec![],
            )
        }
        _ => None,
    }
}

/// `look up Rules in Town records`.
pub(crate) fn offer(
    offer: &Affordance<serde_json::Value>,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    let act: LookUp = serde_json::from_value(offer.payload()?.clone()).ok()?;
    let (what, _) = titles(world, &act.collection, &act.heading);
    words(format!("look up {what}"), vec![])
}

/// Why a `look-up` did not happen.
pub(crate) fn refusal(
    rejection: &Rejection,
    request: &RefusedRequest<'_>,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    let act = request
        .payload
        .and_then(|payload| serde_json::from_value::<LookUp>(payload.clone()).ok());
    let text = match (rejection, act) {
        (Rejection::TooFarAway, Some(act)) => {
            let (_, collection) = titles(world, &act.collection, &act.heading);
            format!("{collection} cannot be looked up here.")
        }
        (Rejection::Busy, _) => "I am still looking something up.".to_owned(),
        (Rejection::System { .. }, _) => "There are no such records.".to_owned(),
        (Rejection::NoSupportedInteraction, _) => "Nobody can be looked up like that.".to_owned(),
        _ => return None,
    };
    words(text, vec![])
}

/// One sample per worded kind, for the installed set's wording gate (I-FR-6): a world that keeps no
/// records, so collections are named by their ids.
pub(crate) fn samples() -> Vec<mineworld_sdk::wording::WordingSample> {
    use mineworld_contracts::WorldTime;

    use crate::shelf::Version;

    let town = || CollectionId::new("town-records").expect("an id");
    let rules = || HeadingId::new("rules").expect("an id");
    let said = |withdrawn| Version {
        title: "Fines for lateness".to_owned(),
        text: "It is in force since {0}.".to_owned(),
        values: vec![WordingRef::Instant(WorldTime::from_seconds(3_600))],
        by: None,
        filed_at: WorldTime::from_seconds(7_200),
        withdrawn,
    };
    let entry = |reader, version, withdrawn| EntryRead {
        reader,
        collection: town(),
        heading: rules(),
        entry: 1,
        version,
        said: said(withdrawn),
    };
    let looked = |reader, matched, shown| LookedUp {
        reader,
        collection: town(),
        heading: rules(),
        matched,
        shown,
    };
    let ended = |reader, reason| LookUpEnded {
        reader,
        collection: town(),
        heading: rules(),
        reason,
    };
    vec![
        sample(|reader, place| LookUpBegan {
            reader,
            place,
            collection: town(),
            heading: rules(),
        }),
        sample(|reader, _| looked(reader, 7, 5)),
        sample(|reader, _| looked(reader, 0, 0)),
        sample(|reader, _| entry(reader, 3, false)),
        sample(|reader, _| entry(reader, 1, true)),
        sample(|reader, _| ended(reader, WhyEnded::Left)),
        sample(|reader, _| ended(reader, WhyEnded::FellAsleep)),
    ]
}

/// A world with Ada, who looks something up in the hall, and Ben, who never perceives it: he stands in
/// for the second perceiver the gate asks for, and reads the same words.
fn sample<E: mineworld_contracts::Event + serde::Serialize>(
    make: impl FnOnce(mineworld_contracts::PersonId, mineworld_contracts::PlaceId) -> E,
) -> mineworld_sdk::wording::WordingSample {
    use mineworld_contracts::{EntityKey, EntityType, PersonId, PlaceId, Visibility, WorldTime};

    let mut world = mineworld_kernel::World::new();
    let mut create = |key: &str, kind| {
        let key = EntityKey::new(key).expect("a key");
        world.create_entity(key, kind).expect("created")
    };
    let (ada, ben) = (
        create("ada", EntityType::Person),
        create("ben", EntityType::Person),
    );
    let hall = create("hall", EntityType::Place);
    let event = make(
        PersonId::new(ada, EntityType::Person).expect("a person"),
        PlaceId::new(hall, EntityType::Place).expect("a place"),
    );
    let fact = mineworld_sdk::wording::sample_fact::<E>(
        codec::encode(&event),
        WorldTime::from_seconds(9 * 3_600),
        Visibility::Entities([ada].into()),
        vec![ada],
        vec![ada],
    );
    mineworld_sdk::wording::WordingSample {
        world,
        fact,
        actor: ada,
        other: ben,
        perspectives_differ: false,
    }
}
