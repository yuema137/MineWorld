//! "Ready for bed" from a disclosed sleepiness (`pr-ready-for-bed.md` D2 and D3; AC-RB-4, AC-RB-5; `ARC-419`),
//! from records written as the world discloses them.

use mineworld_contracts::{
    Action, Affordance, ComponentRecord, EntityId, EntityType, Location, Observation,
    PerceivedEntity, PlaceId, SpatialRequirement, WorldTime,
};
use mineworld_sleep::{Sleep, SleepTerms};
use serde_json::{Value, json};

use crate::needs::{Felt, NeedsPolicy, own};
use crate::ready::{ReadyForBed, past_ready};

const ME: u64 = 41;
const ROOM: u64 = 7;
const HOUR: i64 = 3_600;

/// Me in a room where I may sleep, at `at`, with this `needs` record's tiredness fields.
fn seen(at: i64, needs: Value) -> Observation<Value> {
    let me = EntityId::from_raw(ME);
    let here = Location::in_place(
        PlaceId::new(EntityId::from_raw(ROOM), EntityType::Place).expect("a place"),
    );
    let mut payload = json!({ "hunger": 0, "tiredness": 454 });
    for (key, value) in needs.as_object().expect("fields") {
        payload[key] = value.clone();
    }
    let mine = vec![
        ComponentRecord::new::<SleepTerms>(
            me,
            json!({ "shortest_minutes": 15, "longest_minutes": 840 }),
        ),
        serde_json::from_value(json!({
            "entity": ME.to_string(), "component_type": "needs", "schema_version": 3,
            "payload": payload,
        }))
        .expect("a record"),
    ];
    Observation::new(me, WorldTime::from_seconds(at))
        .at_location(here)
        .perceiving(vec![
            PerceivedEntity::new(me, EntityType::Person)
                .at(here)
                .with_components(mine),
        ])
        .offering(vec![Affordance::available(
            Sleep::ACTION_TYPE,
            None,
            SpatialRequirement::NONE,
        )])
}

/// A body that says how sleepy it is: as felt, and apart from having just woken.
fn sleepy(at: i64, felt: u16, settled: u16) -> Observation<Value> {
    seen(
        at,
        json!({ "tiredness_model": "three-process",
                "sleepiness": { "kss_tenths": felt, "settled_kss_tenths": settled, "word": "drowsy" } }),
    )
}

fn felt(observation: &Observation<Value>) -> Felt {
    own(observation).expect("my needs")
}

/// Minutes `policy` sleeps for now, if it goes to bed.
fn bed(policy: &NeedsPolicy, observation: &Observation<Value>) -> Option<i64> {
    let request = policy.bed(observation, 7, None)?;
    let payload: Value = serde_json::from_slice(request.payload().payload()).expect("JSON");
    payload["for"].as_i64()
}

fn ready(text: Value) -> Result<ReadyForBed, serde_json::Error> {
    serde_json::from_value(text)
}

#[test]
fn the_points_follow_the_block_and_nothing_under_the_level_is_ready() {
    let at =
        |block: &ReadyForBed, settled| past_ready(&felt(&sleepy(0, settled, settled)), block, 0);
    let plain = ReadyForBed::default();
    let points: Vec<i64> = [10, 34, 45, 50, 55, 56, 57, 66]
        .into_iter()
        .map(|settled| at(&plain, settled))
        .collect();
    assert_eq!(points, [-300, -300, -100, -55, -10, 0, 9, 90]);
    // The evening moves with the level, and a gentle one never rounds to "ready".
    for (block, level) in [
        (json!({ "from_kss_tenths": 40 }), 40),
        (json!({ "before": [{ "tenths": 11, "points": 5 }] }), 56),
        (
            json!({ "from_kss_tenths": 72, "before": [{ "tenths": 60, "points": 1 }], "past_points_per_tenth": 0 }),
            72,
        ),
    ] {
        let block = ready(block).expect("a block");
        for settled in 10..=90 {
            assert_eq!(
                at(&block, settled) >= 0,
                settled >= level,
                "{block:?} at {settled}"
            );
        }
    }
}

