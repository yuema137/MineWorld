//! F-Ni-4 (`ARC-330` F-Ni-4 note) through the real binary, on a fixture with no controller history:
//! `tests/worlds/give-way-apartments`, Market Town's apartments with its twelve residents where they
//! lay at 05:00 on day 16 (seed 7, all seats `motivated`). Only Alice is a seat, with a routine that
//! takes her to the street from the first consult; the other eleven never act.
//!
//! ```text
//! the scene    found by its facts, not by the clock: at one instant, one walker's stride makes two or
//!              more people give way — one who stood in the stride's corridor and steps farther than a
//!              nudge can push (NUDGE_MAX + GAP, 260 mm today) onto a point another of them stood too near (the hemmed-in
//!              person), and that other, who stood outside the corridor (a neighbour making room). A
//!              nudge's second generation cannot pass for it: nudged people move at most NUDGE_MAX + GAP. No such
//!              instant fails the test as INCONCLUSIVE: the scene this test exists for did not happen
//! the walk     the walker's walk that contains it ends `arrived`, with no `stopped-short` in it
//! restart      the committed prefix at the walker's stride just before that instant — what a crash
//!              mid-walk leaves on disk — is run again by a new process, which resumes there and
//!              finishes with a history byte-identical to the uninterrupted run's
//! ```
//!
//! The crash is made by cutting the save at that revision rather than by a timed SIGKILL: this world
//! runs a day in milliseconds, so no signal lands on a chosen revision, while a `ProcessCrash`-durable
//! save after a SIGKILL holds exactly a committed prefix (`ARC-25`; `run_restart.rs` and
//! `bodies_yard_restart.rs` kill real processes). Nothing here reads a controller's tuning: the only
//! decision is the routine's walk out.

mod headless;

use std::collections::BTreeMap;
use std::path::Path;

use headless::{Tables, fresh, mineworld, stderr, stdout};
use mineworld_bodies::{GAP, GaveWay, NUDGE_MAX, PERSON_RADIUS};
use mineworld_contracts::{Event, EventEnvelope};
use mineworld_movement::{Ended, WalkEnded, WalkStarted};
use mineworld_persistence::format;
use mineworld_presence::Arrived;

const WORLD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/worlds/give-way-apartments"
);

fn run(save: &Path) -> String {
    let save = save.to_str().expect("a path");
    let output = mineworld(&[
        "run",
        WORLD,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--save",
        save,
    ]);
    assert!(output.status.success(), "run failed: {}", stderr(&output));
    stdout(&output)
}

/// A fact's payload as its owner's type.
fn payload<T: Event + serde::de::DeserializeOwned>(fact: &EventEnvelope) -> Option<T> {
    (*fact.event_type() == T::EVENT_TYPE).then(|| {
        let bytes = fact.payload().payload_for::<T>().expect("the owner's fact");
        serde_json::from_slice(bytes).expect("it decodes")
    })
}

type Xy = (i64, i64);

/// Squared distance from `p` to the segment `a`–`b` (test arithmetic: whole millimetres are exact in
/// f64).
fn to_segment2(p: Xy, a: Xy, b: Xy) -> i64 {
    let f = |v: i64| v as f64;
    let (dx, dy) = (f(b.0 - a.0), f(b.1 - a.1));
    let length2 = dx * dx + dy * dy;
    let t = if length2 == 0.0 {
        0.0
    } else {
        ((f(p.0 - a.0) * dx + f(p.1 - a.1) * dy) / length2).clamp(0.0, 1.0)
    };
    let (ex, ey) = (f(p.0) - (f(a.0) + t * dx), f(p.1) - (f(a.1) + t * dy));
    (ex * ex + ey * ey) as i64
}

