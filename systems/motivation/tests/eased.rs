//! `felt_margin` (`ARC-419`; `pr-company-word.md` AC-CW-1 … AC-CW-6, T-GEN): a feeling begins at its
//! threshold and eases a margin below it.
//!
//! ```text
//! table     every threshold of both feelings, in two worlds with other thresholds, rates and margins: the word
//!           lasts until the first second under `threshold - margin`, and that second is the published change
//! rising    a feeling that has eased begins again at its threshold, not at the margin below it
//! resume    stopped between the two marks, on the way down and on the way up: the same words
//! refold    a provision that changes the rates between the two marks changes no word, nor does a stop there
//! load      a margin as wide as the way down to the next mark, and a margin for one person, are refused
//! ```

mod support;

use mineworld_contracts::ActionResult;
use mineworld_governance::{BallotId, Choice, Vote};
use support::{Cafe, HOUR, Scratch, Setup, section_refusal, t};

/// One world: its section but for `start`, and each threshold with its feeling.
struct Marks {
    section: &'static str,
    margin: u64,
    all: [(&'static str, u64); 4],
}

const WORLDS: [Marks; 2] = [
    Marks {
        section: r#""felt_margin": 25"#,
        margin: 25,
        all: [
            ("company", 300),
            ("company", 600),
            ("solitude", 300),
            ("solitude", 600),
        ],
    },
    Marks {
        section: r#""felt_margin": 40, "company_thresholds": [150, 420], "solitude_thresholds": [220, 700],
            "alone_half_life_minutes": 45, "contact_half_life_minutes": 30"#,
        margin: 40,
        all: [
            ("company", 150),
            ("company", 420),
            ("solitude", 220),
            ("solitude", 700),
        ],
    },
];

fn setup(parameters: &str, start: i64) -> Setup {
    Setup {
        section: Some(format!(
            r#"{{ "parameters": [ {{ "motives": ["social"], "start": {start}, {parameters} }} ] }}"#
        )),
        traits: Vec::new(),
        governance: None,
        needs: None,
    }
}

/// Ed's feeling `id`: (intensity, word).
fn feeling(cafe: &Cafe, id: &str) -> (u64, String) {
    (cafe.intensity("ed", id), cafe.word("ed", id))
}

/// Advances second by second to `until`, Ed and Ivy keeping their talk alive when `talking`, and gives the
/// first second whose word for `id` is another, with the intensities before and at it.
fn first_change(
    cafe: &mut Cafe,
    id: &str,
    talking: bool,
    from: i64,
    until: i64,
) -> (i64, u64, u64) {
    let (mut before, first) = feeling(cafe, id);
    for now in from + 1..=until {
        if talking && (now - from) % 240 == 0 {
            cafe.talk("ivy", "ed", t(now));
        }
        cafe.advance(t(now));
        let (intensity, word) = feeling(cafe, id);
        if word != first {
            return (now, before, intensity);
        }
        before = intensity;
    }
    panic!("{id} is {first} from {from} to {until}");
}

#[test]
fn a_word_lasts_until_the_margin_below_the_threshold_where_it_began() {
    for (number, world) in WORLDS.iter().enumerate() {
        for (id, mark) in world.all {
            let scratch = Scratch::new(format!("motivation-eased-{number}-{id}-{mark}"));
            let start = i64::try_from(mark).expect("small") * if id == "company" { 1 } else { -1 };
            let mut cafe = Cafe::begin_configured(&scratch, setup(world.section, start));
            // Talk brings company down; being alone brings solitude down.
            let talking = id == "company";
            if talking {
                cafe.talk("ed", "ivy", t(0));
            }
            let first = cafe.word("ed", id);
            assert_ne!(first, "content", "{id} begins at {mark}");
            let predicted = cafe.next_change("ed").expect("it eases");
            let (at, before, now) = first_change(&mut cafe, id, talking, 0, 2 * HOUR);
            let eases_under = mark - world.margin;
            assert!(
                before >= eases_under && now < eases_under,
                "{id} from {mark}: {before} then {now} at {at} s"
            );
            assert_eq!(predicted, t(at), "{id} from {mark}: the published instant");
        }
    }
}

/// Talk until the want has eased, then silence: company rises past the easing mark and the word waits for
/// its threshold.
#[test]
fn a_feeling_that_has_eased_begins_again_at_its_threshold() {
    let scratch = Scratch::new("motivation-eased-rising");
    let mut cafe = Cafe::begin_configured(&scratch, setup(WORLDS[1].section, 150));
    cafe.talk("ed", "ivy", t(0));
    let (eased, _, _) = first_change(&mut cafe, "company", true, 0, HOUR);
    assert_eq!(cafe.word("ed", "company"), "content");
    let (_, before, now) = first_change(&mut cafe, "company", false, eased, eased + 2 * HOUR);
    assert!(before < 150 && now >= 150, "{before} then {now}");
}

/// Ed's words, second by second, over `[0, until)`: a talk of 12 minutes, then silence; killed and resumed
/// at each of `kills`.
fn words(name: &str, kills: &[i64], until: i64) -> Vec<(i64, u64, String, Option<i64>)> {
    let scratch = Scratch::new(format!("motivation-eased-resume-{name}"));
    let mut cafe = Cafe::begin_configured(&scratch, setup(WORLDS[1].section, 150));
    let mut all = Vec::new();
    for now in 0..until {
        cafe.advance(t(now));
        if now <= 720 && now % 240 == 0 {
            cafe.talk("ed", "ivy", t(now));
        }
        if kills.contains(&now) {
            cafe = cafe.restarted(&scratch);
            cafe.advance(t(now));
        }
        let (intensity, word) = feeling(&cafe, "company");
        let next = cafe.next_change("ed").map(|at| at.seconds());
        all.push((now, intensity, word, next));
    }
    all
}

#[test]
fn a_restart_between_the_two_marks_changes_no_word() {
    let until = 50 * 60;
    let straight = words("straight", &[], until);
    let between = |after: i64, word: &str| {
        straight
            .iter()
            .find(|(at, intensity, held, _)| {
                *at > after && (111..150).contains(intensity) && held == word
            })
            .unwrap_or_else(|| panic!("never {word} between the marks after {after}"))
            .0
    };
    let down = between(0, "wanting-company");
    let up = between(1_020, "content");
    assert_eq!(words("killed", &[down, up], until), straight, "{down} {up}");
}

const GOVERNANCE: &str = r#"{ "provisions": { "quiet-hours": { "quorum": 1, "pass_permille": 501,
    "voting_minutes": 15 } },
  "ballots": [ { "provision": "quiet-hours", "change": "enact", "day": 0, "at": "09:00" } ] }"#;

