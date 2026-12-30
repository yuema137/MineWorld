//! When a rested person cannot fall asleep (`ARC-428`; `pr-rested-sleep.md` §5.2), in the Ferry House of `needs_world`.
//!
//! No act is refused yet, because the kernel's `Restrains` is not built. So the people here ask the pack's own rule
//! before they lie down. When the world refuses, [`lies_down`] sends the act and reads the answer; nothing else changes.
//!
//! ```text
//! long_nights_in_bed_settle_at_the_laboratorys_hours     AC-2
//! somebody_who_always_tries_sleeps_no_more_than_needed   AC-5
//! after_a_full_night_nobody_falls_asleep_by_day          AC-5, AC-11
//! somebody_woken_in_the_night_falls_asleep_again         AC-5
//! a_night_worker_is_open_for_sleep_in_the_evening        AC-12
//! by_day_it_can_begin_with_time_alone                    AC-13, the rule's half
//! each_value_of_a_world_opens_its_own_minute             AC-14, second and third column
//! the_waking_level_of_a_world_closes_its_own_afternoon    AC-14, a column the design lacks
//! without_the_block_everybody_falls_asleep               AC-8
//! ```

#[path = "needs_world/mod.rs"]
mod support;

#[path = "needs_world/nights.rs"]
mod nights;

use mineworld_contracts::WorldTime;
use mineworld_needs::falling_asleep::not_sleepy_enough;
use mineworld_sleep::{Asleep, WokeReason};
use nights::{MINUTE, clock, genesis, house, near, night, wakings};
use serde_json::{Value, json};
use support::{HOUR, Kind, Town, accepted};

/// Whether `who` could fall asleep now.
fn could(town: &Town, who: &str) -> bool {
    !not_sleepy_enough(&town.world.read(), town.id(who))
}

/// `who` lies down for up to 14 hours, and falls asleep if they can.
fn lies_down(town: &mut Town, who: &str) {
    if could(town, who) {
        assert!(accepted(&town.sleep(who, 840)), "falls asleep");
    }
}

/// `who` sleeps `minutes` until an alarm at `up`; then they are awake.
fn up_at(town: &mut Town, who: &str, up: WorldTime, minutes: u16) {
    let bed = WorldTime::from_seconds(up.seconds() - i64::from(minutes) * MINUTE);
    let (woke, reason, _) = night(town, who, bed, minutes);
    assert_eq!((woke, reason), (up, WokeReason::Alarm));
}

/// The first minute, from now on, at which `who` could fall asleep.
fn opens(town: &mut Town, who: &str) -> WorldTime {
    let start = town.now().seconds().div_euclid(MINUTE) * MINUTE;
    // The night left the clock a second past the waking, so its own minute is looked at from there.
    if could(town, who) {
        return WorldTime::from_seconds(start);
    }
    for minute in 1..24 * 60 {
        let now = WorldTime::from_seconds(start + minute * MINUTE);
        town.pass_to(now);
        if could(town, who) {
            return now;
        }
    }
    panic!("not within a day");
}

/// 14 days from genesis in which `who` lies down at every minute that `in_bed` names, and gets up when it ends. The
/// hours asleep a day over the last seven.
fn a_fortnight(town: &mut Town, who: &str, in_bed: impl Fn(i64) -> bool) -> f64 {
    let mut slept = 0;
    for minute in 1..=14 * 24 * 60 {
        let now = WorldTime::from_seconds(genesis().seconds() + minute * MINUTE);
        town.pass_to(now);
        let wants = in_bed(now.seconds().rem_euclid(24 * HOUR) / HOUR);
        let asleep = town.world.read().has_component::<Asleep>(town.id(who));
        if asleep && minute > 7 * 24 * 60 {
            slept += 1;
        }
        if asleep && !wants {
            assert!(accepted(&town.wake(who)), "out of bed");
        } else if !asleep && wants {
            lies_down(town, who);
        }
    }
    f64::from(slept) / 60.0 / 7.0
}

/// AC-2: long times in bed. The mean of the last seven days is the laboratory's.
#[test]
fn long_nights_in_bed_settle_at_the_laboratorys_hours() {
    let mut town = house(&json!({}));
    let hours = a_fortnight(&mut town, "tove", |hour| !(8..18).contains(&hour));
    assert!((hours - 8.8).abs() <= 0.2, "18:00 to 08:00: {hours:.2} h");
    let mut town = house(&json!({}));
    let hours = a_fortnight(&mut town, "tove", |hour| {
        !(9..21).contains(&hour) || (13..17).contains(&hour)
    });
    assert!((hours - 8.9).abs() <= 0.2, "night and noon: {hours:.2} h");
}

/// AC-5: somebody who tries at every minute of 14 days sleeps no longer than in the laboratory, at most twice a day, and
/// never over nine hours.
#[test]
fn somebody_who_always_tries_sleeps_no_more_than_needed() {
    let mut town = house(&json!({}));
    let hours = a_fortnight(&mut town, "mara", |_| true);
    assert!((hours - 8.8).abs() <= 0.2, "{hours:.2} h");
    let woke = wakings(&town, "mara");
    assert!(woke.iter().all(|(.., slept)| *slept <= 9 * 60), "{woke:?}");
    for day in 0..14 {
        let from = genesis().seconds() + day * 24 * HOUR;
        let sleeps = woke
            .iter()
            .filter(|(at, ..)| (from..from + 24 * HOUR).contains(&at.seconds()))
            .count();
        assert!(sleeps <= 2, "day {day}: {sleeps} sleeps");
    }
}

