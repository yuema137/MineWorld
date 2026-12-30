//! MC-1: a line nobody answered, and leaving somebody one was talking with, are facts
//! (`.structured-coding/plans/research-use/pr-mc1-conversation-world.md` D-MC1-1, D-MC1-2; tests T-1, T-2,
//! T-5, T-6). In a made-up world of this test: a cabin people may sleep in, a jetty, and Ida, Jon and Kit.
//!
//! ```text
//! unanswered   the silence closed it and the one spoken to never said a word, awake at the last line and at
//!              the end
//! departed     one of them is in another place: at once, whatever the gap; the pair is parted
//! walked out   gone during a line said to them, or without a word to somebody who had spoken to them
//! ```
//!
//! Every test runs in a real SQLite save through `PersistentWorld`, with the real `sleep`.

mod shore;

use mineworld_conversation::{
    Closing, ConversationEnded, EndConversation, Talk, Unanswered, Utterance,
};
use shore::{GAP, LONG, SHORT, Shore, left, person};

/// T-1: who is left unanswered. A line of 1 s at `n` ends at `n + 1`, and the silence closes at `n + 2 + GAP`.
#[test]
fn a_line_is_unanswered_only_if_the_one_spoken_to_never_said_a_word() {
    // Said once, and three times: never answered.
    for lines in [1, 3] {
        let scratch = mineworld_test_support::scratch!(empty "unanswered");
        let mut shore = Shore::new(&scratch);
        let (ida, jon) = (shore.ida, shore.jon);
        for n in 0..lines {
            shore.say(ida, jon, SHORT, n * 5);
        }
        let end = (lines - 1) * 5 + 2 + GAP;
        shore.pass(end - 1);
        assert_eq!(shore.ends(), vec![], "not before the gap has passed");
        shore.pass(end);
        let left_so = Unanswered {
            speaker: person(ida),
            addressee: person(jon),
            line: shore.last_line(),
        };
        assert_eq!(
            shore.ends(),
            vec![(end, Closing::Silence, Some(left_so))],
            "{lines} lines"
        );
    }
    // He answered, and she said the last word: nobody was ignored.
    let scratch = mineworld_test_support::scratch!(empty "answered");
    let mut shore = Shore::new(&scratch);
    let (ida, jon) = (shore.ida, shore.jon);
    shore.say(ida, jon, SHORT, 0);
    shore.say(jon, ida, SHORT, 5);
    shore.pass(500 + GAP);
    assert_eq!(shore.ends(), vec![(7 + GAP, Closing::Silence, None)]);
    shore.say(jon, ida, SHORT, 1_000);
    shore.say(ida, jon, SHORT, 1_005);
    shore.say(ida, jon, SHORT, 1_010);
    shore.pass(1_500 + GAP);
    assert_eq!(shore.ends()[1], (1_012 + GAP, Closing::Silence, None));
}

/// T-1: a sleeper ignores nobody, whether asleep when spoken to or asleep before the silence has lasted.
#[test]
fn somebody_asleep_ignores_nobody() {
    let scratch = mineworld_test_support::scratch!(empty "unanswered-asleep");
    let mut shore = Shore::new(&scratch);
    let (ida, jon, kit) = (shore.ida, shore.jon, shore.kit);
    shore.sleep(jon, 0);
    shore.say(ida, jon, SHORT, 100);
    let woke = |shore: &Shore| {
        let mut facts = shore.log.iter();
        facts.any(|fact| fact.event_type().as_str() == "woke")
    };
    assert!(
        woke(&shore),
        "her line woke him: awake at the end, but not when it was said"
    );
    shore.say(ida, kit, SHORT, 110);
    shore.sleep(kit, 120);
    shore.pass(1_000 + GAP);
    assert_eq!(
        shore.ends(),
        vec![
            (102 + GAP, Closing::Silence, None),
            (112 + GAP, Closing::Silence, None)
        ]
    );
    // The next line after the one that woke him is one he heard.
    shore.sleep(jon, 2_000);
    shore.say(ida, jon, SHORT, 2_100);
    shore.say(ida, jon, SHORT, 2_110);
    shore.pass(3_000 + GAP);
    let last = shore.ends()[2];
    assert_eq!(last.2.map(|left_so| left_so.addressee), Some(person(jon)));
}

