//! Hunger as it is felt, through the real owners (`ARC-401`; `pr-fn-felt-needs.md` §8: T-2 for motivation,
//! T-5, T-8, T-9, and the world's half of T-1 and T-4). The food-energy world with `hunger_feeling:
//! meal-swells` and a learning speed of 500, so that one meal makes half a habit.
//!
//! ```text
//! hal   1 500 kcal at 00:00, eats a 500 kcal loaf at 12:00 on day 0 and nothing after
//!       a usual time at 12:00, strength 500, read every 15 min from the meal
//! by hand (level, relief, felt):
//!   d0 12:00  500    0  500 peckish      1 000 of 2 000 kcal left
//!   d0 17:00  708  150  601 hungry       far from noon: relief 300 × 500 ÷ 1 000
//!   d1 10:30 1000  112  888 hungry       closeness ¼, swell 125
//!   d1 10:45 1000   93  907 famished     closeness ⅜, swell 187
//!   d1 12:00 1000    0 1000 famished
//!   d1 13:30 1000  112  888 hungry       the same distance on the other side
//!   d1 13:45 1000   65  935 famished     lunch was missed: strength 250
//! ```

#[path = "needs_world/mod.rs"]
mod support;

use std::collections::BTreeSet;

use mineworld_contracts::{EventTypeId, Visibility, WorldTime};
use mineworld_decision::Seed;
use mineworld_drive::DriveParameters;
use mineworld_kernel::Emission;
use mineworld_motivation::{MotivationSystem, next_band_change, urges};
use mineworld_needs::interactions::parameters;
use mineworld_needs::{Needs, NeedsSystem, felt_hunger};
use mineworld_persistence::{Creation, Durability, PersistentWorld, SqliteBackend};
use mineworld_presence::OccasionProvider;
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use mineworld_test_support::occasions::check;
use serde::Deserialize;
use serde_json::Value;
use support::{Assembled, GENESIS, HOUR, Kind, Town, accepted, assemble, compose};

const SWELLS: &str = r#"{ "parameters": [ { "hunger_model": "food-energy", "energy_kcal_per_day": 2000,
    "hunger_feeling": "meal-swells", "meal_learning_permille": 500 },
    { "actor": "big", "energy_kcal_per_day": 2400 } ] }"#;

/// The largest ebb a world may write where `hungry` begins at 600, and a habit made by one meal.
const LARGEST_EBB: &str = r#"{ "parameters": [ { "hunger_model": "food-energy", "energy_kcal_per_day": 2000,
    "hunger_feeling": "meal-swells", "hunger_ebb_permille": 400, "meal_learning_permille": 1000 },
    { "actor": "big", "energy_kcal_per_day": 2400 } ] }"#;

/// `hour:minute` on `day`.
fn on(day: i64, hour: i64, minute: i64) -> WorldTime {
    WorldTime::from_seconds((day * 24 + hour) * HOUR + minute * 60)
}

/// `kind`'s genesis with needs' section replaced by `section`, in its place.
fn with_section(kind: Kind, section: &str) -> Assembled {
    let mut assembled = assemble(kind, true);
    let configured = EventTypeId::from_static("needs-interactions-configured");
    let place = assembled
        .facts
        .iter()
        .position(|fact| *fact.event_type() == configured)
        .expect("configured");
    assembled.facts[place] = support::configured(section, support::BIG_CLASSES);
    assembled
}

fn town(kind: Kind, section: &str) -> Town {
    Town::from_assembled(kind, with_section(kind, section))
}

/// hal's own (hunger, felt hunger, hunger word), and that the `felt` list says the same word.
fn hunger(town: &Town) -> (u64, u64, String) {
    let record = town.disclosed("hal", "hal").expect("disclosed to oneself");
    let word = record["words"]["hunger"]
        .as_str()
        .expect("a word")
        .to_owned();
    let felt = record["felt"]
        .as_array()
        .expect("a list")
        .iter()
        .find(|entry| entry["state"] == "hunger")
        .expect("hunger is felt");
    assert_eq!(felt["word"], word.as_str());
    let number = |key: &str| record[key].as_u64().expect("a number");
    (number("hunger"), number("felt_hunger"), word)
}

