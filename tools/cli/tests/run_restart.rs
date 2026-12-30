//! `AC-6` end to end with controllers in the loop, and `F-13` closed for `run` (step-08 C5, `ARC-27`).
//!
//! ```text
//! control     mineworld run … --days 30 --save A                       uninterrupted
//! killed      mineworld run … --days 30 --save K   SIGKILL at day k    (k = 5, 15, 25)
//!             mineworld run … --days 30 --save K   the same command, a new process
//! continued   mineworld run … --days 10 --save C   then  --days 30 --save C
//! ```
//!
//! Every survivor's facts, journal and snapshots must equal the control's, byte for byte.
//!
//! What would make this pass without proving anything, and how each is excluded (`ARC-23`):
//!
//! ```text
//! the victim was never killed       its status is a signal, it printed no summary, and the save's
//!                                   head is short of the control's
//! the survivor ignored the save     it reports resuming at that head, with a re-executed tail on at
//!                                   least one kill point
//! F-13 never arose                  a line heard before a day-boundary restart and answered after it is
//!                                   located in the log when one exists, and it is answered exactly
//!                                   once. A reply comes at its line's end (ARC-393), so few lines straddle
//!                                   midnight, and none does at this seed: reply_consults.rs makes the case,
//!                                   cutting a save at every revision of a line
//! ```

mod headless;
mod social;

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

use headless::{BINARY, PACK, Tables, every_seat_active_in_every_bucket, fresh, run, seats};
use mineworld_contracts::{EventEnvelope, EventRecord};
use mineworld_conversation::Spoke;
use mineworld_persistence::format;
use mineworld_test_support::process;

const SEED: u64 = 7;
const DAYS: u64 = 30;
/// `mineworld run`'s pace (`tools/cli/src/run.rs` `PACE`): the reply window is one pace long.
const PACE: i64 = 900;
const DAY: i64 = 86_400;

