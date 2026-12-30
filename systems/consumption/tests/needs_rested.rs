//! A body that has slept enough wakes by itself (`ARC-428`; `pr-rested-sleep.md` RS-1, RS-3), in the Ferry House of
//! `needs_world`: a world that is not shipped, with names of its own, run by the real packs from 07:00.
//!
//! The expected minutes come from the published formulas in floating point, worked out before this code existed
//! (`.structured-coding/plans/research-use/evidence/rested-sleep/`); the pack's integers may differ by two.
//!
//! ```text
//! an_ordinary_night_ends_by_itself_in_the_morning        AC-1
//! long_nights_in_bed_settle_at_the_laboratorys_hours     AC-2, the refusal of RS-2 played by the test
//! a_day_sleep_after_a_night_awake_is_short               AC-3
//! whichever_comes_first_wakes_and_only_once              AC-4
//! each_value_of_a_world_moves_its_own_minute             AC-14, first and last column
//! without_the_block_only_the_alarm_ends_a_sleep          AC-8
//! a_collapse_ends_when_the_body_has_slept_enough         AC-9
//! a_collapse_slept_out_is_followed_by_no_pause           no refractory after it
//! a_restart_in_mid_sleep_changes_no_minute               AC-9
//! somebody_just_woken_is_not_drowsy                      AC-6
//! short_of_sleep_the_words_are_as_before                 AC-6
//! the_next_change_of_the_word_is_told_to_the_second      ARC-398 with the new word
//! the_block_is_refused_by_name                           §5.4
//! ```

#[path = "needs_world/mod.rs"]
mod support;

use mineworld_contracts::WorldTime;
use mineworld_needs::watch::slept_enough_at;
use mineworld_needs::{Needs, NeedsSystem, interactions as needs_interactions};
use mineworld_needs_facts::{OvercomeBySleep, SleptEnough};
use mineworld_persistence::{Creation, Durability, PersistentWorld, SqliteBackend};
use mineworld_presence::OccasionProvider;
use mineworld_sdk::interactions::{self, Section};
use mineworld_sleep::{Asleep, Sleep, Woke, WokeReason};
use serde_json::{Value, json};
use support::{Assembled, HOUR, Kind, Town, accepted, assemble_with, compose, facts_of};

const MINUTE: i64 = 60;

/// The clock time `hours:minutes` on `day`, counted from the midnight before genesis.
fn clock(day: i64, hours: i64, minutes: i64) -> WorldTime {
    WorldTime::from_seconds((day * 24 + hours) * HOUR + minutes * MINUTE)
}

/// Every world here begins at 07:00 on day 0.
fn genesis() -> WorldTime {
    clock(0, 7, 0)
}

/// `configure/needs.yaml` with this `rested` block.
fn section(rested: &Value) -> String {
    json!({ "parameters": [ { "tiredness_model": "three-process", "rested": rested } ] })
        .to_string()
}

fn house(rested: &Value) -> Town {
    Town::begun_with(Kind::FerryHouse, &section(rested), genesis())
}

/// `who`'s wakings: when, why, and how many minutes they slept.
fn wakings(town: &Town, who: &str) -> Vec<(WorldTime, WokeReason, i64)> {
    let who = town.id(who);
    facts_of::<Woke>(&town.log)
        .into_iter()
        .filter(|(_, woke)| woke.person().entity_id() == who)
        .map(|(at, woke)| {
            let slept = i64::try_from(woke.slept()).expect("a sleep");
            (at, woke.reason(), slept / MINUTE)
        })
        .collect()
}

/// `who` goes to bed at `bed` for up to `minutes` and is left alone until the alarm would have rung; the last waking.
fn night(town: &mut Town, who: &str, bed: WorldTime, minutes: u16) -> (WorldTime, WokeReason, i64) {
    town.pass_to(bed);
    assert!(accepted(&town.sleep(who, minutes)), "to bed at {bed:?}");
    town.pass_to(WorldTime::from_seconds(
        bed.seconds() + i64::from(minutes) * MINUTE + 1,
    ));
    *wakings(town, who).last().expect("they woke")
}

