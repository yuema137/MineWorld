//! The vote band, decided from observations built by hand (`ARC-380`; `pr-gov-a-provisions.md` §3.4,
//! C5). The `vote` offers and the `ballots` and `employment` records are written as the world discloses
//! them — slugs and JSON — since this controller may not name the packs that offer them.

use mineworld_contracts::{
    ActionTypeId, Affordance, ComponentRecord, EntityId, EntityType, Observation, PerceivedEntity,
    SimDuration, SpatialRequirement, WorldTime,
};
use serde_json::{Value, json};

use crate::PacedRuleController;
use crate::governance::{GovernancePolicy, Own, Stance};

const PACE: i64 = 900;
const NOW: i64 = 18 * 3_600 + 60;

fn vote(ballot: u64, choice: &str) -> Affordance<Value> {
    Affordance::available(
        ActionTypeId::from_static("vote"),
        None,
        SpatialRequirement::NONE,
    )
    .with_payload(json!({ "ballot": ballot, "choice": choice }))
}

fn record(me: u64, component_type: &str, payload: Value) -> ComponentRecord<Value> {
    serde_json::from_value(json!({
        "entity": me.to_string(),
        "component_type": component_type,
        "schema_version": 1,
        "payload": payload,
    }))
    .expect("a record")
}

/// Person `me`, told of ballot 1 on `fines` asking `change` (voted or not), late `late` times, offered
/// both votes.
fn observation(me: u64, change: &str, voted: bool, late: usize) -> Observation<Value> {
    let ballots = record(
        me,
        "ballots",
        json!([{ "ballot": 1, "provision": "fines", "change": change, "closes_at": 99_999,
                 "voted": voted }]),
    );
    let employment = record(me, "employment", json!({ "late": vec![28_800; late] }));
    Observation::new(EntityId::from_raw(me), WorldTime::from_seconds(NOW))
        .perceiving(vec![
            PerceivedEntity::new(EntityId::from_raw(me), EntityType::Person)
                .with_components(vec![ballots, employment]),
        ])
        .offering(vec![vote(1, "yes"), vote(1, "no")])
}

fn policy(json: &str) -> GovernancePolicy {
    serde_json::from_str(json).expect("a policy")
}

fn controller(seed: u64, governance: GovernancePolicy) -> PacedRuleController {
    PacedRuleController::new(seed, SimDuration::from_seconds(PACE)).voting(governance)
}

/// The decided vote's choice, or none.
fn choice(controller: &PacedRuleController, observation: &Observation<Value>) -> Option<String> {
    let request = controller.decide(observation)?;
    if request.action_type().as_str() != "vote" {
        return None;
    }
    let payload: Value = serde_json::from_slice(request.payload().payload()).expect("JSON");
    payload["choice"].as_str().map(str::to_owned)
}

#[test]
fn the_stance_arithmetic_clamps_on_its_boundaries() {
    let stance: Stance = serde_json::from_value::<GovernancePolicy>(json!({ "stances": [
        { "provision": "fines", "base": 500, "per_own_lateness": -150,
          "attribute": { "id": "core.conscientiousness", "per_level": [-200, -100, 0, 100, 200] } }
    ]}))
    .expect("decodes")
    .stances
    .remove(0);
    let own = |latenesses, rank| Own { latenesses, rank };
    assert_eq!(stance.permille(own(0, None)), 500);
    assert_eq!(stance.permille(own(2, None)), 200);
    assert_eq!(stance.permille(own(4, None)), 0, "clamped at 0");
    assert_eq!(stance.permille(own(0, Some(4))), 700);
    assert_eq!(stance.permille(own(1, Some(0))), 150);
    assert_eq!(
        stance.permille(own(0, Some(9))),
        500,
        "a rank past the list adds nothing"
    );
    let all: Stance = serde_json::from_value::<GovernancePolicy>(
        json!({ "stances": [{ "provision": "fines", "base": 2_000 }] }),
    )
    .expect("decodes")
    .stances
    .remove(0);
    assert_eq!(all.permille(own(3, None)), 1_000, "clamped at 1 000");
    // 1 000 always favours, 0 never: enact yes / no, repeal inverted.
    let me = EntityId::from_raw(3);
    assert!(all.votes_yes(own(0, None), 1, me, 1, true));
    assert!(!all.votes_yes(own(0, None), 1, me, 1, false));
    assert!(!stance.votes_yes(own(9, None), 1, me, 1, true));
    assert!(stance.votes_yes(own(9, None), 1, me, 1, false));
}

