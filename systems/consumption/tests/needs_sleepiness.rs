//! Felt sleepiness under `tiredness_model: three-process` (`pr-ps1-sleep-pressure.md` D-PS1-2, T-3, T-7),
//! in a world composed from the real packs and begun at 07:00, read through the holder's own
//! Observation as every controller and client reads it.
//!
//! ```text
//! a_seven_o_clock_riser_feels_each_word_at_the_fixtures_minute   T-3: alert → drowsy → sleepy →
//!                       struggling-to-stay-awake → fighting-sleep at FIPS's crossing minutes ± 3
//! asleep_no_sleepiness_and_never_a_tiredness_word                  T-3, M-14, N3
//! each_model_refuses_the_others_parameters_naming_them              T-7
//! ```

#[path = "needs_world/mod.rs"]
mod support;

use mineworld_contracts::WorldTime;
use mineworld_needs::NeedsSystem;
use mineworld_sdk::interactions::{self, Section};
use serde_json::Value;
use support::{HOUR, Kind, Town, accepted};

/// 07:00 on day 0: ann's waking.
const WAKING: i64 = 7 * HOUR;

/// FIPS's first minute after the waking (past the first two hours) at which 10·KSS reaches each threshold,
/// from the committed oracle file (`systems/needs/tests/fixtures/tpm-fips/SOURCE.md`).
fn fixture_crossings() -> Vec<(u16, i64)> {
    include_str!("../../needs/tests/fixtures/tpm-fips/crossings-after-day-8-wake.csv")
        .lines()
        .skip(1)
        .filter_map(|line| {
            let (threshold, minute) = line.split_once(',')?;
            let threshold: i32 = threshold.parse().ok()?;
            (threshold > 0 && threshold < 90).then(|| {
                (
                    u16::try_from(threshold).expect("a tenth"),
                    minute.parse().expect("a minute"),
                )
            })
        })
        .collect()
}

fn record(town: &Town) -> Value {
    town.disclosed("ana", "ana").expect("disclosed to oneself")
}

/// T-3: a 07:00 riser's sleepiness word changes at the fixture's crossing minutes, ± 3 minutes, read
/// minute by minute from her own Observation; the word follows the KSS, not the tiredness level (M-4).
#[test]
fn a_seven_o_clock_riser_feels_each_word_at_the_fixtures_minute() {
    let mut town = Town::begun_at(Kind::ThreeProcess, WorldTime::from_seconds(WAKING));
    let expected = fixture_crossings();
    assert_eq!(expected.len(), 4, "{expected:?}");
    let words = [
        "drowsy",
        "sleepy",
        "struggling-to-stay-awake",
        "fighting-sleep",
    ];
    let last = expected
        .iter()
        .map(|(_, minute)| *minute)
        .max()
        .expect("four")
        + 10;
    let mut seen: Vec<Option<i64>> = vec![None; 4];
    for minute in 121..=last {
        town.pass_to(WorldTime::from_seconds(WAKING + minute * 60));
        let felt = record(&town);
        let kss = felt["sleepiness"]["kss_tenths"]
            .as_u64()
            .expect("awake: a KSS");
        for (index, (threshold, _)) in expected.iter().enumerate() {
            if seen[index].is_none() && kss >= u64::from(*threshold) {
                seen[index] = Some(minute);
                assert_eq!(felt["words"]["sleepiness"], words[index], "minute {minute}");
                assert_eq!(felt["sleepiness"]["word"], words[index], "minute {minute}");
            }
        }
    }
    for (index, (threshold, minute)) in expected.iter().enumerate() {
        let ours = seen[index].expect("crossed");
        assert!(
            (ours - minute).abs() <= 3,
            "KSS {threshold}: ours minute {ours}, FIPS minute {minute}"
        );
    }
    // The alert → drowsy crossing is the evening bedtime cue: about 22:41 (§2.3, "≈ 22:45").
    let drowsy = seen[0].expect("crossed");
    assert!((15 * 60 + 35..=15 * 60 + 50).contains(&drowsy), "{drowsy}");
}

/// `pr-ready-for-bed.md` D1 (AC-RB-4; `ARC-425`): beside the felt KSS the record says how sleepy she is apart from
/// having just woken. After a night she is groggy and yet not ready for bed before the evening; woken after two
/// hours of it she is ready at once.
#[test]
fn the_settled_sleepiness_leaves_out_having_just_woken() {
    let level = mineworld_rule_controller::ready::ReadyForBed::default().from_kss_tenths;
    let read = |town: &Town| {
        let record = record(town);
        let of = |key: &str| {
            u16::try_from(record["sleepiness"][key].as_u64().expect("awake: a KSS"))
                .expect("tenths")
        };
        (of("kss_tenths"), of("settled_kss_tenths"))
    };
    let slept = |minutes: u16| {
        let mut town = Town::begun_at(Kind::ThreeProcess, WorldTime::from_seconds(WAKING));
        town.pass_to(WorldTime::from_seconds(23 * HOUR));
        assert!(read(&town).1 >= level, "ready at 23:00: {:?}", read(&town));
        assert!(accepted(&town.sleep("ana", minutes)));
        let up = 23 * HOUR + i64::from(minutes) * 60;
        town.pass_to(WorldTime::from_seconds(up));
        (town, up)
    };
    let (mut town, up) = slept(480);
    let (felt, settled) = read(&town);
    assert!(
        felt > settled + 10,
        "groggy at 07:00: {felt} against {settled}"
    );
    for quarter in 0..52 {
        town.pass_to(WorldTime::from_seconds(up + quarter * 900));
        let (_, settled) = read(&town);
        assert!(
            settled < level,
            "{} minutes after waking: {settled}",
            quarter * 15
        );
    }
    let (town, _) = slept(120);
    assert!(
        read(&town).1 >= level,
        "01:00 after two hours: {:?}",
        read(&town)
    );
}

