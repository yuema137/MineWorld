//! `motivated` with needs and sleep (`pr-s35-nc-controllers.md` SD-Nc-7): the asleep rung, the `sleep`
//! choice, the four need considerations, their parameters, and that nothing changes without `needs`.
//! The `needs` record is written as the world discloses it, by its slug (F-Nc-3).

use mineworld_contracts::{
    Action, ActionTypeId, Affordance, ComponentRecord, EntityId, EntityType, LocalPosition,
    Location, Millimetres, Observation, PerceivedEntity, PersonId, PlaceId, SimDuration,
    SpatialRequirement, Tag, Tags, WorldTime,
};
use mineworld_conversation::{Talk, talk_requirement};
use mineworld_decision::ModelParameters;
use mineworld_sleep::{Asleep, Sleep, SleepTerms, Wake};
use serde_json::{Value, json};

use crate::considerations::Consideration;
use crate::model::decide;
use crate::options::Choice;
use crate::parameters::MotivatedParameters;
use crate::score::Scored;
use crate::settings::Settings;

const ME: u64 = 2;
const BOB: u64 = 4;
const HOME: u64 = 20;
const PACE: SimDuration = SimDuration::from_seconds(900);
const SEEDS: u64 = 64;
/// 23:00 on the first day.
const NIGHT: i64 = 23 * 3_600;

fn id(raw: u64) -> EntityId {
    EntityId::from_raw(raw)
}

fn here() -> Location {
    let place = PlaceId::new(id(HOME), EntityType::Place).expect("a place");
    Location::in_place(place).with_local(LocalPosition::on_ground(
        Millimetres::new(1_200),
        Millimetres::new(2_400),
    ))
}

/// Me at home (a `residential` place), Bob beside me, at `at`: my needs if any, whether I and Bob
/// sleep, `sleep` offered (or `wake`, asleep), and a complete `eat` of item 7.
struct View {
    at: i64,
    needs: Option<(u16, u16)>,
    /// My sleepiness apart from having just woken, where the body discloses it.
    settled: Option<u16>,
    asleep: bool,
    bob_asleep: bool,
}

impl View {
    fn build(&self) -> Observation<Value> {
        let mut mine = vec![ComponentRecord::new::<SleepTerms>(
            id(ME),
            json!({ "shortest_minutes": 15, "longest_minutes": 840 }),
        )];
        if let Some((hunger, tiredness)) = self.needs {
            let mut payload = json!({
                "hunger": hunger, "tiredness": tiredness,
                "rates": { "rest_per_hour": 125 },
                "nourishment": [{ "item": { "entity": "7", "entity_type": "item" }, "hunger": 400 }],
            });
            if let Some(settled) = self.settled {
                payload["tiredness_model"] = json!("three-process");
                payload["sleepiness"] = json!({
                    "kss_tenths": 90, "settled_kss_tenths": settled, "word": "fighting-sleep",
                });
            }
            mine.push(
                serde_json::from_value(json!({
                    "entity": ME.to_string(), "component_type": "needs", "schema_version": 1,
                    "payload": payload,
                }))
                .expect("a record"),
            );
        }
        let asleep = |who: u64| {
            ComponentRecord::new::<Asleep>(id(who), json!({ "asleep": true, "since": 0 }))
        };
        if self.asleep {
            mine.push(asleep(ME));
        }
        let me = PerceivedEntity::new(id(ME), EntityType::Person)
            .at(here())
            .with_components(mine);
        let mut bob = PerceivedEntity::new(id(BOB), EntityType::Person).at(here());
        if self.bob_asleep {
            bob = bob.with_components(vec![asleep(BOB)]);
        }
        let home = PerceivedEntity::new(id(HOME), EntityType::Place)
            .with_tags(Tags::new([Tag::new("residential").expect("a tag")]));
        let mut offers = vec![
            Affordance::available(Talk::ACTION_TYPE, Some(id(BOB)), talk_requirement()),
            Affordance::available(
                ActionTypeId::from_static("eat"),
                None,
                SpatialRequirement::NONE,
            )
            .with_payload(json!({ "item": { "entity": "7", "entity_type": "item" } })),
        ];
        if self.asleep {
            offers.push(
                Affordance::available(Wake::ACTION_TYPE, None, SpatialRequirement::NONE)
                    .with_payload(json!({})),
            );
        } else {
            offers.push(Affordance::available(
                Sleep::ACTION_TYPE,
                None,
                SpatialRequirement::NONE,
            ));
        }
        Observation::new(id(ME), WorldTime::from_seconds(self.at))
            .at_location(here())
            .perceiving(vec![me, bob, home])
            .offering(offers)
    }
}