fn lunch_then_nothing(section: &str) -> Town {
    let mut town = town(Kind::FoodEnergy, section);
    town.pass_to(on(0, 12, 0));
    assert!(accepted(&town.eat("hal", "loaf")));
    town
}

/// The table above, and what it leaves alone: the reserve is the level's.
#[test]
fn hunger_returns_at_the_usual_meal_time_of_somebody_who_does_not_eat() {
    let mut town = lunch_then_nothing(SWELLS);
    let second_before = |at: WorldTime| WorldTime::from_seconds(at.seconds() - 1);
    for (at, level, felt, word) in [
        (on(0, 12, 0), 500, 500, "peckish"),
        (on(0, 17, 0), 708, 601, "hungry"),
        (second_before(on(1, 10, 45)), 1_000, 888, "hungry"),
        (on(1, 10, 45), 1_000, 907, "famished"),
        (on(1, 12, 0), 1_000, 1_000, "famished"),
        (second_before(on(1, 13, 30)), 1_000, 907, "famished"),
        (on(1, 13, 30), 1_000, 888, "hungry"),
        (on(1, 13, 45), 1_000, 935, "famished"),
    ] {
        town.pass_to(at);
        assert_eq!(hunger(&town), (level, felt, word.to_owned()), "at {at:?}");
    }
    let record = town.disclosed("hal", "hal").expect("disclosed");
    assert_eq!(record["food_energy"]["available_kcal"], 0);
}

/// The observation every reader of the record is tested with: hal at 22:48 on day 0, whose level says
/// `famished` (950) and whose feeling says `hungry` (650). Committed, so that a change in what is disclosed is seen here
/// before a reader meets it.
#[test]
fn the_recorded_observation_is_what_the_world_discloses() {
    // By hand: 2 000 − 2 000 × 22.8 ÷ 24 = 100 kcal at 22:48, 43 grid steps after a loaf at 12:03; nobody is
    // near a full habit at 12:03, so relief is the whole ebb: ⌊950 × 685 ÷ 1 000⌋ = 650.
    let mut town = town(
        Kind::FoodEnergy,
        r#"{ "parameters": [ { "hunger_model": "food-energy", "energy_kcal_per_day": 2000,
            "hunger_feeling": "meal-swells", "hunger_ebb_permille": 315,
            "meal_learning_permille": 1000 },
            { "actor": "big", "energy_kcal_per_day": 2400 } ] }"#,
    );
    town.pass_to(on(0, 12, 3));
    assert!(accepted(&town.eat("hal", "loaf")));
    town.pass_to(on(0, 22, 48));
    assert_eq!(hunger(&town), (950, 650, "hungry".to_owned()));
    let value = serde_json::to_value(town.observation("hal")).expect("serialises");
    let now = serde_json::to_string_pretty(&value).expect("serialises") + "\n";
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/observations/needs/felt-hunger.json"
    );
    if std::env::var_os("MINEWORLD_WRITE_FIXTURES").is_some() {
        std::fs::write(path, &now).expect("writable");
    }
    let recorded = std::fs::read_to_string(path)
        .expect("the recording is committed")
        .replace("\r\n", "\n");
    assert_eq!(now, recorded);
}

/// A portion of a bigger kind teaches a time as a whole unit does (`portion-used`), and a drink without
/// energy neither teaches nor starts the grid again.
#[test]
fn a_portion_is_a_meal_and_water_is_nothing() {
    let mut town = town(Kind::Portions, SWELLS);
    town.pass_to(on(0, 9, 0));
    assert!(accepted(&town.drink_water("hal")));
    assert_eq!(town.needs("hal").expect("needs").usual_meals(), None);
    assert!(accepted(&town.eat("hal", "loaf")));
    let needs = town.needs("hal").expect("needs");
    let read = town.world.read();
    let found = parameters(&read, town.id("hal"));
    let times: Vec<(u32, u16)> = needs
        .usual_meals()
        .expect("learned")
        .standing(town.now(), &found)
        .iter()
        .flatten()
        .map(|time| (time.second_of_day(), time.strength()))
        .collect();
    assert_eq!(times, vec![(9 * 3_600, 500)]);
}

