//! Usual meal times a run gives its people (`ARC-401` item 8; `pr-fn-felt-needs.md` §12.4), through the real
//! owners, in the food-energy test world: hal, gus and ivy, no shipped world.
//!
//! ```text
//! hal   1 500 kcal at 00:00, 2 000 a day; given 12:00 at strength 500, learning speed 500, ebb 300
//!       he eats nothing; by hand (level, relief, felt), level = 1 000 − kcal left ÷ 2:
//!   d0 06:00  500  150  425   far from noon: relief 300 × 500 ÷ 1 000
//!   d0 10:30  687  112  610   closeness ¼, swell 125
//!   d0 12:00  750    0  750   at the time he was given, though he has never eaten in this world
//!   d0 13:30  812  112  721   the same distance on the other side
//!   d0 13:45  822   65  768   lunch was missed: strength 250, swell gone, relief 75 − swell's share
//! ```

#[path = "needs_world/mod.rs"]
mod support;

use mineworld_contracts::{EntityKey, EventTypeId, Visibility, WorldTime};
use mineworld_kernel::KernelError;
use mineworld_needs::interactions::parameters;
use mineworld_needs::{GivenMeals, GivenRefused, NO_RESERVE, Needs, felt_hunger};
use mineworld_persistence::{Creation, Durability, PersistentWorld, SqliteBackend};
use support::{
    Assembled, BIG_CLASSES, FOOD_ENERGY_SECTION, GENESIS, HOUR, Kind, Town, accepted, assemble,
    compose, configured,
};

const SWELLS: &str = r#"{ "parameters": [ { "hunger_model": "food-energy", "energy_kcal_per_day": 2000,
    "hunger_feeling": "meal-swells", "meal_learning_permille": 500 },
    { "actor": "big", "energy_kcal_per_day": 2400 } ] }"#;

const NOON_FOR_HAL: &str =
    r#"{ "from": "a made-up survey", "people": { "hal": [["12:00", 500]], "gus": [] } }"#;

const GIVEN: EventTypeId = EventTypeId::from_static("usual-meals-given");

fn on(day: i64, hour: i64, minute: i64) -> WorldTime {
    WorldTime::from_seconds((day * 24 + hour) * HOUR + minute * 60)
}

fn file(json: &str) -> GivenMeals {
    serde_json::from_str(json).expect("a file that is right")
}

/// The food-energy world under `section`, with what `given` says at the end of its genesis.
fn begun_with(section: &str, given: Option<&str>) -> Assembled {
    let mut assembled = assemble(Kind::FoodEnergy, true);
    let about = EventTypeId::from_static("needs-interactions-configured");
    let place = assembled
        .facts
        .iter()
        .position(|fact| *fact.event_type() == about)
        .expect("configured");
    assembled.facts[place] = configured(section, BIG_CLASSES);
    if let Some(given) = given {
        let more = file(given)
            .facts(&assembled.world.read())
            .expect("people of this world");
        assembled.facts.extend(more);
    }
    assembled
}

fn town(section: &str, given: Option<&str>) -> Town {
    Town::from_assembled(Kind::FoodEnergy, begun_with(section, given))
}

/// (second of the day, strength) of each usual time in force for `who` now.
fn times(town: &Town, who: &str) -> Vec<(u32, u16)> {
    let read = town.world.read();
    let found = parameters(&read, town.id(who));
    let needs = town.needs(who).expect("needs");
    needs.usual_meals().map_or_else(Vec::new, |usual| {
        usual
            .standing(town.now(), &found)
            .iter()
            .flatten()
            .map(|time| (time.second_of_day(), time.strength()))
            .collect()
    })
}

/// The table above: a given time swells on the first day, is missed like a learned one, and is learned from.
#[test]
fn a_given_time_is_felt_before_the_first_meal_of_the_world() {
    let mut town = town(SWELLS, Some(NOON_FOR_HAL));
    assert_eq!(times(&town, "hal"), vec![(12 * 3_600, 500)]);
    assert_eq!(times(&town, "gus"), vec![]);
    for (at, level, felt) in [
        (on(0, 6, 0), 500, 425),
        (on(0, 10, 30), 687, 610),
        (on(0, 12, 0), 750, 750),
        (on(0, 13, 30), 812, 721),
    ] {
        town.pass_to(at);
        let record = town.disclosed("hal", "hal").expect("disclosed to oneself");
        assert_eq!(
            (&record["hunger"], &record["felt_hunger"]),
            (&level.into(), &felt.into()),
            "{at:?}"
        );
    }
    town.pass_to(on(0, 14, 0));
    assert_eq!(times(&town, "hal"), vec![(12 * 3_600, 250)], "missed once");
    town.pass_to(on(1, 12, 30));
    assert!(accepted(&town.eat("hal", "loaf")));
    let learned = vec![(12 * 3_600 + 900, 625)];
    assert_eq!(
        times(&town, "hal"),
        learned,
        "half way to 12:30, and half way to full"
    );
}

