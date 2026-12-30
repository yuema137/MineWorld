//! Reply consults in `mineworld run` (`DECISIONS.md` `ARC-392`; `pr-research-parity.md` §5.2, INV-RP-7, N1), through
//! the real binary on the social café (`headless::PACK`), every seat the default `rule`.
//!
//! ```text
//! line's end       every reply that quotes a line — "I remember you. You said …" — comes exactly when that line
//!                  ends, max(h + 1, until) (CC-d: a line takes speaking time): the listener's reply consult, never
//!                  its next lattice consult and never one second after a line still being said (M-4); some of
//!                  the lines answered last longer than a second, so the two rules differ here. A line that ended while
//!                  the listener was speaking is answered one second after their own line (ARC-429)
//! once             no line is quoted back twice, though a reply consult and a lattice consult may share an
//!                  instant (M-b4: an `elapsed` that is the pace again would answer a line in two windows)
//! resume           the save cut at every revision from the longest answered line said to a seat to just after its
//!                  reply — what a crash at any instant from h to the line's end leaves on disk — is run again by a
//!                  new process,
//!                  which finishes with the uninterrupted run's history byte for byte (N1: the pending reply
//!                  consult and each seat's last deciding consult are recomputed from the log)
//! ```
//!
//! The crash is made by cutting the committed prefix (`give_way_restart.rs` explains why rather than a signal).

mod headless;

use std::path::Path;

use headless::{Tables, fresh, run};
use mineworld_contracts::{Event, EventEnvelope};
use mineworld_conversation::Spoke;
use mineworld_persistence::format;

const SEED: u64 = 7;
const DAYS: u64 = 2;

fn facts_of(tables: &Tables) -> Vec<(u64, EventEnvelope)> {
    tables
        .facts
        .iter()
        .map(|(id, bytes)| (*id, format::decode(bytes, "fact").expect("a fact")))
        .collect()
}

fn spoke(fact: &EventEnvelope) -> Option<Spoke> {
    (*fact.event_type() == Spoke::EVENT_TYPE).then(|| {
        let bytes = fact
            .payload()
            .payload_for::<Spoke>()
            .expect("conversation's fact");
        serde_json::from_slice(bytes).expect("it decodes")
    })
}

/// How the rule quotes a line: at most 80 characters, then an ellipsis (`act.rs` `reply_to`).
fn quoted(said: &str) -> String {
    match said.char_indices().nth(80) {
        None => said.to_owned(),
        Some((boundary, _)) => format!("{}…", &said[..boundary]),
    }
}

/// Every reply that quotes a line, as `(line's fact index, reply's fact index)`: the line is the newest one its
/// speaker said to the replier before the reply whose words the reply quotes.
fn replies(lines: &[(usize, i64, Spoke)]) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    for (r, (reply_index, reply_at, reply)) in lines.iter().enumerate() {
        let Some((line_index, _, line)) = lines[..r].iter().rev().find(|(_, at, line)| {
            *at < *reply_at
                && line.speaker() == reply.listener()
                && line.listener() == reply.speaker()
        }) else {
            continue;
        };
        let opening = format!(
            "I remember you. You said \"{}\"",
            quoted(line.utterance().as_str())
        );
        if reply.utterance().as_str().starts_with(&opening) {
            found.push((*line_index, *reply_index));
        }
    }
    found
}

/// A copy of `control`'s save cut after revision `revision`: what a crash then leaves on disk.
fn cut(control: &Path, name: &str, revision: i64) -> headless::Scratch {
    let k = fresh(name);
    std::fs::create_dir_all(&*k).expect("the copy's directory");
    for entry in std::fs::read_dir(control).expect("the control's save") {
        let entry = entry.expect("an entry");
        std::fs::copy(entry.path(), k.join(entry.file_name())).expect("copied");
    }
    let file = mineworld_persistence::SqliteBackend::file(&k);
    let connection = rusqlite::Connection::open(&file).expect("the copy opens");
    for table in ["facts", "snapshots", "journal"] {
        connection
            .execute(
                &format!("DELETE FROM {table} WHERE revision > ?1"),
                [revision],
            )
            .expect("cut");
    }
    k
}

fn revision_of(save: &Path, event: u64) -> i64 {
    let file = mineworld_persistence::SqliteBackend::file(save);
    let connection = rusqlite::Connection::open(&file).expect("the save opens");
    connection
        .query_row(
            "SELECT revision FROM facts WHERE event_id = ?1",
            [i64::try_from(event).expect("fits")],
            |row| row.get(0),
        )
        .expect("the fact's revision")
}

/// The save's requests, as `(revision, instant)` in journal order.
fn journal_of(save: &Path) -> Vec<(i64, i64)> {
    use mineworld_persistence::{JournalEntry, WorldInput};
    Tables::read(save)
        .journal
        .iter()
        .filter_map(|(revision, bytes)| {
            let entry: JournalEntry = format::decode(bytes, "journal entry").expect("an entry");
            matches!(entry.input, WorldInput::Dispatch { .. }).then(|| {
                (
                    i64::try_from(*revision).expect("fits"),
                    entry.input.at().seconds(),
                )
            })
        })
        .collect()
}

