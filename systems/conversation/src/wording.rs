//! How this pack words the end of a conversation for the two it happened to (`ARC-396`; MC-1).
//!
//! ```text
//! unanswered   the speaker         {0} did not answer me.
//!              the other           I did not answer {0}.
//! walked out   the one left        {0} walked away while I was talking.   or   {0} left without answering me.
//!              the one who left    I walked away while {0} was talking.   or   I left without answering {0}.
//! ```
//!
//! Only what happened, never why. Every other end, and everybody else who perceives one, has no words here yet.

use mineworld_contracts::{
    EntityId, EntityRole, Event, EventEnvelope, PersonId, Wording, WordingRef,
};
use mineworld_sdk::wording::{WordingSample, words};

use crate::codec;
use crate::event::{Closing, ConversationEnded};

/// This pack's wording of `fact` for `observer`, or [`None`] for what it does not word.
pub(crate) fn fact(fact: &EventEnvelope, observer: EntityId) -> Option<Wording> {
    if *fact.event_type() != ConversationEnded::EVENT_TYPE {
        return None;
    }
    let ended: ConversationEnded = codec::event_payload(fact.payload()).ok()?;
    // Whom it was done to, who did it, and the sentence for each about the other.
    let (left_so, doer, told, tells) = if let Some(line) = ended.unanswered() {
        let words = ("{0} did not answer me.", "I did not answer {0}.");
        (line.speaker, line.addressee, words.0, words.1)
    } else if let Closing::Departed {
        by,
        walked_out: true,
    } = ended.how()
    {
        let words = if fact.at() < ended.last_line_at() {
            (
                "{0} walked away while I was talking.",
                "I walked away while {0} was talking.",
            )
        } else {
            (
                "{0} left without answering me.",
                "I left without answering {0}.",
            )
        };
        let other = if by == ended.speaker() {
            ended.listener()
        } else {
            ended.speaker()
        };
        (other, by, words.0, words.1)
    } else {
        return None;
    };
    if observer == left_so.entity_id() {
        about(told, doer)
    } else if observer == doer.entity_id() {
        about(tells, left_so)
    } else {
        None
    }
}

fn about(text: &str, who: PersonId) -> Option<Wording> {
    let id = who.entity_id();
    let role = EntityRole::Person;
    words(text, vec![WordingRef::Entity { id, role }])
}

/// One sample per sentence.
pub(crate) fn samples() -> Vec<WordingSample> {
    use serde_json::json;
    let walked_out = |_: &serde_json::Value, ben: &serde_json::Value| json!({ "how": { "departed": { "by": ben, "walked_out": true } } });
    vec![
        sample(
            10,
            |ada, ben| json!({ "how": "silence", "unanswered": { "speaker": ada, "addressee": ben, "line": "1" } }),
        ),
        sample(0, walked_out),
        sample(10, walked_out),
    ]
}

/// A conversation of Ada's with Ben whose last line ended at 5 s, over at `at` in the way `ending` says.
fn sample(
    at: i64,
    ending: impl Fn(&serde_json::Value, &serde_json::Value) -> serde_json::Value,
) -> WordingSample {
    use mineworld_contracts::{EntityKey, EntityType, Visibility, WorldTime};

    let mut world = mineworld_kernel::World::new();
    let mut someone = |key: &str| {
        world
            .create_entity(EntityKey::new(key).expect("a key"), EntityType::Person)
            .expect("an entity")
    };
    let (ada, ben) = (someone("ada"), someone("ben"));
    let whom = |id| {
        serde_json::to_value(PersonId::new(id, EntityType::Person).expect("a person"))
            .expect("encodes")
    };
    let mut payload = serde_json::json!({
        "speaker": whom(ada), "listener": whom(ben), "first_line_at": 0, "last_line_at": 5, "lines": 1,
    });
    let ending = ending(&whom(ada), &whom(ben));
    for (field, value) in ending.as_object().expect("fields") {
        payload[field] = value.clone();
    }
    let fact = mineworld_sdk::wording::sample_fact::<ConversationEnded>(
        serde_json::to_vec(&payload).expect("encodes"),
        WorldTime::from_seconds(at),
        Visibility::Participants,
        vec![ada, ben],
        vec![ada, ben],
    );
    WordingSample {
        world,
        fact,
        actor: ada,
        other: ben,
        perspectives_differ: true,
    }
}
