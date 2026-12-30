//! Looking something up: who may, how long it takes, who perceives what, and the ways it ends.
//!
//! The reading times are worked out by hand from the lines below: `sea-log` takes a minute to find and is read at
//! 100 words a minute; `salvage` has the defaults, two minutes and 238 words a minute.

mod lighthouse;

use lighthouse::{By, Island, TIDES, WRECKS, island, key, on_tides, statement, words};
use mineworld_archive::{ArchiveSystem, EntryRead, UNKNOWN_COLLECTION, UNKNOWN_HEADING};
use mineworld_archive_filing::{Filed, Filing};
use mineworld_contracts::{
    ActionResult, EntityId, EventEnvelope, Rejection, WordingRef, WorldTime,
};
use mineworld_sdk::SystemPack;

const WATERS: (&str, &str) = ("sea-log", "waters");
const LOSSES: (&str, &str) = ("sea-log", "losses");
const SALVAGE: (&str, &str) = ("salvage", "all");

/// This pack's facts among `facts`, as `who` reads them: the instant and the sentence, `{n}` filled in.
fn read_by(island: &Island, facts: &[EventEnvelope], who: EntityId) -> Vec<(i64, String)> {
    let world = island.world.read();
    facts
        .iter()
        .filter(|fact| {
            fact.provenance().emitted_by().as_str() == "archive" && perceives(&world, fact, who)
        })
        .map(|fact| {
            let wording = ArchiveSystem.word_fact(fact, who, &world).expect("worded");
            let mut text = wording.text().to_owned();
            for (n, value) in wording.refs().iter().enumerate() {
                let WordingRef::Instant(at) = value else {
                    panic!("only instants are filed here");
                };
                text = text.replace(&format!("{{{n}}}"), &format!("at {}", at.seconds()));
            }
            (fact.at().seconds(), text)
        })
        .collect()
}

fn perceives(world: &mineworld_kernel::WorldRead<'_>, fact: &EventEnvelope, who: EntityId) -> bool {
    let whereabouts = mineworld_presence::audience::Whereabouts::from_world(world);
    mineworld_presence::audience::admits(&whereabouts, fact, who)
}

fn refused(result: ActionResult) -> Rejection {
    match result {
        ActionResult::Rejected(reason) => reason,
        other => panic!("{other:?}"),
    }
}

fn wreck(n: usize) -> Filing {
    let subject = format!("wreck {n}");
    Filing::current(
        WRECKS,
        key(&subject),
        statement(vec![words(&subject)], "It sank at night."),
    )
}

/// T-15, T-27: the time is the world's own; the words are read when it is over, newest first, by the reader alone.
#[test]
fn a_look_up_takes_the_time_its_words_take_and_is_the_readers_alone() {
    let mut island = island(true);
    let (keeper, mate) = (island.keeper, island.mate);
    island
        .states(By::Everybody, vec![wreck(1), wreck(2), wreck(3)], 100)
        .expect("stated");

    // Two lines of eight words: `"wreck 3", filed {0}: "It sank at night."` 16 words at 100 a minute: 10 s.
    let (_, began) = island.looks_up(mate, LOSSES, 200);
    assert_eq!(
        read_by(&island, &began, mate),
        [(200, "I began to look up Lost ships in Sea log.".to_owned())]
    );
    assert!(island.passes(269).expect("runs").is_empty());
    let facts = island.passes(270).expect("runs");
    assert_eq!(
        read_by(&island, &facts, mate),
        [
            (
                270,
                "I looked up Lost ships in Sea log: 3 entries, 2 read.".to_owned()
            ),
            (
                270,
                "\"wreck 3\", filed at 100: \"It sank at night.\"".to_owned()
            ),
            (
                270,
                "\"wreck 2\", filed at 100: \"It sank at night.\"".to_owned()
            ),
        ]
    );
    assert!(
        read_by(&island, &began, keeper).is_empty(),
        "he is on the same pier"
    );
    assert!(read_by(&island, &facts, keeper).is_empty());

    // The same three lines elsewhere at the default speed: 120 + 24 words at 238 a minute, 6.05 s, so 7.
    let cave = island.cave;
    island.carried(mate, cave, None, 300);
    island.looks_up(mate, SALVAGE, 400);
    assert!(island.passes(526).expect("runs").is_empty());
    assert_eq!(island.passes(527).expect("runs").len(), 4);
}

