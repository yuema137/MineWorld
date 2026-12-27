//! How this pack words a tie a person held before the world began (`ARC-396`, `ARC-400`): the holder's side
//! only, and only what the state says.
//!
//! ```text
//! always                        I already knew {0} when day 1 began.
//! reads as close                … I feel close to {0}.
//! reads as friend               … I think of {0} as a friend.
//! reads as friendly             … I feel friendly towards {0}.
//! acquaintance, regard ≤ −100   … I do not like {0}.
//! acquaintance otherwise        nothing more
//! ```
//!
//! One function for two readers: the genesis fact, with the values it states, and the holder's disclosed
//! record, with the values as they read at that moment. The words follow the state, describe, and never
//! instruct; no relation type is named, because this pack does not know what a marriage is.

use mineworld_contracts::{EntityId, EntityRole, EventEnvelope, PersonId, Wording, WordingRef};
use mineworld_sdk::wording::{WordingSample, words};

use crate::codec;
use crate::component::RelationshipValues;
use crate::event::AcquaintanceAuthored;
use crate::level::{Level, level};

/// Regard at or below this reads as dislike in an acquaintance: Friendly's lowest regard, mirrored.
const DISLIKE: i32 = -Level::Friendly.lowest().1;

fn person(id: PersonId) -> WordingRef {
    WordingRef::Entity {
        id: id.entity_id(),
        role: EntityRole::Person,
    }
}

/// What a holder reads about `counterpart`, known since before the world, at these values.
fn prior(counterpart: PersonId, familiarity: i32, regard: i32) -> Option<Wording> {
    let feeling = match level(familiarity, regard) {
        Level::Close => " I feel close to {0}.",
        Level::Friend => " I think of {0} as a friend.",
        Level::Friendly => " I feel friendly towards {0}.",
        Level::Acquaintance if regard <= DISLIKE => " I do not like {0}.",
        Level::Acquaintance => "",
    };
    words(
        format!("I already knew {{0}} when day 1 began.{feeling}"),
        vec![person(counterpart)],
    )
}

/// The words of a disclosed entry, from the values as they read now; [`None`] for a tie formed in the
/// world, which keeps the record it always had.
pub(crate) fn tie(counterpart: PersonId, now: &RelationshipValues) -> Option<Wording> {
    if now.first_met().is_some() {
        return None;
    }
    prior(counterpart, now.familiarity(), now.regard())
}

/// This pack's wording of `fact` for `observer`, or [`None`] for a kind it does not word.
///
/// Only the holder ever perceives an `acquaintance-authored`. The other form says no more than that they
/// knew each other, so a reader that shows it to anybody else shows nobody's feelings.
pub(crate) fn fact(fact: &EventEnvelope, observer: EntityId) -> Option<Wording> {
    let authored: AcquaintanceAuthored = codec::event_payload(fact.payload()).ok()?;
    if authored.person().entity_id() == observer {
        return prior(
            authored.counterpart(),
            authored.familiarity(),
            authored.regard(),
        );
    }
    words(
        "{0} already knew {1} when day 1 began.",
        vec![person(authored.person()), person(authored.counterpart())],
    )
}

/// One sample per sentence, so the wording fingerprint holds every text an authored tie can read as —
/// in the fact and in the disclosed record, which share [`prior`].
pub(crate) fn samples() -> Vec<WordingSample> {
    [
        Level::Close.lowest(),
        Level::Friend.lowest(),
        Level::Friendly.lowest(),
        Level::Acquaintance.lowest(),
        (700, DISLIKE),
    ]
    .into_iter()
    .map(|(familiarity, regard)| sample(familiarity, regard))
    .collect()
}

fn sample(familiarity: i32, regard: i32) -> WordingSample {
    use mineworld_contracts::{EntityKey, EntityType, Visibility, WorldTime};

    let mut world = mineworld_kernel::World::new();
    let mut someone = |key: &str| {
        let id = world
            .create_entity(EntityKey::new(key).expect("a key"), EntityType::Person)
            .expect("an entity");
        PersonId::new(id, EntityType::Person).expect("a person")
    };
    let (ada, ben) = (someone("ada"), someone("ben"));
    let fact = mineworld_sdk::wording::sample_fact::<AcquaintanceAuthored>(
        codec::encode(&AcquaintanceAuthored::new(ada, ben, familiarity, regard)),
        WorldTime::EPOCH,
        Visibility::Participants,
        vec![ada.entity_id()],
        vec![ada.entity_id()],
    );
    WordingSample {
        world,
        fact,
        actor: ada.entity_id(),
        other: ben.entity_id(),
        perspectives_differ: true,
    }
}