/// A world that begins on a later day, after the time has passed: nobody missed a meal before the world began.
#[test]
fn no_meal_is_missed_before_the_world_begins() {
    let begins = on(3, 14, 0);
    let mut town = Town::from_assembled_at(
        Kind::FoodEnergy,
        begun_with(SWELLS, Some(NOON_FOR_HAL)),
        begins,
    );
    assert_eq!(times(&town, "hal"), vec![(12 * 3_600, 500)], "as given");
    town.pass_to(on(4, 14, 0));
    assert_eq!(times(&town, "hal"), vec![(12 * 3_600, 250)], "missed once");
}

/// Several times, seconds, the least and the greatest strength, and a time the learning speed could not have made.
#[test]
fn every_given_time_is_kept_as_written() {
    let given =
        r#"{ "people": { "gus": [["07:30:09", 1000], ["00:00", 50], ["23:59:59", 640]] } }"#;
    let town = town(SWELLS, Some(given));
    assert_eq!(
        times(&town, "gus"),
        vec![(27_009, 1_000), (0, 50), (86_399, 640)]
    );
}

/// Told to nobody: the person's page differs only by what they feel, and the fact is nobody's to perceive.
#[test]
fn nobody_is_told_what_was_given() {
    let town = town(SWELLS, Some(NOON_FOR_HAL));
    let given: Vec<_> = town
        .log
        .iter()
        .filter(|fact| *fact.event_type() == GIVEN)
        .collect();
    assert_eq!(given.len(), 2, "one a person in the file");
    assert!(
        given
            .iter()
            .all(|fact| *fact.visibility() == Visibility::SystemInternal)
    );
    for who in ["hal", "gus", "ivy"] {
        let seen = serde_json::to_string(&town.observation(who)).expect("serialises");
        assert!(
            !seen.contains("usual") && !seen.contains("strength"),
            "{who}: {seen}"
        );
    }
}

/// Under `level` the given times are kept and change nothing: the same facts at the same instants, and the same page.
#[test]
fn under_the_level_feeling_a_world_goes_on_as_without_the_file() {
    let run = |given: Option<&str>| {
        let mut town = town(FOOD_ENERGY_SECTION, given);
        for day in 0..3 {
            town.pass_to(on(day, 12, 0));
            let _ = town.eat("hal", "loaf");
            town.pass_to(on(day, 23, 0));
            let _ = town.sleep("hal", 480);
            town.pass_to(on(day, 23, 30));
        }
        let facts: Vec<_> = town
            .log
            .iter()
            .filter(|fact| *fact.event_type() != GIVEN)
            .map(|fact| (fact.at(), fact.event_type().clone(), fact.payload().clone()))
            .collect();
        (facts, town.disclosed("hal", "hal"), times(&town, "hal"))
    };
    let (without, with) = (run(None), run(Some(NOON_FOR_HAL)));
    assert_eq!(with.0, without.0);
    assert_eq!(with.1, without.1);
    assert_eq!(without.2, vec![], "none given, none kept");
    // 500 less 140 ‰ at each of the three noons nobody counted: 430, 370, 319. Three meals at noon taught nothing.
    assert_eq!(
        with.2,
        vec![(12 * 3_600, 319)],
        "kept, and never learned from"
    );
}

