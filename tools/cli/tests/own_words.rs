//! What residents without a language model say, through the real binary (`ARC-423`; `pr-740-own-words.md`).
//!
//! ```text
//! another world   net-loft, which is no bundled world: other names and labels, one greeting and two tells in another
//!                 language, every line answered. Exactly these sentences are said, the n-th line of a speaker
//!                 within one part of the listener's day gets the n-th tell, and the third gets nothing, unless it
//!                 comes after a silence that ends a talk in that world: 30 minutes, not the pack's 5
//! a town          30 days of the social café with no decision list: every line is a default greeting or a default
//!                 tell filled from the speaker's own day, so nobody quotes anybody
//! too short       a world whose people remember no more lines than there are tells is refused by name: for
//!                 everybody, for one class of listener, and for a model's seat that falls back
//! ```

mod headless;
mod social;

use std::collections::BTreeMap;
use std::path::Path;

use headless::{Scratch, Tables, fresh, mineworld, run, stderr};
use mineworld_contracts::EntityId;
use mineworld_conversation::Spoke;

const LOFT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/net-loft");
const DAY: i64 = 86_400;
/// How long "Hei der." takes: whoever answers may take the gap and this long, and it is still the same talk.
const HELLO: i64 = 1;
/// `gap` of net-loft's `configure/conversation.yaml`.
const GAP: i64 = 1_800;

/// Every line of a save, `(begun, speaker, listener, words, over)`, in log order.
fn lines_of(save: &Path) -> Vec<(i64, EntityId, EntityId, String, i64)> {
    social::facts_of(&Tables::read(save))
        .iter()
        .filter_map(|fact| {
            let line = social::decoded::<Spoke>(fact)?;
            Some((
                fact.at().seconds(),
                line.speaker().entity_id(),
                line.listener().entity_id(),
                line.utterance().as_str().to_owned(),
                line.until().seconds(),
            ))
        })
        .collect()
}

/// Net-loft, or a copy of it with one file written anew.
fn loft(name: &str, file: &str, text: &str) -> Scratch {
    let copy = fresh(name).within("net-loft");
    let from = Path::new(LOFT);
    for directory in ["", "people", "places", "configure"] {
        std::fs::create_dir_all(copy.join(directory)).expect("a directory");
        for entry in std::fs::read_dir(from.join(directory)).expect("the pack lists") {
            let entry = entry.expect("an entry");
            if entry.file_type().expect("a type").is_file() {
                let to = copy.join(directory).join(entry.file_name());
                std::fs::copy(entry.path(), to).expect("a copy");
            }
        }
    }
    std::fs::write(copy.join(file), text).expect("written");
    copy
}