/// T-27: the collection kept at two Places reads alike in both.
#[test]
fn a_collection_kept_at_two_places_reads_alike_in_both() {
    let mut island = island(true);
    let (mate, loft) = (island.mate, island.loft);
    island
        .states(By::Everybody, vec![wreck(1)], 100)
        .expect("stated");
    let mut read = Vec::new();
    for (at, place) in [(200, None), (400, Some(loft))] {
        if let Some(place) = place {
            island.carried(mate, place, None, at - 50);
        }
        island.looks_up(mate, LOSSES, at);
        let facts = island.passes(at + 100).expect("runs");
        let lines = read_by(&island, &facts, mate);
        read.push(
            lines
                .into_iter()
                .map(|(when, line)| (when - at, line))
                .collect::<Vec<_>>(),
        );
    }
    assert_eq!(read[0].len(), 2);
    assert_eq!(read[0], read[1]);
}

/// Nothing filed is an answer too, and still takes the search. An empty heading of a world without search time: a
/// second.
#[test]
fn an_empty_heading_is_an_answer() {
    let mut island = island(true);
    let mate = island.mate;
    island.looks_up(mate, WATERS, 100);
    let facts = island.passes(1_000).expect("runs");
    assert_eq!(
        read_by(&island, &facts, mate),
        [(
            160,
            "I looked up Tides and shoals in Sea log: nothing is filed there.".to_owned()
        )]
    );
}

/// Every refusal, and how it is worded.
#[test]
fn what_cannot_be_looked_up_is_refused_by_name() {
    let mut island = island(true);
    let mate = island.mate;
    assert_eq!(
        refused(island.looks_up(mate, SALVAGE, 10).0),
        Rejection::TooFarAway
    );
    let code = |reason| match reason {
        Rejection::System { code, .. } => code,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        code(refused(island.looks_up(mate, ("almanac", "all"), 11).0)),
        UNKNOWN_COLLECTION
    );
    assert_eq!(
        code(refused(island.looks_up(mate, ("sea-log", "all"), 12).0)),
        UNKNOWN_HEADING
    );
    island.looks_up(mate, WATERS, 20);
    assert_eq!(
        refused(island.looks_up(mate, LOSSES, 21).0),
        Rejection::Busy
    );
    // Somebody else may, at the same time.
    let keeper = island.keeper;
    assert!(!matches!(
        island.looks_up(keeper, LOSSES, 22).0,
        ActionResult::Rejected(_)
    ));
}

/// T-10, T-11: what is on offer and shown, to whom. Another person sees that somebody looks something up in a
/// collection, and nothing of what; somebody elsewhere sees nothing of it.
#[test]
fn others_see_the_collection_and_nothing_of_what_is_read() {
    let mut island = island(true);
    let (keeper, mate, pier, loft) = (island.keeper, island.mate, island.pier, island.loft);
    island
        .states(By::Everybody, vec![on_tides("bar", "Two fathoms.")], 100)
        .expect("stated");
    let text =
        |island: &Island, who| serde_json::to_string(&island.observation(who)).expect("encodes");
    let record = |island: &Island, who, of, name: &str| {
        let observation = island.observation(who);
        let entity = observation.entity(of)?;
        let mut records = entity.components().iter();
        records
            .find(|record| record.component_type().as_str() == name)
            .map(|record| record.payload().clone())
    };
    let here = record(&island, keeper, pier, "collections-here").expect("kept here");
    assert_eq!(
        here,
        serde_json::json!({ "collections": [{ "id": "sea-log", "title": "Sea log", "headings": [
            { "id": "waters", "title": "Tides and shoals", "last_filed": 100 },
            { "id": "losses", "title": "Lost ships" } ] }] })
    );
    assert!(!text(&island, keeper).contains("fathoms"));

    island.looks_up(mate, WATERS, 200);
    let seen = record(&island, keeper, mate, "looking-up").expect("seen to look something up");
    assert_eq!(seen, serde_json::json!({ "collection": "sea-log" }));

    let offers = |island: &Island, who| text(island, who).matches("\"look-up\"").count();
    assert_eq!(
        offers(&island, keeper),
        2,
        "one for each heading kept here, and none of the cave's"
    );
    let cave = island.cave;
    island.carried(keeper, cave, None, 210);
    assert_eq!(offers(&island, keeper), 1);
    assert!(record(&island, keeper, pier, "collections-here").is_none());
    assert!(
        record(&island, mate, loft, "collections-here").is_none(),
        "kept there, but she is not"
    );
}