/// T-8: the record gains `felt_hunger` and nothing else, for its holder alone. What the person has learned,
/// and when hunger will return, is in no record at all.
#[test]
fn nobody_is_told_a_usual_meal_time() {
    let level = r#"{ "parameters": [ { "hunger_model": "food-energy", "energy_kcal_per_day": 2000 },
            { "actor": "big", "energy_kcal_per_day": 2400 } ] }"#;
    let keys = |section: &str| -> BTreeSet<String> {
        let mut town = lunch_then_nothing(section);
        town.pass_to(on(1, 9, 0));
        assert!(town.disclosed("gus", "hal").is_none(), "holder only");
        let record = town.disclosed("hal", "hal").expect("disclosed");
        let seen = serde_json::to_string(&town.observation("hal")).expect("serialises");
        assert!(!seen.contains("usual") && !seen.contains("strength") && !seen.contains("swell"));
        let object = record.as_object().expect("an object");
        object.keys().cloned().collect()
    };
    let (before, after) = (keys(level), keys(SWELLS));
    let added: Vec<&String> = after.difference(&before).collect();
    assert_eq!(added, vec!["felt_hunger"]);
    assert!(before.is_subset(&after));
}

/// A night between two meals keeps the habit: falling asleep and waking each store the person's needs anew, and
/// the usual time is still there, so hunger comes back around noon the next day.
#[test]
fn a_night_s_sleep_keeps_the_usual_meal_times() {
    let mut town = lunch_then_nothing(SWELLS);
    let habit = |town: &Town| town.needs("hal").expect("needs").usual_meals().copied();
    let after_lunch = habit(&town);
    assert!(after_lunch.is_some(), "lunch made a habit");
    town.pass_to(on(0, 23, 0));
    assert!(accepted(&town.sleep("hal", 480)));
    let asleep = |town: &Town| town.disclosed("hal", "hal").expect("disclosed")["asleep"] == true;
    town.pass_to(on(1, 3, 0));
    assert!(asleep(&town));
    assert_eq!(habit(&town), after_lunch, "asleep");
    town.pass_to(on(1, 8, 0));
    assert!(!asleep(&town));
    assert_eq!(habit(&town), after_lunch, "awake again");
    // The same numbers as without the night: see the table above.
    for (at, felt, word) in [
        (on(1, 10, 30), 888, "hungry"),
        (on(1, 10, 45), 907, "famished"),
        (on(1, 12, 0), 1_000, "famished"),
        (on(1, 13, 30), 888, "hungry"),
    ] {
        town.pass_to(at);
        assert_eq!(hunger(&town), (1_000, felt, word.to_owned()), "at {at:?}");
    }
}

