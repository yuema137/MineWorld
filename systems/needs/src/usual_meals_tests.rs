//! T-4 (`pr-fn-felt-needs.md` §8): how usual meal times are made, moved, kept and lost. Every expected number
//! is worked by hand from the rule, never read from the module.

use super::*;

const HOUR: i64 = 3_600;
const MINUTE: i64 = 60;

fn at(day: i64, hour: i64, minute: i64) -> WorldTime {
    WorldTime::from_seconds(day * DAY + hour * HOUR + minute * MINUTE)
}

/// The usual times in force at `now`, as (second of the day, strength), earliest first.
fn times(usual: &UsualMeals, now: WorldTime, found: &NeedsParameters) -> Vec<(i64, u16)> {
    let mut all: Vec<(i64, u16)> = usual
        .standing(now, found)
        .iter()
        .flatten()
        .map(|time| (i64::from(time.second_of_day()), time.strength()))
        .collect();
    all.sort_unstable();
    all
}

fn clock(hour: i64, minute: i64) -> i64 {
    hour * HOUR + minute * MINUTE
}

/// Three meals a day at 07:30, 12:30 and 18:30 for `days`.
fn regular(days: i64, found: &NeedsParameters) -> UsualMeals {
    let mut usual = UsualMeals::NONE;
    for day in 0..days {
        for (hour, minute) in [(7, 30), (12, 30), (18, 30)] {
            usual = usual.eaten(667, at(day, hour, minute), found);
        }
    }
    usual
}

/// 14 meals at one time: 140, 260, 363 … 877, each step 14 % of the way to 1 000, floored. A second meal
/// late the same day touches no other time.
#[test]
fn a_time_grows_strong_over_two_weeks() {
    let found = NeedsParameters::default();
    let usual = regular(1, &found);
    let lunch = clock(12, 30);
    let all = |strength| {
        vec![
            (clock(7, 30), strength),
            (lunch, strength),
            (clock(18, 30), strength),
        ]
    };
    assert_eq!(times(&usual, at(0, 18, 30), &found), all(140));
    assert_eq!(times(&regular(3, &found), at(2, 18, 30), &found), all(363));
    assert_eq!(
        times(&regular(14, &found), at(13, 18, 30), &found),
        all(877)
    );
}

/// A lunch an hour late moves lunch by 14 % of the hour (504 s) and strengthens it alone; a meal at 15:30, 90
/// min or more from everything, is a new time.
#[test]
fn a_shifted_lunch_moves_the_nearest_time_only_and_a_far_meal_makes_its_own() {
    let found = NeedsParameters::default();
    let usual = regular(3, &found).eaten(667, at(3, 7, 30), &found);
    let late = usual.eaten(667, at(3, 13, 30), &found);
    let now = at(3, 13, 30);
    assert_eq!(
        times(&late, now, &found),
        vec![
            (clock(7, 30), 452),
            (clock(12, 30) + 504, 452),
            (clock(18, 30), 363)
        ]
    );
    let early = usual.eaten(667, at(3, 11, 30), &found);
    assert_eq!(
        times(&early, at(3, 11, 30), &found)[1],
        (clock(12, 30) - 504, 452)
    );
    // 12:38:24 to 15:30 is more than 90 min, and so is 15:30 to 18:30.
    let far = late.eaten(667, at(3, 15, 30), &found);
    assert_eq!(times(&far, at(3, 15, 30), &found).len(), 4);
    assert!(times(&far, at(3, 15, 30), &found).contains(&(clock(15, 30), 140)));
}

/// 90 minutes away is near, one second more is not; and a meal at the last near second is no miss.
#[test]
fn the_match_window_is_inclusive() {
    let found = NeedsParameters::default();
    let usual = UsualMeals::NONE.eaten(500, at(0, 12, 0), &found);
    let edge = at(1, 13, 30);
    let past = WorldTime::from_seconds(edge.seconds() + 1);
    assert_eq!(times(&usual, edge, &found), vec![(clock(12, 0), 140)]);
    // 90 min × 14 % = 756 s; 140 + ⌊860 × 0.14⌋ = 260.
    assert_eq!(
        times(&usual.eaten(500, edge, &found), edge, &found),
        vec![(clock(12, 0) + 756, 260)]
    );
    // One second later the day's lunch is missed (140 − ⌊19.6⌋ = 121) and the meal is its own.
    assert_eq!(
        times(&usual.eaten(500, past, &found), past, &found),
        vec![(clock(12, 0), 121), (clock(13, 30) + 1, 140)]
    );
}