/// Bo, alone, holding `level` when quiet hours begin at 09:15, which then turn `after`: his solitude words
/// at 09:14:59, 09:15 and at the first change after it, with the intensities around that change.
fn governed(name: &str, start: i64, after: &str) -> (String, String, u64, u64) {
    let scratch = Scratch::new(format!("motivation-eased-refold-{name}"));
    let section = format!(
        r#"{{ "parameters": [ {{ "motives": ["social"], "start": {start}, "felt_margin": 25 }},
            {{ "while": "quiet-hours", {after} }} ] }}"#
    );
    let mut cafe = Cafe::begin_configured(
        &scratch,
        Setup {
            section: Some(section),
            traits: Vec::new(),
            governance: Some(GOVERNANCE.to_owned()),
            needs: None,
        },
    );
    let vote = Vote::new(BallotId::new(1), Choice::Yes);
    let result = cafe.request("ivy", None, &vote, t(2 * HOUR + 300));
    assert!(
        matches!(result, ActionResult::Accepted { .. }),
        "{result:?}"
    );
    let enacted = 2 * HOUR + 900;
    cafe.advance(t(enacted - 1));
    let before = cafe.word("bo", "solitude");
    cafe.advance(t(enacted));
    // The balance was folded here, between the two marks: from now on only the kept band knows the word, and it
    // is in the save.
    cafe = cafe.restarted(&scratch);
    let at = cafe.word("bo", "solitude");
    let mut last = cafe.intensity("bo", "solitude");
    for now in enacted + 1..enacted + 3 * HOUR {
        cafe.advance(t(now));
        let intensity = cafe.intensity("bo", "solitude");
        if cafe.word("bo", "solitude") != at {
            return (before, at, last, intensity);
        }
        last = intensity;
    }
    panic!("{name}: Bo's solitude stays {at}");
}

#[test]
fn a_provision_that_changes_the_rates_between_the_marks_keeps_the_word() {
    // From -648 alone, Bo is near -287 at 09:15: under 300, over 275. The shorter half-life changes nothing.
    let (before, at, last, now) = governed("down", -648, r#""alone_half_life_minutes": 189"#);
    assert_eq!(
        (before.as_str(), at.as_str()),
        ("had-enough-company", "had-enough-company")
    );
    assert!(last >= 275 && now < 275, "{last} then {now}");
    // From -500 he is near -171 and content. Turned round, his solitude rises and begins at 300, not at 275.
    let (before, at, last, now) = governed("up", -500, r#""alone_target": -1000"#);
    assert_eq!((before.as_str(), at.as_str()), ("content", "content"));
    assert!(last < 300 && now >= 300, "{last} then {now}");
}

#[test]
fn a_margin_that_reaches_the_mark_below_is_refused() {
    let refusal = |parameters: &str| {
        section_refusal(&format!(r#"{{ "parameters": [ {{ {parameters} }} ] }}"#))
    };
    for wide in [
        r#""felt_margin": 300"#,
        r#""felt_margin": 40, "company_thresholds": [300, 340]"#,
        r#""felt_margin": 40, "solitude_thresholds": [40, 600]"#,
    ] {
        let words = refusal(wide);
        assert!(words.contains("motivation-felt-margin-too-wide"), "{words}");
    }
    let scratch = Scratch::new("motivation-eased-widest");
    let widest = r#""felt_margin": 39, "company_thresholds": [300, 340]"#;
    let cafe = Cafe::begin_configured(&scratch, setup(widest, 340));
    assert_eq!(cafe.word("ed", "company"), "lonely");
    // Never for one person: the check above reads the base alone.
    let words = section_refusal(
        r#"{ "parameters": [ { "felt_margin": 25 }, { "actor": "ed", "felt_margin": 500 } ] }"#,
    );
    assert!(
        words.contains("'felt_margin'") && words.contains("may not be scoped"),
        "{words}"
    );
}
