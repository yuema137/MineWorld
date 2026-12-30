//! `motivated` with needs and sleep (`pr-s35-nc-controllers.md` SD-Nc-7): the asleep rung, the `sleep`
//! choice, the four need considerations, their parameters, and that nothing changes without `needs`.
//! The `needs` record is written as the world discloses it, by its slug (F-Nc-3).

use mineworld_contracts::{
    Action, ActionTypeId, Affordance, ComponentRecord, EntityId, EntityType, LocalPosition,
    Location, Millimetres, Observation, PerceivedEntity, PersonId, PlaceId, Rejection,
    RejectionCode, SimDuration, SpatialRequirement, Tag, Tags, WorldTime,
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
            mine.push(
                serde_json::from_value(json!({
                    "entity": ME.to_string(), "component_type": "needs", "schema_version": 1,
                    "payload": { "hunger": hunger, "tiredness": tiredness,
                                 "rates": { "rest_per_hour": 125 },
                                 "nourishment": [{ "item": { "entity": "7", "entity_type": "item" },
                                                   "hunger": 400 }] },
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

// ---- S35 N-i: an errand to the nearest shop that has food (F-600-1) ------------------------------

const STREET: u64 = 31;
const SHOP: u64 = 33;
const WORK: u64 = 40;

fn place(raw: u64) -> PlaceId {
    PlaceId::new(id(raw), EntityType::Place).expect("a place")
}

/// Me at home at `at` with `hunger`, holding a loaf when `holding`; one door to the street; the café two
/// doorways away stocks the loaf, and movement discloses the way there when `ways`. With `job`, a shift
/// at a workplace from that time; with `needs` false, no `needs` record at all.
struct Errand {
    at: i64,
    hunger: u16,
    holding: bool,
    ways: bool,
    needs: bool,
    job: Option<&'static str>,
    /// The part of my day in force, at this place (a habit: not punctual), with no next part.
    agenda: Option<u64>,
    /// Whether food for me is sold where I stand.
    sells: bool,
    /// With `sells`, the code the offer here is refused with, if it is.
    refused: Option<&'static str>,
    /// A punctual next part of my day at this place, an hour from now (with `agenda`).
    next: Option<u64>,
}

impl Errand {
    fn hungry(at: i64, hunger: u16) -> Self {
        Self {
            at,
            hunger,
            holding: false,
            ways: true,
            needs: true,
            job: None,
            agenda: None,
            sells: false,
            refused: None,
            next: None,
        }
    }

    fn build(&self) -> Observation<Value> {
        let loaf = json!({ "entity": LOAF.to_string(), "entity_type": "item" });
        let record = |slug: &str, payload: Value| -> ComponentRecord<Value> {
            serde_json::from_value(json!({
                "entity": ME.to_string(), "component_type": slug, "schema_version": 1,
                "payload": payload,
            }))
            .expect("a record")
        };
        let at_home = Location::in_place(place(HOME));
        let mut mine = vec![record(
            "shop-stock",
            json!({ "shops": [{ "place": place(SHOP), "stocked": [loaf] }] }),
        )];
        if self.needs {
            let nourishment: Vec<Value> = if self.holding {
                vec![json!({ "item": loaf, "hunger": 400 })]
            } else {
                Vec::new()
            };
            mine.push(record(
                "needs",
                json!({ "hunger": self.hunger, "tiredness": 0, "rates": { "rest_per_hour": 125 },
                        "nourishment": nourishment, "kinds": [{ "item": loaf, "hunger": 400 }] }),
            ));
        }
        if self.ways {
            mine.push(ComponentRecord::new::<mineworld_movement::Ways>(
                id(ME),
                json!([{ "place": place(STREET), "doors": 1, "length": 3_000 },
                       { "place": place(SHOP), "doors": 2, "length": 40_000 }]),
            ));
        }
        if let Some(from) = self.job {
            mine.push(record(
                "employment",
                json!({ "job": {
                    "employer": { "entity": "41", "entity_type": "organization" },
                    "workplace": place(WORK), "from": from, "until": "23:59", "wage": 100,
                    "produces": [],
                }}),
            ));
        }
        if let Some(part) = self.agenda {
            let agenda = mineworld_schedule::Agenda::new(
                place(part),
                mineworld_schedule::AgendaLabel::new("wander").expect("a label"),
                WorldTime::from_seconds(self.at - 3_600),
                WorldTime::from_seconds(self.at + 3_600),
                mineworld_contracts::ProcessId::from_raw(1),
            );
            // A punctual next part at `next`, beginning when the part in force ends (one hour on).
            let next = self.next.map(|to| mineworld_schedule::NextPart {
                place: place(to),
                label: mineworld_schedule::AgendaLabel::new("meet").expect("a label"),
                from: WorldTime::from_seconds(self.at + 3_600),
                punctual: true,
            });
            let disclosed = mineworld_schedule::DisclosedAgenda { agenda, next };
            mine.push(ComponentRecord::new::<mineworld_schedule::Agenda>(
                id(ME),
                serde_json::to_value(&disclosed).expect("serializes"),
            ));
        }
        let me = PerceivedEntity::new(id(ME), EntityType::Person)
            .at(at_home)
            .with_components(mine);
        let mut door =
            serde_json::to_value(mineworld_movement::Passage::new(place(STREET), None, None))
                .expect("serializes");
        door["to_tags"] = json!(["street"]);
        let home = PerceivedEntity::new(id(HOME), EntityType::Place)
            .with_tags(Tags::new([Tag::new("residential").expect("a tag")]))
            .with_components(vec![ComponentRecord::new::<mineworld_movement::Passages>(
                id(HOME),
                json!({ "leads_to": [door] }),
            )]);
        Observation::new(id(ME), WorldTime::from_seconds(self.at))
            .at_location(at_home)
            .perceiving(vec![me, home])
            .offering(self.offers())
    }

    /// `walk-to`, and a complete `buy` of the loaf where I stand when `sells`, available or `refused`.
    fn offers(&self) -> Vec<Affordance<Value>> {
        let mut offers = vec![Affordance::available(
            mineworld_movement::WalkTo::ACTION_TYPE,
            None,
            mineworld_movement::move_offer_requirement(),
        )];
        if self.sells {
            let buy = ActionTypeId::from_static("buy");
            let offer = match self.refused {
                None => Affordance::available(buy, None, SpatialRequirement::NONE),
                Some(code) => Affordance::unavailable(
                    buy,
                    None,
                    SpatialRequirement::NONE,
                    Rejection::System {
                        code: RejectionCode::new(code).expect("a code"),
                        detail: None,
                    },
                ),
            };
            offers.push(offer.with_payload(
                json!({ "item": { "entity": LOAF.to_string(), "entity_type": "item" },
                                      "price": 95 }),
            ));
        }
        offers
    }
}

/// How many of [`SEEDS`] consults set out for the café.
fn errands(observation: &Observation<Value>) -> usize {
    let to_shop = serde_json::to_value(mineworld_movement::Destination::Place(Location::in_place(
        place(SHOP),
    )))
    .expect("serializes");
    (0..SEEDS)
        .filter_map(|seed| decide(&Settings::defaults(), seed, PACE, PACE, observation))
        .filter(|request| {
            let payload: Value =
                serde_json::from_slice(request.payload().payload()).expect("a JSON payload");
            payload["to"] == to_shop
        })
        .count()
}

/// AC-Ni (C2): a hungry person two doorways from the only shop with food sets out for it at lunch, weighed
/// exactly as an `eat` offer would be (`base.eat` × the eating hour × `hungry`); a sated one stays.
#[test]
fn a_hungry_person_two_doorways_from_a_cafe_sets_out_and_a_sated_one_does_not() {
    let settings = Settings::defaults();
    let lunch = 12 * 3_600;
    let entries = scored(&Errand::hungry(lunch, 900).build());
    let errand = entries
        .iter()
        .find(|entry| entry.choice == Choice::Errand(place(SHOP)))
        .expect("an errand to the café");
    let eating = settings.curves.atus.get("eating").expect("eating").at(12);
    let hungry = settings.curves.hungry.at(900);
    assert_eq!(
        errand.score,
        crate::score::combine(settings.base.eat, &[eating, hungry]),
        "{errand:?}"
    );
    let stay = score_of(&entries, |choice| *choice == Choice::Stay);
    assert!(
        errand.score > stay,
        "errand {} vs stay {stay}",
        errand.score
    );
    assert!(errands(&Errand::hungry(lunch, 900).build()) > SEEDS as usize / 2);
    let sated = scored(&Errand::hungry(lunch, 100).build());
    // Sated, the errand weighs less than going out of the door on a whim (`door`, 250).
    let best_other = sated
        .iter()
        .filter(|entry| !matches!(entry.choice, Choice::Errand(_)))
        .map(|entry| entry.score)
        .max()
        .unwrap_or(0);
    assert!(score_of(&sated, |choice| matches!(choice, Choice::Errand(_))) < best_other);
    assert_eq!(errands(&Errand::hungry(lunch, 100).build()), 0, "sated");
}

/// Food for me sold where I stand: no errand to another shop, however hungry. The same when I am refused it
/// for want of money or a free hand, which a walk would not mend (F-Nh-3); sold out here, I do go.
#[test]
fn food_sold_where_i_stand_leaves_no_errand_unless_it_is_sold_out() {
    let goes = |sells, refused| {
        let here = Errand {
            sells,
            refused,
            ..Errand::hungry(12 * 3_600, 900)
        };
        scored(&here.build())
            .iter()
            .any(|entry| matches!(entry.choice, Choice::Errand(_)))
    };
    assert!(goes(false, None), "nothing sold here");
    assert!(goes(true, Some("out-of-stock")), "sold out here");
    assert!(!goes(true, None), "sold here");
    assert!(!goes(true, Some("insufficient-funds")), "too poor");
    assert!(!goes(true, Some("cannot-carry")), "hands full");
}

/// Holding a loaf, I eat it rather than walk for another: no errand is offered.
#[test]
fn a_person_holding_food_is_offered_no_errand() {
    let holding = Errand {
        holding: true,
        ..Errand::hungry(12 * 3_600, 900)
    };
    let entries = scored(&holding.build());
    assert!(
        !entries
            .iter()
            .any(|entry| matches!(entry.choice, Choice::Errand(_))),
        "{entries:?}"
    );
    assert_eq!(errands(&holding.build()), 0);
}

/// F-Nh-7 for `motivated`: an errand that would make me miss setting out for a shift is not offered at the
/// consult; one far ahead of the shift is.
#[test]
fn near_a_punctual_shift_there_is_no_errand() {
    let settings = Settings::defaults();
    let lunch = 12 * 3_600;
    let hosted = |job: &'static str| {
        let observation = Errand {
            job: Some(job),
            ..Errand::hungry(lunch, 900)
        }
        .build();
        let mut context = crate::options::Context::new(&observation, &settings).expect("me");
        context.hosted(&settings.commute, PACE);
        context.errand
    };
    assert_eq!(hosted("13:00"), None, "the shift at 13:00 is too near");
    assert_eq!(
        hosted("22:00"),
        Some(place(SHOP)),
        "the shift at 22:00 is far"
    );
    let near = Errand {
        job: Some("13:00"),
        ..Errand::hungry(lunch, 900)
    };
    assert_eq!(errands(&near.build()), 0);
}

/// I-Nc-1: without `needs`, or without `ways`, no errand and no hunger consideration is added, so every
/// score is as before.
#[test]
fn without_needs_or_ways_there_is_no_errand() {
    let lunch = 12 * 3_600;
    for scene in [
        Errand {
            needs: false,
            ..Errand::hungry(lunch, 900)
        },
        Errand {
            ways: false,
            ..Errand::hungry(lunch, 900)
        },
    ] {
        let entries = scored(&scene.build());
        assert!(
            !entries
                .iter()
                .any(|entry| matches!(entry.choice, Choice::Errand(_))),
            "{entries:?}"
        );
        assert_eq!(errands(&scene.build()), 0);
    }
    let needless = scored(
        &Errand {
            needs: false,
            ..Errand::hungry(lunch, 900)
        }
        .build(),
    );
    assert!(!carries(&needless, Consideration::Hungry));
}

/// S35 N-i §2.1 rule 1 (F2): late for a shift in force that I have not reached, hungry: no errand — the obligation comes first.
#[test]
fn late_and_hungry_there_is_no_errand() {
    let settings = Settings::defaults();
    let lunch = 12 * 3_600;
    let hosted = |job: &'static str| {
        let observation = Errand {
            job: Some(job),
            ..Errand::hungry(lunch, 900)
        }
        .build();
        let mut context = crate::options::Context::new(&observation, &settings).expect("me");
        context.hosted(&settings.commute, PACE);
        (context.errand, context.needs_first)
    };
    // The shift began at 11:00 and runs to 23:59; I am at home, not at work.
    assert_eq!(
        hosted("11:00"),
        (None, false),
        "late: no errand, and the agenda is not overridden"
    );
    // Off shift (it begins at 22:00): the errand stands, and the need outranks the habit.
    assert_eq!(hosted("22:00"), (Some(place(SHOP)), true));
    // Late, with food sold right here: the need still does not outrank the shift (§2.1 rule 2).
    let observation = Errand {
        job: Some("11:00"),
        sells: true,
        ..Errand::hungry(lunch, 900)
    }
    .build();
    let mut context = crate::options::Context::new(&observation, &settings).expect("me");
    context.hosted(&settings.commute, PACE);
    assert!(
        !context.needs_first,
        "late for a shift in force: the obligation comes first"
    );
}

/// S35 N-i §2.1 rules 2 and 4: at or above the fetch line with food reachable, a habit (the agenda's park)
/// does not call me away — no `Agenda` choice, and the errand stands. Below the line there is no errand and
/// the agenda stays; with no food reachable (no `ways`) the agenda stays too.
#[test]
fn a_need_at_the_fetch_line_outranks_a_habit_while_food_is_reachable() {
    let settings = Settings::defaults();
    let lunch = 12 * 3_600;
    let choices = |scene: Errand| {
        let observation = scene.build();
        let mut context = crate::options::Context::new(&observation, &settings).expect("me");
        context.hosted(&settings.commute, PACE);
        crate::score::score_all(&context, &settings)
            .into_iter()
            .map(|entry| entry.choice)
            .collect::<Vec<_>>()
    };
    let at_park = |hunger: u16| Errand {
        agenda: Some(STREET),
        ..Errand::hungry(lunch, hunger)
    };
    let hungry = choices(at_park(900));
    assert!(hungry.contains(&Choice::Errand(place(SHOP))), "{hungry:?}");
    assert!(!hungry.contains(&Choice::Agenda), "{hungry:?}");
    let peckish = choices(at_park(500));
    assert!(peckish.contains(&Choice::Agenda), "{peckish:?}");
    assert!(
        !peckish
            .iter()
            .any(|choice| matches!(choice, Choice::Errand(_)))
    );
    let unreachable = choices(Errand {
        ways: false,
        ..at_park(900)
    });
    assert!(unreachable.contains(&Choice::Agenda), "{unreachable:?}");
}

/// S35 N-i §2.1 rules 2 to 4 (F-Ni-5): a hungry person is kept from their agenda by food only while eating weighs
/// enough to be chosen over staying. At 23:00 nobody eats, so the same food at the same hunger gives the agenda
/// back, sold here or a walk away; the hour is the scores', no clock is written into the rule: a list under which
/// staying weighs next to nothing keeps the food first at 23:00 too.
#[test]
fn food_nobody_eats_at_this_hour_gives_the_agenda_back() {
    let agenda_at = |hour: i64, sells: bool, stay: Option<u32>| {
        let mut settings = Settings::defaults();
        settings.base.stay = stay.unwrap_or(settings.base.stay);
        let observation = Errand {
            agenda: Some(STREET),
            sells,
            ..Errand::hungry(hour * 3_600, 900)
        }
        .build();
        let mut context = crate::options::Context::new(&observation, &settings).expect("me");
        context.hosted(&settings.commute, PACE);
        assert!(context.needs_first, "food is within reach at {hour}:00");
        crate::score::score_all(&context, &settings)
            .iter()
            .any(|entry| entry.choice == Choice::Agenda)
    };
    for sells in [true, false] {
        assert!(!agenda_at(12, sells, None), "at lunch, sells here: {sells}");
        assert!(agenda_at(23, sells, None), "at night, sells here: {sells}");
        assert!(
            !agenda_at(23, sells, Some(1)),
            "another list, sells here: {sells}"
        );
    }
}

/// The same measure as the draw's: food that scores a little under staying, but in its band, keeps the agenda out;
/// food just under the band gives it back.
#[test]
fn food_keeps_the_agenda_out_as_long_as_it_could_be_drawn_instead_of_staying() {
    let observation = Errand {
        agenda: Some(STREET),
        sells: true,
        ..Errand::hungry(12 * 3_600, 900)
    }
    .build();
    let scored = |stay: u32| {
        let mut settings = Settings::defaults();
        settings.base.stay = stay;
        let mut context = crate::options::Context::new(&observation, &settings).expect("me");
        context.hosted(&settings.commute, PACE);
        let scored = crate::score::score_all(&context, &settings);
        let best = |wanted: fn(&Choice) -> bool| {
            let scores = scored.iter().filter(|entry| wanted(&entry.choice));
            scores.map(|entry| entry.score).max().unwrap_or(0)
        };
        let food = best(|choice| matches!(choice, Choice::Eat(_) | Choice::Errand(_)));
        let floor = u64::from(best(|choice| *choice == Choice::Stay))
            * (1_000 - u64::from(settings.top_band))
            / 1_000;
        (food, floor, best(|choice| *choice == Choice::Agenda) > 0)
    };
    let (mut below_staying, mut under_the_band) = (0, 0);
    for stay in (100..=1_000).step_by(10) {
        let (food, floor, agenda) = scored(stay);
        assert_eq!(
            agenda,
            u64::from(food) < floor,
            "stay {stay}: food {food}, band from {floor}"
        );
        below_staying += i32::from(!agenda && food < stay);
        under_the_band += i32::from(agenda);
    }
    assert!(
        below_staying > 0 && under_the_band > 0,
        "both sides are met"
    );
}

/// S35 N-i §2.1 rule 1, the agenda walk: with `needs` disclosed, heading for a habit (the street) that would
/// no longer fit before a punctual shift elsewhere (13:00, no way to work disclosed: a two-hour lead) sets out
/// for the shift instead. Without `needs` the agenda walk is as before (I-Nc-1).
#[test]
fn the_agenda_walk_yields_to_a_shift_it_would_make_late_only_where_needs_are_disclosed() {
    let settings = Settings::defaults();
    let lunch = 12 * 3_600;
    let heading = |needs: bool| {
        let observation = Errand {
            agenda: Some(STREET),
            job: Some("13:00"),
            needs,
            ..Errand::hungry(lunch, 100)
        }
        .build();
        let mut context = crate::options::Context::new(&observation, &settings).expect("me");
        context.hosted(&settings.commute, PACE);
        let request = crate::options::request(&Choice::Agenda, &context, "hi", "chat", (0, 0))
            .expect("a walk");
        let payload: Value =
            serde_json::from_slice(request.payload().payload()).expect("a JSON payload");
        payload["to"]["place"]["place"]["entity"].clone()
    };
    assert_eq!(
        heading(true),
        json!(WORK.to_string()),
        "sets out for the shift"
    );
    assert_eq!(
        heading(false),
        json!(STREET.to_string()),
        "as before without needs"
    );
}

/// S35 N-i §2.1 rule 4 (red team R1): an errand that no longer fits before an obligation, with no food here,
/// gives the agenda back — at 12:00, a shift at 14:31 (no way to work disclosed: a two-hour lead) leaves no
/// room for the café 40 m and two doorways away and back, but does for the agenda's street; so `Agenda` is
/// offered, no errand, and the agenda walk goes to the street.
#[test]
fn an_errand_that_no_longer_fits_gives_the_agenda_back() {
    let settings = Settings::defaults();
    let observation = Errand {
        agenda: Some(STREET),
        job: Some("14:31"),
        ..Errand::hungry(12 * 3_600, 900)
    }
    .build();
    let mut context = crate::options::Context::new(&observation, &settings).expect("me");
    assert!(
        context.needs_first,
        "unhosted, the errand stands and the need comes first"
    );
    context.hosted(&settings.commute, PACE);
    assert_eq!(context.errand, None, "the errand no longer fits");
    assert!(!context.needs_first, "rule 4: the agenda is back");
    let choices = crate::options::choices(&context);
    assert!(choices.contains(&Choice::Agenda), "{choices:?}");
    let request =
        crate::options::request(&Choice::Agenda, &context, "hi", "chat", (0, 0)).expect("a walk");
    let payload: Value =
        serde_json::from_slice(request.payload().payload()).expect("a JSON payload");
    assert_eq!(
        payload["to"]["place"]["place"]["entity"],
        json!(STREET.to_string())
    );
}

/// S35 N-i §2.1 rule 1 (red team S1), `motivated`: late for a shift in force that I have not reached, with a
/// later punctual part elsewhere pending, the agenda walk goes to the shift — an unreached obligation in
/// force outranks a later part.
#[test]
fn an_unreached_obligation_in_force_outranks_a_later_part() {
    let settings = Settings::defaults();
    let observation = Errand {
        agenda: Some(STREET),
        next: Some(SHOP),
        job: Some("11:00"),
        ..Errand::hungry(12 * 3_600, 100)
    }
    .build();
    let mut context = crate::options::Context::new(&observation, &settings).expect("me");
    context.hosted(&settings.commute, PACE);
    let request =
        crate::options::request(&Choice::Agenda, &context, "hi", "chat", (0, 0)).expect("a walk");
    let payload: Value =
        serde_json::from_slice(request.payload().payload()).expect("a JSON payload");
    assert_eq!(
        payload["to"]["place"]["place"]["entity"],
        json!(WORK.to_string())
    );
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
