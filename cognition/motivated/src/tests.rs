//! What the model decides, from observations built by hand (`pr-dl-b-motivated.md` §9, unit tier).
//!
//! The same discipline as `rule-controller`'s tests: the observation is assembled here, so the model is
//! tested against exactly the view it is given. Whether a running world produces such a view is the
//! integration tests' claim (`tools/cli/tests/motivated.rs`).

use mineworld_contracts::{
    Action, Affordance, ComponentRecord, EntityId, EntityType, LocalPosition, Location,
    Millimetres, Observation, PerceivedEntity, PersonId, PlaceId, Rejection, SimDuration,
    WorldTime,
};
use mineworld_conversation::{
    ConversationHistory, DisclosedHistory, Heard, Running, Talk, Utterance, talk_requirement,
};
use mineworld_decision::Draw;
use serde_json::Value;

use crate::considerations::Consideration;
use crate::model::{MOTIVATED_SALT, decide};
use crate::options::Choice;
use crate::score::{Scored, combine, select};
use crate::settings::Settings;

const ME: u64 = 2;
const BOB: u64 = 4;
const CAFE: u64 = 1;

/// A pace of fifteen minutes, the social-cafe pace.
const PACE: SimDuration = SimDuration::from_seconds(900);

fn id(raw: u64) -> EntityId {
    EntityId::from_raw(raw)
}

/// Noon, on the first day.
const NOON: i64 = 12 * 3_600;

/// Where the observer stands: the cafe, on the ground.
fn here() -> Location {
    let place = PlaceId::new(id(CAFE), EntityType::Place).expect("a place");
    Location::in_place(place).with_local(LocalPosition::on_ground(
        Millimetres::new(1_200),
        Millimetres::new(2_400),
    ))
}

/// An observer alone in the cafe: presence and nothing else disclosed, and no affordances.
fn presence_only(at: i64) -> Observation<Value> {
    let me = PerceivedEntity::new(id(ME), EntityType::Person).at(here());
    Observation::new(id(ME), WorldTime::from_seconds(at))
        .at_location(here())
        .perceiving(vec![me])
        .offering(Vec::new())
}

/// The observer and Bob in the cafe, with the server's verdict on whether Bob may be addressed.
fn with_bob(at: i64, may_talk: bool) -> Observation<Value> {
    let me = PerceivedEntity::new(id(ME), EntityType::Person).at(here());
    let bob = PerceivedEntity::new(id(BOB), EntityType::Person).at(here());
    let verdict = if may_talk {
        Affordance::available(Talk::ACTION_TYPE, Some(id(BOB)), talk_requirement())
    } else {
        Affordance::unavailable(
            Talk::ACTION_TYPE,
            Some(id(BOB)),
            talk_requirement(),
            Rejection::TooFarAway,
        )
    };
    Observation::new(id(ME), WorldTime::from_seconds(at))
        .at_location(here())
        .perceiving(vec![me, bob])
        .offering(vec![verdict])
}

fn bob() -> PersonId {
    PersonId::new(id(BOB), EntityType::Person).expect("a person")
}

/// What `me` is told when `line` was said to them and is still the latest of a conversation that runs.
pub(crate) fn waiting(me: EntityId, line: &Heard) -> ComponentRecord<Value> {
    let told = DisclosedHistory {
        history: ConversationHistory::of(line.clone()),
        conversations: vec![Running {
            with: line.speaker(),
            until: line.until(),
        }],
    };
    ComponentRecord::new::<ConversationHistory>(me, serde_json::to_value(told).expect("json"))
}

/// Issue #873, `rule`'s test of the same name in this model: Bob speaks for two seconds from noon and I am consulted
/// every second. The consult that falls inside the line cannot answer it and does not use it up; the one at its end
/// may; none after it. A floor of 1 000 answers every line it may, so the verdicts do not rest on a draw.
#[test]
fn a_line_is_answerable_at_its_end_and_only_there() {
    let settings = Settings {
        reply_floor: 1_000,
        ..Settings::defaults()
    };
    let line = Heard::new(
        bob(),
        WorldTime::from_seconds(NOON),
        WorldTime::from_seconds(NOON + 2),
        Utterance::new("the coffee is good today").expect("an utterance"),
    );
    let answered: Vec<i64> = (NOON + 1..NOON + 6)
        .filter(|at| {
            let mut observation = with_bob(*at, *at >= NOON + 2);
            let mine = waiting(id(ME), &line);
            let me = PerceivedEntity::new(id(ME), EntityType::Person)
                .at(here())
                .with_components(vec![mine]);
            let bob = PerceivedEntity::new(id(BOB), EntityType::Person).at(here());
            observation = observation.perceiving(vec![me, bob]);
            decide(
                &settings,
                7,
                SimDuration::from_seconds(1),
                PACE,
                &observation,
            )
            .is_some_and(|request| {
                request.payload().payload_for::<Talk>().is_ok_and(|bytes| {
                    String::from_utf8_lossy(bytes).contains("the coffee is good today")
                })
            })
        })
        .collect();
    assert_eq!(answered, [NOON + 2]);
}