/// A day in net-loft: when its two parts begin, in minutes, and their labels.
type Parts = [(i64, &'static str); 2];
const RUNA: Parts = [(6 * 60 + 15, "nets"), (14 * 60 + 45, "smoke")];
const TOVE: Parts = [(7 * 60 + 30, "rope"), (19 * 60 + 20, "rest")];

fn clock(minutes: i64) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// When the part of `day` in force at `at` began, and the two tells for it.
fn in_force(day: &Parts, at: i64) -> (i64, [String; 2]) {
    let midnight = at.div_euclid(DAY) * DAY;
    let minute = at.rem_euclid(DAY) / 60;
    let (now, since) = if minute < day[0].0 {
        (1, midnight - DAY + day[1].0 * 60)
    } else if minute < day[1].0 {
        (0, midnight + day[0].0 * 60)
    } else {
        (1, midnight + day[1].0 * 60)
    };
    let (ends, next) = day[1 - now];
    let tells = [
        format!("Nå er det {}, til {}.", day[now].1, clock(ends)),
        format!("Så kommer {next} klokka {}.", clock(ends)),
    ];
    (since, tells)
}

/// The claim about net-loft, for the model `decisions` drives it with; `gaps` are what ends a talk for Runa and for Tove
/// when they are spoken to.
fn says_only_what_the_list_says(name: &str, world: &Path, gaps: [i64; 2]) {
    let save = fresh(name);
    let output = mineworld(&[
        "run",
        world.to_str().expect("path"),
        "--headless",
        "--seed",
        "5",
        "--days",
        "12",
        "--save",
        save.to_str().expect("path"),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let lines = lines_of(&save);
    // Who is who: Runa's id is below Tove's (`population:`), and nobody else ever speaks.
    let mut speakers: Vec<EntityId> = lines.iter().map(|line| line.1).collect();
    speakers.sort_unstable();
    speakers.dedup();
    let [runa, _] = speakers[..] else {
        panic!("two people speak: {speakers:?}")
    };
    let day_of = |who: EntityId| if who == runa { &RUNA } else { &TOVE };
    let gap_of = |who: EntityId| gaps[usize::from(who != runa)] + HELLO;

    // The k-th line a speaker says within one part of the listener's day.
    let mut told: BTreeMap<(EntityId, i64), usize> = BTreeMap::new();
    let mut seen = [0_usize; 3];
    // Lines past the tells, and how many of them were followed at once by a line of the listener: after a silence of
    // more than the listener's gap, of 5 minutes to that, and shorter.
    let mut past = [(0_usize, 0_usize); 3];
    for (index, (at, speaker, listener, words, over)) in lines.iter().enumerate() {
        let answer = words != "Hei der.";
        if answer {
            // What this person was last told, by the only other one there.
            let last = lines[..index]
                .iter()
                .rev()
                .find(|line| line.1 == *listener)
                .expect("an answer answers somebody");
            let (since, tells) = in_force(day_of(*speaker), *at);
            // A line begun before the part in force is answered as its first.
            let nth = told.get(&(*speaker, since)).copied().unwrap_or(1);
            assert!(
                nth <= 2,
                "line {nth} of one part of the day gets no answer: {words:?} at {at}, to {last:?}"
            );
            assert_eq!(*words, tells[nth - 1], "line {nth} at {at}, to {last:?}");
            seen[nth - 1] += 1;
        }
        let (since, _) = in_force(day_of(*listener), *at);
        let count = told.entry((*listener, since)).or_default();
        *count += 1;
        if *count > 2 {
            seen[2] += 1;
            let before = lines[..index].iter().rev().find(|line| line.1 == *speaker);
            let silence = at - before.expect("a third line has one before it").4;
            let back = lines[index + 1..]
                .iter()
                .find(|line| line.1 == *listener)
                .filter(|line| line.0 == *over);
            let kind =
                &mut past[usize::from(silence <= gap_of(*listener)) + usize::from(silence <= 300)];
            kind.0 += 1;
            kind.1 += usize::from(back.is_some());
        }
    }
    println!("{name}: {} lines, {seen:?}, {past:?}", lines.len());
    let [new_talk, between, same_talk] = past;
    assert!(
        new_talk.0 >= 5 && between.0 >= 5,
        "located: silences on both sides of the gap: {past:?}"
    );
    assert_eq!(new_talk.1, new_talk.0, "whoever comes back is greeted back");
    // Nothing is answered, but the listener may be about to speak first at that very moment.
    assert!(
        between.1 * 4 < between.0 && same_talk.1 * 4 <= same_talk.0,
        "within a talk no greeting comes back: {past:?}"
    );
    assert!(
        seen.iter().all(|count| *count >= 5),
        "located: both tells are said, and lines past them are met with silence: {seen:?}"
    );
}

#[test]
fn a_world_s_own_sentences_are_the_only_ones_said_there() {
    says_only_what_the_list_says("own-words-rule", Path::new(LOFT), [GAP, GAP]);
}

/// The host tells each seat the gap of its own person: ten minutes for the elder, not the world's thirty.
#[test]
fn each_person_s_own_gap_counts() {
    let world = loft(
        "own-words-gap-world",
        "configure/conversation.yaml",
        "parameters:\n  - { remembered: 3, gap: 1800 }\n  - { target: elder, gap: 600 }\n",
    );
    says_only_what_the_list_says("own-words-gap", &world, [GAP, 600]);
}

#[test]
fn motivated_says_a_world_s_own_sentences_too() {
    let list = "models:\n  motivated:\n    parameters:\n      reply_floor: 1000\n      conversation:\n\
                \x20       greetings: [\"Hei der.\"]\n        tells:\n\
                \x20         - \"Nå er det {label}, til {until}.\"\n\
                \x20         - \"Så kommer {next_label} klokka {next_from}.\"\n\
                default: motivated\n";
    let world = loft("own-words-motivated-world", "decisions.yaml", list);
    // It speaks a few times a day, so a talk there ends after four hours.
    std::fs::write(
        world.join("configure/conversation.yaml"),
        "parameters:\n  - { remembered: 3, gap: 14400 }\n",
    )
    .expect("written");
    says_only_what_the_list_says("own-words-motivated", &world, [14_400, 14_400]);
}

/// Where a greeting takes longer than the silence that ends a talk, two who always answer still stop: at most three greetings
/// follow each other.
#[test]
fn greetings_longer_than_the_gap_come_to_an_end() {
    let hello = "Hei der du, det var da hyggelig at du kom innom oss her i dag igjen.";
    let world = loft(
        "own-words-slow-world",
        "decisions.yaml",
        &format!(
            "models:\n  rule:\n    parameters:\n      conversation:\n        answers_percent: 100\n\
             \x20       greetings: [\"{hello}\"]\n        tells: [\"{{label}}.\"]\ndefault: rule\n"
        ),
    );
    std::fs::write(
        world.join("configure/conversation.yaml"),
        "parameters:\n  - { remembered: 3, gap: 1 }\n",
    )
    .expect("written");
    let save = fresh("own-words-slow");
    let output = mineworld(&[
        "run",
        world.to_str().expect("path"),
        "--headless",
        "--seed",
        "5",
        "--days",
        "3",
        "--save",
        save.to_str().expect("path"),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let lines = lines_of(&save);
    let (mut row, mut longest, mut until) = (0, 0, i64::MIN);
    for (at, _, _, words, over) in &lines {
        assert!(
            words != hello || over - at > 1,
            "located: longer than the gap"
        );
        row = match (words == hello, *at <= until + 1) {
            (true, true) => row + 1,
            (true, false) => 1,
            (false, _) => 0,
        };
        longest = longest.max(row);
        until = *over;
    }
    println!(
        "{} lines, at most {longest} greetings in a row",
        lines.len()
    );
    assert!((2..=3).contains(&longest), "{longest} greetings in a row");
}

/// Thirty days of a bundled town with no list of its own: every line is a default sentence, filled from the speaker's
/// day or a greeting. A quotation, whole or cut, would be neither.
#[test]
fn nobody_in_a_town_quotes_anybody() {
    const GREETINGS: [&str; 6] = [
        "Good morning.",
        "Lovely day, isn't it?",
        "Have you been here long?",
        "Hello again.",
        "Busy in here today.",
        "Nice to see you.",
    ];
    let save = fresh("own-words-town");
    run(7, 30, Some(&save));
    let lines = lines_of(&save);
    let slug = |text: &str| {
        !text.is_empty()
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    let time = |text: &str| text.len() == 5 && text.as_bytes()[2] == b':';
    let tell = |words: &str| {
        let filled = |start: &str, middle: &str| {
            words
                .strip_prefix(start)
                .and_then(|rest| rest.strip_suffix('.'))
                .and_then(|rest| rest.split_once(middle))
                .is_some_and(|(label, at)| slug(label) && time(at))
        };
        words == "That is all I have to tell at the moment."
            || filled("My day says ", ", until ")
            || filled("After that: ", ", from ")
    };
    let answers = lines.iter().filter(|line| tell(&line.3)).count();
    let strange: Vec<&String> = lines
        .iter()
        .map(|line| &line.3)
        .filter(|words| !tell(words) && !GREETINGS.contains(&words.as_str()))
        .take(3)
        .collect();
    println!("{} lines in 30 days, {answers} answers", lines.len());
    assert!(strange.is_empty(), "neither greeting nor tell: {strange:?}");
    assert!(answers > 100, "located: people answer: {answers}");
}

/// `mineworld validate` of a copy of net-loft with `file` as `text`: whether it is valid, and the refusal.
fn validated(name: &str, file: &str, text: &str) -> (bool, String) {
    let world = loft(name, file, text);
    let output = mineworld(&["validate", world.to_str().expect("path")]);
    (output.status.success(), stderr(&output))
}

#[test]
fn a_memory_no_longer_than_the_tells_is_refused_by_name() {
    const CONVERSATION: &str = "configure/conversation.yaml";
    let (valid, why) = validated(
        "own-words-short",
        CONVERSATION,
        "parameters:\n  - { remembered: 2 }\n",
    );
    assert!(!valid);
    for part in [
        "runa",
        "'rule'",
        "counts 2 line(s)",
        "as few as 2",
        "remembered",
    ] {
        assert!(why.contains(part), "{part}: {why}");
    }

    // One class of listener only; and only from one class of speaker.
    for entry in [
        "{ target: elder, remembered: 1 }",
        "{ target: elder, actor: person, remembered: 1 }",
    ] {
        let text = format!("parameters:\n  - {entry}\n");
        let (valid, why) = validated("own-words-class", CONVERSATION, &text);
        assert!(!valid, "{entry}");
        assert!(
            why.contains("tove (class elder)") && why.contains("as few as 1"),
            "{entry}: {why}"
        );
    }
    // In one place only.
    let (valid, why) = validated(
        "own-words-region",
        CONVERSATION,
        "regions:\n  quay:\n    parameters: [ { remembered: 1 } ]\n",
    );
    assert!(!valid && why.contains("as few as 1"), "{why}");
    // A short memory of everybody that the only class with seats overrides everywhere is not short for them.
    let (valid, why) = validated(
        "own-words-overridden",
        CONVERSATION,
        "parameters:\n  - { remembered: 1 }\n  - { target: person, remembered: 9 }\n",
    );
    assert!(valid, "{why}");

    // A seat with a language model counts as what it falls back to.
    let list = "models:\n  rule:\n    parameters:\n      conversation: { tells: [\"{label}\", \"{until}\", \"{next_label}\"] }\n\
                \x20 lm: { fallback: rule }\n  motivated:\n    parameters:\n      conversation: { tells: [] }\n\
                default: motivated\nassign:\n  - { seat: tove, model: lm }\n";
    let (valid, why) = validated("own-words-fallback", "decisions.yaml", list);
    assert!(!valid);
    assert!(
        why.contains("tove") && why.contains("counts 3 line(s)") && why.contains("as few as 3"),
        "{why}"
    );
}