/// T-5: stopped while hal sleeps after lunch, and again after the next day's lunch was missed, a world resumed
/// from its stored components reads what one that never stopped reads: he wakes with the meal times he had.
#[test]
fn a_resumed_world_feels_what_the_uninterrupted_one_feels() {
    fn create(scratch: &mineworld_test_support::Scratch) -> (PersistentWorld, support::Keys) {
        let Assembled {
            world, keys, facts, ..
        } = with_section(Kind::FoodEnergy, SWELLS);
        let backend = SqliteBackend::create(scratch, Durability::ProcessCrash).expect("creates");
        let (persisted, _) = PersistentWorld::create(
            Box::new(backend),
            world,
            Creation {
                instance: 0x5eed_0000_0000_0000_0000_0000_0401_0001,
                pack: "felt-hunger-test".to_owned(),
                at: GENESIS,
                facts,
            },
        )
        .expect("a save is created");
        (persisted.snapshot_every(1), keys)
    }
    let reopen = |scratch: &mineworld_test_support::Scratch| {
        let backend = SqliteBackend::open(scratch, Durability::ProcessCrash).expect("opens");
        PersistentWorld::resume(Box::new(backend), compose(true).0)
            .expect("resumes")
            .0
            .snapshot_every(1)
    };
    let needs = |world: &PersistentWorld, keys: &support::Keys| -> Needs {
        *world
            .world()
            .read()
            .component::<Needs>(keys["hal"])
            .expect("needs")
    };
    // Every quarter of an hour from `from` to `to`: what hal feels.
    let felt =
        |world: &mut PersistentWorld, keys: &support::Keys, from: WorldTime, to: WorldTime| {
            let mut seen = Vec::new();
            for at in (from.seconds()..to.seconds()).step_by(900) {
                let at = WorldTime::from_seconds(at);
                let _ = world.advance_to(at).expect("advances");
                let read = world.world().read();
                let found = parameters(&read, keys["hal"]);
                let needs = read.component::<Needs>(keys["hal"]).expect("needs");
                seen.push(felt_hunger(needs, at, &found).expect("forward"));
            }
            seen
        };
    let lunch = |world: &mut PersistentWorld, keys: &support::Keys| {
        let _ = world.advance_to(on(0, 12, 0)).expect("advances");
        support::request_eat(world, keys, "hal", "loaf", 1);
        let learned = needs(world, keys).usual_meals().copied();
        support::request_sleep(world, keys, "hal", 480, 2);
        assert!(learned.is_some());
        assert_eq!(needs(world, keys).usual_meals().copied(), learned);
    };
    let supper = |world: &mut PersistentWorld, keys: &support::Keys| {
        let _ = world.advance_to(on(2, 18, 0)).expect("advances");
        support::request_eat(world, keys, "hal", "loaf", 3);
    };
    let (evening, afternoon, end) = (on(0, 18, 7), on(1, 14, 7), on(4, 0, 0));

    let straight = mineworld_test_support::scratch!(empty "felt-hunger-straight");
    let (mut one, keys) = create(&straight);
    lunch(&mut one, &keys);
    let mut expected = felt(&mut one, &keys, evening, afternoon);
    expected.extend(felt(&mut one, &keys, afternoon, on(2, 18, 0)));
    supper(&mut one, &keys);
    expected.extend(felt(&mut one, &keys, on(2, 18, 0), end));

    let stopped = mineworld_test_support::scratch!(empty "felt-hunger-stopped");
    let (mut first, keys) = create(&stopped);
    lunch(&mut first, &keys);
    let stored = needs(&first, &keys);
    drop(first);
    let mut second = reopen(&stopped);
    assert_eq!(needs(&second, &keys), stored);
    let mut got = felt(&mut second, &keys, evening, afternoon);
    drop(second);
    let mut third = reopen(&stopped);
    got.extend(felt(&mut third, &keys, afternoon, on(2, 18, 0)));
    supper(&mut third, &keys);
    drop(third);
    let mut fourth = reopen(&stopped);
    got.extend(felt(&mut fourth, &keys, on(2, 18, 0), end));

    assert_eq!(got, expected);
    assert_eq!(needs(&fourth, &keys), needs(&one, &keys));
    assert!(expected.contains(&1_000) && expected.contains(&888));
}

/// motivation's configured fact with the food motive alone, so that every band change is food's.
fn food_only() -> Emission {
    let json = r#"{ "parameters": [ { "motives": ["food"] } ] }"#;
    let section: Section<MotivationSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(json)).expect("decodes");
    let resolved = interactions::resolve(&section, &serde_json::from_str("[]").expect("classes"))
        .expect("resolves");
    Emission::new::<SectionConfigured<MotivationSystem>>(
        <MotivationSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    )
}