fn choices_of(observation: &Observation<Value>) -> Vec<Choice> {
    crate::explain(&Settings::defaults(), observation)
        .expect("the observer is in the observation")
        .into_iter()
        .map(|entry| entry.choice)
        .collect()
}

#[test]
fn a_presence_only_observation_decides_and_the_only_choice_is_to_stay() {
    // I-DLb-4: every input is optional. With nothing disclosed but presence, the one choice is to stay,
    // and staying submits nothing.
    let observation = presence_only(NOON);
    assert_eq!(choices_of(&observation), vec![Choice::Stay]);
    let decision = decide(&Settings::defaults(), 7, PACE, PACE, &observation);
    assert_eq!(decision, None);
}

#[test]
fn a_person_the_server_will_not_let_me_address_is_never_greeted() {
    // M-DLb-5: an offer of `greet` without the server's `may_talk_to` verdict would greet Bob here.
    let refused = choices_of(&with_bob(NOON, false));
    assert!(
        !refused
            .iter()
            .any(|choice| matches!(choice, Choice::Greet(_))),
        "{refused:?}"
    );
    let allowed = choices_of(&with_bob(NOON, true));
    assert!(allowed.contains(&Choice::Greet(bob())), "{allowed:?}");
}

#[test]
fn compensation_matches_three_hand_computed_cases() {
    // k = 1: the modification is 0, so the value passes through: 1 000 × 600 / 1 000.
    assert_eq!(combine(1_000, &[600]), 600);
    // k = 2: the modification is 500. A value of 500 adjusts to 500 + 250 × 500 / 1 000 = 625, and the
    // score is 1 000 × 625 / 1 000 = 625, then 625 × 625 / 1 000 = 390 (floored from 390.6).
    assert_eq!(combine(1_000, &[500, 500]), 390);
    // k = 5: the modification is 800. A value of 500 adjusts to 500 + 400 × 500 / 1 000 = 700, and
    // 1 000 → 700 → 490 → 343 → 240 → 168 over five multiplications.
    assert_eq!(combine(1_000, &[500, 500, 500, 500, 500]), 168);
}

#[test]
fn a_zero_consideration_takes_the_whole_score_to_zero() {
    assert_eq!(combine(900, &[0, 1_000]), 0);
    assert_eq!(combine(300, &[]), 300, "no considerations score the base");
}

#[test]
fn the_top_band_draw_chooses_only_within_the_band_and_a_low_door_is_never_chosen() {
    // Scores 500 (stay) and 480 (greet) are within 100 per mille of the best; a door at 100 is not.
    // A draw over instants covers the band and never the door.
    let scored = vec![
        Scored {
            choice: Choice::Stay,
            considerations: Vec::new(),
            score: 500,
        },
        Scored {
            choice: Choice::Greet(bob()),
            considerations: Vec::new(),
            score: 480,
        },
        Scored {
            choice: Choice::Door(PlaceId::new(id(CAFE), EntityType::Place).expect("a place")),
            considerations: Vec::new(),
            score: 100,
        },
    ];
    let mut seen_stay = false;
    let mut seen_greet = false;
    for step in 0..200 {
        let observation = presence_only(NOON + step * 60);
        let draw = Draw::salted(MOTIVATED_SALT, 7, &observation);
        let chosen = select(&scored, 100, &draw, 0).expect("the band is not empty");
        match chosen {
            Choice::Stay => seen_stay = true,
            Choice::Greet(_) => seen_greet = true,
            other => panic!("{other:?} is outside the top band"),
        }
    }
    assert!(
        seen_stay && seen_greet,
        "the band is drawn over: both choices appear"
    );
}

#[test]
fn nothing_scoring_above_zero_chooses_nothing() {
    let scored = vec![Scored {
        choice: Choice::Stay,
        considerations: Vec::new(),
        score: 0,
    }];
    let observation = presence_only(NOON);
    let draw = Draw::salted(MOTIVATED_SALT, 7, &observation);
    assert_eq!(select(&scored, 100, &draw, 0), None);
}

#[test]
fn the_same_observation_and_seed_decide_the_same() {
    // ARC-27: a model is a function of its settings, seed, pace and observation.
    let observation = with_bob(NOON, true);
    let settings = Settings::defaults();
    assert_eq!(
        decide(&settings, 7, PACE, PACE, &observation),
        decide(&settings, 7, PACE, PACE, &observation)
    );
}