#[test]
fn the_block_is_decoded_with_bounds() {
    for (json, expected) in [
        (
            r#"{ "stances": [{ "provision": "fines", "base": 2001 }] }"#,
            "'base' is",
        ),
        (
            r#"{ "stances": [{ "provision": "fines", "base": 1, "per_own_lateness": -1001 }] }"#,
            "'per_own_lateness' is",
        ),
        (
            r#"{ "stances": [{ "provision": "Fines", "base": 1 }] }"#,
            "is not a provision id",
        ),
        (
            r#"{ "stances": [{ "provision": "fines", "base": 1 }, { "provision": "fines", "base": 2 }] }"#,
            "has two stances",
        ),
        (
            r#"{ "stances": [{ "provision": "fines", "base": 1, "attribute": { "id": "nodot", "per_level": [1] } }] }"#,
            "not a qualified attribute id",
        ),
        (
            r#"{ "stances": [{ "provision": "fines", "base": 1, "mood": 3 }] }"#,
            "unknown field",
        ),
    ] {
        let refused = serde_json::from_str::<GovernancePolicy>(json).expect_err(json);
        assert!(refused.to_string().contains(expected), "{json}: {refused}");
    }
}

/// Yes always at 1 000, no always at 0; nothing voted twice, nothing without a stance, and an `enact`
/// favoured is a `repeal` opposed.
#[test]
fn a_seat_votes_by_its_stance_once_and_only_with_one() {
    let yes_all = controller(
        7,
        policy(r#"{ "stances": [{ "provision": "fines", "base": 1000 }] }"#),
    );
    let no_all = controller(
        7,
        policy(r#"{ "stances": [{ "provision": "fines", "base": 0 }] }"#),
    );
    for me in 1..=20 {
        assert_eq!(
            choice(&yes_all, &observation(me, "enact", false, 0)).as_deref(),
            Some("yes")
        );
        assert_eq!(
            choice(&no_all, &observation(me, "enact", false, 0)).as_deref(),
            Some("no")
        );
        assert_eq!(
            choice(&yes_all, &observation(me, "repeal", false, 0)).as_deref(),
            Some("no")
        );
        assert_eq!(
            choice(&yes_all, &observation(me, "enact", true, 0)),
            None,
            "voted already"
        );
    }
    let other = controller(
        7,
        policy(r#"{ "stances": [{ "provision": "levy", "base": 1000 }] }"#),
    );
    let none = controller(7, GovernancePolicy::default());
    for me in 1..=20 {
        assert_eq!(
            choice(&other, &observation(me, "enact", false, 0)),
            None,
            "no stance: abstain"
        );
        assert_eq!(
            choice(&none, &observation(me, "enact", false, 0)),
            None,
            "never by chance"
        );
    }
}

/// The same seed votes the same; another seed votes differently for some seats; lateness moves the
/// vote. Twenty seats at 500 ‰ show both choices.
#[test]
fn votes_are_seeded_and_depend_on_the_stance_data() {
    let mixed = policy(
        r#"{ "stances": [{ "provision": "fines", "base": 500, "per_own_lateness": -400 }] }"#,
    );
    let votes = |seed: u64, late: usize| -> Vec<Option<String>> {
        (1..=20)
            .map(|me| {
                choice(
                    &controller(seed, mixed.clone()),
                    &observation(me, "enact", false, late),
                )
            })
            .collect()
    };
    assert_eq!(votes(7, 0), votes(7, 0), "the same seed decides the same");
    assert_ne!(
        votes(7, 0),
        votes(8, 0),
        "another seed decides otherwise for some seat"
    );
    let at_seven = votes(7, 0);
    assert!(
        at_seven.contains(&Some("yes".to_owned())) && at_seven.contains(&Some("no".to_owned()))
    );
    assert!(
        votes(7, 2).iter().all(|vote| vote.as_deref() == Some("no")),
        "two latenesses at −400 each clamp the chance to 0"
    );
}

/// With no ballot disclosed, a policy changes nothing: the same request, the same draws.
#[test]
fn no_ballot_means_identical_decisions() {
    let with = controller(
        11,
        policy(r#"{ "stances": [{ "provision": "fines", "base": 1000 }] }"#),
    );
    let without = PacedRuleController::new(11, SimDuration::from_seconds(PACE));
    for me in 1..=30 {
        let plain = Observation::new(
            EntityId::from_raw(me),
            WorldTime::from_seconds(NOW + me as i64),
        )
        .perceiving(vec![PerceivedEntity::new(
            EntityId::from_raw(me),
            EntityType::Person,
        )]);
        assert_eq!(with.decide(&plain), without.decide(&plain));
    }
}

/// The attribute term reads the rank of my own disclosed level through the one attribute reader
/// (`Disclosed`), from a `traits` block as the attributes pack discloses it: the same stance votes yes at
/// `very-high` and no at `very-low` (review of #706, R1).
#[test]
fn the_attribute_term_reads_my_disclosed_level() {
    let stance = policy(
        r#"{ "stances": [{ "provision": "fines", "base": 500,
             "attribute": { "id": "core.conscientiousness",
                            "per_level": [-1000, -500, 0, 500, 1000] } }] }"#,
    );
    let with_level = |me: u64, slug: &str, rank: u16| {
        let traits = record(
            me,
            "traits",
            json!({ "schema": 3, "entries": [{
                "attribute": "core.conscientiousness", "kind": "level", "label": "Conscientiousness",
                "facets": ["decision"], "value": { "level": slug, "rank": rank } }] }),
        );
        let seen = observation(me, "enact", false, 0);
        let mine = seen.entity(EntityId::from_raw(me)).expect("me").clone();
        let mut components = mine.components().to_vec();
        components.push(traits);
        Observation::new(EntityId::from_raw(me), WorldTime::from_seconds(NOW))
            .perceiving(vec![
                PerceivedEntity::new(EntityId::from_raw(me), EntityType::Person)
                    .with_components(components),
            ])
            .offering(seen.affordances().to_vec())
    };
    for me in 1..=10 {
        let high = choice(
            &controller(7, stance.clone()),
            &with_level(me, "very-high", 4),
        );
        let low = choice(
            &controller(7, stance.clone()),
            &with_level(me, "very-low", 0),
        );
        assert_eq!(high.as_deref(), Some("yes"), "rank 4 adds 1 000");
        assert_eq!(low.as_deref(), Some("no"), "rank 0 subtracts 1 000");
    }
}

/// D-GA-10 pinned: a `rule` block without governance encodes exactly the keys it encoded before `ARC-380`, so
/// the decision list's digest (`run`'s header) does not move; one stance adds the key and changes the encoding.
#[test]
fn a_rule_block_without_governance_encodes_as_before_arc_380() {
    use crate::RuleParameters;
    let keys = |parameters: &RuleParameters| -> Vec<String> {
        let value = serde_json::to_value(parameters).expect("encodes");
        value.as_object().expect("a map").keys().cloned().collect()
    };
    let plain = RuleParameters::default();
    assert_eq!(
        keys(&plain),
        ["boss", "commute", "needs", "pricing"],
        "pre-ARC-380 keys"
    );
    let voting = RuleParameters {
        governance: policy(r#"{ "stances": [{ "provision": "fines", "base": 500 }] }"#),
        ..RuleParameters::default()
    };
    assert!(keys(&voting).contains(&"governance".to_owned()));
    assert_ne!(
        serde_json::to_vec(&plain).expect("encodes"),
        serde_json::to_vec(&voting).expect("encodes")
    );
}

/// What a ballot would change (`effects`, `ARC-412`) is for reading: with and without it a seat decides the same,
/// request for request, over seeds that vote both ways.
#[test]
fn the_effects_of_a_ballot_change_no_decision() {
    let even = policy(r#"{ "stances": [ { "provision": "fines", "base": 500 } ] }"#);
    let mut chosen = std::collections::BTreeSet::new();
    for seed in 0..40 {
        let controller = controller(seed, even.clone());
        for change in ["enact", "repeal"] {
            let plain = observation(7, change, false, 0);
            let mut told = serde_json::to_value(&plain).expect("encodes");
            let ballot = told
                .pointer_mut("/entities/0/components/0/payload/0")
                .expect("the ballot");
            ballot["effects"] = json!([
                { "text": "If it passes, for 1 employee: nothing is deducted for lateness.", "refs": [] }
            ]);
            let told: Observation<Value> = serde_json::from_value(told).expect("decodes");
            assert_ne!(told, plain);
            assert_eq!(controller.decide(&told), controller.decide(&plain));
            chosen.insert(choice(&controller, &told));
        }
    }
    assert!(chosen.contains(&Some("yes".to_owned())) && chosen.contains(&Some("no".to_owned())));
}
