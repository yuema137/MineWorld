//! What a meal teaches the eater (`docs/DECISIONS.md` `ARC-405`): that they ate this kind.
//!
//! ```text
//! consumption.i-ate   (kind) = true, from meal-ended, to the eater alone; food, not drinks
//! ```
//!
//! The value never changes, so having the same thing again counts days and is held longer: what somebody
//! eats often stays with them, what they had once fades. A short list shows only the newest of these rows:
//! when somebody last ate, and what. That is why a drink teaches nothing here, or a coffee would hide the
//! last meal.

use mineworld_contracts::{
    EntityId, Event, EventEnvelope, EventTypeId, SystemId, Wording, WordingRef,
};
use mineworld_kernel::{SystemIdentity, WorldRead};
use mineworld_presence::lesson::{
    Lesson, LessonProvider, LessonSource, LessonValue, Referent, SlotDeclaration, SlotId,
};
use mineworld_sdk::wording::words;

use crate::action::EATEN;
use crate::meal::MealEnded;
use crate::offer::category;
use crate::system::ConsumptionSystem;

/// That I ate one of a kind.
pub const I_ATE: SlotId = SlotId::from_static("consumption.i-ate");

impl LessonProvider for ConsumptionSystem {
    fn lessons_of(&self) -> SystemId {
        Self::ID
    }

    fn slots(&self) -> Vec<SlotDeclaration> {
        vec![SlotDeclaration::ordinary(I_ATE).newest_only()]
    }

    fn taught_by(&self) -> Vec<EventTypeId> {
        vec![MealEnded::EVENT_TYPE]
    }

    fn teaches(
        &self,
        world: &WorldRead<'_>,
        fact: &EventEnvelope,
        learner: EntityId,
    ) -> Vec<Lesson> {
        let Some(meal) = fact
            .payload()
            .payload_for::<MealEnded>()
            .ok()
            .and_then(|payload| serde_json::from_slice::<MealEnded>(payload).ok())
            .filter(|meal| meal.person().entity_id() == learner)
        else {
            return Vec::new();
        };
        let mut kinds: Vec<EntityId> = meal
            .items()
            .iter()
            .filter(|item| category(world, **item) == Some(EATEN))
            .map(|item| item.entity_id())
            .collect();
        kinds.sort();
        kinds.dedup();
        kinds
            .into_iter()
            .map(|kind| Lesson {
                subject: Referent::Entity(kind),
                slot: I_ATE,
                key: None,
                value: LessonValue::of(&true),
                source: LessonSource::Mine,
            })
            .collect()
    }

    /// `I ate {0}.`
    fn words_lesson(
        &self,
        _world: &WorldRead<'_>,
        _holder: EntityId,
        lesson: &Lesson,
    ) -> Option<Wording> {
        let kind = lesson.subject.entity()?;
        words("I ate {0}.", vec![WordingRef::Kind(kind.raw().to_string())])
    }
}