fn view(at: i64, needs: Option<(u16, u16)>) -> View {
    View {
        at,
        needs,
        settled: None,
        asleep: false,
        bob_asleep: false,
    }
}

fn scored(observation: &Observation<Value>) -> Vec<Scored> {
    crate::explain(&Settings::defaults(), observation).expect("the observer is in it")
}

fn score_of(entries: &[Scored], wanted: impl Fn(&Choice) -> bool) -> u32 {
    entries
        .iter()
        .find(|entry| wanted(&entry.choice))
        .map_or(0, |entry| entry.score)
}

fn carries(entries: &[Scored], consideration: Consideration) -> bool {
    entries.iter().any(|entry| {
        entry
            .considerations
            .iter()
            .any(|(carried, _)| *carried == consideration)
    })
}

#[test]
fn without_needs_no_choice_or_consideration_is_added() {
    let entries = scored(&view(NIGHT, None).build());
    assert!(
        !entries
            .iter()
            .any(|entry| matches!(entry.choice, Choice::Sleep(_))),
        "sleep is offered, but nobody here has needs"
    );
    for consideration in [
        Consideration::Hungry,
        Consideration::Sated,
        Consideration::Tired,
        Consideration::Wakeful,
    ] {
        assert!(!carries(&entries, consideration), "{consideration:?}");
    }
}

#[test]
fn a_tired_person_at_night_scores_sleep_above_staying_and_mostly_sleeps() {
    let tired = view(NIGHT, Some((0, 900))).build();
    let entries = scored(&tired);
    let sleep = score_of(&entries, |choice| matches!(choice, Choice::Sleep(_)));
    let stay = score_of(&entries, |choice| *choice == Choice::Stay);
    assert!(sleep > stay, "sleep {sleep} vs stay {stay}: {entries:?}");
    // From 900 at 23:00, recovering in proportion to its level, tiredness meets `wake_at` at 07:15: 495
    // minutes (SD-Nc3-3), with no punctual part to wake for.
    assert!(
        entries
            .iter()
            .any(|entry| entry.choice == Choice::Sleep(495))
    );
    let slept = (0..SEEDS)
        .filter_map(|seed| decide(&Settings::defaults(), seed, PACE, PACE, &tired))
        .filter(|request| *request.action_type() == Sleep::ACTION_TYPE)
        .count();
    assert!(slept * 2 > SEEDS as usize, "{slept} of {SEEDS}");
    // Rested, sleep scores nothing.
    let rested = scored(&view(NIGHT, Some((0, 0))).build());
    assert_eq!(
        score_of(&rested, |choice| matches!(choice, Choice::Sleep(_))),
        0
    );
}