#[test]
fn a_block_that_does_not_rise_or_is_out_of_bounds_is_refused_by_name() {
    for (block, named) in [
        (
            json!({ "before": [] }),
            "'before' lists 1 … 8 entries, not 0",
        ),
        (
            json!({ "before": [{ "tenths": 11, "points": 100 }, { "tenths": 11, "points": 300 }] }),
            "entry 1 (11, 300) does not",
        ),
        (
            json!({ "before": [{ "tenths": 11, "points": 100 }, { "tenths": 22, "points": 100 }] }),
            "entry 1 (22, 100) does not",
        ),
        (
            json!({ "before": [{ "tenths": 81, "points": 100 }] }),
            "'tenths' is 1 … 80, not 81",
        ),
        (
            json!({ "from_kss_tenths": 91 }),
            "'from_kss_tenths' is 10 … 90, not 91",
        ),
        (
            json!({ "past_points_per_tenth": -1 }),
            "'past_points_per_tenth' is 0 … 100, not -1",
        ),
        (json!({ "level": 56 }), "unknown field `level`"),
    ] {
        let refused = ready(block.clone()).expect_err("refused").to_string();
        assert!(refused.contains(named), "{block}: {refused}");
    }
}

#[test]
fn bed_comes_at_any_hour_from_the_level_and_grogginess_is_not_tiredness() {
    let policy = NeedsPolicy::default();
    // In the night: to the night's end. Outside it: a usual sleep, not one to the next night's end.
    assert_eq!(bed(&policy, &sleepy(23 * HOUR, 56, 56)), Some(7 * 60));
    assert_eq!(
        bed(&policy, &sleepy(22 * HOUR, 56, 56)),
        Some(8 * 60),
        "no bedtime offset"
    );
    assert_eq!(bed(&policy, &sleepy(6 * HOUR, 68, 68)), Some(480));
    assert_eq!(bed(&policy, &sleepy(14 * HOUR, 60, 60)), Some(480));
    assert_eq!(bed(&policy, &sleepy(23 * HOUR, 55, 55)), None);
    // Just woken at 07:00: the felt sleepiness is high, the settled one is not.
    assert_eq!(bed(&policy, &sleepy(7 * HOUR, 78, 34)), None);
    // The list's own values, not these defaults.
    let other: NeedsPolicy = serde_json::from_value(json!({
        "usual_sleep_minutes": 400, "ready_for_bed": { "from_kss_tenths": 62 },
    }))
    .expect("a policy");
    assert_eq!(bed(&other, &sleepy(14 * HOUR, 61, 61)), None);
    assert_eq!(bed(&other, &sleepy(14 * HOUR, 62, 62)), Some(400));
    let rested: NeedsPolicy =
        serde_json::from_value(json!({ "sleep_until": "rested" })).expect("a policy");
    assert_eq!(
        bed(&rested, &sleepy(23 * HOUR, 56, 56)),
        Some(480),
        "never the linear formula"
    );
}

#[test]
fn a_body_that_does_not_tell_goes_by_tiredness_as_before() {
    let policy = NeedsPolicy::default();
    let ready = ReadyForBed::default();
    // An older server: the model is named, the settled number is missing.
    let older = json!({ "tiredness": 600, "tiredness_model": "three-process",
                        "sleepiness": { "kss_tenths": 90, "word": "very-sleepy" } });
    for (needs, points) in [
        (json!({ "tiredness": 599 }), -1),
        (json!({ "tiredness": 600 }), 0),
        (older, 0),
    ] {
        let night = seen(23 * HOUR + 1_800, needs.clone());
        assert_eq!(past_ready(&felt(&night), &ready, 600), points, "{needs}");
        assert_eq!(bed(&policy, &night).is_some(), points >= 0, "{needs}");
        assert_eq!(
            bed(&policy, &seen(14 * HOUR, needs)),
            None,
            "by day only from 1 000"
        );
    }
}

#[test]
fn a_setting_the_body_makes_idle_is_named_and_a_default_is_not() {
    let set: NeedsPolicy = serde_json::from_value(json!({
        "tired_from": 435, "bedtime_spread_minutes": 0, "usual_sleep_minutes": 400,
    }))
    .expect("a policy");
    let told = set.unread(&sleepy(0, 30, 30)).expect("a sentence");
    assert!(
        told.starts_with("tired_from, bedtime_spread_minutes not read"),
        "{told}"
    );
    assert!(told.contains("'three-process'"), "{told}");
    let told = set.unread(&seen(0, json!({}))).expect("a sentence");
    assert!(told.starts_with("usual_sleep_minutes not read"), "{told}");
    assert!(told.contains("'linear'"), "{told}");
    for body in [sleepy(0, 30, 30), seen(0, json!({}))] {
        assert_eq!(NeedsPolicy::default().unread(&body), None);
    }
}
