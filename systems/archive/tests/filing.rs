//! From a fact to an entry: whom the archive asks, what it refuses, and what stands on the shelf.

mod lighthouse;

use lighthouse::{
    By, Island, LAMPS, TIDES, UNDECLARED, WRECKS, asked, island, island_at, key, on_tides,
    statement, words,
};
use mineworld_archive::{ARCHIVE_UNCONFIGURED, EntryFiled, FILING_REFUSED};
use mineworld_archive_filing::{Filed, Filing, TitlePart};
use mineworld_contracts::{
    Causation, EntityRole, Event, EventEnvelope, Rejection, RejectionCode, Visibility, WordingRef,
    WorldTime,
};
use mineworld_kernel::KernelError;

fn filed(facts: &[EventEnvelope]) -> usize {
    facts
        .iter()
        .filter(|fact| *fact.event_type() == EntryFiled::EVENT_TYPE)
        .count()
}

fn refusal(error: KernelError) -> (RejectionCode, String) {
    match error {
        KernelError::FactRefusedByOwner {
            reason: Rejection::System { code, detail },
            ..
        } => (code, detail.expect("a detail")),
        other => panic!("another refusal: {other}"),
    }
}

/// T-1, T-2, T-3: only a fact of the filer's own pack that is for everybody, or stated for the record,
/// reaches the filer. Everything else is not even shown to it.
#[test]
fn a_filer_sees_only_its_own_open_facts() {
    let mut island = island(true);
    let cases = [
        (By::Everybody, 1),
        (By::Room, 0),
        (By::Named, 0),
        (By::Taking, 0),
        (By::Sealed, 0),
        (By::ForTheRecord, 1),
        (By::Ferry, 0),
    ];
    for (n, (by, times)) in (1..).zip(cases) {
        let subject = format!("from {by:?}");
        let facts = island
            .states(by, vec![on_tides(&subject, "High water at noon.")], n)
            .expect("stated");
        assert_eq!(asked(&subject), u32::from(times == 1), "{by:?}: asked");
        assert_eq!(filed(&facts), times, "{by:?}");
        let held = island.titles("sea-log", "waters").contains(&subject);
        assert_eq!(held, times == 1, "{by:?}");
    }
}

/// §3.3: what no heading of this world lists leaves nothing behind, not even a fact.
#[test]
fn a_topic_that_no_heading_lists_leaves_no_trace() {
    let mut island = island(true);
    let lamp = Filing::current(LAMPS, key("lamp"), statement(vec![words("Lamp")], "Lit."));
    let facts = island
        .states(By::Everybody, vec![lamp], 60)
        .expect("stated");
    assert_eq!((facts.len(), filed(&facts)), (1, 0));
}

/// Filing tells nobody anything, and an entry leads back to the fact it reports.
#[test]
fn an_entry_is_stated_to_nobody_and_caused_by_its_fact() {
    let mut island = island(true);
    let facts = island
        .states(By::Everybody, vec![on_tides("moon", "New.")], 60)
        .expect("stated");
    let [fact, entry] = &facts[..] else {
        panic!("{} facts", facts.len());
    };
    assert_eq!(*entry.visibility(), Visibility::SystemInternal);
    assert_eq!(entry.caused_by(), &Causation::Event(fact.id()));
}

/// T-4 and the rules of a filing: each breach is refused by name, and the fact with it.
#[test]
fn a_filing_against_the_rules_is_refused_by_name() {
    let mut island = island(true);
    let (keeper, pier) = (island.keeper, island.pier);
    let current = |title, text: &str| Filing::current(TIDES, key("k"), statement(title, text));
    let with = |values: Vec<WordingRef>, text: &str| {
        let mut filing = current(vec![words("t")], text);
        if let Filed::Current(statement) = &mut filing.filed {
            statement.values = values;
        }
        filing
    };
    let noon = WordingRef::Instant(WorldTime::from_seconds(43_200));
    let cases = [
        (
            Filing::withdrawn(UNDECLARED, key("k")),
            "a topic it does not declare",
        ),
        (
            current(
                vec![words("Seen by "), TitlePart::Name(keeper)],
                "On watch.",
            ),
            "a name that is not a Place's or an Organization's",
        ),
        (current(vec![], "Nothing."), "a title of 0 parts"),
        (
            current(vec![words(&"w".repeat(41))], "Long."),
            "41 bytes of fixed words",
        ),
        (
            current(vec![words("t")], &"x".repeat(216)),
            "a text of 216 bytes",
        ),
        (
            current(vec![words("t")], "one\ntwo"),
            "a text that is not a wording",
        ),
        (
            current(vec![words("t")], "a brace { alone"),
            "a text that is not a wording",
        ),
        (with(vec![noon; 10], "No."), "10 values"),
        (
            with(
                vec![WordingRef::Entity {
                    id: pier,
                    role: EntityRole::Place,
                }],
                "At {0}.",
            ),
            "an entity among its values",
        ),
    ];
    for (at, (filing, rule)) in (1..).zip(cases) {
        let topic = filing.topic.to_string();
        let (code, detail) = refusal(
            island
                .states(By::Everybody, vec![filing], at)
                .expect_err("refused"),
        );
        assert_eq!(code, FILING_REFUSED);
        assert!(
            detail.contains("'office'") && detail.contains(&topic),
            "{detail}"
        );
        assert!(detail.contains(rule), "{detail} for {rule}");
    }
    assert!(island.titles("sea-log", "waters").is_empty());
}

