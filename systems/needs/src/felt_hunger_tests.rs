//! T-1, T-2 (needs' half), T-3 and the arithmetic of T-9 (`pr-fn-felt-needs.md` §8).
//!
//! The states are seeded by a small generator and built by eating through [`Needs::energized`], the only way
//! a reserve or a habit changes in a world.

use super::*;
use crate::level::band;
use crate::usual_meals::UsualMeals;

const HOUR: i64 = 3_600;
const DAY: i64 = 86_400;
const THRESHOLDS: [u16; 3] = [400, 600, 900];

/// A small deterministic generator.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, limit: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i64::try_from((self.0 >> 33) % u64::try_from(limit).expect("positive")).expect("small")
    }
}

fn at(seconds: i64) -> WorldTime {
    WorldTime::from_seconds(seconds)
}

fn swells(ebb: u16, learning: u16) -> NeedsParameters {
    NeedsParameters {
        hunger_feeling: HungerFeeling::MealSwells,
        hunger_ebb_permille: ebb,
        meal_learning_permille: learning,
        ..NeedsParameters::default()
    }
}

/// A person arriving at second 0 with `kcal`.
fn arrived(kcal: u32) -> Needs {
    Needs::assigned(
        Hunger::FoodEnergy(Reserve::holding(kcal, at(0))),
        0,
        at(0),
        false,
    )
}

fn word(needs: &Needs, now: i64, found: &NeedsParameters) -> u8 {
    band(
        felt_hunger(needs, at(now), found).expect("forward"),
        THRESHOLDS,
    )
}

/// One full habit at `second` of the day (learning 1 000: one meal makes it) and an empty reserve since:
/// the day after a 2 000 kcal meal, read under `found`.
fn one_habit(second: i64, found: &NeedsParameters) -> Needs {
    let learned = NeedsParameters {
        meal_learning_permille: 1_000,
        ..found.clone()
    };
    arrived(0)
        .energized(2_000, 1, at(second), &learned)
        .expect("eats")
}

/// T-1: at the top of a full swell the whole level is felt; never more than the level; far from every meal
/// the ebb, no more. By hand at an empty reserve: 1 000 at noon a day later, 700 at 300, 850 an hour off.
#[test]
fn the_whole_level_is_felt_at_a_usual_meal_and_never_more() {
    let found = swells(300, 140);
    let needs = one_habit(12 * HOUR, &found);
    let felt = |now| felt_hunger(&needs, at(now), &found).expect("forward");
    let noon = 12 * HOUR + DAY;
    assert_eq!(felt(noon), 1_000);
    // 23 h after the meal: level ⌊1 000 × 23/24⌋ = 958; closeness ½, relief 150: ⌊958 × 0.85⌋ = 814.
    assert_eq!(felt(noon - HOUR), 814);
    // After noon the level is 1 000: an hour off, relief 150.
    assert_eq!(felt(noon + HOUR), 850);
    // Two hours off: the whole ebb (13:30 to 14:00 is where the day's meal is given up: 1 000 → 860).
    // relief ⌊300 × 860 / 1 000⌋ = 258.
    assert_eq!(felt(noon + 2 * HOUR), 742);
    for now in (12 * HOUR..12 * HOUR + 3 * DAY).step_by(61) {
        let level = needs
            .hunger_level(at(now), &rates(&found), 2_000)
            .expect("forward");
        assert!(felt(now) <= level, "at {now}");
    }
}

/// T-1: without an ebb, and without a habit, the feeling is the level read at the grid instant.
#[test]
fn no_ebb_and_no_habit_are_the_level_on_the_grid() {
    let habit = one_habit(12 * HOUR, &swells(300, 140));
    let none = arrived(1_500);
    for (needs, found, from) in [
        (habit, swells(0, 140), 12 * HOUR),
        (none, swells(300, 140), 0),
    ] {
        for now in (from..from + 2 * DAY).step_by(7) {
            let grid = from + (now - from) / 900 * 900;
            assert_eq!(
                felt_hunger(&needs, at(now), &found),
                needs.hunger_level(at(grid), &rates(&found), 2_000),
                "at {now}"
            );
        }
    }
}

/// T-1: `hunger_feeling: level` is the level at every second, in both models.
#[test]
fn the_default_feeling_is_the_level_at_every_second() {
    let found = NeedsParameters::default();
    let unitless = Needs::assigned(
        Hunger::Unitless(crate::level::Level::new(
            300,
            at(0),
            crate::level::Mode::Awake,
        )),
        0,
        at(0),
        false,
    );
    let habit = one_habit(0, &swells(300, 140));
    for needs in [unitless, arrived(1_500), habit] {
        for now in 0..DAY {
            assert_eq!(
                felt_hunger(&needs, at(now), &found),
                needs
                    .current(at(now), &rates(&found), 2_000)
                    .map(|(hunger, _)| hunger)
            );
        }
    }
}

/// A default world stores nothing new for anybody, whatever they eat.
#[test]
fn eating_in_a_level_world_stores_no_usual_time() {
    let fed = arrived(500)
        .energized(600, 1, at(HOUR), &NeedsParameters::default())
        .expect("eats");
    assert_eq!(fed.usual_meals(), None);
}

