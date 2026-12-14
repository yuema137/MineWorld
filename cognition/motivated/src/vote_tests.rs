//! A vote is its own scored choice, `base.vote` with no consideration, whose yes or no is `rule`'s stance
//! (`ARC-380`; `pr-gov-a-provisions.md` §3.4, C5). The generic offered choice never picks a vote.

use mineworld_contracts::{
    ActionTypeId, Affordance, ComponentRecord, EntityId, EntityType, Observation, PerceivedEntity,
    SimDuration, SpatialRequirement, WorldTime,
};
use serde_json::{Value, json};

use crate::considerations;
use crate::model::decide;
use crate::options::{Choice, Context, choices};
use crate::settings::Settings;

const ME: u64 = 3;

fn voter(voted: bool) -> Observation<Value> {
    let record: ComponentRecord<Value> = serde_json::from_value(json!({
        "entity": ME.to_string(),
        "component_type": "ballots",
        "schema_version": 1,
        "payload": [{ "ballot": 1, "provision": "fines", "change": "enact", "closes_at": 99_999,
                      "voted": voted }],
    }))
    .expect("a record");
    let vote = |choice: &str| {
        Affordance::available(
            ActionTypeId::from_static("vote"),
            None,
            SpatialRequirement::NONE,
        )
        .with_payload(json!({ "ballot": 1, "choice": choice }))
    };
    Observation::new(
        EntityId::from_raw(ME),
        WorldTime::from_seconds(18 * 3_600 + 60),
    )
    .perceiving(vec![
        PerceivedEntity::new(EntityId::from_raw(ME), EntityType::Person)
            .with_components(vec![record]),
    ])
    .offering(if voted {
        Vec::new()
    } else {
        vec![vote("yes"), vote("no")]
    })
}

fn settings(stances: &str) -> Settings {
    let mut settings = Settings::defaults();
    settings.governance = serde_json::from_str(stances).expect("a policy");
    settings
}

#[test]
fn a_vote_is_its_own_choice_weighted_by_base_vote() {
    let settings = settings(r#"{ "stances": [{ "provision": "fines", "base": 0 }] }"#);
    assert_eq!(settings.base.vote, 1_000);
    let observation = voter(false);
    let mut context = Context::new(&observation, &settings).expect("a context");
    let without = choices(&context);
    assert!(
        !without
            .iter()
            .any(|choice| matches!(choice, Choice::Offered(_) | Choice::Vote(_))),
        "never the generic offer, and no vote without the consult's stance: {without:?}"
    );
    context.vote =
        mineworld_rule_controller::governance::chosen(&settings.governance, 7, &observation);
    assert_eq!(
        context.vote,
        Some(1),
        "a stance of 0 votes no, the second offer"
    );
    assert!(choices(&context).contains(&Choice::Vote(1)));
    assert!(considerations::of(&Choice::Vote(1), &context, &settings).is_empty());
}

#[test]
fn a_motivated_seat_votes_by_its_stance_and_only_with_one() {
    let pace = SimDuration::from_seconds(900);
    let decided = |settings: &Settings, observation: &Observation<Value>| {
        decide(
            settings,
            7,
            pace,
            pace,
            SimDuration::from_seconds(30),
            observation,
        )
        .filter(|request| request.action_type().as_str() == "vote")
        .map(|request| {
            let payload: Value = serde_json::from_slice(request.payload().payload()).expect("JSON");
            payload["choice"].as_str().unwrap_or_default().to_owned()
        })
    };
    let yes = settings(r#"{ "stances": [{ "provision": "fines", "base": 1000 }] }"#);
    assert_eq!(decided(&yes, &voter(false)).as_deref(), Some("yes"));
    assert_eq!(decided(&yes, &voter(true)), None, "voted already");
    assert_eq!(
        decided(&Settings::defaults(), &voter(false)),
        None,
        "no stance: abstain"
    );
}

/// D-GA-10 pinned: a `motivated` block without governance and with the default vote weight encodes no
/// `governance` key and no `base.vote`, as before `ARC-380`; a non-default vote or one stance changes it.
#[test]
fn a_motivated_block_without_governance_encodes_as_before_arc_380() {
    use mineworld_decision::ModelParameters;

    use crate::parameters::MotivatedParameters;
    let decoded = |json: &str| {
        MotivatedParameters::decode(&mut serde_json::Deserializer::from_str(json)).expect("decodes")
    };
    let encoded =
        |parameters: &MotivatedParameters| serde_json::to_value(parameters).expect("encodes");
    let plain = encoded(&MotivatedParameters::default());
    assert!(plain.get("governance").is_none(), "{plain}");
    assert!(plain["base"].get("vote").is_none(), "{plain}");
    assert_eq!(encoded(&decoded("{}")), plain);
    let weighted = encoded(&decoded(r#"{ "base": { "vote": 900 } }"#));
    assert_eq!(weighted["base"]["vote"], 900);
    let voting = encoded(&decoded(
        r#"{ "governance": { "stances": [{ "provision": "fines", "base": 500 }] } }"#,
    ));
    assert!(voting.get("governance").is_some());
    assert_ne!(voting, plain);
}
