//! What a resident says about their own day (`words.rs`, `ARC-423`), from observations built by hand. The names,
//! labels and sentences here are no bundled world's.

use mineworld_contracts::{
    Action, ActionRequest, Affordance, ComponentRecord, EntityId, EntityType, Observation,
    PerceivedEntity, PersonId, PlaceId, ProcessId, SimDuration, WorldTime,
};
use mineworld_conversation::{ConversationHistory, Heard, Talk, Utterance, talk_requirement};
use mineworld_decision::Draw;
use mineworld_schedule::{Agenda, AgendaLabel, DisclosedAgenda, NextPart};
use serde_json::{Value, json};

use crate::PacedRuleController;
use crate::words::{Conversation, RuleConversation};

const ME: u64 = 3;
const ODA: u64 = 4;
const PIET: u64 = 5;
/// When the part of my day in force began: 07:00 of day 2.
const SINCE: i64 = 2 * 86_400 + 7 * 3_600;
const NEXT: i64 = SINCE + 5 * 3_600 + 30 * 60;
const PACE: i64 = 900;

fn person(raw: u64) -> PersonId {
    PersonId::new(EntityId::from_raw(raw), EntityType::Person).expect("a person")
}

fn label(text: &str) -> AgendaLabel {
    AgendaLabel::new(text).expect("a label")
}

fn place() -> PlaceId {
    PlaceId::new(EntityId::from_raw(1), EntityType::Place).expect("a place")
}

/// My day: mending nets until 12:30, then the smokehouse when `next`.
fn day(next: bool) -> DisclosedAgenda {
    DisclosedAgenda {
        agenda: Agenda::new(
            place(),
            label("nets"),
            WorldTime::from_seconds(SINCE),
            WorldTime::from_seconds(NEXT),
            ProcessId::from_raw(1),
        ),
        next: next.then(|| NextPart {
            place: place(),
            label: label("smokehouse"),
            from: WorldTime::from_seconds(NEXT),
            punctual: false,
        }),
    }
}

fn line(speaker: u64, at: i64, words: &str) -> Heard {
    Heard::new(
        person(speaker),
        WorldTime::from_seconds(at),
        WorldTime::from_seconds(at + 1),
        Utterance::new(words).expect("a line"),
    )
}

fn history(lines: &[Heard]) -> ConversationHistory {
    let mut history = ConversationHistory::default();
    for heard in lines {
        history.remember(heard.clone());
    }
    history
}

/// What `me` sees at `at`: their day, what they remember, and that both others may be spoken to.
fn seen(
    me: u64,
    at: i64,
    day: Option<&DisclosedAgenda>,
    history: &ConversationHistory,
) -> Observation<Value> {
    let mut mine = vec![ComponentRecord::new::<ConversationHistory>(
        EntityId::from_raw(me),
        serde_json::to_value(history).expect("encodes"),
    )];
    if let Some(day) = day {
        mine.push(ComponentRecord::new::<Agenda>(
            EntityId::from_raw(me),
            serde_json::to_value(day).expect("encodes"),
        ));
    }
    let others = [ME, ODA, PIET].into_iter().filter(|other| *other != me);
    let offers = others
        .map(|other| {
            Affordance::available(
                Talk::ACTION_TYPE,
                Some(EntityId::from_raw(other)),
                talk_requirement(),
            )
        })
        .collect();
    Observation::new(EntityId::from_raw(me), WorldTime::from_seconds(at))
        .perceiving(vec![
            PerceivedEntity::new(EntityId::from_raw(me), EntityType::Person).with_components(mine),
        ])
        .offering(offers)
}

fn rule(block: Value) -> RuleConversation {
    serde_json::from_value(block).expect("a block")
}

/// The answers to 1, 2, 3 … lines Oda says a minute apart, with the default sentences.
fn told(lines: usize, first_at: i64, day: Option<&DisclosedAgenda>) -> Vec<Option<String>> {
    let said: Vec<Heard> = (0..lines)
        .map(|n| {
            line(
                ODA,
                first_at + i64::try_from(n).expect("small") * 60,
                "Well?",
            )
        })
        .collect();
    (1..=lines)
        .map(|n| {
            let history = history(&said[..n]);
            let seen = seen(ME, SINCE + 3_600, day, &history);
            Conversation::default()
                .answer(
                    &seen,
                    &history,
                    EntityId::from_raw(ODA),
                    (&Draw::new(7, &seen), 0),
                )
                .map(|said| said.as_str().to_owned())
        })
        .collect()
}

fn some(said: &str) -> Option<String> {
    Some(said.to_owned())
}

