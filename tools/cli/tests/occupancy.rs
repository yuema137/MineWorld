//! LT-a — per-place occupancy through the real binary (`DECISIONS.md` `ARC-394`;
//! `.structured-coding/plans/research-use/pr-lt-a-occupancy.md` §1.2, §6 C4).
//!
//! `tests/worlds/occupancy-town`: a street (outdoor, no limit) with three doors, everyone starting in
//! it, each walking where their routine says from the first consult on.
//!
//! ```text
//! shop   occupancy: 2                       sam, sid, sue go there at 08:00: two get in, one is
//!                                           turned away at the door
//! home   occupancy: ibc, 36 m² residential  load 1, + 2 residents = 3 besides them; gia, gil, gus,
//!                                           gwen visit at 10:00: three get in, one is turned away;
//!                                           ann and ben, who live there, come home at 12:00 and are
//!                                           both admitted although it holds three
//! hall   occupancy: ibc, tagged `hall`      no IBC use: no limit, listed by `mineworld validate`
//! ```
//!
//! ```text
//! validate_lists_the_place_without_a_use    the note names the hall, and only the hall
//! a_day_of_the_town                         the counts above, from the save's own facts
//! two_processes_and_a_kill_give_one_history run twice: byte-identical; SIGKILLed and run again:
//!                                           identical to the uninterrupted run; `replay` re-executes it
//! ```
//!
//! What would make this pass without proving anything, and how it is excluded (`ARC-23`): nobody was
//! refused (the turned-away walks are counted per person before any comparison); the limits were never
//! reached (the people inside each place at the end are counted from `person-entered-place` facts and
//! must equal each limit exactly); a resident was never tested against a full home (ann and ben enter
//! after three guests, which the fact order shows).

mod headless;

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

use headless::{BINARY, Tables, fresh, mineworld, stderr, stdout};
use mineworld_contracts::{EntityId, Event, EventEnvelope, WorldTime};
use mineworld_movement::{Ended, WalkEnded};
use mineworld_persistence::format;
use mineworld_presence::PersonEnteredPlace;
use mineworld_test_support::process;

const TOWN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/occupancy-town");
const SEED: &str = "7";
const DAYS: &str = "2";

fn run(save: &Path) -> String {
    let output = mineworld(&[
        "run",
        TOWN,
        "--headless",
        "--seed",
        SEED,
        "--days",
        DAYS,
        "--save",
        save.to_str().expect("a path"),
    ]);
    assert!(
        output.status.success(),
        "run failed: {}\n{}",
        stderr(&output),
        stdout(&output)
    );
    stdout(&output)
}

/// The world's keys by id, as the loader allocates them.
fn keys() -> BTreeMap<EntityId, String> {
    let loaded = mineworld_worldpack::WorldPack::read(TOWN)
        .expect("the fixture reads")
        .load(WorldTime::EPOCH)
        .expect("the fixture loads");
    loaded
        .ids()
        .iter()
        .map(|(key, id)| (*id, key.as_str().to_owned()))
        .collect()
}

fn facts(tables: &Tables) -> Vec<EventEnvelope> {
    tables
        .facts
        .iter()
        .map(|(_, bytes)| format::decode::<EventEnvelope>(bytes, "fact").expect("a fact"))
        .collect()
}

fn payload<E: Event + serde::de::DeserializeOwned>(fact: &EventEnvelope) -> Option<E> {
    (*fact.event_type() == E::EVENT_TYPE).then(|| {
        let bytes = fact.payload().payload_for::<E>().expect("the owner's fact");
        serde_json::from_slice(bytes).expect("it decodes")
    })
}

/// What a day did: who was turned away, how often; and, in order, who entered which place and where
/// each person is at the end.
struct Day {
    turned_away: BTreeMap<String, usize>,
    entered: Vec<(String, String)>,
    inside: BTreeMap<String, BTreeSet<String>>,
}

fn day_of(tables: &Tables) -> Day {
    let keys = keys();
    let key = |id: EntityId| keys.get(&id).cloned().unwrap_or_default();
    let mut day = Day {
        turned_away: BTreeMap::new(),
        entered: Vec::new(),
        inside: BTreeMap::new(),
    };
    let mut where_now: BTreeMap<String, String> = BTreeMap::new();
    for fact in facts(tables) {
        if let Some(ended) = payload::<WalkEnded>(&fact)
            && ended.outcome() == Ended::TurnedAway
        {
            *day.turned_away
                .entry(key(ended.person().entity_id()))
                .or_default() += 1;
        }
        if let Some(entered) = payload::<PersonEnteredPlace>(&fact) {
            let (person, place) = (
                key(entered.person().entity_id()),
                key(entered.place().entity_id()),
            );
            day.entered.push((person.clone(), place.clone()));
            where_now.insert(person, place);
        }
    }
    for (person, place) in where_now {
        day.inside.entry(place).or_default().insert(person);
    }
    day
}