/// A seeded life: a few days of meals near up to four times of day, then a long gap.
fn life(lcg: &mut Lcg, found: &NeedsParameters) -> (Needs, i64) {
    let mut needs = arrived(u32::try_from(lcg.below(2_001)).expect("small"));
    let clocks: Vec<i64> = (0..lcg.below(5)).map(|_| lcg.below(DAY)).collect();
    let mut acts = Vec::new();
    for day in 0..1 + lcg.below(16) {
        for clock in &clocks {
            if lcg.below(5) > 0 {
                acts.push(day * DAY + clock + lcg.below(2 * HOUR));
            }
        }
    }
    acts.sort_unstable();
    for act in &acts {
        let kcal = u32::try_from(150 + lcg.below(700)).expect("small");
        needs = needs.energized(kcal, 1, at(*act), found).expect("forward");
    }
    let last = acts.last().copied().unwrap_or(0);
    (needs, last + lcg.below(DAY))
}

/// Scans every second of `[from, to)`; at each word change, checks that it is the instant the provider named
/// from the last change (or start) and from a random instant in between; returns the changes.
fn exact(
    needs: &Needs,
    from: i64,
    to: i64,
    found: &NeedsParameters,
    lcg: &mut Lcg,
    label: &str,
) -> Vec<i64> {
    let named = |after: i64| {
        next_change(needs, at(after), found, 72 * HOUR, |hunger| {
            band(hunger, THRESHOLDS)
        })
        .map(WorldTime::seconds)
    };
    let mut changes = Vec::new();
    let (mut since, mut last, mut expected) = (from, word(needs, from, found), named(from));
    for now in from + 1..to {
        let here = word(needs, now, found);
        if here == last {
            assert_ne!(expected, Some(now), "{label}: named {now}, nothing changed");
            continue;
        }
        assert_eq!(expected, Some(now), "{label}: changed at {now}");
        let between = since + lcg.below(now - since);
        assert_eq!(named(between), Some(now), "{label}: asked at {between}");
        changes.push(now);
        (since, last, expected) = (now, here, named(now));
    }
    changes
}

/// T-3's bound: no two changes within 900 s of each other.
fn apart(changes: &[i64], label: &str) {
    for pair in changes.windows(2) {
        assert!(pair[1] - pair[0] >= 900, "{label}: {pair:?}");
    }
}

/// T-2 and T-3: over 72 h of 200 seeded states, each with a 50 kcal snack at a random second, every word
/// change is at exactly the instant named, and none follows another within 900 s without eating.
#[test]
fn the_next_change_is_exact_at_every_second() {
    let mut lcg = Lcg(401);
    let (mut seen, mut falls) = (0, 0);
    for state in 0..200 {
        let ebb = u16::try_from(lcg.below(401)).expect("small");
        let learning = [140, 280, 500][usize::try_from(lcg.below(3)).expect("small")];
        let found = swells(ebb, learning);
        let (needs, from) = life(&mut lcg, &found);
        let snack = from + 1 + lcg.below(72 * HOUR - 1);
        let label = format!("state {state}");
        let before = exact(&needs, from, snack, &found, &mut lcg, &label);
        let fed = needs.energized(50, 1, at(snack), &found).expect("forward");
        let after = exact(&fed, snack, from + 72 * HOUR, &found, &mut lcg, &label);
        apart(&before, &label);
        apart(&after, &label);
        seen += before.len() + after.len();
        falls += before
            .iter()
            .filter(|now| word(&needs, **now, &found) < word(&needs, **now - 1, &found))
            .count();
    }
    assert!(seen >= 400, "{seen} changes");
    assert!(falls >= 50, "{falls} falls without eating");
}

/// T-3 where it is tight: habits and ebbs chosen so that the felt level hangs at `famished` (900) or `hungry`
/// (600) while the level still rises and the swell already falls.
#[test]
fn a_feeling_on_a_threshold_does_not_flicker() {
    let mut lcg = Lcg(7);
    for ebb in (10..=400).step_by(10) {
        let found = swells(ebb, 140);
        // `famished` is reached from 21.6 h, `hungry` from 14.4 h after the meal: a second habit there.
        for hours in [15, 21, 22] {
            let first = one_habit(6 * HOUR, &found);
            let habit = first
                .energized(300, 1, at((6 + hours) * HOUR), &swells(ebb, 1_000))
                .expect("forward");
            let from = (6 + hours) * HOUR;
            let label = format!("ebb {ebb}, {hours} h");
            apart(
                &exact(&habit, from, from + 48 * HOUR, &found, &mut lcg, &label),
                &label,
            );
        }
    }
}

/// T-9's arithmetic: with an empty reserve and a full habit, 400 leaves 600, still `hungry`; 401 would leave
/// 599.
#[test]
fn at_the_largest_ebb_an_empty_person_is_hungry() {
    for (ebb, felt, word) in [(400, 600, 2), (401, 599, 1), (300, 700, 2)] {
        let relief = {
            let found = swells(ebb, 1_000);
            let usual = UsualMeals::NONE.eaten(500, at(0), &found);
            // 12 h away, the habit not yet missed.
            usual.relief(at(12 * HOUR), &found)
        };
        assert_eq!(relief, ebb);
        assert_eq!(1_000 - relief, felt);
        assert_eq!(band(1_000 - relief, THRESHOLDS), word);
    }
}