/// Two radii and a gap: how far a person keeps from a stride's corridor, and from another person —
/// read from bodies, so a change of radius or gap moves the test with it.
const APART: i64 = 2 * PERSON_RADIUS.value() as i64 + GAP.value() as i64;
/// The farthest a nudge pushes anybody: bodies' NUDGE_MAX plus the gap.
const NUDGE_REACH: i64 = NUDGE_MAX.value() as i64 + GAP.value() as i64;

/// The chained give-way, found by its facts: its instant, the walker, the hemmed-in person and the
/// neighbours who made room, and the index of the walker's last fact before that instant.
struct Scene {
    at: i64,
    walker: u64,
    hemmed_in: Vec<u64>,
    neighbours: Vec<u64>,
}

fn chained_give_way(facts: &[EventEnvelope]) -> Option<Scene> {
    let mut position: BTreeMap<u64, Xy> = BTreeMap::new();
    let mut index = 0;
    while index < facts.len() {
        let at = facts[index].at().seconds();
        let end = facts[index..]
            .iter()
            .position(|fact| fact.at().seconds() != at)
            .map_or(facts.len(), |n| index + n);
        let instant = &facts[index..end];
        let before = position.clone();
        let mut moved: BTreeMap<u64, Xy> = BTreeMap::new();
        for fact in instant {
            if let Some(arrived) = payload::<Arrived>(fact)
                && let Some(local) = arrived.location().local()
            {
                let at = (i64::from(local.x().value()), i64::from(local.y().value()));
                moved.insert(arrived.person().entity_id().raw(), at);
            }
        }
        let mut gave: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for fact in instant {
            if let Some(gave_way) = payload::<GaveWay>(fact) {
                gave.entry(gave_way.walker().entity_id().raw())
                    .or_default()
                    .push(gave_way.person().entity_id().raw());
            }
        }
        for (walker, movers) in &gave {
            let (Some(from), Some(to)) = (before.get(walker), moved.get(walker)) else {
                continue;
            };
            if movers.len() < 2 {
                continue;
            }
            let (in_corridor, neighbours): (Vec<u64>, Vec<u64>) =
                movers.iter().partition(|mover| {
                    before
                        .get(mover)
                        .is_some_and(|stood| to_segment2(*stood, *from, *to) < APART * APART)
                });
            // The hemmed-in person steps farther than a nudge can push (NUDGE_MAX + GAP), onto a
            // point a neighbour stood too near: that excludes a nudge's second generation, whose
            // people are pushed at most 260 mm by the first.
            let hemmed_in: Vec<u64> = in_corridor
                .into_iter()
                .filter(|mover| {
                    let (Some(stood), Some(now)) = (before.get(mover), moved.get(mover)) else {
                        return false;
                    };
                    let step2 = (now.0 - stood.0).pow(2) + (now.1 - stood.1).pow(2);
                    step2 > NUDGE_REACH * NUDGE_REACH
                        && neighbours.iter().any(|neighbour| {
                            before.get(neighbour).is_some_and(|was| {
                                (now.0 - was.0).pow(2) + (now.1 - was.1).pow(2) < APART * APART
                            })
                        })
                })
                .collect();
            if !hemmed_in.is_empty() && !neighbours.is_empty() {
                return Some(Scene {
                    at,
                    walker: *walker,
                    hemmed_in,
                    neighbours,
                });
            }
        }
        position.extend(moved);
        index = end;
    }
    None
}

fn facts_of(tables: &Tables) -> Vec<(u64, EventEnvelope)> {
    tables
        .facts
        .iter()
        .map(|(id, bytes)| (*id, format::decode(bytes, "fact").expect("a fact")))
        .collect()
}

