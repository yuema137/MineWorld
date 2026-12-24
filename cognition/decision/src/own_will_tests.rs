//! `LeavesOwnWill`: the declared offers are gone, and everything else is the model's own (`ARC-399`).

use std::sync::Arc;

use mineworld_contracts::{
    ActionRequest, ActionTypeId, Affordance, Causation, EntityId, Event, EventEnvelope, EventId,
    EventRecord, EventSchemaVersion, EventTypeId, Observation, Provenance, SimDuration,
    SpatialRequirement, SystemId, Visibility, WorldTime,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::model::{Configured, Consult, DecisionModel, SeatModel, Seed};
use crate::own_will::LeavesOwnWill;
use crate::rate::PerHour;

const PLEDGE: ActionTypeId = ActionTypeId::from_static("pledge");
const EAT: ActionTypeId = ActionTypeId::from_static("eat");
const BUSIEST: PerHour = PerHour::per_consult(20, 900);

/// Takes the first complete offer it sees; its walk takes the last.
#[derive(Default)]
struct Eager;

impl DecisionModel for Eager {
    const ID: &'static str = "eager";
    const PACKAGE: crate::Package = mineworld_sdk::package!();
    type Parameters = ();

    fn decide(&self, (): &(), consult: &Consult<'_>) -> Option<ActionRequest> {
        let offer = consult.observation.affordances().first()?;
        offer.request(consult.observation.observer(), encode)
    }

    fn step(&self, (): &(), consult: &Consult<'_>) -> Option<ActionRequest> {
        let offer = consult.observation.affordances().last()?;
        offer.request(consult.observation.observer(), encode)
    }

    fn busiest_draw(&self, (): &()) -> PerHour {
        BUSIEST
    }

    fn addressed(&self, (): &(), _: EntityId, fact: &EventEnvelope) -> Option<WorldTime> {
        Some(fact.at())
    }
}

fn encode(payload: &Value) -> Vec<u8> {
    serde_json::to_vec(payload).expect("JSON")
}

fn offers(kinds: &[ActionTypeId]) -> Observation<Value> {
    let affordances = kinds
        .iter()
        .map(|kind| {
            Affordance::available(kind.clone(), None, SpatialRequirement::NONE)
                .with_payload(json!({}))
        })
        .collect();
    Observation::new(EntityId::from_raw(1), WorldTime::from_seconds(60)).offering(affordances)
}

fn asked(observation: &Observation<Value>) -> Consult<'_> {
    let second = SimDuration::from_seconds(1);
    Consult {
        seed: Seed::new(7),
        elapsed: second,
        period: second,
        stride: second,
        observation,
    }
}

fn plain() -> Arc<dyn SeatModel> {
    Arc::new(Configured::<Eager>::default())
}

fn left_alone() -> LeavesOwnWill {
    LeavesOwnWill::new(plain(), [PLEDGE])
}

fn chosen(request: Option<ActionRequest>) -> Option<ActionTypeId> {
    request.map(|request| request.action_type().clone())
}

#[test]
fn the_declared_act_is_left_alone_and_the_next_choice_is_made() {
    let model = left_alone();
    let first = offers(&[PLEDGE, EAT]);
    assert_eq!(chosen(plain().decide(&asked(&first))), Some(PLEDGE));
    assert_eq!(chosen(model.decide(&asked(&first))), Some(EAT));
    let last = offers(&[EAT, PLEDGE]);
    assert_eq!(chosen(plain().step(&asked(&last))), Some(PLEDGE));
    assert_eq!(chosen(model.step(&asked(&last))), Some(EAT));
    assert_eq!(chosen(model.decide(&asked(&offers(&[PLEDGE])))), None);
}

#[test]
fn an_observation_without_a_declared_offer_is_answered_as_before() {
    let seen = offers(&[EAT]);
    assert_eq!(
        left_alone().decide(&asked(&seen)),
        plain().decide(&asked(&seen))
    );
}

#[derive(Serialize, Deserialize)]
struct Said;

impl Event for Said {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("said");
    const OWNER: SystemId = SystemId::from_static("speech");
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

/// When a host consults the seat, and how long its period may be, are read from these: they must not move.
#[test]
fn the_id_the_busiest_draw_and_the_reply_instants_are_the_models_own() {
    let fact = EventEnvelope::new(
        EventId::from_raw(9),
        WorldTime::from_seconds(120),
        EventRecord::new::<Said>(b"null".to_vec()),
        Causation::WorldGenesis,
        Visibility::Public,
        Provenance::new(SystemId::from_static("speech")),
    );
    let model = left_alone();
    assert_eq!(model.id().as_str(), "eager");
    assert_eq!(model.busiest_draw(), BUSIEST);
    assert_eq!(
        model.addressed(EntityId::from_raw(1), &fact),
        Some(WorldTime::from_seconds(120))
    );
}