/// `pr-ready-for-bed.md` D2: by the body's own sleepiness bed is a choice at any hour and only from the level, for a
/// usual sleep; both are the list's to set. The felt 9.0 of somebody just woken is no tiredness (AC-RB-4).
#[test]
fn where_the_body_tells_its_sleepiness_bed_goes_by_the_settled_one() {
    let bed = |text: &str, at: i64, settled: u16| -> Option<u16> {
        let mut deserializer = serde_json::Deserializer::from_str(text);
        let parameters = MotivatedParameters::decode(&mut deserializer).expect("accepted");
        let mut seen = view(at, Some((0, 454)));
        seen.settled = Some(settled);
        crate::explain(parameters.settings(), &seen.build())
            .expect("the observer is in it")
            .iter()
            .find_map(|entry| match entry.choice {
                Choice::Sleep(minutes) => Some(minutes),
                _ => None,
            })
    };
    for at in [NIGHT, 7 * 3_600, 14 * 3_600] {
        assert_eq!(bed("{}", at, 55), None, "at {at}");
        assert_eq!(bed("{}", at, 56), Some(480), "at {at}");
    }
    let other = r#"{"usual_sleep_minutes": 400, "ready_for_bed": {"from_kss_tenths": 62}}"#;
    assert_eq!(bed(other, NIGHT, 61), None);
    assert_eq!(bed(other, NIGHT, 62), Some(400));
    // Ready for bed, sleep beats staying up, as it does by tiredness.
    let mut ready = view(NIGHT, Some((0, 454)));
    ready.settled = Some(66);
    let entries = scored(&ready.build());
    let sleep = score_of(&entries, |choice| matches!(choice, Choice::Sleep(_)));
    assert!(
        sleep > score_of(&entries, |choice| *choice == Choice::Stay),
        "{entries:?}"
    );
}

/// D3: `motivated` names the curves this body makes idle, and its two new settings where they are.
#[test]
fn a_curve_the_body_makes_idle_is_named() {
    let unread = |text: &str, settled: Option<u16>| {
        let mut deserializer = serde_json::Deserializer::from_str(text);
        let parameters = MotivatedParameters::decode(&mut deserializer).expect("accepted");
        let mut seen = view(NIGHT, Some((0, 454)));
        seen.settled = settled;
        mineworld_decision::DecisionModel::unread(&crate::Motivated, &parameters, &seen.build())
    };
    let drawn = r#"{"curve": {"sleep_from": [[0, 500], [1439, 500]]}, "usual_sleep_minutes": 400}"#;
    let told = unread(drawn, Some(30)).expect("a sentence");
    assert!(told.starts_with("curve sleep_from not read"), "{told}");
    let told = unread(drawn, None).expect("a sentence");
    assert!(told.starts_with("usual_sleep_minutes not read"), "{told}");
    assert_eq!(unread("{}", Some(30)), None);
    assert_eq!(unread("{}", None), None);
}

#[test]
fn hunger_raises_eating_and_tiredness_lowers_small_talk() {
    let fed = scored(&view(12 * 3_600, Some((0, 0))).build());
    let hungry = scored(&view(12 * 3_600, Some((900, 0))).build());
    let eat = |entries: &[Scored]| score_of(entries, |choice| matches!(choice, Choice::Eat(1)));
    assert!(
        eat(&hungry) > eat(&fed),
        "{} vs {}",
        eat(&hungry),
        eat(&fed)
    );
    let bob = PersonId::new(id(BOB), EntityType::Person).expect("a person");
    let greet = |entries: &[Scored]| score_of(entries, |choice| *choice == Choice::Greet(bob));
    let tired = scored(&view(12 * 3_600, Some((0, 900))).build());
    assert!(greet(&tired) < greet(&fed));
    // `wakeful` is the inverse of `pressure` (#686): 0 once tiredness reaches the two-process threshold.
    let sleepy = scored(&view(NIGHT, Some((0, 1_000))).build());
    assert_eq!(
        greet(&sleepy),
        0,
        "wakeful is 0 at the threshold: {sleepy:?}"
    );
}