#[test]
fn a_hemmed_in_person_gives_way_and_the_world_survives_a_crash_mid_walk() {
    let a = fresh("give-way-apartments-a");
    run(&a);
    let control = Tables::read(&a);
    let facts = facts_of(&control);
    let envelopes: Vec<EventEnvelope> = facts.iter().map(|(_, fact)| fact.clone()).collect();
    let scene = chained_give_way(&envelopes).unwrap_or_else(|| {
        panic!(
            "INCONCLUSIVE: no chained give-way (a hemmed-in person and a neighbour moving at one \
             instant for one walker's stride) happened, so this test proved nothing"
        )
    });
    println!(
        "chained give-way at second {} for {}: hemmed in {:?}, neighbours {:?}",
        scene.at, scene.walker, scene.hemmed_in, scene.neighbours
    );

    // The walk containing it: from the walker's last walk-started before it to the next walk-ended.
    let is_walker =
        |fact: &EventEnvelope| fact.subjects().iter().any(|who| who.raw() == scene.walker);
    let started = facts
        .iter()
        .rposition(|(_, fact)| {
            fact.at().seconds() <= scene.at
                && is_walker(fact)
                && payload::<WalkStarted>(fact).is_some()
        })
        .expect("the walk started");
    let ended = facts
        .iter()
        .skip(started)
        .find_map(|(_, fact)| payload::<WalkEnded>(fact).filter(|_| is_walker(fact)))
        .expect("the walk ended");
    assert_eq!(ended.outcome(), Ended::Arrived, "the walk out arrives");
    let stopped = facts
        .iter()
        .skip(started)
        .take_while(|(_, fact)| payload::<WalkEnded>(fact).is_none() || !is_walker(fact))
        .filter(|(_, fact)| is_walker(fact) && fact.event_type().as_str() == "stopped-short")
        .count();
    assert_eq!(stopped, 0, "no stride of the walk was stopped short");

    // The crash: the committed prefix up to the revision of the walk's own `walk-started` (its `walk-to`). Since
    // `ARC-391` the strides are the stride clock's wakes, which a host's next advance records in one revision with
    // whatever else fell due — the give-way among them — so the last revision before it at which the walker is
    // mid-walk is the request's: the resumed world must stride the saved walk from its persisted clock.
    let cut_fact = facts[started].0;
    let k = fresh("give-way-apartments-crashed");
    std::fs::create_dir_all(&*k).expect("the copy's directory");
    for entry in std::fs::read_dir(&*a).expect("the control's save") {
        let entry = entry.expect("an entry");
        std::fs::copy(entry.path(), k.join(entry.file_name())).expect("copied");
    }
    let file = mineworld_persistence::SqliteBackend::file(&k);
    let connection = rusqlite::Connection::open(&file).expect("the copy opens");
    let revision: i64 = connection
        .query_row(
            "SELECT revision FROM facts WHERE event_id = ?1",
            [i64::try_from(cut_fact).expect("fits")],
            |row| row.get(0),
        )
        .expect("the walk-to's revision");
    let sealed_after: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sealed WHERE last_revision > ?1",
            [revision],
            |row| row.get(0),
        )
        .expect("counted");
    assert_eq!(sealed_after, 0, "the cut lies in the live tail");
    for table in ["facts", "snapshots", "journal"] {
        connection
            .execute(
                &format!("DELETE FROM {table} WHERE revision > ?1"),
                [revision],
            )
            .expect("cut");
    }
    drop(connection);
    let cut = Tables::read(&k);
    assert!(
        cut.journal.len() < control.journal.len(),
        "the cut is short of the end"
    );
    let walking: i64 = facts_of(&cut)
        .iter()
        .filter(|(_, fact)| is_walker(fact))
        .map(|(_, fact)| match fact.event_type().as_str() {
            "walk-started" => 1,
            "walk-ended" => -1,
            _ => 0,
        })
        .sum();
    assert_eq!(walking, 1, "the walker is mid-walk at the cut");

    let survivor = run(&k);
    assert!(
        survivor
            .lines()
            .next()
            .is_some_and(|header| header.contains("resumed")),
        "a resume: {survivor}"
    );
    println!(
        "cut at revision {revision}; {}",
        survivor.lines().next().unwrap_or("")
    );
    Tables::read(&k).assert_same_history(&control, "crashed mid-walk and run again");
}