/// T-2 for motivation: the food urge follows the felt hunger, and `next_band_change` names each of its
/// changes, up and down, to the second; between two of them no second differs.
#[test]
fn the_food_urge_follows_the_feeling_and_its_changes_are_named() {
    let mut assembled = with_section(Kind::FoodEnergy, SWELLS);
    assembled
        .world
        .install(MotivationSystem)
        .expect("motivation");
    assembled.facts.push(food_only());
    let mut town = Town::from_assembled(Kind::FoodEnergy, assembled);
    town.pass_to(on(0, 12, 0));
    assert!(accepted(&town.eat("hal", "loaf")));

    let hal = town.id("hal");
    let read = town.world.read();
    let found = mineworld_motivation::interactions::parameters(&read, hal).expect("parameters");
    let balance = read
        .component::<mineworld_motivation::Motivation>(hal)
        .expect("a balance");
    let band = |at: WorldTime| {
        let all = urges(&read, hal, balance, at, &found);
        assert_eq!(all.len(), 1, "food alone");
        all[0].band
    };
    let mut at = on(0, 12, 0);
    let mut seen = vec![(at, band(at))];
    while let Some(next) = next_band_change(&read, hal, at) {
        for second in at.seconds()..next.seconds() {
            let now = WorldTime::from_seconds(second);
            assert_eq!(band(now), band(at), "changed at {now:?}, named {next:?}");
        }
        assert_ne!(band(next), band(at), "nothing changed at {next:?}");
        at = next;
        seen.push((at, band(at)));
    }
    assert_eq!(
        seen,
        vec![
            (on(0, 12, 0), 1),
            (on(0, 17, 0), 2),
            (on(1, 10, 45), 3),
            (on(1, 13, 30), 2),
            (on(1, 13, 45), 3),
        ]
    );
}

/// The occasion channel (`ARC-398`): hal rests on nothing but the clock from lunch on, and the instants needs answers
/// include each at which hunger falls or rises again, by hand from the table above; no felt word changes before one.
/// A bisection would miss 13:30, where hunger falls and is back a quarter of an hour later.
#[test]
fn hunger_that_falls_between_two_facts_is_an_occasion_at_that_second() {
    let mut town = lunch_then_nothing(SWELLS);
    let person = town.id("hal");
    let ask = |town: &Town| NeedsSystem.next_occasion(&town.world.read(), person, town.now());
    let start = town.now().seconds();
    let answers = check(start, start + 26 * HOUR, 900, false, |at| {
        town.pass_to(WorldTime::from_seconds(at));
        let record = town.disclosed("hal", "hal").expect("a needs record");
        let felt = (record["words"].clone(), record["felt"].clone());
        (felt, ask(&town).map(WorldTime::seconds))
    });
    for (what, at) in [
        ("hungry", on(0, 17, 0)),
        ("famished", on(1, 10, 45)),
        ("it falls", on(1, 13, 30)),
        ("it is back", on(1, 13, 45)),
    ] {
        assert!(answers.contains(&at.seconds()), "{what}: {answers:?}");
    }
}

fn resolved(parameters: &str) -> Result<(), String> {
    let json = format!(r#"{{ "parameters": [ {parameters} ] }}"#);
    let section: Section<NeedsSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(&json))
            .map_err(|error| error.to_string())?;
    interactions::resolve(&section, &serde_json::from_str("[]").expect("classes"))
        .map(|_| ())
        .map_err(|refusal| format!("{refusal:?}"))
}