/// Starts `run --save save` and SIGKILLs it once it has printed the line for `day`.
fn killed_at(save: &Path, day: u64) {
    let mut child = Command::new(BINARY)
        .args([
            "run",
            PACK,
            "--headless",
            "--seed",
            &SEED.to_string(),
            "--days",
            &DAYS.to_string(),
            "--save",
            save.to_str().expect("path"),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the binary starts");
    let reader = BufReader::new(child.stdout.take().expect("piped"));
    let wanted = format!("day {day} ");
    let mut printed = Vec::new();
    for line in reader.lines() {
        let line = line.expect("utf-8");
        let reached = line.starts_with(&wanted);
        printed.push(line);
        if reached {
            break;
        }
    }
    let killed = process::kill(&mut child);
    assert!(
        killed.killed(),
        "killed by SIGKILL, not finished: {killed:?}"
    );
    assert!(
        !printed.iter().any(|line| line.starts_with("history ")),
        "the victim did not finish: {printed:?}"
    );
}

/// "resumed … at revision R (snapshot S + N re-executed)" → (R, N).
fn resumed(printed: &str) -> (u64, u64) {
    let header = printed.lines().next().expect("a header");
    let number_after = |label: &str| -> u64 {
        header
            .split(label)
            .nth(1)
            .and_then(|rest| {
                rest.trim_start()
                    .split(|c: char| !c.is_ascii_digit())
                    .next()
            })
            .and_then(|digits| digits.parse().ok())
            .unwrap_or_else(|| panic!("no '{label}' in: {header}"))
    };
    assert!(
        header.contains("resumed"),
        "a resume, not a creation: {header}"
    );
    (number_after("at revision "), number_after(" + "))
}

#[test]
fn a_killed_run_re_run_finishes_the_same_world_byte_for_byte() {
    let control = fresh("run-restart-control");
    let printed = run(SEED, DAYS, Some(&control));
    let seats = seats();
    let seats: Vec<&str> = seats.iter().map(String::as_str).collect();
    every_seat_active_in_every_bucket(&printed, &seats);
    let control = Tables::read(&control);
    // Social life too, before any comparison (step-09 C7): the kills land in a world where activities
    // are running and relationships are moving, so the restart has social state to get right.
    social::precondition(&social::facts_of(&control), 30, true);
    let control_head = u64::try_from(control.journal.len()).expect("fits");

    let mut tails = Vec::new();
    let mut open_at_kill = Vec::new();
    for day in [5, 15, 25] {
        let save = fresh(&format!("run-restart-killed-{day}"));
        killed_at(&save, day);
        let at_kill = Tables::read(&save);
        open_at_kill.push(open_walks(&at_kill));
        let head_at_kill = u64::try_from(at_kill.journal.len()).expect("fits");
        assert!(
            head_at_kill < control_head,
            "day {day}: killed short of the end ({head_at_kill} of {control_head})"
        );

        let survivor = run(SEED, DAYS, Some(&save));
        let (head, tail) = resumed(&survivor);
        assert_eq!(head, head_at_kill, "day {day}: resumed at the head on disk");
        tails.push(tail);
        Tables::read(&save).assert_same_history(&control, &format!("killed at day {day}"));
    }
    assert!(
        tails.iter().any(|tail| *tail > 0),
        "at least one resume re-executed a tail after its snapshot: {tails:?}"
    );
    // Where a kill lands is a race, so whether somebody was walking then is printed, not claimed;
    // `a_run_stopped_mid_walk_continues_the_same_world` locates that case deterministically.
    eprintln!("walks open at the kills (days 5, 15, 25): {open_at_kill:?}");
}

/// How many walks were started and not yet ended before `until` (seconds; all of them if `None`).
/// Strictly before: a run to day `d` consults only at instants before `d × DAY`.
fn open_walks_until(tables: &Tables, until: Option<i64>) -> usize {
    let (mut started, mut ended) = (0, 0);
    for (_, bytes) in &tables.facts {
        let fact: EventEnvelope = format::decode(bytes, "fact").expect("a fact decodes");
        if until.is_some_and(|until| fact.at().seconds() >= until) {
            continue;
        }
        match fact.event_type().as_str() {
            "walk-started" => started += 1,
            "walk-ended" => ended += 1,
            _ => {}
        }
    }
    started - ended
}

/// How many walks the save has started and not ended: people walking at its head.
fn open_walks(tables: &Tables) -> usize {
    open_walks_until(tables, None)
}

/// A field whose gate opens onto a street 1.4 km from the street's shop door, and a walker who idles in the
/// field until its day says "the shop" from 23:45: the walk there — 1 044 strides along the street, one a world
/// second (`ARC-391`), 17 minutes from the 23:45:01 consult — is still under way at midnight, where a run to
/// day 1 stops. At its agenda's place the rule controller takes no doorway (`agenda.rs`), so the walker is still
/// in the field at 23:45.
fn late_walk_world(directory: &Path) -> std::path::PathBuf {
    let pack = directory.join("late-walk");
    for sub in ["places", "people"] {
        std::fs::create_dir_all(pack.join(sub)).expect("a directory");
    }
    std::fs::write(
        pack.join("world.yaml"),
        "world:\n  id: late-walk\n  name: Late Walk\n  version: 0.1.0\n  license: MIT\n\
         mineworld: \"^0.1\"\nsystems:\n  - presence\n  - movement\n  - schedule\nplaces:\n  \
         - field\n  - shop\n  - street\npopulation:\n  - idler\n  - walker\nseats:\n  - idler\n  - walker\ndecisions: decisions.yaml\n",
    )
    .expect("world.yaml");
    // No spread (ARC-392): this case needs somebody who sets out at 23:45 sharp.
    std::fs::write(
        pack.join("decisions.yaml"),
        "models:\n  rule:\n    parameters:\n      commute: { departure_spread_minutes: 0 }\n",
    )
    .expect("decisions.yaml");
    std::fs::write(pack.join("places/street.yaml"), "tags:\n  - street\n").expect("street");
    std::fs::write(
        pack.join("places/field.yaml"),
        "tags:\n  - field\npassages:\n  - to: street\n    here: { x: 1000, y: 1000 }\n    \
         there: { x: 1400000, y: 3000 }\n",
    )
    .expect("field");
    std::fs::write(
        pack.join("places/shop.yaml"),
        "tags:\n  - shop\npassages:\n  - to: street\n    here: { x: 1500, y: 200 }\n    \
         there: { x: 2000, y: 3000 }\n",
    )
    .expect("shop");
    std::fs::write(
        pack.join("people/walker.yaml"),
        "routine:\n  - { from: \"00:00\", place: field, label: idle }\n  \
         - { from: \"23:45\", place: shop, label: late }\nlocation:\n  place: field\n  \
         position:\n    x: 3000\n    y: 3000\n",
    )
    .expect("walker");
    std::fs::write(
        pack.join("people/idler.yaml"),
        "routine:\n  - { from: \"00:00\", place: street, label: idle }\n  \
         - { from: \"12:00\", place: street, label: rest }\nlocation:\n  \
         place: street\n  position:\n    x: 40000\n    y: 9000\n",
    )
    .expect("idler");
    pack
}

/// `run` of `pack` to `days` with this save, which must succeed; its stdout.
fn run_pack(pack: &Path, days: u64, save: &Path) -> String {
    let output = headless::mineworld(&[
        "run",
        pack.to_str().expect("a printable path"),
        "--headless",
        "--seed",
        &SEED.to_string(),
        "--days",
        &days.to_string(),
        "--save",
        save.to_str().expect("a printable path"),
    ]);
    assert!(
        output.status.success(),
        "run failed: {}",
        headless::stderr(&output)
    );
    headless::stdout(&output)
}

/// step-11 NW-10 (SD-N15): a run stopped while somebody is walking, and continued, finishes the same
/// world byte for byte: the walk's stride clock is a `Process` in the save (ARC-391), so the walker
/// strides on at the same instants as in the uninterrupted run. Where a kill
/// lands is a race, so the case is made rather than hoped for: a walk that starts at 23:45 and is
/// under way at midnight, where a run to day 1 stops.
#[test]
fn a_run_stopped_mid_walk_continues_the_same_world() {
    let directory = fresh("run-mid-walk");
    std::fs::create_dir_all(&*directory).expect("the scratch directory");
    let pack = late_walk_world(&directory);
    let control = directory.join("control");
    run_pack(&pack, 2, &control);
    let control = Tables::read(&control);
    let open = open_walks_until(&control, Some(DAY));
    assert!(open > 0, "located: a walk is under way at midnight");

    let continued = directory.join("continued");
    run_pack(&pack, 1, &continued);
    assert_eq!(
        open_walks(&Tables::read(&continued)),
        open,
        "the stopped save holds the open walk"
    );
    let second = run_pack(&pack, 2, &continued);
    resumed(&second);
    Tables::read(&continued).assert_same_history(&control, "stopped mid-walk and continued");
    let ended_after_midnight = control
        .facts
        .iter()
        .map(|(_, bytes)| format::decode::<EventEnvelope>(bytes, "fact").expect("a fact"))
        .filter(|fact| {
            fact.event_type().as_str() == "walk-ended"
                && (DAY..DAY + 3_600).contains(&fact.at().seconds())
        })
        .count();
    assert!(
        ended_after_midnight > 0,
        "the walk under way at midnight ended in the next hour, by the resumed run's steps"
    );
}

fn spoken(fact: &EventEnvelope) -> Option<Spoke> {
    let record: &EventRecord = fact.payload();
    serde_json::from_slice(record.payload_for::<Spoke>().ok()?).ok()
}

/// Lines said to somebody before `restart` and answered by them — quoted back — after it, within one
/// pace: `(said at, speaker, listener)`.
///
/// Located by the quotation, not by "the listener said anything to the speaker": since S8 (step-09
/// C5) the listener's next consult may answer an invitation first, and then a later greeting would
/// be mistaken for the answer (`ARC-23` rule 3: measure the property the claim names).
///
/// A reply quotes only the first 80 characters, and two people who answer each other in turn soon share those. So the
/// reply is this line's only when its speaker said nothing newer to the listener before it: only the newest line is
/// ever answered. Without that, a line left unanswered before midnight was matched to a morning reply to another
/// (seed 7, day 21: said at 1 813 568, matched at 1 814 449).
fn straddling(facts: &[(i64, Spoke)], restart: i64) -> Vec<(i64, Spoke)> {
    facts
        .iter()
        .filter(|(said_at, line)| {
            let opening = format!(
                "I remember you. You said \"{}\"",
                quoted(line.utterance().as_str())
            );
            *said_at < restart
                && facts.iter().any(|(at, reply)| {
                    *at >= restart
                        && *at - *said_at < PACE
                        && !facts.iter().any(|(newer, other)| {
                            newer > said_at
                                && newer < at
                                && other.speaker() == line.speaker()
                                && other.listener() == line.listener()
                        })
                        && reply.speaker() == line.listener()
                        && reply.listener() == line.speaker()
                        && reply.utterance().as_str().starts_with(&opening)
                })
        })
        .cloned()
        .collect()
}

#[test]
fn stopping_and_continuing_finishes_the_same_world_and_answers_no_line_twice() {
    let control = fresh("run-continue-control");
    run(SEED, DAYS, Some(&control));
    let control = Tables::read(&control);
    let facts: Vec<(i64, Spoke)> = control
        .facts
        .iter()
        .map(|(_, bytes)| format::decode::<EventEnvelope>(bytes, "fact").expect("a fact"))
        .filter_map(|fact| spoken(&fact).map(|spoke| (fact.at().seconds(), spoke)))
        .collect();
    assert!(
        facts.len() > 1_000,
        "the spoke facts were read: {}",
        facts.len()
    );

    // F-13's case, located rather than hoped for: the first day boundary at which a line said
    // before it is answered after it. A run stopped at that day must answer it once, not twice. A
    // line is answered at its end (ARC-393), so only one being said at midnight straddles a day boundary. At
    // this seed none is: the stop falls on day 10, and the case itself — a resume between a line and its
    // reply — is `reply_consults.rs`'s, which cuts the save there.
    let (day, lines) = (1..i64::try_from(DAYS).expect("fits"))
        .map(|day| (day, straddling(&facts, day * DAY)))
        .find(|(_, lines)| !lines.is_empty())
        .unwrap_or((10, Vec::new()));
    eprintln!("stopping at day {day}: {} straddling line(s)", lines.len());

    let continued = fresh("run-continue");
    run(
        SEED,
        u64::try_from(day).expect("positive"),
        Some(&continued),
    );
    let second = run(SEED, DAYS, Some(&continued));
    resumed(&second);
    Tables::read(&continued)
        .assert_same_history(&control, &format!("stopped at day {day} and continued"));

    // In the history both runs share, a line is answered — quoted back — at most once before its
    // speaker says anything new to the same listener, and each straddling line exactly once. A
    // controller that forgot it had answered would quote it again at its next consult.
    let answered = |said_at: i64, line: &Spoke| -> usize {
        let quoted = quoted(line.utterance().as_str());
        let opening = format!("I remember you. You said \"{quoted}\"");
        let next_line = facts
            .iter()
            .filter(|(at, later)| {
                *at > said_at
                    && later.speaker() == line.speaker()
                    && later.listener() == line.listener()
            })
            .map(|(at, _)| *at)
            .min()
            .unwrap_or(i64::MAX);
        facts
            .iter()
            .filter(|(at, reply)| {
                *at > said_at
                    && *at < next_line
                    && reply.speaker() == line.listener()
                    && reply.listener() == line.speaker()
                    && reply.utterance().as_str().starts_with(&opening)
            })
            .count()
    };
    let twice: Vec<i64> = facts
        .iter()
        .filter(|(said_at, line)| answered(*said_at, line) > 1)
        .map(|(said_at, _)| *said_at)
        .collect();
    assert!(
        twice.is_empty(),
        "lines answered more than once, said at: {twice:?}"
    );
    for (said_at, line) in &lines {
        assert_eq!(
            answered(*said_at, line),
            1,
            "the line said at {said_at} is answered exactly once"
        );
    }
}

/// How the rule controllers quote somebody: at most 80 characters, then an ellipsis.
fn quoted(said: &str) -> String {
    match said.char_indices().nth(80) {
        None => said.to_owned(),
        Some((boundary, _)) => format!("{}…", &said[..boundary]),
    }
}
