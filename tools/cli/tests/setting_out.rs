//! When rule-driven people set out for a part of their day, on a world made for it (`ARC-392`, amendment of
//! 2026-12-29): sixteen net-menders of `harbour-row`, which shares no key with a bundled world, are all called to the
//! tea hut at ten, for one hour.
//!
//! ```text
//! a spread the world states     everybody sets out within it and one pace, at different consults, and gets there
//! the default                   somebody sets out later than that spread: the 10 is read from the world's file
//! ```

mod headless;
mod social;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use headless::{Tables, fresh, mineworld, stderr};
use mineworld_contracts::{EntityId, EventEnvelope, PlaceId};
use mineworld_presence::Arrived;
use mineworld_schedule::AgendaChanged;
use social::decoded;

const PEOPLE: usize = 16;
/// The spread the world states, minutes; the default is another.
const SPREAD: i64 = 10;
const PACE: i64 = 60;
/// When the tea hour begins.
const TEN: i64 = 10 * 3_600;

fn harbour_row(scratch: &Path, commute: &str) -> PathBuf {
    let world = scratch.join("harbour-row");
    for directory in ["places", "people"] {
        std::fs::create_dir_all(world.join(directory)).expect("writable");
    }
    let people: Vec<String> = (1..=PEOPLE).map(|n| format!("mender-{n}")).collect();
    let mut files = vec![
        (
            "world.yaml".to_owned(),
            format!(
                "world:\n  id: harbour-row\n  name: Harbour Row\n  version: 0.1.0\n  license: MIT\n\
                 mineworld: \"^0.1\"\nsystems: [presence, movement, schedule]\n\
                 places: [net-loft, quay, tea-hut]\npopulation: [{0}]\nseats: [{0}]\n\
                 decisions: decisions.yaml\n",
                people.join(", ")
            ),
        ),
        (
            "decisions.yaml".to_owned(),
            format!("models:\n  rule:\n    parameters:\n      commute: {commute}\n"),
        ),
        ("places/quay.yaml".to_owned(), "tags: [street]\n".to_owned()),
        (
            "places/net-loft.yaml".to_owned(),
            "passages:\n  - to: quay\n".to_owned(),
        ),
        (
            "places/tea-hut.yaml".to_owned(),
            "passages:\n  - to: quay\n".to_owned(),
        ),
    ];
    for person in &people {
        files.push((
            format!("people/{person}.yaml"),
            "location:\n  place: net-loft\nroutine:\n  - { from: \"01:00\", place: net-loft, label: mend }\n\
             \x20 - { from: \"10:00\", place: tea-hut, label: tea }\n\
             \x20 - { from: \"11:00\", place: net-loft, label: tidy }\n"
                .to_owned(),
        ));
    }
    for (file, text) in files {
        std::fs::write(world.join(file), text).expect("writes");
    }
    world
}

/// How many seconds after ten each person left the net loft for the first time, and who reached the tea hut by eleven.
fn day(name: &str, commute: &str) -> (Vec<i64>, usize) {
    let scratch = mineworld_test_support::scratch!(empty name);
    let world = harbour_row(scratch.path(), commute);
    let save = fresh(&format!("{name}-save"));
    let output = mineworld(&[
        "run",
        world.to_str().expect("a printable path"),
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--pace",
        &PACE.to_string(),
        "--save",
        save.to_str().expect("a printable path"),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let mut called: BTreeMap<EntityId, PlaceId> = BTreeMap::new();
    let mut left: BTreeMap<EntityId, i64> = BTreeMap::new();
    let mut there: BTreeMap<EntityId, i64> = BTreeMap::new();
    for (_, bytes) in &Tables::read(&save).facts {
        let fact: EventEnvelope =
            mineworld_persistence::format::decode(bytes, "fact").expect("a fact");
        let after_ten = fact.at().seconds() - TEN;
        if !(0..3_600).contains(&after_ten) {
            continue;
        }
        if let Some(changed) = decoded::<AgendaChanged>(&fact) {
            called.insert(changed.person().entity_id(), changed.place());
        } else if let Some(arrived) = decoded::<Arrived>(&fact) {
            let person = arrived.person().entity_id();
            left.entry(person).or_insert(after_ten);
            if called.get(&person) == Some(&arrived.location().place()) {
                there.entry(person).or_insert(after_ten);
            }
        }
    }
    assert_eq!(called.len(), PEOPLE, "everybody is called to tea at ten");
    let mut left: Vec<i64> = left.into_values().collect();
    left.sort_unstable();
    println!("{name}: left after {left:?} s, {} reached it", there.len());
    (left, there.len())
}

#[test]
fn a_town_of_its_own_sets_out_within_the_spread_it_states() {
    // A walk's first stride comes a second after it is asked for (`ARC-391`).
    let within = SPREAD * 60 + PACE + 1;
    let (left, reached) = day(
        "setting-out-ten",
        &format!("{{ departure_spread_minutes: {SPREAD} }}"),
    );
    assert_eq!(
        (left.len(), reached),
        (PEOPLE, PEOPLE),
        "everybody goes and gets there"
    );
    assert!(left.iter().all(|after| *after <= within), "{left:?}");
    let consults: std::collections::BTreeSet<i64> = left.iter().map(|after| after / PACE).collect();
    assert!(consults.len() >= 4, "not all at once: {left:?}");

    let (by_default, _) = day("setting-out-default", "{ mode: plan }");
    assert_eq!(by_default.len(), PEOPLE);
    assert!(
        by_default.iter().any(|after| *after > within),
        "located: the default spread is wider: {by_default:?}"
    );
}