/// Within a minute: both sides are whole minutes, each rounded its own way. The design allows two.
fn near(found: WorldTime, expected: WorldTime) -> bool {
    (found.seconds() - expected.seconds()).abs() <= MINUTE
}

/// AC-1: up since 07:00 and rested, no early alarm: the later the bed, the later the morning, and the shorter the night.
#[test]
fn an_ordinary_night_ends_by_itself_in_the_morning() {
    for (bed, wakes) in [
        (clock(0, 22, 0), clock(1, 6, 5)),
        (clock(0, 23, 0), clock(1, 6, 27)),
        (clock(1, 0, 0), clock(1, 6, 53)),
    ] {
        let mut town = house(&json!({}));
        let (woke, reason, _) = night(&mut town, "tove", bed, 840);
        assert_eq!(reason, WokeReason::Rested);
        assert!(near(woke, wakes), "bed {bed:?}: {woke:?}, not {wakes:?}");
        assert_eq!(wakings(&town, "tove").len(), 1, "one waking");
        assert!(!town.world.read().has_component::<Asleep>(town.id("tove")));
    }
}

/// AC-2: 14 days of long times in bed. Falling asleep while rested is not refused by the world yet (RS-2), so the
/// person here does not try then, by the design's two levels. The mean of the last seven days is the laboratory's.
#[test]
fn long_nights_in_bed_settle_at_the_laboratorys_hours() {
    let in_bed = |spans: &[(i64, i64)], hour: i64| {
        spans.iter().any(|(from, to)| {
            if from < to {
                (*from..*to).contains(&hour)
            } else {
                hour >= *from || hour < *to
            }
        })
    };
    for (spans, expected) in [(&[(18, 8)][..], 8.8), (&[(21, 9), (13, 17)][..], 8.9)] {
        let mut town = house(&json!({}));
        let tove = town.id("tove");
        let mut slept = 0;
        for minute in 1..=14 * 24 * 60 {
            let now = WorldTime::from_seconds(genesis().seconds() + minute * MINUTE);
            town.pass_to(now);
            let wants = in_bed(spans, now.seconds().rem_euclid(24 * HOUR) / HOUR);
            let asleep = town.world.read().has_component::<Asleep>(tove);
            if asleep && minute > 7 * 24 * 60 {
                slept += 1;
            }
            if asleep && !wants {
                assert!(accepted(&town.wake("tove")), "out of bed");
            }
            if asleep || !wants {
                continue;
            }
            let level = {
                let read = town.world.read();
                let found = needs_interactions::parameters(&read, tove);
                let needs = read.component::<Needs>(tove).expect("needs");
                needs
                    .alertness_without_inertia_micro(now, &found)
                    .expect("three-process")
            };
            let just_woken = wakings(&town, "tove")
                .last()
                .is_some_and(|(woke, ..)| now.seconds() - woke.seconds() < 120 * MINUTE);
            let limit = if just_woken { 10_000_000 } else { 11_380_000 };
            if level < limit {
                assert!(accepted(&town.sleep("tove", 840)), "falls asleep");
            }
        }
        let hours = f64::from(slept) / 60.0 / 7.0;
        assert!((hours - expected).abs() <= 0.2, "{spans:?}: {hours:.2} h");
    }
}

/// AC-3: awake for a day and a night, in bed at 07:00: five hours, as the time of day is in the sum.
#[test]
fn a_day_sleep_after_a_night_awake_is_short() {
    let mut town = house(&json!({}));
    let (_, reason, slept) = night(&mut town, "mara", clock(1, 7, 0), 840);
    assert_eq!(reason, WokeReason::Rested);
    assert!((slept - 300).abs() <= 1, "{slept} min");
}