/// T-12: whoever goes into another Place has read nothing, also when they come back in time. Moving within the
/// Place, and another person's leaving, change nothing.
#[test]
fn leaving_ends_it_and_walking_about_does_not() {
    let mut island = island(true);
    let (keeper, mate, pier, cave) = (island.keeper, island.mate, island.pier, island.cave);
    island
        .states(By::Everybody, vec![wreck(1)], 100)
        .expect("stated");
    island.looks_up(mate, LOSSES, 200);
    let gone = island.carried(mate, cave, None, 210);
    assert_eq!(
        read_by(&island, &gone, mate),
        [(
            210,
            "I left before I had read anything in Sea log.".to_owned()
        )]
    );
    island.carried(mate, pier, None, 220);
    let facts = island.passes(500).expect("runs");
    assert!(read_by(&island, &facts, mate).is_empty());

    island.looks_up(mate, LOSSES, 600);
    island.carried(mate, pier, Some(2_000), 610);
    island.carried(keeper, cave, None, 620);
    let facts = island.passes(700).expect("runs");
    assert_eq!(read_by(&island, &facts, mate).len(), 2);
}

/// Falling asleep ends it, and it can be begun again afterwards.
#[test]
fn whoever_falls_asleep_has_read_nothing() {
    let mut island = island(true);
    let mate = island.mate;
    island.looks_up(mate, LOSSES, 200);
    let asleep = island.sleeps(mate, 210);
    assert_eq!(
        read_by(&island, &asleep, mate),
        [(
            210,
            "I fell asleep before I had read anything in Sea log.".to_owned()
        )]
    );
    let next_day = 86_400;
    let facts = island.passes(next_day).expect("runs");
    assert!(read_by(&island, &facts, mate).is_empty());
    assert!(!matches!(
        island.looks_up(mate, LOSSES, next_day).0,
        ActionResult::Rejected(_)
    ));
}

/// C2's failure case: at the end there is nobody left who could have read anything.
#[test]
fn a_reader_who_is_gone_has_read_nothing() {
    let mut island = island(true);
    let mate = island.mate;
    island
        .states(By::Everybody, vec![wreck(1)], 100)
        .expect("stated");
    island.looks_up(mate, LOSSES, 200);
    island.world.destroy_entity(mate).expect("destroyed");
    let after = island.passes(1_000).expect("runs");
    assert!(
        after
            .iter()
            .all(|fact| fact.provenance().emitted_by().as_str() != "archive"),
        "{after:?}"
    );
}