/// AC-5, AC-11: rested in the morning, somebody cannot fall asleep again just after waking, at two or at seven, and can
/// in the evening.
#[test]
fn after_a_full_night_nobody_falls_asleep_by_day() {
    let mut town = house(&json!({}));
    town.pass_to(clock(0, 23, 0));
    assert!(accepted(&town.sleep("tove", 840)));
    for (hours, minutes, open) in [
        (7, 4, false),
        (14, 0, false),
        (19, 0, false),
        (20, 30, true),
    ] {
        town.pass_to(clock(1, hours, minutes));
        assert_eq!(could(&town, "tove"), open, "at {hours}:{minutes:02}");
    }
    assert_eq!(wakings(&town, "tove").len(), 1, "she woke by herself");
}

/// AC-5: somebody woken at 03:00, still short of sleep, falls asleep again at once, and at every minute after it.
#[test]
fn somebody_woken_in_the_night_falls_asleep_again() {
    let mut town = house(&json!({}));
    up_at(&mut town, "mara", clock(1, 3, 0), 240);
    for minute in 1..30 {
        assert!(could(&town, "mara"), "{minute} min after waking");
        town.pass_to(clock(1, 3, minute));
    }
}

/// AC-12: awake since 07:00 the day before, in bed at 07:30 for 5.2 hours: not at 18:00, and open at 20:00.
#[test]
fn a_night_worker_is_open_for_sleep_in_the_evening() {
    let mut town = house(&json!({}));
    let (_, _, slept) = night(&mut town, "mara", clock(1, 7, 30), 312);
    assert!((280..=312).contains(&slept), "{slept} min");
    town.pass_to(clock(1, 18, 0));
    assert!(!could(&town, "mara"));
    town.pass_to(clock(1, 20, 0));
    assert!(could(&town, "mara"));
}

/// AC-13: after 5.5 hours of sleep the way into sleep is open at 14:00 and closed at 14:30, with nothing done between.
#[test]
fn by_day_it_can_begin_with_time_alone() {
    let mut town = house(&json!({}));
    up_at(&mut town, "mara", clock(1, 7, 0), 330);
    for (hours, minutes, open) in [(8, 59, false), (9, 1, true), (14, 0, true), (14, 30, false)] {
        town.pass_to(clock(1, hours, minutes));
        assert_eq!(could(&town, "mara"), open, "at {hours}:{minutes:02}");
    }
}

/// AC-14: each value moves its own minute and no other. The minutes were worked out before this code from the published
/// formulas: woken at 03:59 after a bed at 23:00, and up at 07:00 after five hours.
///
/// 04:29 comes out as 04:26. The pack keeps tiredness in whole thousandths, and at that hour the level falls by only
/// 0.004 a minute, so the two roundings of the night are three minutes. The formulas rounded the same way give 04:26.
#[test]
fn each_value_of_a_world_opens_its_own_minute() {
    let ferry = json!({ "wakes_from_milli": 10_900, "just_woken_below_milli": 9_600,
        "just_woken_minutes": 60, "first_sleep_minutes": 30 });
    let rows: [(Value, WorldTime, WorldTime); 6] = [
        (json!({}), clock(1, 3, 59), clock(1, 9, 0)),
        (
            json!({ "wakes_from_milli": 10_900 }),
            clock(1, 3, 59),
            clock(1, 9, 0),
        ),
        (
            json!({ "just_woken_below_milli": 9_600 }),
            clock(1, 4, 29),
            clock(1, 9, 0),
        ),
        (
            json!({ "just_woken_minutes": 60 }),
            clock(1, 3, 59),
            clock(1, 8, 0),
        ),
        (
            json!({ "first_sleep_minutes": 30 }),
            clock(1, 3, 59),
            clock(1, 9, 0),
        ),
        (ferry, clock(1, 4, 29), clock(1, 8, 0)),
    ];
    for (rested, in_the_night, in_the_morning) in rows {
        let mut town = house(&rested);
        up_at(&mut town, "mara", clock(1, 3, 59), 299);
        let open = opens(&mut town, "mara");
        let apart = (open.seconds() - in_the_night.seconds()).abs();
        assert!(apart <= 3 * MINUTE, "{rested}: the night, {open:?}");

        let mut town = house(&rested);
        up_at(&mut town, "mara", clock(1, 7, 0), 300);
        let open = opens(&mut town, "mara");
        assert!(
            near(open, in_the_morning),
            "{rested}: the morning, {open:?}"
        );
    }
}

/// AC-14, beside the design's columns, in which `wakes_from_milli` moves no minute of falling asleep: after five hours of
/// sleep the day closes at 16:05, and at 13:22 in a world whose bodies wake at 10.9. Both from the published formulas.
#[test]
fn the_waking_level_of_a_world_closes_its_own_afternoon() {
    for (rested, closes) in [
        (json!({}), clock(1, 16, 5)),
        (json!({ "wakes_from_milli": 10_900 }), clock(1, 13, 22)),
    ] {
        let mut town = house(&rested);
        up_at(&mut town, "mara", clock(1, 7, 0), 300);
        for (apart, open) in [(-2, true), (2, false)] {
            town.pass_to(WorldTime::from_seconds(closes.seconds() + apart * MINUTE));
            assert_eq!(could(&town, "mara"), open, "{rested}: {apart} min");
        }
    }
}

/// AC-8: a world without the block closes sleep to nobody, rested or not.
#[test]
fn without_the_block_everybody_falls_asleep() {
    let plain = r#"{ "parameters": [ { "tiredness_model": "three-process" } ] }"#;
    let mut town = Town::begun_with(Kind::FerryHouse, plain, genesis());
    for hour in 8..24 {
        town.pass_to(clock(0, hour, 0));
        assert!(could(&town, "tove"), "at {hour}:00");
    }
}
