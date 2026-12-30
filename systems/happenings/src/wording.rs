//! How this pack words a happening, for anybody who hears of it (`docs/DECISIONS.md` `ARC-396`).
//!
//! ```text
//! happening-announced   Saturday market was announced at {0}, from {1} until {2}.
//! happening-began       Saturday market began at {0}.
//! happening-ended       Saturday market ended at {0}.
//! ```
//!
//! Only the announcement carries the title, so the other two read it from the world's configured kinds, as the
//! disclosed records do. A kind without a title is called by its own word ("Market day").

use mineworld_contracts::{EntityRole, Event, EventEnvelope, Wording, WordingRef};
use mineworld_sdk::wording::{WordingSample, words};

use crate::event::{HappeningAnnounced, HappeningBegan, HappeningEnded};
use crate::host::HappeningRef;
use crate::kind::Title;

/// This pack's wording of `fact`, `title` being the configured title of a happening's kind.
pub(crate) fn fact(
    fact: &EventEnvelope,
    title: impl FnOnce(&HappeningRef) -> Option<Title>,
) -> Option<Wording> {
    let kind = fact.event_type();
    if *kind == HappeningAnnounced::EVENT_TYPE {
        let news: HappeningAnnounced = read(fact)?;
        let happening = news.happening();
        return words(
            format!(
                "{} was announced at {{0}}, from {{1}} until {{2}}.",
                called(happening, news.title())
            ),
            vec![
                place(happening),
                WordingRef::Instant(happening.start()),
                WordingRef::Instant(news.until()),
            ],
        );
    }
    let (happening, verb) = if *kind == HappeningBegan::EVENT_TYPE {
        (read::<HappeningBegan>(fact)?.happening().clone(), "began")
    } else if *kind == HappeningEnded::EVENT_TYPE {
        (read::<HappeningEnded>(fact)?.happening().clone(), "ended")
    } else {
        return None;
    };
    let name = called(&happening, title(&happening).as_ref());
    words(format!("{name} {verb} at {{0}}."), vec![place(&happening)])
}

fn read<E: Event + serde::de::DeserializeOwned>(fact: &EventEnvelope) -> Option<E> {
    serde_json::from_slice(fact.payload().payload_for::<E>().ok()?).ok()
}

fn place(happening: &HappeningRef) -> WordingRef {
    WordingRef::Entity {
        id: happening.place().entity_id(),
        role: EntityRole::Place,
    }
}

/// The title, or the kind's id as words; braces would read as a reference, so they are left out.
fn called(happening: &HappeningRef, title: Option<&Title>) -> String {
    let name = title.map_or_else(
        || {
            let words = happening.kind().as_str().replace('-', " ");
            let mut letters = words.chars();
            letters
                .next()
                .map(|first| first.to_uppercase().chain(letters).collect())
                .unwrap_or_default()
        },
        |title| title.as_str().to_owned(),
    );
    name.replace(['{', '}'], "")
}

/// A market day, announced, begun and ended, for the installed set's wording gate (I-FR-6).
pub(crate) fn samples() -> Vec<WordingSample> {
    use mineworld_contracts::{EntityId, EntityKey, EntityType, Visibility, WorldTime};

    fn sample<E: Event>(mut payload: serde_json::Value) -> WordingSample {
        let mut world = mineworld_kernel::World::new();
        let street = world
            .create_entity(EntityKey::new("street").expect("a key"), EntityType::Place)
            .expect("an entity");
        payload["happening"] = serde_json::json!({
            "kind": "market-day",
            "place": {"entity": street.raw().to_string(), "entity_type": "place"},
            "start": 201_600,
        });
        WordingSample {
            world,
            fact: mineworld_sdk::wording::sample_fact::<E>(
                serde_json::to_vec(&payload).expect("JSON"),
                WorldTime::from_seconds(86_400),
                Visibility::Public,
                vec![street],
                Vec::new(),
            ),
            actor: EntityId::from_raw(98),
            other: EntityId::from_raw(99),
            perspectives_differ: false,
        }
    }
    vec![
        sample::<HappeningAnnounced>(serde_json::json!({
            "title": "Saturday market", "source": "calendar", "until": 223_200,
        })),
        sample::<HappeningBegan>(serde_json::json!({"until": 223_200})),
        sample::<HappeningEnded>(serde_json::json!({})),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_happening_is_called_by_its_title_and_without_one_by_its_kind() {
        let samples = samples();
        let [announced, began, ended] = samples.as_slice() else {
            panic!("three samples");
        };
        let market = || Title::try_from("Saturday {market}".to_owned()).ok();
        let text = |sample: &WordingSample, title: Option<Title>| {
            let wording = fact(&sample.fact, |_| title).expect("worded");
            wording.text().to_owned()
        };
        assert_eq!(
            text(announced, None),
            "Saturday market was announced at {0}, from {1} until {2}."
        );
        assert_eq!(text(began, market()), "Saturday market began at {0}.");
        assert_eq!(text(ended, market()), "Saturday market ended at {0}.");
        assert_eq!(text(ended, None), "Market day ended at {0}.");
    }
}