/// The day's ordinary rise in tiredness does not silence the evening (#686, operator ruling 2026-12-06): at
/// 18:00, with a day's tiredness well short of the sleep threshold, `wakeful` is near its top, where read as raw
/// tiredness it was 240.
#[test]
fn an_ordinary_evening_leaves_a_person_wakeful() {
    let evening = scored(&view(18 * 3_600, Some((0, 660))).build());
    let wakeful = evening
        .iter()
        .flat_map(|entry| entry.considerations.iter())
        .find(|(consideration, _)| *consideration == Consideration::Wakeful)
        .map(|(_, value)| *value)
        .expect("small talk carries wakeful with needs disclosed");
    assert!(wakeful >= 900, "wakeful {wakeful} at 18:00, tiredness 660");
}

#[test]
fn a_sleeper_with_no_commute_due_scores_nothing_and_submits_nothing() {
    // The wake itself is `rule`'s shared rung (`NeedsPolicy::asleep`), tested there.
    let mut asleep = view(NIGHT, Some((900, 100)));
    asleep.asleep = true;
    let observation = asleep.build();
    for seed in 0..SEEDS {
        assert_eq!(
            decide(&Settings::defaults(), seed, PACE, PACE, &observation),
            None,
            "seed {seed}"
        );
    }
}

#[test]
fn nobody_greets_or_approaches_a_sleeper() {
    let mut view = view(12 * 3_600, Some((0, 0)));
    view.bob_asleep = true;
    let entries = scored(&view.build());
    assert!(
        !entries
            .iter()
            .any(|entry| matches!(entry.choice, Choice::Greet(_) | Choice::Approach(_))),
        "{entries:?}"
    );
}