/// The observer alone in the cafe, its own `traits` disclosing `chronotype` as `value` (a level), or
/// nothing when `None`.
fn with_chronotype(value: Option<&str>) -> Observation<Value> {
    use mineworld_attributes_model::Traits;
    use mineworld_contracts::ComponentRecord;
    let mut me = PerceivedEntity::new(id(ME), EntityType::Person).at(here());
    if let Some(value) = value {
        let block = serde_json::json!({ "schema": 3, "entries": [ { "attribute": "town.chronotype",
            "kind": "level", "label": "Chronotype", "facets": ["decision"],
            "value": { "level": value, "rank": 0 }, "text": "an early riser" } ] });
        me = me.with_components(vec![ComponentRecord::new::<Traits>(id(ME), block)]);
    }
    Observation::new(id(ME), WorldTime::from_seconds(NOON))
        .at_location(here())
        .perceiving(vec![me])
        .offering(Vec::new())
}

/// Settings whose `attributes` entry scores `stay` by the observer's own chronotype.
fn chronotype_settings() -> Settings {
    use mineworld_decision::ModelParameters;
    let text = r#"{"attributes": [{"attribute": "town.chronotype", "option": "stay",
        "by": {"early-bird": 1000, "night-owl": 450}}]}"#;
    let mut deserializer = serde_json::Deserializer::from_str(text);
    crate::MotivatedParameters::decode(&mut deserializer)
        .expect("accepted")
        .settings()
        .clone()
}

/// AC-f-6 (S30-f §5.7): a disclosed, named value adds the `Attribute` consideration with its value; an
/// absent value adds nothing — not a neutral 1 000 (M-f-6) — so the score is what it was.
#[test]
fn an_attribute_consideration_is_added_only_when_my_value_is_disclosed_and_named() {
    use crate::considerations::Consideration;
    let settings = chronotype_settings();
    let stay_of = |observation: &Observation<Value>, settings: &Settings| {
        crate::explain(settings, observation)
            .expect("in the observation")
            .into_iter()
            .find(|scored| scored.choice == Choice::Stay)
            .expect("stay is offered")
    };
    let early = stay_of(&with_chronotype(Some("early-bird")), &settings);
    assert!(
        early
            .considerations
            .contains(&(Consideration::Attribute(0), 1_000)),
        "{:?}",
        early.considerations
    );
    let late = stay_of(&with_chronotype(Some("night-owl")), &settings);
    assert!(
        late.considerations
            .contains(&(Consideration::Attribute(0), 450)),
        "{:?}",
        late.considerations
    );
    let defaults = Settings::defaults();
    for value in [None, Some("neutral")] {
        let observation = with_chronotype(value);
        let absent = stay_of(&observation, &settings);
        let without = stay_of(&observation, &defaults);
        assert_eq!(absent, without, "{value:?}: nothing is appended");
    }
}

/// What I hold about a counterpart, as `relationships` discloses it: familiarity and regard set, the rest as at
/// a meeting at the start of the day.
fn known(counterpart: u64, familiarity: i32, regard: i32) -> Value {
    let met = mineworld_relationships::RelationshipValues::met(
        WorldTime::from_seconds(0),
        mineworld_contracts::EventId::from_raw(1),
    );
    let mut values = serde_json::to_value(met).expect("values encode");
    values["familiarity"] = familiarity.into();
    values["regard"] = regard.into();
    let person = PersonId::new(id(counterpart), EntityType::Person).expect("a person");
    serde_json::json!({ "counterpart": person, "values": values })
}