/// A save holds what was given: a world resumed without any file feels what one that never stopped feels.
#[test]
fn a_resumed_world_needs_no_file() {
    let create = |scratch: &mineworld_test_support::Scratch| {
        let Assembled {
            world, keys, facts, ..
        } = begun_with(SWELLS, Some(NOON_FOR_HAL));
        let backend = SqliteBackend::create(scratch, Durability::ProcessCrash).expect("creates");
        let creation = Creation {
            instance: 0x5eed_0000_0000_0000_0000_0000_0401_0008,
            pack: "usual-meals-given-test".to_owned(),
            at: GENESIS,
            facts,
        };
        let (world, _) =
            PersistentWorld::create(Box::new(backend), world, creation).expect("a save");
        (world, keys["hal"])
    };
    let feels = |world: &mut PersistentWorld, hal, at: WorldTime| {
        let _ = world.advance_to(at).expect("advances");
        let read = world.world().read();
        let needs: Needs = *read.component::<Needs>(hal).expect("needs");
        (
            needs,
            felt_hunger(&needs, at, &parameters(&read, hal)).expect("forward"),
        )
    };
    let straight = mineworld_test_support::scratch!(empty "usual-meals-straight");
    let (mut one, hal) = create(&straight);
    let stopped = mineworld_test_support::scratch!(empty "usual-meals-stopped");
    drop(create(&stopped));
    let backend = SqliteBackend::open(&stopped, Durability::ProcessCrash).expect("opens");
    let (mut two, _) =
        PersistentWorld::resume(Box::new(backend), compose(true).0).expect("resumes");
    for at in [on(0, 6, 0), on(0, 12, 0), on(1, 12, 0)] {
        assert_eq!(
            feels(&mut two, hal, at),
            feels(&mut one, hal, at),
            "at {at:?}"
        );
    }
    assert_eq!(
        feels(&mut two, hal, on(1, 12, 1)).0.usual_meals(),
        feels(&mut one, hal, on(1, 12, 1)).0.usual_meals()
    );
}

/// A file that says something no habit can be is refused where it is read, by what is wrong with it.
#[test]
fn a_wrong_file_is_refused() {
    let nine: Vec<String> = (0..9)
        .map(|hour| format!(r#"["0{hour}:00", 500]"#))
        .collect();
    let nine = nine.join(",");
    for (times, why) in [
        (r#"["7:30", 500]"#, "is not a time of day"),
        (r#"["24:00", 500]"#, "is not a time of day"),
        (r#"["12:60", 500]"#, "is not a time of day"),
        (r#"["12:00:60", 500]"#, "is not a time of day"),
        (r#"["12", 500]"#, "is not a time of day"),
        (r#"["+1:00", 500]"#, "is not a time of day"),
        (r#"["12:00", 49]"#, "the strength 49 is not 50"),
        (r#"["12:00", 1001]"#, "the strength 1001 is not 50"),
        (r#"["12:00", 500], ["12:00:00", 600]"#, "given twice"),
        (nine.as_str(), "at most 8"),
    ] {
        let json = format!(r#"{{ "people": {{ "hal": [{times}] }} }}"#);
        let error = serde_json::from_str::<GivenMeals>(&json).expect_err(times);
        assert!(error.to_string().contains(why), "{times}: {error}");
    }
    let misspelt = r#"{ "form": "x", "people": {} }"#;
    assert!(
        serde_json::from_str::<GivenMeals>(misspelt).is_err(),
        "an unknown field"
    );
    let twice = r#"{ "people": { "hal": [["12:00", 500]], "ivo": [], "hal": [] } }"#;
    let error = serde_json::from_str::<GivenMeals>(twice).expect_err("twice");
    assert!(error.to_string().contains("hal is named twice"), "{error}");
}

/// Somebody who is not there, something that is no person, and a person without a reserve of kcal.
#[test]
fn times_are_given_only_to_a_person_who_can_be_hungry_by_a_reserve() {
    let key = |name: &str| EntityKey::new(name).expect("a key");
    let to = |who: &str| {
        file(&format!(
            r#"{{ "people": {{ "{who}": [["12:00", 500]] }} }}"#
        ))
    };
    let world = assemble(Kind::FoodEnergy, true);
    assert_eq!(
        to("zoe").facts(&world.world.read()).err(),
        Some(GivenRefused::Unknown(key("zoe")))
    );
    assert_eq!(
        to("loaf").facts(&world.world.read()).err(),
        Some(GivenRefused::NotAPerson(key("loaf")))
    );

    // dee's hunger is a unitless deficit; ivy has no needs at all.
    for (kind, who) in [(Kind::NightShift, "dee"), (Kind::FoodEnergy, "ivy")] {
        let mut assembled = assemble(kind, true);
        let more = to(who)
            .facts(&assembled.world.read())
            .expect("a person of this world");
        assembled.facts.extend(more);
        let begun = assembled.world.genesis(GENESIS, assembled.facts);
        let refused = begun.expect_err("no reserve");
        let KernelError::InvalidGenesisContent { code, subject, .. } = refused else {
            panic!("expected InvalidGenesisContent, got {refused:?}");
        };
        assert_eq!((code, subject), (NO_RESERVE, key(who)));
    }
}