/// T-17: names are printed as they are now; one that has none says so; the fixed words stay whole.
#[test]
fn a_title_is_printed_with_the_names_of_its_places() {
    let mut island = island(true);
    let (pier, cave) = (island.pier, island.cave);
    let at = |entity, subject: &str| {
        let title = vec![TitlePart::Name(entity), words(": depth")];
        Filing::current(TIDES, key(subject), statement(title, "Four fathoms."))
    };
    let long = vec![
        TitlePart::Quoted(
            "The Wreck Of The Merchantman That Nobody Ever Came Back To Claim".into(),
        ),
        words(" at "),
        TitlePart::Name(pier),
    ];
    let filings = vec![
        at(pier, "a"),
        at(cave, "b"),
        Filing::current(TIDES, key("c"), statement(long, "Lost.")),
    ];
    island.states(By::Everybody, filings, 60).expect("stated");
    let titles = island.titles("sea-log", "waters");
    assert_eq!(
        titles[1..],
        ["a place with no name: depth", "North Pier: depth"]
    );
    assert!(
        titles[0].starts_with("The Wreck Of The Merchantman"),
        "{}",
        titles[0]
    );
    assert!(titles[0].ends_with("… at North Pier"), "{}", titles[0]);
    assert!(serde_json::to_string(&titles[0]).expect("encodes").len() <= 64);
}

/// T-26: what is said again files nothing; a withdrawal keeps the words, and is one.
#[test]
fn a_position_stated_again_is_no_new_version() {
    let mut island = island(true);
    let mut say = |filing: Filing, at| {
        filed(
            &island
                .states(By::Everybody, vec![filing], at)
                .expect("stated"),
        )
    };
    let withdrawal = || Filing::withdrawn(TIDES, key("bar"));
    assert_eq!(say(withdrawal(), 1), 0, "never filed");
    assert_eq!(say(on_tides("bar", "Two fathoms."), 2), 1);
    assert_eq!(say(on_tides("bar", "Two fathoms."), 3), 0, "said again");
    assert_eq!(say(withdrawal(), 4), 1);
    assert_eq!(say(withdrawal(), 5), 0, "withdrawn already");
    let entries = island.held("sea-log", "waters");
    let [entry] = &entries[..] else {
        panic!("{} entries", entries.len());
    };
    let now = entry.current();
    assert!(now.withdrawn);
    assert_eq!(
        (now.title.as_str(), now.text.as_str()),
        ("bar", "Two fathoms.")
    );
    assert_eq!(now.filed_at, WorldTime::from_seconds(4));
    assert_eq!(entry.versions(), 2);

    assert_eq!(
        filed(
            &island
                .states(By::Everybody, vec![on_tides("bar", "Two fathoms.")], 6)
                .expect("stated")
        ),
        1
    );
    assert!(
        !island.held("sea-log", "waters")[0].current().withdrawn,
        "it holds again"
    );
}

/// One fact may say the same thing twice, or change its mind: what is applied last stands, once.
#[test]
fn two_filings_of_one_fact_are_judged_one_after_the_other() {
    let mut island = island(true);
    let twice = vec![
        on_tides("bar", "Two fathoms."),
        on_tides("bar", "Two fathoms."),
    ];
    island.states(By::Everybody, twice, 60).expect("stated");
    assert_eq!(island.held("sea-log", "waters")[0].versions(), 1);
}

/// T-14: an entry changed after 64 others comes first; of those filed at one instant, the higher number.
/// An old page that is empty is ended. All of it holds after a restart.
#[test]
fn what_was_filed_last_comes_first_on_any_number_of_pages() {
    let mut island = island(true);
    let name = |n: usize| format!("shoal {n:03}");
    let shoals = |range: std::ops::Range<usize>, text: &str| {
        range.map(|n| on_tides(&name(n), text)).collect::<Vec<_>>()
    };
    for (range, at) in [(0..64, 58), (64..128, 59), (128..150, 60)] {
        island
            .states(By::Everybody, shoals(range, "One."), at)
            .expect("stated");
    }
    let expected: Vec<String> = (0..150).rev().map(name).collect();
    assert_eq!(island.titles("sea-log", "waters"), expected);

    island
        .states(By::Everybody, shoals(3..4, "Two."), 120)
        .expect("stated");
    // Reading two looks at the newest pages only, and finds it.
    let newest = island.newest("sea-log", "waters", 2);
    let titles = newest.iter().map(|entry| entry.current().title.clone());
    assert_eq!(titles.collect::<Vec<_>>(), [name(3), name(149)]);

    // Every entry of the first page changes: the page goes.
    let pages = |island: &Island| island.world.read().processes().count();
    let before = pages(&island);
    island
        .states(By::Everybody, shoals(0..64, "Three."), 180)
        .expect("stated");
    assert_eq!(pages(&island), before + 1 - 1, "one page began, one ended");

    let titles = island.titles("sea-log", "waters");
    let island = island.restarted();
    assert_eq!(island.titles("sea-log", "waters"), titles);
    assert_eq!(titles[0], name(63));
    assert_eq!(titles[64], name(149));
    assert_eq!(titles.len(), 150);
}