/// Familiarity and feeling are separate inputs (operator rulings of 2026-12-06, F-DLb-6): three people at
/// the same distance, each addressable — a liked friend, a disliked acquaintance I know as well, and a
/// stranger — are greeted, approached and invited in that order: friend, stranger, disliked. The friend is known
/// from before the world, so that entry also carries its owner's words, which are not this model's to read.
#[test]
fn a_liked_friend_outscores_a_stranger_who_outscores_a_disliked_acquaintance() {
    const FRIEND: u64 = 5;
    const DISLIKED: u64 = 6;
    const STRANGER: u64 = 7;
    let mut friend = known(FRIEND, 500, 500);
    friend["values"]["first_met"] = Value::Null;
    friend["words"] = serde_json::json!({
        "text": "I already knew {0} when day 1 began.",
        "refs": [{ "entity": { "id": FRIEND, "as": "person" } }],
    });
    let acquaintances =
        mineworld_contracts::ComponentRecord::new::<mineworld_relationships::Acquaintances>(
            id(ME),
            serde_json::json!({ "known": [friend, known(DISLIKED, 500, -500)] }),
        );
    let me = PerceivedEntity::new(id(ME), EntityType::Person)
        .at(here())
        .with_components(vec![acquaintances]);
    let others = [FRIEND, DISLIKED, STRANGER];
    let mut perceived = vec![me];
    perceived.extend(
        others
            .iter()
            .map(|who| PerceivedEntity::new(id(*who), EntityType::Person).at(here())),
    );
    let offers = others
        .iter()
        .map(|who| Affordance::available(Talk::ACTION_TYPE, Some(id(*who)), talk_requirement()))
        .collect();
    let observation = Observation::new(id(ME), WorldTime::from_seconds(18 * 3_600))
        .at_location(here())
        .perceiving(perceived)
        .offering(offers);
    let scored = crate::explain(&Settings::defaults(), &observation).expect("I am in it");
    let person = |raw: u64| PersonId::new(id(raw), EntityType::Person).expect("a person");
    let greet = |raw: u64| {
        scored
            .iter()
            .find(|entry| entry.choice == Choice::Greet(person(raw)))
            .map(|entry| entry.score)
            .expect("each of them may be greeted")
    };
    // A stranger reads exactly familiarity 0 and regard 0 (neutral) through the curves, each its own input.
    let curves = &Settings::defaults().curves;
    let stranger_inputs = scored
        .iter()
        .find(|entry| entry.choice == Choice::Greet(person(STRANGER)))
        .map(|entry| entry.considerations.clone())
        .expect("the stranger may be greeted");
    for (consideration, at_zero) in [
        (Consideration::Familiarity, curves.familiarity.at(0)),
        (Consideration::Regard, curves.regard.at(0)),
    ] {
        assert!(
            stranger_inputs.contains(&(consideration, at_zero)),
            "{consideration:?} of a stranger reads 0: {stranger_inputs:?}"
        );
    }
    let (friend, stranger, disliked) = (greet(FRIEND), greet(STRANGER), greet(DISLIKED));
    assert!(
        friend > stranger && stranger > disliked,
        "friend {friend}, stranger {stranger}, disliked {disliked}: {scored:?}"
    );
}

/// The ruled social base weights (operator ruling of 2026-12-06, F-DLb-5, #686) are what a perfectly suited
/// social choice scores: an old friend (familiarity and regard 1 000), across the room, at 18:00 when ATUS
/// sociability peaks, not seen for hours. Every consideration is then 1 000, so each score is its base:
/// `greet` 600, `approach` 650, `invite` 600 — each above `stay`'s 300.
#[test]
fn a_perfectly_suited_social_choice_scores_its_ruled_base() {
    const FRIEND: u64 = 5;
    let acquaintances =
        mineworld_contracts::ComponentRecord::new::<mineworld_relationships::Acquaintances>(
            id(ME),
            serde_json::json!({ "known": [known(FRIEND, 1_000, 1_000)] }),
        );
    let me = PerceivedEntity::new(id(ME), EntityType::Person)
        .at(here())
        .with_components(vec![acquaintances]);
    let across =
        Location::in_place(PlaceId::new(id(CAFE), EntityType::Place).expect("a place")).with_local(
            LocalPosition::on_ground(Millimetres::new(6_200), Millimetres::new(2_400)),
        );
    let friend = PerceivedEntity::new(id(FRIEND), EntityType::Person).at(across);
    let offers = vec![
        Affordance::available(Talk::ACTION_TYPE, Some(id(FRIEND)), talk_requirement()),
        Affordance::available(
            mineworld_movement::WalkTo::ACTION_TYPE,
            None,
            mineworld_movement::move_offer_requirement(),
        ),
        Affordance::available(
            mineworld_group_activity::Invite::ACTION_TYPE,
            Some(id(FRIEND)),
            mineworld_contracts::SpatialRequirement::NONE,
        ),
    ];
    let observation = Observation::new(id(ME), WorldTime::from_seconds(18 * 3_600))
        .at_location(here())
        .perceiving(vec![me, friend])
        .offering(offers);
    let scored = crate::explain(&Settings::defaults(), &observation).expect("I am in it");
    let person = PersonId::new(id(FRIEND), EntityType::Person).expect("a person");
    let score = |choice: Choice| {
        scored
            .iter()
            .find(|entry| entry.choice == choice)
            .map(|entry| entry.score)
            .unwrap_or_else(|| panic!("{choice:?} is offered: {scored:?}"))
    };
    assert_eq!(
        (
            score(Choice::Greet(person)),
            score(Choice::Approach(person)),
            score(Choice::Invite(person)),
            score(Choice::Stay),
        ),
        (600, 650, 600, 300),
        "{scored:?}"
    );
}