/// AC-4: an alarm before the body has slept enough wakes as before; and an alarm at the very second gives one waking.
#[test]
fn whichever_comes_first_wakes_and_only_once() {
    let bed = clock(0, 23, 0);
    let mut early = house(&json!({}));
    let (woke, reason, _) = night(&mut early, "mara", bed, 300);
    assert_eq!((woke, reason), (clock(1, 4, 0), WokeReason::Alarm));

    let mut alone = house(&json!({}));
    let (rested, _, slept) = night(&mut alone, "mara", bed, 840);
    let mut together = house(&json!({}));
    let minutes = u16::try_from(slept).expect("a night");
    let (woke, ..) = night(&mut together, "mara", bed, minutes);
    assert_eq!(woke, rested, "the same second");
    together.pass_to(clock(1, 12, 0));
    assert_eq!(wakings(&together, "mara").len(), 1);
}

/// AC-14: each value a world may state moves its own minute and no other, and the four together all of theirs. The
/// night begins at 23:00; the nap at 14:00, after a night of 4.5 hours that an alarm ended at 07:00.
#[test]
fn each_value_of_a_world_moves_its_own_minute() {
    for (rested, night_ends, nap_minutes) in [
        (json!({}), clock(1, 6, 31), 60),
        (json!({ "wakes_from_milli": 10_900 }), clock(1, 5, 47), 60),
        (
            json!({ "just_woken_below_milli": 9_600 }),
            clock(1, 6, 31),
            60,
        ),
        (json!({ "just_woken_minutes": 60 }), clock(1, 6, 31), 60),
        (json!({ "first_sleep_minutes": 30 }), clock(1, 6, 31), 36),
        (
            json!({ "wakes_from_milli": 10_900, "just_woken_below_milli": 9_600,
                "just_woken_minutes": 60, "first_sleep_minutes": 30 }),
            clock(1, 5, 47),
            30,
        ),
    ] {
        let mut town = house(&rested);
        let (woke, reason, _) = night(&mut town, "mara", clock(0, 23, 0), 840);
        assert_eq!(reason, WokeReason::Rested, "{rested}");
        assert!(near(woke, night_ends), "{rested}: the night, {woke:?}");

        let mut town = house(&rested);
        let (woke, reason, _) = night(&mut town, "mara", clock(1, 2, 30), 270);
        assert_eq!(
            (woke, reason),
            (clock(1, 7, 0), WokeReason::Alarm),
            "{rested}"
        );
        let (_, reason, slept) = night(&mut town, "mara", clock(1, 14, 0), 240);
        assert_eq!(reason, WokeReason::Rested, "{rested}");
        assert!(
            (slept - nap_minutes).abs() <= 1,
            "{rested}: the nap, {slept} min"
        );
    }
}

/// AC-8: without the block a rested sleeper sleeps to the alarm, nobody is watched, and the world's section says
/// nothing new: its bytes are those of a build that does not know the block.
#[test]
fn without_the_block_only_the_alarm_ends_a_sleep() {
    let plain = r#"{ "parameters": [ { "tiredness_model": "three-process" } ] }"#;
    let mut town = Town::begun_with(Kind::FerryHouse, plain, genesis());
    assert_eq!(town.world.read().processes().count(), 0, "no watch");
    let (woke, reason, slept) = night(&mut town, "tove", clock(0, 23, 0), 840);
    assert_eq!(
        (woke, reason, slept),
        (clock(1, 13, 0), WokeReason::Alarm, 840)
    );
    assert!(facts_of::<SleptEnough>(&town.log).is_empty());
    let section: Section<NeedsSystem> = serde_json::from_str(plain).expect("decodes");
    let resolved = interactions::resolve(&section, &serde_json::from_str("[]").expect("classes"))
        .expect("resolves");
    let written = String::from_utf8(<NeedsSystem as interactions::InteractionSection>::encode(
        &resolved,
    ))
    .expect("JSON");
    assert!(!written.contains("rested"), "{written}");
}