/// T-13: what is in the reader's hands is what was on the shelf when they took it. The next look-up reads the new
/// version, which says that there was one before; a withdrawn entry still says what it said.
#[test]
fn a_version_filed_meanwhile_is_not_read() {
    let mut island = island(true);
    let mate = island.mate;
    let line = |island: &mut Island, at: i64| {
        island.looks_up(mate, WATERS, at);
        let facts = island.passes(at + 100).expect("runs");
        read_by(island, &facts, mate).pop().expect("a line").1
    };
    island
        .states(By::Everybody, vec![on_tides("bar", "Two fathoms.")], 100)
        .expect("stated");
    island.looks_up(mate, WATERS, 200);
    let facts = {
        let mut facts = island
            .states(By::Everybody, vec![on_tides("bar", "One.")], 210)
            .expect("stated");
        facts.extend(island.passes(300).expect("runs"));
        facts
    };
    let read = read_by(&island, &facts, mate).pop().expect("a line").1;
    assert_eq!(read, "\"bar\", filed at 100: \"Two fathoms.\"");
    assert_eq!(
        line(&mut island, 400),
        "\"bar\", filed at 210: \"One.\" It has 1 earlier version."
    );
    island
        .states(
            By::Everybody,
            vec![Filing::withdrawn(TIDES, key("bar"))],
            600,
        )
        .expect("stated");
    assert_eq!(
        line(&mut island, 700),
        "\"bar\", withdrawn at 600. It said: \"One.\" It has 2 earlier versions."
    );
}

/// T-16: the longest text, nine values and a long title still make one line, whole at its end.
#[test]
fn the_longest_text_keeps_its_end_and_the_title_gives_way() {
    let mut island = island(true);
    let mate = island.mate;
    let marks: String = (0..9).map(|n| format!("{{{n}}} ")).collect();
    let text = format!("{marks}{}", "e".repeat(215 - marks.len()));
    let title = "A title of exactly sixty-two bytes, as long as one may be: yes";
    let mut said = statement(
        vec![mineworld_archive_filing::TitlePart::Quoted(title.into())],
        &text,
    );
    said.values = vec![WordingRef::Instant(WorldTime::from_seconds(7)); 9];
    let filing = Filing {
        topic: TIDES,
        key: key("long"),
        filed: Filed::Current(said),
    };
    let before = mineworld_sdk::wording::wording_faults();
    for (at, filing) in [
        (100, filing),
        (1_000, Filing::withdrawn(TIDES, key("long"))),
    ] {
        island
            .states(By::Everybody, vec![filing], at)
            .expect("stated");
        island.looks_up(mate, WATERS, at + 100);
        let facts = island.passes(at + 800).expect("runs");
        let entry = facts
            .iter()
            .find(|fact| fact.event_type().as_str() == "entry-read")
            .expect("read");
        let wording = ArchiveSystem
            .word_fact(entry, mate, &island.world.read())
            .expect("worded");
        assert!(wording.text().len() <= 280, "{}", wording.text().len());
        assert!(wording.text().ends_with("eee\""), "{}", wording.text());
        assert!(
            wording.text().starts_with("\"A title of exactly"),
            "{}",
            wording.text()
        );
        assert_eq!(wording.refs().len(), 10);
        let bytes = entry
            .payload()
            .payload_for::<EntryRead>()
            .expect("its type");
        let held: EntryRead = serde_json::from_slice(bytes).expect("decodes");
        assert_eq!(held.said.title, title, "the fact holds it whole");
    }
    let after = mineworld_sdk::wording::wording_faults();
    assert_eq!(
        (after.shortened, after.malformed),
        (before.shortened, before.malformed)
    );
}

/// T-22 in one process: a save in the middle of a look-up, read back, ends at the same instant with the same facts.
#[test]
fn a_look_up_survives_a_restart() {
    let run = |restarted: bool| {
        let mut island = island(true);
        let mate = island.mate;
        island
            .states(By::Everybody, vec![wreck(1), wreck(2)], 100)
            .expect("stated");
        island.looks_up(mate, LOSSES, 200);
        island.passes(230).expect("runs");
        let mut island = if restarted {
            island.restarted()
        } else {
            island
        };
        let facts = island.passes(1_000).expect("runs");
        serde_json::to_string(&facts).expect("encodes")
    };
    assert_eq!(run(true), run(false));
}