/// Each missed day takes 14 %: 877 → 755 → 650 → 559 → 481 after four days, and below 50 after the 20th
/// miss the time is gone. Reading changes nothing stored.
#[test]
fn an_unused_time_fades_and_disappears() {
    let found = NeedsParameters::default();
    let usual = regular(14, &found);
    let stored = usual;
    let lunch = |day| {
        times(&usual, at(day, 14, 1), &found)
            .into_iter()
            .find(|(second, _)| *second == clock(12, 30))
            .map(|(_, strength)| strength)
    };
    // Day 13 is the last lunch; its window on day 14 closes at 14:00.
    assert_eq!(lunch(13), Some(877));
    assert_eq!(
        (14..18).map(lunch).collect::<Vec<_>>(),
        vec![Some(755), Some(650), Some(559), Some(481)]
    );
    assert_eq!(lunch(32), Some(54), "19 misses");
    assert_eq!(lunch(33), None, "20 misses");
    assert_eq!(usual, stored);
    // Written at the next meal, not before: supper alone, day 18, keeps the four misses of lunch.
    let supper = usual.eaten(667, at(18, 18, 30), &found);
    assert_eq!(times(&supper, at(18, 18, 30), &found)[1].1, 414);
}

/// The circle, not the line: a habit at 23:50 and a meal at 00:20 are 30 min apart, and 14 % of that later is
/// 23:54:12; a meal at 23:20 draws a 00:10 habit back over midnight.
#[test]
fn midnight_is_not_a_wall() {
    let found = NeedsParameters::default();
    let late = UsualMeals::NONE.eaten(500, at(0, 23, 50), &found);
    let over = late.eaten(500, at(2, 0, 20), &found);
    assert_eq!(
        times(&over, at(2, 0, 20), &found),
        vec![(clock(23, 50) + 252, 260)]
    );
    let early = UsualMeals::NONE.eaten(500, at(1, 0, 10), &found);
    let back = early.eaten(500, at(1, 23, 20), &found);
    // −50 min × 14 % = −420 s from 00:10: 00:03.
    assert_eq!(
        times(&back, at(1, 23, 20), &found),
        vec![(clock(0, 3), 260)]
    );
}

/// A snack makes no habit and is no meal at a habit's time either.
#[test]
fn a_snack_does_nothing() {
    let found = NeedsParameters::default();
    let snack = UsualMeals::NONE.eaten(199, at(0, 16, 0), &found);
    assert_eq!(times(&snack, at(0, 16, 0), &found), vec![]);
    let usual = regular(1, &found).eaten(50, at(1, 7, 30), &found);
    assert_eq!(times(&usual, at(1, 9, 1), &found)[0].1, 121, "a miss");
}

/// Acts within an hour of the first are one meal, at the first act, learned once: two halves of 150 kcal
/// make one time at 12:00; a third course adds nothing. An act 61 min later is another meal.
#[test]
fn acts_within_the_hour_are_one_meal_at_its_first_act() {
    let found = NeedsParameters::default();
    let first = UsualMeals::NONE.eaten(150, at(0, 12, 0), &found);
    assert_eq!(times(&first, at(0, 12, 0), &found), vec![]);
    let both = first.eaten(150, at(0, 12, 40), &found);
    assert_eq!(
        times(&both, at(0, 12, 40), &found),
        vec![(clock(12, 0), 140)]
    );
    let more = both.eaten(500, at(0, 13, 0), &found);
    assert_eq!(
        times(&more, at(0, 13, 0), &found),
        vec![(clock(12, 0), 140)]
    );
    let another = both.eaten(500, at(0, 13, 1), &found);
    // 61 min × 14 % = 512.4 s, near the noon habit.
    assert_eq!(
        times(&another, at(0, 13, 1), &found),
        vec![(clock(12, 0) + 512, 260)]
    );
}

/// Nine far-apart times do not fit: the weakest, here the oldest of eight single meals, gives way.
#[test]
fn the_weakest_of_eight_gives_way() {
    let found = NeedsParameters::default();
    let mut usual = UsualMeals::NONE;
    for hour in [0, 2, 4, 6, 8, 10, 12, 14] {
        usual = usual.eaten(500, at(0, hour, 0), &found);
    }
    assert_eq!(times(&usual, at(0, 14, 0), &found).len(), 8);
    let ninth = usual.eaten(500, at(0, 16, 0), &found);
    let left = times(&ninth, at(0, 16, 0), &found);
    assert_eq!(left.len(), 8);
    assert!(left.contains(&(clock(16, 0), 140)) && !left.contains(&(0, 140)));
}

/// A learning speed below the fading floor makes no habit.
#[test]
fn no_learning_makes_no_habit() {
    let found = NeedsParameters {
        meal_learning_permille: 0,
        ..NeedsParameters::default()
    };
    assert_eq!(
        times(&regular(5, &found), at(4, 18, 30), &found),
        Vec::new()
    );
}