/// T-3 (M-14, N3): asleep, the record carries no sleepiness and no sleepiness word; awake or asleep,
/// no `tiredness` word ever, while the numeric tiredness stays disclosed and the model is named.
#[test]
fn asleep_no_sleepiness_and_never_a_tiredness_word() {
    let mut town = Town::begun_at(Kind::ThreeProcess, WorldTime::from_seconds(WAKING));
    town.pass_to(WorldTime::from_seconds(WAKING + 16 * HOUR));
    let awake = record(&town);
    assert_eq!(awake["tiredness_model"], "three-process");
    assert!(awake["sleepiness"]["kss_tenths"].is_u64(), "{awake}");
    assert!(awake["words"].get("tiredness").is_none(), "{awake}");
    assert!(
        awake["rates"].get("tiredness_per_hour").is_none(),
        "{awake}"
    );
    let keys: Vec<&String> = awake["words"].as_object().expect("words").keys().collect();
    assert_eq!(keys, ["hunger", "sleepiness"]);
    assert!(accepted(&town.sleep("ana", 480)));
    town.pass_to(WorldTime::from_seconds(WAKING + 17 * HOUR));
    let asleep = record(&town);
    assert_eq!(asleep["asleep"], true);
    assert!(asleep.get("sleepiness").is_none(), "{asleep}");
    assert!(asleep["words"].get("sleepiness").is_none(), "{asleep}");
    assert!(asleep["words"].get("tiredness").is_none(), "{asleep}");
    // Tiredness (Process S) recovers asleep: lower an hour into the night than at bedtime.
    let bedtime = awake["tiredness"].as_u64().expect("a level");
    assert!(asleep["tiredness"].as_u64().expect("a level") < bedtime);
}

fn refusal(yaml: &str) -> String {
    let section: Section<NeedsSystem> = serde_saphyr::from_str(yaml).expect("decodes");
    // Resolution asks the owner's `validate_authored`, as the loader does.
    let refused = interactions::resolve(&section, &serde_json::from_str("[]").expect("classes"))
        .expect_err(yaml);
    format!("{refused:?}")
}

/// T-7: `overcome_from_kss_tenths` with `linear` is refused by its own code, naming the parameter; each
/// model refuses the other's parameters, even shadowed; and the bounds are checked at decode.
#[test]
fn each_model_refuses_the_others_parameters_naming_them() {
    let overcome = refusal("parameters:\n  - { overcome_from_kss_tenths: 95 }\n");
    assert!(
        overcome.contains("needs-overcome-needs-three-process")
            && overcome.contains("overcome_from_kss_tenths"),
        "{overcome}"
    );
    for field in [
        "circadian_peak_minute: 960",
        "sleepiness_thresholds: [50, 60, 70, 80]",
        "overcome_wake_tiredness: 200",
    ] {
        let refused = refusal(&format!("parameters:\n  - {{ {field} }}\n"));
        assert!(
            refused.contains("needs-tiredness-parameter-conflict"),
            "{field}: {refused}"
        );
    }
    for field in ["tiredness_per_hour: 70", "rest_per_hour: 150"] {
        let refused = refusal(&format!(
            "parameters:\n  - {{ tiredness_model: three-process }}\n  - {{ {field} }}\n"
        ));
        assert!(
            refused.contains("needs-tiredness-parameter-conflict")
                && refused.contains("three-process tiredness model"),
            "{field}: {refused}"
        );
    }
    for (yaml, needle) in [
        (
            "parameters:\n  - { sleepiness_thresholds: [65, 55, 75, 85] }\n",
            "strictly increasing",
        ),
        (
            "parameters:\n  - { overcome_from_kss_tenths: 30 }\n",
            "50 … 150",
        ),
        (
            "parameters:\n  - { circadian_peak_minute: 1440 }\n",
            "0 … 1439",
        ),
        (
            "parameters:\n  - { three_process: { low_asymptote_milli: 13000 } }\n",
            "0 < la < bl < ha",
        ),
    ] {
        let refused = serde_saphyr::from_str::<Section<NeedsSystem>>(yaml).expect_err(yaml);
        assert!(refused.to_string().contains(needle), "{yaml}: {refused}");
    }
}

/// D-PS1-3 (T-4's second half, N3): `felt` mirrors `words` — the same states in the same order with the
/// same words — under `linear` and under `three-process`, each entry with its band, its band count and
/// the server's words in English and zh_Hans.
#[test]
fn felt_mirrors_the_words_in_both_models() {
    for kind in [Kind::FlatAndCafe, Kind::ThreeProcess] {
        let mut town = Town::begun_at(kind, WorldTime::from_seconds(WAKING));
        town.pass_to(WorldTime::from_seconds(WAKING + 15 * HOUR));
        let record = record(&town);
        let words: Vec<(String, String)> = record["words"]
            .as_object()
            .expect("words")
            .iter()
            .map(|(state, word)| (state.clone(), word.as_str().expect("a word").to_owned()))
            .collect();
        let felt: Vec<(String, String)> = record["felt"]
            .as_array()
            .expect("felt")
            .iter()
            .map(|entry| {
                assert!(entry["band"].as_u64() < entry["bands"].as_u64(), "{entry}");
                assert!(entry["texts"]["en"]["word"].is_string(), "{entry}");
                assert!(entry["texts"]["zh_Hans"]["state"].is_string(), "{entry}");
                (
                    entry["state"].as_str().expect("a state").to_owned(),
                    entry["word"].as_str().expect("a word").to_owned(),
                )
            })
            .collect();
        assert_eq!(felt, words, "{kind:?}");
    }
}