/// AC-9: somebody who cannot keep awake any longer sleeps where they are until the body has slept enough, before the
/// alarm that a collapse sets, and is not overcome again for it.
#[test]
fn a_collapse_ends_when_the_body_has_slept_enough() {
    let section = r#"{ "parameters": [ { "tiredness_model": "three-process",
        "overcome_from_kss_tenths": 95, "rested": {} } ] }"#;
    let mut town = Town::begun_with(Kind::FerryHouse, section, genesis());
    let mara = town.id("mara");
    while !town.world.read().has_component::<Asleep>(mara) {
        let next = WorldTime::from_seconds(town.now().seconds() + MINUTE);
        assert!(next < clock(3, 0, 0), "she falls asleep within two nights");
        town.pass_to(next);
    }
    let (predicted, alarm) = {
        let read = town.world.read();
        let found = needs_interactions::parameters(&read, mara);
        let needs = read.component::<Needs>(mara).expect("needs");
        let rested = found.rested.0.expect("stated");
        let alarm = read.component::<Asleep>(mara).expect("asleep").alarm();
        (slept_enough_at(needs, town.now(), &rested, &found), alarm)
    };
    assert!(predicted < alarm, "{predicted:?} before {alarm:?}");
    town.pass_to(WorldTime::from_seconds(predicted.seconds() - 1));
    assert!(wakings(&town, "mara").is_empty());
    town.pass_to(WorldTime::from_seconds(predicted.seconds() + 8 * HOUR));
    let woke = wakings(&town, "mara");
    assert_eq!(woke.len(), 1, "{woke:?}");
    assert_eq!((woke[0].0, woke[0].1), (predicted, WokeReason::Rested));
    let collapses = facts_of::<OvercomeBySleep>(&town.log)
        .into_iter()
        .filter(|(_, fact)| fact.person().entity_id() == mara)
        .count();
    assert_eq!(collapses, 1);
}