/// T-2: leaving ends it at that second, and says whether it was a walk-out.
#[test]
fn leaving_ends_a_conversation_and_says_whether_it_was_a_walk_out() {
    // (what is said, who leaves and when, whether that is walking out)
    type Said = (bool, &'static str, i64);
    let cases: [(&str, &[Said], bool, i64, bool); 6] = [
        (
            "both spoke and nobody is speaking",
            &[(true, SHORT, 0), (false, SHORT, 5)],
            true,
            20,
            false,
        ),
        (
            "during a line to the leaver",
            &[(true, SHORT, 0), (false, LONG, 5)],
            true,
            11,
            true,
        ),
        (
            "at the second that line ends",
            &[(true, SHORT, 0), (false, LONG, 5)],
            true,
            12,
            false,
        ),
        (
            "spoken to, and gone without a word",
            &[(true, SHORT, 0)],
            false,
            20,
            true,
        ),
        (
            "spoke, and gone before an answer",
            &[(true, SHORT, 0)],
            true,
            20,
            false,
        ),
        (
            "in the middle of the leaver's own line",
            &[(true, SHORT, 0), (false, SHORT, 5), (true, LONG, 10)],
            true,
            12,
            false,
        ),
    ];
    for (what, said, ida_leaves, at, walked_out) in cases {
        let scratch = mineworld_test_support::scratch!(empty "departed");
        let mut shore = Shore::new(&scratch);
        let (ida, jon, jetty) = (shore.ida, shore.jon, shore.jetty);
        for (by_ida, line, at) in said {
            let (from, to) = if *by_ida { (ida, jon) } else { (jon, ida) };
            shore.say(from, to, line, *at);
        }
        let leaver = if ida_leaves { ida } else { jon };
        shore.row(leaver, jetty, at);
        let end = vec![(at, left(leaver, walked_out), None)];
        assert_eq!(shore.ends(), end, "{what}");
        // The pair is parted for the gap; then it may talk again, and nothing more was said of the first.
        let cabin = shore.cabin;
        shore.row(leaver, cabin, at + 20);
        let line = Talk::new(Utterance::new(SHORT).expect("a line"));
        assert!(!shore.ask(ida, Some(jon), &line, at + 30), "{what}: parted");
        assert!(
            shore.ask(ida, Some(jon), &line, at + GAP + 60),
            "{what}: free again"
        );
        assert_eq!(shore.ends(), end, "{what}: ended once");
    }
}

/// T-2: what is no departure, and a sleeper who was carried off mid-line walked out on nobody.
#[test]
fn talking_to_somebody_else_or_falling_asleep_here_is_no_departure() {
    let scratch = mineworld_test_support::scratch!(empty "no-departure");
    let mut shore = Shore::new(&scratch);
    let (ida, jon, kit) = (shore.ida, shore.jon, shore.kit);
    shore.say(ida, jon, SHORT, 0);
    shore.say(jon, ida, SHORT, 5);
    shore.say(ida, kit, SHORT, 10);
    shore.sleep(jon, 20);
    shore.pass(30);
    assert_eq!(shore.ends(), vec![]);
    // Ida leaves two people at once: each conversation ends on its own account.
    let jetty = shore.jetty;
    shore.row(ida, jetty, 40);
    assert_eq!(
        shore.ends(),
        vec![(40, left(ida, false), None), (40, left(ida, false), None)]
    );
    // Kit goes too, later: his conversation is over already.
    shore.row(kit, jetty, 50);
    assert_eq!(shore.ends().len(), 2);

    let scratch = mineworld_test_support::scratch!(empty "carried-off");
    let mut shore = Shore::new(&scratch);
    shore.sleep(jon, 0);
    shore.say(ida, jon, LONG, 100);
    let jetty = shore.jetty;
    shore.row(jon, jetty, 102);
    assert_eq!(shore.ends(), vec![(102, left(jon, false), None)]);
}

/// T-2: a farewell still being said when one of them goes is what ended it, whichever of the two took leave.
#[test]
fn a_farewell_in_flight_is_a_farewell_not_a_departure() {
    for leaver_said_it in [true, false] {
        let scratch = mineworld_test_support::scratch!(empty "farewell-in-flight");
        let mut shore = Shore::new(&scratch);
        let (ida, jon, jetty) = (shore.ida, shore.jon, shore.jetty);
        shore.say(ida, jon, SHORT, 0);
        shore.say(jon, ida, SHORT, 5);
        let bye = EndConversation::new(Some(Utterance::new(LONG).expect("a line")));
        assert!(shore.ask(ida, Some(jon), &bye, 10));
        shore.row(if leaver_said_it { ida } else { jon }, jetty, 12);
        shore.pass(1_000);
        let how = Closing::Farewell { by: person(ida) };
        assert_eq!(shore.ends(), vec![(12, how, None)], "once");
    }
}

/// T-2: she arrives elsewhere in the very second a line between them ends, and her arrival comes first. The
/// line is over: the floor is free, the pair is parted once, and the world goes on.
#[test]
fn arriving_elsewhere_as_the_line_ends_is_a_departure_like_any_other() {
    for (hers, walked_out) in [(true, false), (false, true)] {
        let scratch = mineworld_test_support::scratch!(empty "same-second");
        let mut shore = Shore::new(&scratch);
        let (ida, jon, jetty) = (shore.ida, shore.jon, shore.jetty);
        shore.set_out(ida, jetty, 0, 6);
        let (from, to) = if hers { (ida, jon) } else { (jon, ida) };
        shore.say(from, to, SHORT, 5);
        shore.pass(20);
        let end = vec![(6, left(ida, walked_out), None)];
        assert_eq!(shore.ends(), end, "her line {hers}");
        shore.pass(500 + GAP);
        assert_eq!(shore.ends(), end, "her line {hers}: once");
    }
}

/// T-5: stopped mid-line, mid-gap, at the closing second and right after a departure, a resumed world goes on as
/// the one that never stopped.
#[test]
fn a_resumed_world_ends_its_conversations_as_the_uninterrupted_one() {
    let run = |stops: bool| {
        let scratch = mineworld_test_support::scratch!(empty "mc1-restart");
        let mut shore = Shore::new(&scratch);
        let (ida, jon, kit, jetty) = (shore.ida, shore.jon, shore.kit, shore.jetty);
        let stop = |shore: Shore| {
            if stops {
                shore.reopened(&scratch)
            } else {
                shore
            }
        };
        shore.say(ida, jon, LONG, 0);
        shore = stop(shore);
        shore.pass(100);
        shore = stop(shore);
        shore.pass(8 + GAP);
        shore = stop(shore);
        shore.say(kit, jon, LONG, 1_000);
        shore = stop(shore);
        shore.row(jon, jetty, 1_002);
        shore = stop(shore);
        shore.pass(3_000);
        (shore.ends(), shore.log)
    };
    let (ends, log) = run(false);
    assert!(
        matches!(ends[0], (_, Closing::Silence, Some(_))),
        "{ends:?}"
    );
    assert!(
        matches!(
            ends[1],
            (
                1_002,
                Closing::Departed {
                    walked_out: true,
                    ..
                },
                None
            )
        ),
        "{ends:?}"
    );
    assert_eq!(run(true), (ends, log));
}

/// T-6: the older schemas have no `unanswered`, and a conversation that left nobody so writes none.
#[test]
fn an_older_end_decodes_and_nothing_is_written_when_nobody_was_ignored() {
    let scratch = mineworld_test_support::scratch!(empty "mc1-schema");
    let mut shore = Shore::new(&scratch);
    let (ida, jon) = (shore.ida, shore.jon);
    shore.say(ida, jon, SHORT, 0);
    shore.pass(2 + GAP);
    let end = shore.log.last().expect("the end");
    assert_eq!(end.payload().schema_version().get(), 3);
    let mut payload: serde_json::Map<String, serde_json::Value> =
        serde_json::from_slice(end.payload().payload()).expect("an object");
    let left_so = payload.remove("unanswered").expect("stated");
    assert_eq!(left_so["addressee"], serde_json::json!(person(jon)));
    let older: ConversationEnded = serde_json::from_value(payload.into()).expect("schema 2");
    assert_eq!((older.how(), older.unanswered()), (Closing::Silence, None));
    let written = serde_json::to_string(&older).expect("encodes");
    assert!(!written.contains("unanswered"), "{written}");
}