fn last_sealed(save: &Path) -> i64 {
    let file = mineworld_persistence::SqliteBackend::file(save);
    let connection = rusqlite::Connection::open(&file).expect("the save opens");
    connection
        .query_row(
            "SELECT COALESCE(MAX(last_revision), 0) FROM sealed",
            [],
            |row| row.get(0),
        )
        .expect("counted")
}

#[test]
fn a_line_is_answered_at_its_end_once_and_a_crash_around_it_changes_nothing() {
    let a = fresh("reply-consults-control");
    run(SEED, DAYS, Some(&a));
    let control = Tables::read(&a);
    let facts = facts_of(&control);
    let lines: Vec<(usize, i64, Spoke)> = facts
        .iter()
        .enumerate()
        .filter_map(|(index, (_, fact))| spoke(fact).map(|line| (index, fact.at().seconds(), line)))
        .collect();
    let answered = replies(&lines);
    assert!(
        answered.len() >= 10,
        "replies are found and counted: {}",
        answered.len()
    );

    // At the line's end, every time: the reply consult, not the listener's next lattice consult (CC-d). Or, for a line
    // that ended while the listener was speaking, exactly one second after a line of their own ended (ARC-429).
    let at = |index: usize| facts[index].1.at().seconds();
    let ends = |index: usize| spoke(&facts[index].1).expect("a line").until().seconds();
    let due = |line: usize| ends(line).max(at(line) + 1);
    let late: Vec<(i64, i64, i64)> = answered
        .iter()
        .filter(|(line, reply)| at(*reply) != due(*line))
        .filter(|(line, reply)| {
            let replier = spoke(&facts[*reply].1).expect("a line").speaker();
            !lines.iter().any(|(_, _, own)| {
                let mine_over = own.until().seconds();
                own.speaker() == replier && mine_over >= due(*line) && at(*reply) == mine_over + 1
            })
        })
        .map(|(line, reply)| (at(*line), ends(*line), at(*reply)))
        .collect();
    assert!(
        late.is_empty(),
        "replies neither at their line's end nor one second after the replier's own: {late:?}"
    );
    // Some answered line lasts more than a second, so "one second after" and "at the end" differ (M-4).
    assert!(
        answered.iter().any(|(line, _)| ends(*line) > at(*line) + 1),
        "a longer line was answered"
    );

    // Once: no line is quoted back twice.
    let mut lines_answered: Vec<usize> = answered.iter().map(|(line, _)| *line).collect();
    lines_answered.sort_unstable();
    let before = lines_answered.len();
    lines_answered.dedup();
    assert_eq!(before, lines_answered.len(), "a line was quoted back twice");

    // A crash at h, h + 1 and h + 2: the latest answered line whose cuts all lie in the live tail.
    let sealed = last_sealed(&a);
    // The longest answered line after the last sealed block: a crash at every revision from it to just after
    // its reply (every instant from h to the line's end) is resumed (CC-d c3).
    let (line, reply) = *answered
        .iter()
        .filter(|(line, _)| revision_of(&a, facts[*line].0) > sealed)
        .max_by_key(|(line, _)| (ends(*line) - at(*line), *line))
        .expect("an answered line after the last sealed block");
    let line_revision = revision_of(&a, facts[line].0);
    let reply_revision = revision_of(&a, facts[reply].0);
    eprintln!(
        "longest answered line: {}..{}, revisions {line_revision}..={reply_revision}",
        at(line),
        ends(line)
    );
    let mut cuts: Vec<(String, i64)> = (line_revision..=reply_revision)
        .map(|revision| (format!("at revision {revision}"), revision))
        .collect();
    // Between two acts at one shared instant (LT-e red team R1): the head is the first of two requests at an instant
    // whose facts include a line to a seat, so the line was said before the head position and its reply falls due
    // at the next second, after the resume's start.
    let journal = journal_of(&a);
    let shared = journal.windows(2).rev().find(|pair| {
        let ((first, instant), (_, then)) = (pair[0], pair[1]);
        instant == then
            && first > sealed
            && answered
                .iter()
                .any(|(line, _)| revision_of(&a, facts[*line].0) <= first && at(*line) == instant)
    });
    let shared_cut = shared.map(|pair| pair[0].0);
    eprintln!("shared-instant cut: {shared_cut:?}");
    let shared_cut = shared_cut.expect("two requests at one instant, after a line to a seat at it");
    cuts.push(("between two acts at one instant".to_owned(), shared_cut));
    for (what, revision) in cuts {
        let k = cut(
            &a,
            &format!("reply-consults-{}", what.replace(' ', "-")),
            revision,
        );
        let survivor = run(SEED, DAYS, Some(&k));
        assert!(
            survivor
                .lines()
                .next()
                .is_some_and(|header| header.contains("resumed")),
            "{what}: a resume: {survivor}"
        );
        Tables::read(&k)
            .assert_same_history(&control, &format!("cut {what} (revision {revision})"));
    }
}