#[test]
fn the_need_curves_and_the_sleep_base_are_parameters() {
    let decode = |text: &str| {
        let mut deserializer = serde_json::Deserializer::from_str(text);
        MotivatedParameters::decode(&mut deserializer)
    };
    let parameters = decode(
        r#"{"base": {"sleep": 400}, "curve": {"tired": [[0, 0], [1000, 1000]], "hungry": [[0, 0], [1000, 500]]}}"#,
    )
    .expect("accepted");
    let settings = parameters.settings();
    assert_eq!(settings.base.sleep, 400);
    assert_eq!(settings.curves.tired.at(500), 500);
    assert_eq!(settings.curves.hungry.at(1_000), 500);
    let refused = decode(r#"{"curve": {"wakeful": [[0, 0], [1001, 0]]}}"#)
        .expect_err("outside the input")
        .to_string();
    assert!(refused.contains("outside the input 0 … 1000"), "{refused}");
    assert!(decode(r#"{"curve": {"sated": [[0, 1000], [1000, 0]]}}"#).is_ok());
    let defaults = Settings::defaults();
    assert_eq!(
        (
            defaults.curves.hungry.at(600),
            defaults.curves.tired.at(600),
            defaults.curves.wakeful.at(600),
            defaults.curves.sated.at(900),
            defaults.base.sleep,
        ),
        (800, 700, 300, 0, 1_000)
    );
}

/// Me on a street (place 30) whose one doorway leads to a `shop` (place 31), hungry at 950, holding
/// `held` nourishment.
fn street_with_a_shop(held: u16) -> Observation<Value> {
    let street = PlaceId::new(id(30), EntityType::Place).expect("a place");
    let shop = PlaceId::new(id(31), EntityType::Place).expect("a place");
    let at = Location::in_place(street).with_local(LocalPosition::on_ground(
        Millimetres::new(1_000),
        Millimetres::new(1_000),
    ));
    let mut door = serde_json::to_value(mineworld_movement::Passage::new(shop, None, None))
        .expect("serializes");
    door["to_tags"] = json!(["shop"]);
    let site = PerceivedEntity::new(id(30), EntityType::Place).with_components(vec![
        ComponentRecord::new::<mineworld_movement::Passages>(id(30), json!({ "leads_to": [door] })),
    ]);
    let nourishment: Vec<Value> = if held > 0 {
        vec![json!({ "item": { "entity": "7", "entity_type": "item" }, "hunger": held })]
    } else {
        Vec::new()
    };
    let needs: ComponentRecord<Value> = serde_json::from_value(json!({
        "entity": ME.to_string(), "component_type": "needs", "schema_version": 1,
        "payload": { "hunger": 950, "tiredness": 100, "rates": { "rest_per_hour": 125 },
                     "nourishment": nourishment },
    }))
    .expect("a record");
    let me = PerceivedEntity::new(id(ME), EntityType::Person)
        .at(at)
        .with_components(vec![needs]);
    Observation::new(id(ME), WorldTime::from_seconds(12 * 3_600))
        .at_location(at)
        .perceiving(vec![me, site])
}

#[test]
fn a_hungry_person_holding_no_food_is_drawn_to_a_shop_door() {
    let shop = PlaceId::new(id(31), EntityType::Place).expect("a place");
    let door = |entries: &[Scored]| {
        entries
            .iter()
            .find(|entry| entry.choice == Choice::Door(shop))
            .cloned()
            .expect("the shop door is a choice")
    };
    let empty_handed = door(&scored(&street_with_a_shop(0)));
    assert!(
        empty_handed
            .considerations
            .iter()
            .any(|(carried, _)| *carried == Consideration::Hungry),
        "{empty_handed:?}"
    );
    let holding = door(&scored(&street_with_a_shop(400)));
    assert!(
        !holding
            .considerations
            .iter()
            .any(|(carried, _)| *carried == Consideration::Hungry),
        "{holding:?}"
    );
    assert!(empty_handed.score > holding.score);
}

/// Item 7, a loaf: `needs` says it nourishes me. Item 8, a candle: `needs` names it nowhere.
const LOAF: u64 = 7;
const CANDLE: u64 = 8;

/// Me in a café (an `eat` place, away from home), at `at`, with `hunger`, holding no food, and a complete
/// `buy` of the loaf and of the candle offered: staying and buying are my choices.
fn cafe(at: i64, hunger: u16) -> Observation<Value> {
    const CAFE: u64 = 30;
    let place = PlaceId::new(id(CAFE), EntityType::Place).expect("a place");
    let here = Location::in_place(place);
    let needs = serde_json::from_value(json!({
        "entity": ME.to_string(), "component_type": "needs", "schema_version": 1,
        "payload": { "hunger": hunger, "tiredness": 0, "rates": { "rest_per_hour": 125 },
                     "nourishment": [],
                     "kinds": [{ "item": { "entity": LOAF.to_string(), "entity_type": "item" },
                                 "hunger": 400 }] },
    }))
    .expect("a record");
    let me = PerceivedEntity::new(id(ME), EntityType::Person)
        .at(here)
        .with_components(vec![needs]);
    let site = PerceivedEntity::new(id(CAFE), EntityType::Place)
        .with_tags(Tags::new([Tag::new("cafe").expect("a tag")]));
    let buy = |item: u64| {
        Affordance::available(
            ActionTypeId::from_static("buy"),
            None,
            SpatialRequirement::NONE,
        )
        .with_payload(
            json!({ "item": { "entity": item.to_string(), "entity_type": "item" },
                              "price": 95 }),
        )
    };
    Observation::new(id(ME), WorldTime::from_seconds(at))
        .at_location(here)
        .perceiving(vec![me, site])
        .offering(vec![buy(LOAF), buy(CANDLE)])
}

/// How many of [`SEEDS`] consults at `at` with `hunger` buy `item`.
fn buys_of(at: i64, hunger: u16, item: u64) -> usize {
    let observation = cafe(at, hunger);
    (0..SEEDS)
        .filter_map(|seed| decide(&Settings::defaults(), seed, PACE, PACE, &observation))
        .filter(|request| request.action_type().as_str() == "buy")
        .filter(|request| {
            let payload: Value =
                serde_json::from_slice(request.payload().payload()).expect("a JSON payload");
            payload["item"]["entity"]
                .as_str()
                .and_then(|raw| raw.parse().ok())
                == Some(item)
        })
        .count()
}

/// How many of [`SEEDS`] consults at `at` with `hunger` buy the loaf.
fn buys(at: i64, hunger: u16) -> usize {
    buys_of(at, hunger, LOAF)
}

/// #600 (F-Nc3-1; operator ruling 2026-12-05): a food offer weighs `base.eat` by the eating hour and my
/// hunger, so a hungry person at a mealtime buys, and staying wins when I am fed or it is no mealtime.
/// Before the ruling it weighed `base.offered` (200) by the shopping hour and never reached `stay`'s band.
#[test]
fn a_hungry_resident_at_mealtime_buys_food() {
    let (breakfast, lunch, dinner, afternoon) = (8 * 3_600, 12 * 3_600, 18 * 3_600, 15 * 3_600);
    for at in [lunch, dinner] {
        assert_eq!(buys(at, 700), SEEDS as usize, "hungry at {}:00", at / 3_600);
    }
    let entries = scored(&cafe(breakfast, 900));
    let eat = score_of(&entries, |choice| matches!(choice, Choice::Eat(0)));
    let stay = score_of(&entries, |choice| *choice == Choice::Stay);
    assert!(
        eat > stay,
        "famished at breakfast: eat {eat} vs stay {stay}"
    );
    // Fed, nobody buys even at dinner; hungry, nobody buys in the mid-afternoon lull.
    assert_eq!(buys(dinner, 100), 0, "fed at dinner");
    assert_eq!(buys(afternoon, 700), 0, "hungry at 15:00");
    // A candle is no food (#677 review): never an `eat` choice, and nobody hungry buys it at a meal.
    let entries = scored(&cafe(lunch, 900));
    assert!(
        entries
            .iter()
            .any(|entry| entry.choice == Choice::Offered(1))
            && !entries.iter().any(|entry| entry.choice == Choice::Eat(1)),
        "{entries:?}"
    );
    for at in [breakfast, lunch, dinner] {
        assert_eq!(buys_of(at, 900, CANDLE), 0, "a candle at {}:00", at / 3_600);
    }
}

/// #677: where `needs` discloses nothing, nothing tells food from a candle, so an `eat` (and any `buy`)
/// stays the generic `offered` option, scored `offered` × the shopping hour, exactly as before #600.
#[test]
fn without_needs_a_food_offer_is_offered_by_the_shopping_hour() {
    let settings = Settings::defaults();
    for hour in [8, 12, 15, 18] {
        let entries = scored(&view(hour * 3_600, None).build());
        assert!(
            !entries
                .iter()
                .any(|entry| matches!(entry.choice, Choice::Eat(_))),
            "{hour}:00 {entries:?}"
        );
        let shopping = settings
            .curves
            .atus
            .get("shopping")
            .expect("the shopping curve")
            .at(hour);
        assert_eq!(
            score_of(&entries, |choice| *choice == Choice::Offered(1)),
            crate::score::combine(settings.base.offered, &[shopping]),
            "the eat of item 7 at {hour}:00"
        );
    }
}

/// `ARC-401`: over a record of a `meal-swells` world, recorded from the real packs, `motivated` scores eating
/// by the level (950), not by what the person feels of it (650): it is a declared baseline.
#[test]
fn eating_is_scored_by_the_level_of_a_record_with_a_felt_hunger() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/observations/needs/felt-hunger.json"
    );
    let text = std::fs::read_to_string(path).expect("the recording is committed");
    let eat = |text: &str| {
        let observation: Observation<Value> = serde_json::from_str(text).expect("an observation");
        score_of(&scored(&observation), |choice| {
            matches!(choice, Choice::Eat(_))
        })
    };
    let recorded = eat(&text);
    let without_a_feeling = text.replacen("\"felt_hunger\": 650,", "", 1);
    let less_empty = text.replacen("\"hunger\": 950,", "\"hunger\": 650,", 1);
    assert!(without_a_feeling != text && less_empty != text);
    assert_eq!(recorded, eat(&without_a_feeling));
    assert!(recorded > eat(&less_empty));
}
