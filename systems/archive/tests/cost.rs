//! What a full shelf costs (`pr-kb1-archive.md` §8): 5 000 entries of 8 versions under one heading, with full
//! pages and with old pages that hold one entry each. Ignored: a time is no property of a debug build. The
//! nightly's `acceptance` layer runs it, alone and in release.

mod lighthouse;

use std::time::{Duration, Instant};

use lighthouse::{By, crowded, island_at, on_tides};
use mineworld_archive::{ArchiveSystem, CollectionId, HeadingId, on_record};
use mineworld_presence::{PerceptionProvider, PresenceSystem};
use mineworld_sleep::SleepSystem;

const SECTION: &str = r#"{ "collections": { "log": { "title": "Log", "kept_at": ["pier"], "keep_entries": 5000,
    "headings": { "all": { "title": "All", "files": ["office.tides"] } } } } }"#;
const ENTRIES: usize = 5_000;
/// As long as a text may be.
const PADDING: usize = 200;

#[test]
#[ignore = "a measurement: cargo test --release -p mineworld-archive --test cost -- --ignored --nocapture"]
fn a_full_shelf_is_filed_and_read_in_time() {
    let mut island = island_at(Some(SECTION), &[], true);
    let mut at = 0;
    let mut say = |island: &mut lighthouse::Island, subjects: Vec<usize>, round: usize| {
        at += 1;
        let text = format!("{round:04}{}", "x".repeat(PADDING));
        let filings = subjects
            .iter()
            .map(|n| on_tides(&format!("subject {n}"), &text))
            .collect();
        let start = Instant::now();
        island.states(By::Everybody, filings, at).expect("stated");
        start.elapsed()
    };
    for round in 0..8 {
        for first in (0..ENTRIES).step_by(50) {
            say(&mut island, (first..first + 50).collect(), round);
        }
    }
    measured("full pages", &mut island, &mut say);
    // All but one of each page's 64 change once more: the old pages keep one each.
    for first in (0..ENTRIES).step_by(64) {
        say(
            &mut island,
            (first + 1..(first + 64).min(ENTRIES)).collect(),
            8,
        );
    }
    measured("old pages of one entry", &mut island, &mut say);
}

fn measured(
    shelf: &str,
    island: &mut lighthouse::Island,
    say: &mut impl FnMut(&mut lighthouse::Island, Vec<usize>, usize) -> Duration,
) {
    // The oldest entry of all, and one that is new: both look through every page.
    let filing = say(island, vec![0], 100).max(say(island, vec![ENTRIES + 1], 101));
    let read = island.world.read();
    let (log, all) = (
        CollectionId::new("log").expect("an id"),
        HeadingId::new("all").expect("an id"),
    );
    let start = Instant::now();
    let shown = on_record(&read, &log, &all, 10).expect("kept").len();
    let look = start.elapsed();
    println!("{shelf}: filing {filing:?}, look-up {look:?}");
    assert_eq!(shown, 10);
    assert!(look <= Duration::from_millis(5), "a look-up took {look:?}");
    assert!(
        filing <= Duration::from_millis(20),
        "a filing took {filing:?}"
    );
}

/// Whoever is in the Place perceives, in every observation, which collections are kept there and when each heading
/// was last added to. Measured for 100 people and eight collections there, the newest page of each full.
#[test]
#[ignore = "a measurement: cargo test --release -p mineworld-archive --test cost -- --ignored --nocapture"]
fn a_hundred_people_perceive_what_is_kept_in_time() {
    let log = r#""title": "Log N", "kept_at": ["pier"],
        "headings": { "all": { "title": "All", "files": ["office.tides"] } }"#;
    let logs: Vec<String> = (0..8)
        .map(|n| format!(r#""log-{n}": {{ {} }}"#, log.replace('N', &n.to_string())))
        .collect();
    let section = format!(r#"{{ "collections": {{ {} }} }}"#, logs.join(", "));
    let mut island = crowded(Some(&section), &[], true, 98);
    for round in 0..8 {
        let text = format!("{round:04}{}", "x".repeat(PADDING));
        let filings = (0..64).map(|n| on_tides(&format!("subject {n}"), &text));
        island
            .states(By::Everybody, filings.collect(), round + 1)
            .expect("stated");
    }
    let people: Vec<_> = island
        .world
        .read()
        .entities()
        .filter(|entity| entity.entity_type() == mineworld_contracts::EntityType::Person)
        .map(|entity| entity.id())
        .collect();
    assert_eq!(people.len(), 100);
    let round = |providers: &[&dyn PerceptionProvider]| {
        let start = Instant::now();
        let offers: usize = people
            .iter()
            .map(|who| island.observation_by(*who, providers).affordances().len())
            .sum();
        (start.elapsed(), offers)
    };
    let (without, _) = round(&[&PresenceSystem, &SleepSystem]);
    let (with, offers) = round(&[&PresenceSystem, &SleepSystem, &ArchiveSystem]);
    assert!(offers >= 800, "each of them is offered eight headings");
    let archive = with.saturating_sub(without);
    println!("100 observations: {without:?} without the archive, {archive:?} more with it");
    assert!(
        archive <= Duration::from_millis(100),
        "the archive's share of 100 observations took {archive:?}"
    );
}
