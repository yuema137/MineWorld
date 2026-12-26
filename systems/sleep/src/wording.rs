//! How this pack words its facts and offers for one observer (`docs/DECISIONS.md` `ARC-396`).
//!
//! ```text
//! invited-to-stay   I invited {0} to stay the night here, until {1}.
//!                   {0} invited me to stay the night at {1}, until {2}.
//! invite-to-stay    invite {0} to stay the night here
//! ```
//!
//! `fell-asleep`, `alarm-set` and `woke` are on the wording gate's pending list (FR-2).

use mineworld_contracts::{
    Action, Affordance, EntityId, EntityRole, Event, EventEnvelope, Wording, WordingRef,
};
use mineworld_sdk::wording::{WordingSample, words};

use crate::action::InviteToStay;
use crate::codec;
use crate::event::InvitedToStay;

fn person(id: EntityId) -> WordingRef {
    WordingRef::Entity {
        id,
        role: EntityRole::Person,
    }
}

/// `invited-to-stay` for its host or its guest, the only two who perceive it; nothing else yet.
pub(crate) fn fact(fact: &EventEnvelope, observer: EntityId) -> Option<Wording> {
    if *fact.event_type() != InvitedToStay::EVENT_TYPE {
        return None;
    }
    let invited: InvitedToStay = codec::event_payload(fact.payload()).ok()?;
    let until = WordingRef::Instant(invited.until());
    if observer == invited.host().entity_id() {
        return words(
            "I invited {0} to stay the night here, until {1}.",
            vec![person(invited.guest().entity_id()), until],
        );
    }
    words(
        "{0} invited me to stay the night at {1}, until {2}.",
        vec![
            person(invited.host().entity_id()),
            WordingRef::Entity {
                id: invited.place().entity_id(),
                role: EntityRole::Place,
            },
            until,
        ],
    )
}

/// The offer to ask somebody to stay.
pub(crate) fn offer(offer: &Affordance<serde_json::Value>) -> Option<Wording> {
    if *offer.action_type() != InviteToStay::ACTION_TYPE {
        return None;
    }
    words(
        "invite {0} to stay the night here",
        vec![person(offer.target()?)],
    )
}

/// One sample per worded kind, for the installed set's wording gate (I-FR-6).
pub(crate) fn samples() -> Vec<WordingSample> {
    use mineworld_contracts::{EntityKey, EntityType, PersonId, PlaceId, Visibility, WorldTime};
    use mineworld_sdk::wording::sample_fact;

    let mut world = mineworld_kernel::World::new();
    let mut entity = |key: &str, kind: EntityType| {
        world
            .create_entity(EntityKey::new(key).expect("a key"), kind)
            .expect("an entity")
    };
    let (host, guest) = (
        entity("ada", EntityType::Person),
        entity("ben", EntityType::Person),
    );
    let place = entity("ash-flat", EntityType::Place);
    let as_person = |id| PersonId::new(id, EntityType::Person).expect("a person");
    let invited = InvitedToStay::new(
        as_person(host),
        as_person(guest),
        PlaceId::new(place, EntityType::Place).expect("a place"),
        WorldTime::from_seconds(31 * 3_600),
    );
    vec![WordingSample {
        fact: sample_fact::<InvitedToStay>(
            codec::encode(&invited),
            WorldTime::from_seconds(21 * 3_600),
            Visibility::Participants,
            vec![guest],
            vec![host, guest],
        ),
        world,
        actor: host,
        other: guest,
        perspectives_differ: true,
    }]
}