/// Over the limit the entry filed longest ago leaves, on whichever page it stands.
#[test]
fn what_leaves_a_shelf_of_several_pages_is_the_oldest() {
    let section = lighthouse::LOGBOOKS.replace("\"keep_entries\": 3", "\"keep_entries\": 100");
    let mut island = island_at(Some(&section), &[], true);
    let name = |n: usize| format!("shoal {n:03}");
    for n in 0..5 {
        let thirty = (30 * n..30 * (n + 1)).map(|n| on_tides(&name(n), "One."));
        let at = i64::try_from(n).expect("small") + 1;
        island
            .states(By::Everybody, thirty.collect(), at)
            .expect("stated");
    }
    let expected: Vec<String> = (50..150).rev().map(name).collect();
    assert_eq!(island.titles("salvage", "all"), expected);
}

/// T-27, filing: every number and name of the section is the world's own.
#[test]
fn a_world_decides_what_is_listed_where_and_how_much_is_kept() {
    let mut island = island(true);
    let wreck = |n: i64, text: &str| {
        let subject = format!("wreck {n}");
        Filing::current(
            WRECKS,
            key(&subject),
            statement(vec![words(&subject)], text),
        )
    };
    for n in 1..=5 {
        island
            .states(By::Everybody, vec![wreck(n, "Sank.")], n)
            .expect("stated");
    }
    island
        .states(By::Everybody, vec![on_tides("bar", "Shifts.")], 6)
        .expect("stated");
    assert_eq!(island.titles("sea-log", "waters"), ["bar"]);
    assert_eq!(island.titles("sea-log", "losses").len(), 5);
    // `keep_entries: 3`: the ones filed longest ago left this collection, and only this one.
    assert_eq!(
        island.titles("salvage", "all"),
        ["bar", "wreck 5", "wreck 4"]
    );

    for (at, text) in [(7, "Raised."), (8, "Sank again."), (9, "Gone.")] {
        island
            .states(By::Everybody, vec![wreck(5, text)], at)
            .expect("stated");
    }
    let texts = |entries: Vec<mineworld_archive::Entry>| {
        let entry = &entries[0];
        let earlier: Vec<String> = entry
            .earlier()
            .iter()
            .map(|version| version.text.clone())
            .collect();
        (entry.current().text.clone(), earlier, entry.versions())
    };
    // `keep_versions: 2` here, the default there.
    let sea = texts(island.held("sea-log", "losses"));
    assert_eq!(sea, ("Gone.".into(), vec!["Sank again.".into()], 4));
    let salvage = texts(island.held("salvage", "all"));
    assert_eq!(salvage.1, ["Sank.", "Raised.", "Sank again."]);

    // A number is not used again after its entry left.
    island
        .states(By::Everybody, vec![wreck(1, "Found.")], 10)
        .expect("stated");
    assert_eq!(island.held("salvage", "all")[0].number(), 7);
}

/// T-8's archive half: at genesis the order of the configuration does not matter, and names that come
/// later are printed all the same.
#[test]
fn what_is_stated_at_genesis_is_filed_whatever_the_order() {
    let filings = |pier| {
        let title = vec![TitlePart::Name(pier), words(": lights")];
        vec![Filing::current(
            TIDES,
            key("lights"),
            statement(title, "Green."),
        )]
    };
    let pier = island(true).pier;
    for archive_first in [true, false] {
        let island = island_at(Some(lighthouse::LOGBOOKS), &filings(pier), archive_first);
        assert_eq!(island.titles("sea-log", "waters"), ["North Pier: lights"]);
    }
}

/// The pack enabled without its section: the first filing is refused, naming the file.
#[test]
fn an_archive_without_a_configuration_is_refused_by_name() {
    let mut island = island(false);
    let refused = island.states(By::Everybody, vec![on_tides("bar", "Shifts.")], 60);
    let (code, detail) = refusal(refused.expect_err("refused"));
    assert_eq!(code, ARCHIVE_UNCONFIGURED);
    assert!(detail.contains("configure/archive.yaml"), "{detail}");
}