#[test]
fn validate_lists_the_place_without_a_use() {
    let output = mineworld(&["validate", TOWN]);
    let printed = stdout(&output);
    assert!(output.status.success(), "{}\n{printed}", stderr(&output));
    let notes: Vec<&str> = printed
        .lines()
        .filter(|line| line.trim_start().starts_with("note "))
        .collect();
    assert_eq!(notes.len(), 1, "one note, the hall's: {printed}");
    assert!(
        notes[0].contains("hall body: occupancy: ibc, but no role tag maps")
            && notes[0].contains("tags: hall")
            && notes[0].ends_with("no limit"),
        "{}",
        notes[0]
    );
}

#[test]
fn a_day_of_the_town() {
    let save = fresh("occupancy-day");
    run(save.path());
    let day = day_of(&Tables::read(save.path()));

    let inside = |place: &str| day.inside.get(place).cloned().unwrap_or_default();
    let shoppers = BTreeSet::from(["sam", "sid", "sue"].map(str::to_owned));
    let guests = BTreeSet::from(["gia", "gil", "gus", "gwen"].map(str::to_owned));
    let residents = BTreeSet::from(["ann", "ben"].map(str::to_owned));

    // The shop holds its limit of 2, and the third shopper was turned away at its door.
    let in_shop = inside("shop");
    assert_eq!(
        in_shop.len(),
        2,
        "the shop holds exactly its limit: {in_shop:?}"
    );
    assert!(in_shop.is_subset(&shoppers));
    let refused_shopper: Vec<&String> = shoppers.difference(&in_shop).collect();
    assert_eq!(refused_shopper.len(), 1);
    assert!(
        day.turned_away
            .get(refused_shopper[0])
            .copied()
            .unwrap_or(0)
            >= 1,
        "the third shopper was turned away: {:?}",
        day.turned_away
    );

    // The home: three guests (its load 1 + 2 residents), then both residents, admitted at a full door.
    let in_home = inside("home");
    let guests_in: BTreeSet<String> = in_home.intersection(&guests).cloned().collect();
    assert_eq!(guests_in.len(), 3, "three guests: {in_home:?}");
    assert!(
        residents.is_subset(&in_home),
        "both residents are home: {in_home:?}"
    );
    let refused_guest: Vec<&String> = guests.difference(&guests_in).collect();
    assert_eq!(refused_guest.len(), 1);
    assert!(
        day.turned_away.get(refused_guest[0]).copied().unwrap_or(0) >= 1,
        "the fourth guest was turned away: {:?}",
        day.turned_away
    );
    for resident in &residents {
        assert_eq!(
            day.turned_away.get(resident),
            None,
            "a resident is never refused at their own door (M2)"
        );
        let entered_at = day
            .entered
            .iter()
            .position(|(person, place)| person == resident && place == "home")
            .expect("the resident entered");
        let guests_before = day.entered[..entered_at]
            .iter()
            .filter(|(person, place)| place == "home" && guests.contains(person))
            .count();
        assert_eq!(
            guests_before, 3,
            "{resident} came home to a home already at its limit of three"
        );
    }
}

/// Starts `run --save save` and SIGKILLs it once it has printed `marker`.
fn killed_after(save: &Path, marker: &str) {
    let mut child = Command::new(BINARY)
        .args([
            "run",
            TOWN,
            "--headless",
            "--seed",
            SEED,
            "--days",
            DAYS,
            "--save",
            save.to_str().expect("a path"),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the binary starts");
    let reader = BufReader::new(child.stdout.take().expect("piped"));
    let mut printed = Vec::new();
    for line in reader.lines() {
        let line = line.expect("utf-8");
        let reached = line.starts_with(marker);
        printed.push(line);
        if reached {
            break;
        }
    }
    let killed = process::kill(&mut child);
    assert!(killed.killed(), "killed by SIGKILL: {killed:?}");
    assert!(
        !printed.iter().any(|line| line.starts_with("history ")),
        "the victim did not finish: {printed:?}"
    );
}

#[test]
fn two_processes_and_a_kill_give_one_history() {
    let (a, b, k) = (
        fresh("occupancy-a"),
        fresh("occupancy-b"),
        fresh("occupancy-k"),
    );
    run(a.path());
    run(b.path());
    let control = Tables::read(a.path());
    let refused: usize = day_of(&control).turned_away.values().sum();
    assert!(
        refused >= 2,
        "the run it compares has refusals in it: {refused}"
    );
    control.assert_same_history(&Tables::read(b.path()), "a second process");

    killed_after(k.path(), "day 1 ");
    let resumed = run(k.path());
    assert!(
        resumed
            .lines()
            .next()
            .is_some_and(|line| line.contains("resumed")),
        "the second process resumed the save: {resumed}"
    );
    control.assert_same_history(&Tables::read(k.path()), "killed and run again");

    let replay = mineworld(&["replay", TOWN, "--save", a.path().to_str().expect("a path")]);
    assert!(
        replay.status.success(),
        "replay re-executes the history: {}\n{}",
        stderr(&replay),
        stdout(&replay)
    );
}