const NOW_SENTENCE: &str = "My day says nets, until 12:30.";
const NEXT_SENTENCE: &str = "After that: smokehouse, from 12:30.";
const LAST_SENTENCE: &str = "That is all I have to tell at the moment.";

/// Three lines from one speaker get the three tells in order, the fourth none.
#[test]
fn one_thing_for_each_line_and_then_nothing() {
    assert_eq!(
        told(5, SINCE, Some(&day(true))),
        [
            some(NOW_SENTENCE),
            some(NEXT_SENTENCE),
            some(LAST_SENTENCE),
            None,
            None
        ]
    );
}

/// Told everything, I greet back whoever speaks to me after a silence of theirs, and only then: their next line gets
/// nothing. How long a silence that is, is the world's (37 s, and 3 s for my greeting), and whoever tells nothing never
/// answers.
#[test]
fn whoever_comes_back_is_greeted_and_told_nothing_twice() {
    let block = |tells: Value| -> Conversation {
        serde_json::from_value(json!({
            "greetings": ["Moin."], "tells": tells,
        }))
        .map(|block: Conversation| {
            block.in_a_world(SimDuration::from_seconds(37), &|_| {
                SimDuration::from_seconds(3)
            })
        })
        .expect("a block")
    };
    let answers = |block: &Conversation, silence: i64| -> Vec<Option<String>> {
        let last = SINCE + 100;
        // Each line lasts a second.
        let said = [
            line(ODA, SINCE, "Eins?"),
            line(ODA, last, "Zwei?"),
            line(ODA, last + 1 + silence, "Moin!"),
            line(ODA, last + 1 + silence + 2, "Und?"),
        ];
        (3..=4)
            .map(|n| {
                let history = history(&said[..n]);
                let seen = seen(ME, last + 200, Some(&day(true)), &history);
                block
                    .answer(
                        &seen,
                        &history,
                        EntityId::from_raw(ODA),
                        (&Draw::new(7, &seen), 0),
                    )
                    .map(|said| said.as_str().to_owned())
            })
            .collect()
    };
    let one = block(json!(["{label}."]));
    assert_eq!(answers(&one, 41), [some("Moin."), None]);
    assert_eq!(answers(&one, 40), [None, None]);
    assert_eq!(answers(&block(json!([])), 41), [None, None]);
}

/// A sentence with nothing to fill it is left out and the next moves up; without an agenda every line counts.
#[test]
fn a_sentence_that_cannot_be_filled_is_left_out() {
    assert_eq!(
        told(3, SINCE, Some(&day(false))),
        [some(NOW_SENTENCE), some(LAST_SENTENCE), None]
    );
    assert_eq!(told(2, 0, None), [some(LAST_SENTENCE), None]);
}

/// Lines from before the part in force do not count, and each speaker has their own count.
#[test]
fn the_count_begins_with_the_part_of_the_day_and_is_each_speaker_s() {
    let day = day(true);
    let history = history(&[
        line(ODA, SINCE - 300, "Before?"),
        line(ODA, SINCE - 200, "Before?"),
        line(ODA, SINCE - 100, "Before?"),
        line(ODA, SINCE, "First?"),
        line(PIET, SINCE + 10, "First?"),
        line(PIET, SINCE + 20, "Second?"),
    ]);
    let seen = seen(ME, SINCE + 60, Some(&day), &history);
    let answer = |to: u64| {
        Conversation::default()
            .answer(
                &seen,
                &history,
                EntityId::from_raw(to),
                (&Draw::new(7, &seen), 0),
            )
            .map(|said| said.as_str().to_owned())
    };
    assert_eq!(answer(ODA), some(NOW_SENTENCE));
    assert_eq!(answer(PIET), some(NEXT_SENTENCE));
}

fn spoken(request: &ActionRequest) -> (EntityId, Utterance) {
    let talk: Talk =
        serde_json::from_slice(request.payload().payload_for::<Talk>().expect("a talk"))
            .expect("decodes");
    (
        request.target().expect("to somebody"),
        talk.utterance().clone(),
    )
}