/// T-9: an ebb that would leave a starving person less than hungry is refused by name, wherever `hungry`
/// begins; and at the largest one allowed they are hungry between their meal times.
#[test]
fn an_ebb_that_silences_a_starving_person_is_refused() {
    const ENERGY: &str = r#"{ "hunger_model": "food-energy", "energy_kcal_per_day": 2000 }"#;
    let with = |rest: &str| resolved(&format!("{ENERGY}, {{ {rest} }}"));
    let too_large = |outcome: Result<(), String>| {
        let refusal = outcome.expect_err("refused");
        assert!(refusal.contains("hunger-ebb-too-large"), "{refusal}");
    };
    with(r#""hunger_ebb_permille": 400"#).expect("the limit");
    too_large(with(r#""hunger_ebb_permille": 401"#));
    let early = r#""thresholds": [300, 500, 800], "hunger_ebb_permille""#;
    with(&format!("{early}: 500")).expect("hungry begins at 500");
    too_large(with(&format!("{early}: 501")));
    // The default 300 is above a limit of 200: refused where it is felt, harmless where it is not.
    let late = r#""thresholds": [400, 800, 900]"#;
    with(late).expect("a level world may move its words");
    too_large(with(&format!(r#"{late}, "hunger_feeling": "meal-swells""#)));

    let mut starving = lunch_then_nothing(LARGEST_EBB);
    // 09:00, 3 h before the usual meal and 9 h after the reserve ran out: 1 000 × (1 000 − 400) ÷ 1 000.
    starving.pass_to(on(1, 9, 0));
    assert_eq!(hunger(&starving), (1_000, 600, "hungry".to_owned()));
}

/// T-9, `drive`'s half: that starving person's urge is two bands and not three, and `drive` still has them eat.
#[test]
fn drive_has_a_starving_person_eat_between_two_swells() {
    let mut assembled = with_section(Kind::FoodEnergy, LARGEST_EBB);
    assembled
        .world
        .install(MotivationSystem)
        .expect("motivation");
    assembled.facts.push(food_only());
    let mut town = Town::from_assembled(Kind::FoodEnergy, assembled);
    town.providers.push(Box::new(MotivationSystem));
    let food = |town: &Town| -> u64 {
        let seen = serde_json::to_value(town.observation("hal")).expect("serialises");
        let entities = seen["entities"].as_array().expect("a list");
        let records = entities
            .iter()
            .flat_map(|entity| entity["components"].as_array().into_iter().flatten());
        let motives = records
            .filter(|record| record["component_type"] == "motives")
            .map(|record| record["payload"]["motives"][0].clone())
            .next()
            .expect("a motives record");
        assert_eq!(motives["id"], "food");
        motives["band"].as_u64().expect("a band")
    };
    let chosen = |town: &Town| {
        let seen = town.observation("hal");
        mineworld_drive::decide(&DriveParameters::default(), Seed::new(7), &seen)
            .map(|request| request.payload().action_type().as_str().to_owned())
    };
    town.pass_to(on(0, 12, 0));
    assert!(accepted(&town.eat("hal", "loaf")));
    assert_eq!((food(&town), chosen(&town)), (1, None), "just fed");
    town.pass_to(on(1, 9, 0));
    assert_eq!((food(&town), chosen(&town)), (2, Some("eat".to_owned())));
}

/// Every parameter of the feeling belongs to food energy: refused in a unitless world by the model's own
/// code. `on` and `off` are words, in YAML too.
#[test]
fn a_unitless_world_has_no_feeling_to_choose() {
    for field in [
        r#""hunger_feeling": "level""#,
        r#""hunger_ebb_permille": 100"#,
        r#""swell_minutes": 60"#,
        r#""meal_learning_permille": 100"#,
        r#""meal_match_minutes": 60"#,
        r#""meal_counts_from_kcal": 100"#,
        r#""energy_feeling": "off""#,
        r#""energy_low_from": 500"#,
    ] {
        let refusal = resolved(&format!("{{ {field} }}")).expect_err(field);
        assert!(
            refusal.contains("needs-model-parameter-conflict"),
            "{refusal}"
        );
    }
    for word in ["on", "off"] {
        serde_saphyr::from_str::<Section<NeedsSystem>>(&format!(
            "parameters:\n  - {{ energy_feeling: {word} }}\n"
        ))
        .expect("a word");
    }
    let scoped =
        serde_json::json!({ "parameters": [ { "actor": "person", "swell_minutes": 60 } ] });
    let refused = Section::<NeedsSystem>::deserialize::<Value>(scoped);
    assert!(refused.is_err(), "base only");
}