/// A collapse the body slept out leaves no pause behind: with the longest pause a world may state after somebody was
/// woken too early, the next collapse comes at the same second as with the default one.
#[test]
fn a_collapse_slept_out_is_followed_by_no_pause() {
    let collapses = |pause: &str| {
        let section = format!(
            r#"{{ "parameters": [ {{ "tiredness_model": "three-process", "overcome_from_kss_tenths": 65, "overcome_wake_tiredness": 0,
                "rested": {{}}{pause} }} ] }}"#
        );
        let mut town = Town::begun_with(Kind::FerryHouse, &section, genesis());
        town.pass_to(clock(3, 0, 0));
        let mara = town.id("mara");
        let woke = wakings(&town, "mara");
        assert!(
            woke.iter()
                .all(|(_, reason, _)| *reason == WokeReason::Rested),
            "{woke:?}"
        );
        facts_of::<OvercomeBySleep>(&town.log)
            .into_iter()
            .filter(|(_, fact)| fact.person().entity_id() == mara)
            .map(|(at, _)| at)
            .collect::<Vec<_>>()
    };
    let usual = collapses("");
    assert!(usual.len() > 1, "{usual:?}");
    assert_eq!(collapses(r#", "overcome_refractory_minutes": 1440"#), usual);
}

/// AC-9: a world stopped at 02:00 and opened again wakes the sleeper at the same second as one that ran on.
#[test]
fn a_restart_in_mid_sleep_changes_no_minute() {
    let woken = |restart: bool| {
        let scratch = if restart {
            mineworld_test_support::scratch!(empty "rested-stopped")
        } else {
            mineworld_test_support::scratch!(empty "rested-straight")
        };
        let Assembled {
            world, keys, facts, ..
        } = assemble_with(Kind::FerryHouse, true, Some(&section(&json!({}))));
        let backend = SqliteBackend::create(&scratch, Durability::ProcessCrash).expect("creates");
        let (mut saved, _) = PersistentWorld::create(
            Box::new(backend),
            world,
            Creation {
                instance: 0x5eed_0000_0000_0000_0000_0000_0428_0001,
                pack: "ferry-house".to_owned(),
                at: genesis(),
                facts,
            },
        )
        .expect("a save is created");
        let _ = saved.advance_to(clock(0, 23, 0)).expect("advances");
        support::request(&mut saved, keys["mara"], &Sleep::new(840), 1);
        let _ = saved.advance_to(clock(1, 2, 0)).expect("advances");
        if restart {
            drop(saved);
            let backend = SqliteBackend::open(&scratch, Durability::ProcessCrash).expect("opens");
            (saved, _) =
                PersistentWorld::resume(Box::new(backend), compose(true).0).expect("resumes");
        }
        let advanced = saved.advance_to(clock(1, 14, 0)).expect("advances");
        facts_of::<Woke>(advanced.events())
            .into_iter()
            .map(|(at, woke)| (at, woke.reason(), woke.slept()))
            .collect::<Vec<_>>()
    };
    let straight = woken(false);
    assert_eq!(straight.len(), 1);
    assert_eq!(straight[0].1, WokeReason::Rested);
    assert_eq!(woken(true), straight);
}

/// `who`'s sleepiness: the word, its band, and the number.
fn sleepiness(town: &Town, who: &str) -> (String, u64, u64) {
    let record = town.disclosed(who, who).expect("disclosed to oneself");
    let felt = record["felt"]
        .as_array()
        .expect("a list")
        .iter()
        .find(|entry| entry["state"] == "sleepiness")
        .expect("awake: felt")
        .clone();
    assert_eq!(felt["word"], record["words"]["sleepiness"], "{record}");
    assert_eq!(felt["word"], record["sleepiness"]["word"], "{record}");
    (
        felt["word"].as_str().expect("a word").to_owned(),
        felt["band"].as_u64().expect("a band"),
        record["sleepiness"]["kss_tenths"]
            .as_u64()
            .expect("a number"),
    )
}

/// AC-6: after a full night the first word is `just-woken`, as mild as `alert`, then `alert`; never `drowsy`. The
/// number is the one a world without the block shows for the same night.
#[test]
fn somebody_just_woken_is_not_drowsy() {
    let mut town = house(&json!({}));
    let (woke, _, slept) = night(&mut town, "tove", clock(0, 23, 0), 840);
    let mut again = house(&json!({}));
    let mut plain = Town::begun_with(
        Kind::FerryHouse,
        r#"{ "parameters": [ { "tiredness_model": "three-process" } ] }"#,
        genesis(),
    );
    for town in [&mut again, &mut plain] {
        town.pass_to(clock(0, 23, 0));
        assert!(accepted(
            &town.sleep("tove", u16::try_from(slept).expect("a night"))
        ));
    }
    let mut words = Vec::new();
    let mut before = Vec::new();
    for minute in 0..=120 {
        let now = WorldTime::from_seconds(woke.seconds() + minute * MINUTE);
        again.pass_to(now);
        plain.pass_to(now);
        let (word, band, number) = sleepiness(&again, "tove");
        let (old_word, _, old_number) = sleepiness(&plain, "tove");
        assert_eq!(number, old_number, "minute {minute}");
        assert_eq!(band, 0, "minute {minute}: {word}");
        words.push(word);
        before.push(old_word);
    }
    words.dedup();
    assert_eq!(words, ["just-woken", "alert"]);
    assert!(before.contains(&"drowsy".to_owned()), "what it repairs");
}

/// AC-6: woken an hour into the night, somebody is short of sleep with or without the waking: every word is as it
/// was.
#[test]
fn short_of_sleep_the_words_are_as_before() {
    let mut towns = [
        house(&json!({})),
        Town::begun_with(
            Kind::FerryHouse,
            r#"{ "parameters": [ { "tiredness_model": "three-process" } ] }"#,
            genesis(),
        ),
    ];
    for town in &mut towns {
        town.pass_to(clock(0, 23, 0));
        assert!(accepted(&town.sleep("mara", 60)));
    }
    for minute in 0..=120 {
        let [now, before] = &mut towns;
        let at = clock(1, 0, minute);
        now.pass_to(at);
        before.pass_to(at);
        let (word, band, number) = sleepiness(now, "mara");
        assert_eq!(
            (word, band, number),
            sleepiness(before, "mara"),
            "minute {minute}"
        );
        assert!(band > 0, "minute {minute}");
    }
}

/// `ARC-398`: from one change of the word to the next, the answered instant is the first at which it differs, for
/// the hours after a full night, the new word included.
#[test]
fn the_next_change_of_the_word_is_told_to_the_second() {
    let mut town = house(&json!({}));
    let (woke, ..) = night(&mut town, "tove", clock(0, 23, 0), 840);
    let mut again = house(&json!({}));
    again.pass_to(clock(0, 23, 0));
    assert!(accepted(&again.sleep("tove", 840)));
    again.pass_to(woke);
    let tove = again.id("tove");
    let felt = |town: &Town| {
        let record = town
            .disclosed("tove", "tove")
            .expect("disclosed to oneself");
        record["felt"].clone()
    };
    let told = |town: &Town| {
        NeedsSystem
            .next_occasion(&town.world.read(), tove, town.now())
            .expect("needs")
    };
    let mut next = told(&again);
    let mut changes = 0;
    let mut last = felt(&again);
    for second in 1..=3 * HOUR {
        let now = WorldTime::from_seconds(woke.seconds() + second);
        again.pass_to(now);
        let here = felt(&again);
        if now < next {
            assert_eq!(here, last, "nothing changes before {next:?}: {now:?}");
        } else {
            assert_ne!(here, last, "a change was told for {now:?}");
            changes += 1;
            last = here;
            next = told(&again);
        }
    }
    assert!(changes > 0, "the word changed once at least");
}

/// §5.4: what the block refuses, and that it is refused by name.
#[test]
fn the_block_is_refused_by_name() {
    for (block, says) in [
        (
            "{ wakes_from_milli: 4999 }",
            "wakes_from_milli in 5000 … 100000",
        ),
        (
            "{ just_woken_below_milli: 11381 }",
            "just_woken_below_milli in 0 … wakes_from_milli",
        ),
        ("{ just_woken_minutes: 1441 }", "just_woken_minutes"),
        (
            "{ first_sleep_minutes: 1441 }",
            "first_sleep_minutes in 0 … 1440",
        ),
        ("{ wakes_at: 7 }", "wakes_at"),
    ] {
        let yaml =
            format!("parameters:\n  - {{ tiredness_model: three-process, rested: {block} }}\n");
        let refused = serde_saphyr::from_str::<Section<NeedsSystem>>(&yaml).expect_err(block);
        assert!(refused.to_string().contains(says), "{block}: {refused}");
    }
    let linear: Section<NeedsSystem> =
        serde_saphyr::from_str("parameters:\n  - { rested: {} }\n").expect("decodes");
    let refused = interactions::resolve(&linear, &serde_json::from_str("[]").expect("classes"))
        .expect_err("a linear world has no such level");
    let refused = format!("{refused:?}");
    assert!(
        refused.contains("needs-tiredness-parameter-conflict") && refused.contains("rested"),
        "{refused}"
    );
}

/// The waking level is held against the level this world's bodies recover towards, not against the published one.
#[test]
fn a_level_nobody_here_would_reach_is_refused_at_load() {
    let lower = "three_process: { break_level_milli: 7000, high_asymptote_milli: 8000 }, ";
    let higher = "three_process: { high_asymptote_milli: 16000 }, ";
    for (model, block, most) in [
        ("", "{ wakes_from_milli: 14300 }", None),
        ("", "{ wakes_from_milli: 14301 }", Some("14300")),
        (lower, "{}", Some("8000")),
        (
            lower,
            "{ wakes_from_milli: 8000, just_woken_below_milli: 7000 }",
            None,
        ),
        (higher, "{ wakes_from_milli: 15000 }", None),
        (higher, "{ wakes_from_milli: 16001 }", Some("16000")),
    ] {
        let yaml = format!(
            "parameters:\n  - {{ tiredness_model: three-process, {model}rested: {block} }}\n"
        );
        let section: Section<NeedsSystem> = serde_saphyr::from_str(&yaml).expect("decodes");
        let found = interactions::resolve(&section, &serde_json::from_str("[]").expect("classes"));
        let Some(most) = most else {
            assert!(found.is_ok(), "{yaml}: {:?}", found.err());
            continue;
        };
        let refused = format!("{:?}", found.expect_err(&yaml));
        for says in [
            "needs-rested-out-of-reach",
            &format!("at most {most}"),
            "high_asymptote_milli",
        ] {
            assert!(refused.contains(says), "{yaml}: {refused}");
        }
    }
}