/// Two residents who answer every line: the exchange that a greeting opens ends after at most 2n + 1 lines.
#[test]
fn two_residents_who_answer_everything_stop() {
    for tells in [
        json!(["{label}!"]),
        json!(["{label}!", "{next_label}!", "Dat was alles."]),
    ] {
        let n = tells.as_array().expect("a list").len();
        let block = rule(json!({ "answers_percent": 100, "tells": tells }));
        let mut remembered = [Vec::new(), vec![line(ME, SINCE + 60, "Goedemorgen.")]];
        let mut lines = 1;
        for turn in 0..20 {
            // Oda heard the greeting; then they take turns, each answering a second after the line.
            let listener = usize::from(turn % 2 == 0);
            let me = [ME, ODA][listener];
            let at = SINCE + 60 + 1 + turn;
            let history = history(&remembered[listener]);
            let seen = seen(me, at, Some(&day(true)), &history);
            let answered = PacedRuleController::new(7, SimDuration::from_seconds(PACE))
                .since(SimDuration::from_seconds(1))
                .saying(block.clone())
                .decide(&seen)
                .map(|request| spoken(&request));
            let Some((to, words)) = answered else { break };
            assert_eq!(to, EntityId::from_raw([ODA, ME][listener]));
            remembered[1 - listener].push(line(me, at, words.as_str()));
            lines += 1;
        }
        assert_eq!(lines, 2 * n + 1, "{n} tells");
    }
}

/// Every sentence and number is the block's: nothing of the defaults is said.
#[test]
fn the_block_s_own_sentences_are_said_and_no_others() {
    let block = rule(json!({
        "answers_percent": 100,
        "greetings": ["Moin."],
        "tells": ["Bis {until}: {label}."],
    }));
    let one = history(&[line(ODA, SINCE + 5, "Und?")]);
    let two = history(&[line(ODA, SINCE + 4, "Na?"), line(ODA, SINCE + 5, "Und?")]);
    for seed in 0..64 {
        let decide = |history: &ConversationHistory| {
            PacedRuleController::new(seed, SimDuration::from_seconds(PACE))
                .since(SimDuration::from_seconds(PACE))
                .saying(block.clone())
                .decide(&seen(ME, SINCE + 6, Some(&day(true)), history))
        };
        assert_eq!(
            spoken(&decide(&one).expect("answers")).1.as_str(),
            "Bis 12:30: nets."
        );
        // Nothing left to tell: whatever they do next, it is not an answer.
        assert!(decide(&two).is_none_or(|request| {
            request.payload().payload_for::<Talk>().is_err()
                || spoken(&request).1.as_str() == "Moin."
        }));
    }
    let silent = rule(json!({ "answers_percent": 0 }));
    let never = PacedRuleController::new(1, SimDuration::from_seconds(PACE)).saying(silent);
    assert!(
        never
            .decide(&seen(ME, SINCE + 6, Some(&day(true)), &one))
            .is_none_or(|request| {
                request.payload().payload_for::<Talk>().is_err()
                    || !spoken(&request).1.as_str().contains("nets")
            })
    );
}

/// What cannot be said is refused when it is read, with the reason.
#[test]
fn a_sentence_that_cannot_be_said_is_refused_by_name() {
    let long = "x".repeat(460) + "{label}";
    for (block, reason) in [
        (json!({ "tells": ["I am {mood}."] }), "{mood}"),
        (json!({ "tells": ["I am {label."] }), "brace"),
        (json!({ "tells": ["I am label}."] }), "brace"),
        (json!({ "tells": [" "] }), "empty"),
        (json!({ "tells": [long] }), "492 bytes"),
        (json!({ "tells": vec!["a"; 9] }), "not 9"),
        (json!({ "greetings": [] }), "not 0"),
        (json!({ "greetings": vec!["a"; 33] }), "not 33"),
        (json!({ "greetings": ["Hello, {label}."] }), "only a tell"),
        (json!({ "answers_percent": 101 }), "not 101"),
        (json!({ "answer_percent": 10 }), "answer_percent"),
    ] {
        let refused = serde_json::from_value::<RuleConversation>(block.clone())
            .expect_err(&block.to_string())
            .to_string();
        assert!(refused.contains(reason), "{block}: {refused}");
    }
    // `motivated` decides whether it answers by its scores, so it has no such key.
    let refused = serde_json::from_value::<Conversation>(json!({ "answers_percent": 10 }))
        .expect_err("no such key")
        .to_string();
    assert!(refused.contains("answers_percent"), "{refused}");
}

/// A block written out with the defaults is the default block, which the canonical encoding leaves out.
#[test]
fn a_list_that_changes_nothing_encodes_as_before() {
    let default = RuleConversation::default();
    let written = serde_json::to_value(&default).expect("encodes");
    assert_eq!(written["answers_percent"], 75);
    assert!(rule(written).is_default());
    assert!(rule(json!({})).is_default());
    assert!(!rule(json!({ "tells": [] })).is_default());
    let parameters = serde_json::to_value(crate::RuleParameters::default()).expect("encodes");
    assert!(parameters.get("conversation").is_none(), "{parameters}");
}
