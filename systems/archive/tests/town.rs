//! A harbour town read by the real loader, whose records are filed by the real owners: every sentence governance and
//! economy file, what stays unknown until it happens, and what reading leaves in a memory.
//!
//! ```text
//! office   the records: Rules, Votes, Hours      chandlery, inn (no name), kiosk: shops with other hours each
//! ida      stands in the office and reads
//! ```

use std::collections::BTreeMap;

use mineworld_archive::{ArchiveSystem, CollectionId, HeadingId, LookUp, on_record};
use mineworld_contracts::{
    ActionId, ActionIntent, ActionRecord, ActionResult, EntityId, EntityKey, EventEnvelope,
    WordingRef, WorldTime,
};
use mineworld_governance::{BallotId, Choice, Vote};
use mineworld_kernel::World;
use mineworld_recollection::rows_of;
use mineworld_sdk::SystemPack;
use mineworld_test_support::Scratch;
use mineworld_worldpack::WorldPack;

const HOUR: i64 = 3_600;
const DAY: i64 = 86_400;

const RECORDS: &str = "collections:\n  harbour-books:\n    title: Harbour books\n    kept_at: [office]\n    \
    results: 10\n    headings:\n      rules: { title: Rules, files: [governance.provisions] }\n      votes: { \
    title: Votes, files: [governance.ballots] }\n      hours: { title: Hours, files: [economy.shop-hours] }\n";

/// `quiet` is in force from the start, `tolls` has no title. Quorum one.
const PROVISIONS: &str = "provisions:\n  curfew:\n    title: No boats after dark\n    quorum: 1\n    \
    pass_permille: 501\n    voting_minutes: 60\n  quiet:\n    title: Quiet on the quay\n    in_force: true\n    \
    quorum: 1\n    pass_permille: 501\n    voting_minutes: 60\n  tolls:\n    quorum: 1\n    pass_permille: 501\n    \
    voting_minutes: 60\n";

struct Town {
    _files: Scratch,
    world: World,
    ids: BTreeMap<EntityKey, EntityId>,
    next: u64,
}

/// The town with `more` in `configure/governance.yaml`; with the archive or not, listed `first` or last.
fn town(name: &str, more: &str, archive: Option<bool>) -> Town {
    let files = mineworld_test_support::scratch!(empty name);
    let root = files.path();
    for directory in ["people", "places", "organizations", "items", "configure"] {
        std::fs::create_dir_all(root.join(directory)).expect("writable");
    }
    let write = |file: &str, text: &str| std::fs::write(root.join(file), text).expect("writable");
    let (mut systems, mut configured) = (
        vec![
            "presence",
            "naming",
            "item",
            "inventory",
            "economy",
            "governance",
        ],
        vec!["economy", "governance"],
    );
    match archive {
        Some(true) => {
            systems.insert(1, "archive");
            configured.insert(0, "archive");
        }
        Some(false) => {
            systems.push("archive");
            configured.push("archive");
        }
        None => {}
    }
    systems.push("recollection");
    let list = |names: &[&str]| {
        names
            .iter()
            .map(|name| format!("  - {name}\n"))
            .collect::<String>()
    };
    write(
        "world.yaml",
        &format!(
            "world:\n  id: {name}\n  name: A Harbour Town\nsystems:\n{}configure:\n{}places:\n{}items:\n{}\
             organizations:\n{}population:\n  - ida\n",
            list(&systems),
            list(&configured),
            list(&["office", "chandlery", "inn", "kiosk"]),
            list(&["rope"]),
            list(&["chandlers", "innkeepers", "vendors"]),
        ),
    );
    write("places/office.yaml", "name: Harbour Office\n");
    write("places/chandlery.yaml", "name: Rope and Tar\n");
    write("places/inn.yaml", "tags: [inn]\n");
    write("places/kiosk.yaml", "name: The Kiosk\n");
    write("items/rope.yaml", "item: { category: tool, name: Rope }\n");
    let shop = |place: &str, hours: &str| {
        format!(
            "holdings: {{ rope: 9 }}\neconomy:\n  wallet: 100\n  shop: {{ at: {place}, prices: {{ rope: 50 }}{hours}, \
             keepers: [ida] }}\n"
        )
    };
    let split =
        ", hours: [{ from: \"09:00\", until: \"12:00\" }, { from: \"14:00\", until: \"18:00\" }]";
    write("organizations/chandlers.yaml", &shop("chandlery", split));
    write("organizations/innkeepers.yaml", &shop("inn", ""));
    write("organizations/vendors.yaml", &shop("kiosk", ", hours: []"));
    write(
        "people/ida.yaml",
        "name: Ida\nlocation: { place: office }\n",
    );
    write(
        "configure/economy.yaml",
        "currency: { name: test coin, symbol: tc, exponent: 2, symbol_at: after }\n",
    );
    write("configure/governance.yaml", &format!("{PROVISIONS}{more}"));
    if archive.is_some() {
        write("configure/archive.yaml", RECORDS);
    }
    let loaded = WorldPack::read(root)
        .expect("reads")
        .load(WorldTime::EPOCH)
        .expect("loads");
    let ids = loaded.ids().clone();
    Town {
        world: loaded.into_running().world,
        _files: files,
        ids,
        next: 1,
    }
}

impl Town {
    fn id(&self, name: &str) -> EntityId {
        self.ids[&EntityKey::new(name).expect("a key")]
    }

    fn passes(&mut self, at: i64) -> Vec<EventEnvelope> {
        let advanced = self.world.advance_to(WorldTime::from_seconds(at));
        advanced.expect("advances").into_events()
    }

    fn asks<A: mineworld_contracts::Action + serde::Serialize>(&mut self, act: &A, at: i64) {
        self.passes(at);
        let intent = ActionIntent::new(
            ActionId::from_raw(self.next),
            self.id("ida"),
            ActionRecord::new::<A>(serde_json::to_vec(act).expect("encodes")),
            WorldTime::from_seconds(at),
        );
        self.next += 1;
        let done = self
            .world
            .dispatch(&intent, WorldTime::from_seconds(at))
            .expect("answers");
        assert!(
            !matches!(done.result(), ActionResult::Rejected(_)),
            "{:?}",
            done.result()
        );
    }

    fn votes(&mut self, ballot: u32, choice: Choice, at: i64) {
        self.asks(&Vote::new(BallotId::new(ballot), choice), at);
    }

    /// Titles and texts under `heading`, newest first, instants written as `at <seconds>`.
    fn held(&self, heading: &str) -> Vec<(String, String)> {
        let (books, heading) = (
            CollectionId::new("harbour-books").expect("an id"),
            HeadingId::new(heading).expect("an id"),
        );
        let entries = on_record(&self.world.read(), &books, &heading, usize::MAX).expect("kept");
        let said = entries.iter().map(|entry| {
            let now = entry.current();
            let mut text = now.text.clone();
            for (n, value) in now.values.iter().enumerate() {
                if let WordingRef::Instant(at) = value {
                    text = text.replace(&format!("{{{n}}}"), &format!("at {}", at.seconds()));
                }
            }
            (now.title.clone(), text)
        });
        said.collect()
    }

    /// Everything a Person in the office could tell the records by: what stands there, how much, and since when.
    fn everything(&self) -> String {
        let read = self.world.read();
        let shown = mineworld_presence::PerceptionProvider::discloses(
            &ArchiveSystem,
            &read,
            self.id("ida"),
            self.id("office"),
        );
        assert_eq!(shown.len(), 1);
        let shown = serde_json::to_string(&shown).expect("encodes");
        format!(
            "{:?}{:?}{:?}{shown}",
            self.held("rules"),
            self.held("votes"),
            self.held("hours")
        )
    }
}

fn said(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = |(title, text): &(&str, &str)| ((*title).to_owned(), (*text).to_owned());
    rows.iter().map(owned).collect()
}

/// T-8 for names, §§5.1 and 5.2 at the beginning: names stand in the titles wherever the archive is listed.
#[test]
fn the_beginning_is_on_record_with_the_places_names() {
    for (name, first) in [("harbour-first", true), ("harbour-last", false)] {
        let town = town(name, "", Some(first));
        let mut hours = town.held("hours");
        hours.sort();
        assert_eq!(
            hours,
            said(&[
                (
                    "Rope and Tar: opening hours",
                    "It sells every day from 09:00 to 12:00 and 14:00 to 18:00."
                ),
                ("The Kiosk: opening hours", "It does not sell at any hour."),
                (
                    "a place with no name: opening hours",
                    "It sells at any hour."
                ),
            ])
        );
        let mut rules = town.held("rules");
        rules.sort();
        assert_eq!(
            rules,
            said(&[
                ("No boats after dark", "It is not in force."),
                ("Quiet on the quay", "It is in force."),
                ("tolls", "It is not in force."),
            ])
        );
        assert!(town.held("votes").is_empty());
    }
}

/// §5.1: a ballot from its opening to its close, for each way it can end, and the provision after it.
#[test]
fn a_ballot_and_what_it_changed_are_on_record() {
    let ballots = "ballots:\n  - { provision: curfew, change: enact, day: 0, at: \"01:00\" }\n  - { provision: quiet, \
        change: repeal, day: 0, at: \"03:00\" }\n  - { provision: tolls, change: enact, day: 0, at: \"05:00\" }\n  - { \
        provision: curfew, change: repeal, day: 0, at: \"07:00\" }\n";
    let mut town = town("harbour-votes", ballots, Some(true));
    town.passes(HOUR);
    let asked = |choice: &str, at: i64| format!("It asks to {choice} it. Open until at {at}.");
    assert_eq!(
        town.held("votes"),
        said(&[("Ballot 1: No boats after dark", &asked("enact", 2 * HOUR))])
    );
    town.votes(1, Choice::Yes, HOUR + 60);
    town.passes(3 * HOUR);
    town.votes(2, Choice::No, 3 * HOUR + 60);
    town.passes(7 * HOUR);
    town.votes(4, Choice::Yes, 7 * HOUR + 60);
    town.passes(9 * HOUR);
    assert_eq!(
        town.held("votes"),
        said(&[
            (
                "Ballot 4: No boats after dark",
                "It asked to repeal it. It passed, 1 for and 0 against."
            ),
            (
                "Ballot 3: tolls",
                "It asked to enact it. It did not reach its quorum, 0 for and 0 against."
            ),
            (
                "Ballot 2: Quiet on the quay",
                "It asked to repeal it. It failed, 0 for and 1 against."
            ),
            (
                "Ballot 1: No boats after dark",
                "It asked to enact it. It passed, 1 for and 0 against."
            ),
        ])
    );
    assert_eq!(
        town.held("rules")[0],
        said(&[(
            "No boats after dark",
            &format!(
                "It is not in force since at {}, repealed by ballot 4.",
                8 * HOUR
            )
        )])[0]
    );
    let books = CollectionId::new("harbour-books").expect("an id");
    let rules = HeadingId::new("rules").expect("an id");
    let curfew = on_record(&town.world.read(), &books, &rules, 1)
        .expect("kept")
        .remove(0);
    let earlier: Vec<&str> = curfew
        .earlier()
        .iter()
        .map(|version| version.text.as_str())
        .collect();
    assert_eq!(
        earlier,
        [
            "It is not in force.",
            "It is in force since {0}, enacted by ballot 1."
        ]
    );
}

/// T-23: what the author scheduled is unknown until it happens, whatever its form; and a change nobody voted on names no
/// ballot.
#[test]
fn what_is_scheduled_stays_unknown_until_it_happens() {
    let scheduled = "ballots:\n  - { provision: tolls, change: enact, day: 1, at: \"01:00\" }\nscheduled:\n  - { \
        provision: curfew, change: enact, day: 1, at: \"06:00\" }\n";
    let mut planned = town("harbour-planned", scheduled, Some(true));
    let mut plain = town("harbour-plain", "", Some(true));
    for at in [0, HOUR, DAY, DAY + HOUR - 1] {
        if at > 0 {
            planned.passes(at);
            plain.passes(at);
        }
        assert_eq!(planned.everything(), plain.everything(), "at {at}");
    }
    planned.passes(DAY + HOUR);
    assert_eq!(planned.held("votes")[0].0, "Ballot 1: tolls");
    planned.passes(DAY + 6 * HOUR);
    let since = format!("It is in force since at {}.", DAY + 6 * HOUR);
    assert_eq!(
        planned.held("rules")[0],
        said(&[("No boats after dark", &since)])[0]
    );
}

/// T-18: reading leaves one row for each entry, of the archive's own; whatever else the reader knew stays as it was.
#[test]
fn reading_teaches_that_i_read_it() {
    let mut town = town("harbour-memory", "", Some(true));
    let act = LookUp::new(
        CollectionId::new("harbour-books").expect("an id"),
        HeadingId::new("rules").expect("an id"),
    );
    let ida = town.id("ida");
    let before = rows_of(&town.world.read(), ida).to_vec();
    town.asks(&act, HOUR);
    town.passes(2 * HOUR);
    let read = town.world.read();
    let (mine, others): (Vec<_>, Vec<_>) = rows_of(&read, ida)
        .iter()
        .cloned()
        .partition(|row| row.slot().as_str() == "archive.i-read");
    assert_eq!(others, before);
    let mut titles: Vec<String> = mine.iter().filter_map(|row| row.value().read()).collect();
    titles.sort();
    assert_eq!(
        titles,
        ["No boats after dark", "Quiet on the quay", "tolls"]
    );
}

/// T-20: the archive changes nothing outside itself: without it, every fact of every other pack is the same.
#[test]
fn a_town_without_the_archive_lives_the_same_day() {
    let ballots = "ballots:\n  - { provision: curfew, change: enact, day: 0, at: \"01:00\" }\n";
    let lived = |name: &str, archive| {
        let mut town = town(name, ballots, archive);
        let mut facts = town.passes(HOUR);
        town.votes(1, Choice::Yes, HOUR + 60);
        facts.extend(town.passes(DAY));
        let others = facts
            .iter()
            .filter(|fact| fact.provenance().emitted_by().as_str() != "archive");
        let told = others.map(|fact| {
            format!(
                "{} {:?} {:?}",
                fact.at().seconds(),
                fact.payload(),
                fact.visibility()
            )
        });
        told.collect::<Vec<_>>()
    };
    let with = lived("harbour-with", Some(false));
    assert!(!with.is_empty());
    assert_eq!(with, lived("harbour-without", None));
}

/// The words of the row, and that the pack answers for its own slot.
#[test]
fn a_row_reads_as_a_sentence() {
    use mineworld_presence::LessonProvider;

    let mut town = town("harbour-row", "", Some(true));
    let act = LookUp::new(
        CollectionId::new("harbour-books").expect("an id"),
        HeadingId::new("votes").expect("an id"),
    );
    town.asks(&act, HOUR);
    let read = town.world.read();
    let fact = mineworld_archive::EntryRead {
        reader: mineworld_contracts::PersonId::new(
            town.id("ida"),
            mineworld_contracts::EntityType::Person,
        )
        .expect("a person"),
        collection: CollectionId::new("harbour-books").expect("an id"),
        heading: HeadingId::new("rules").expect("an id"),
        entry: 2,
        version: 1,
        said: mineworld_archive::Version {
            title: "Quiet on the quay".to_owned(),
            text: "It is in force.".to_owned(),
            values: Vec::new(),
            by: None,
            filed_at: WorldTime::EPOCH,
            withdrawn: false,
        },
    };
    let fact = mineworld_sdk::wording::sample_fact::<mineworld_archive::EntryRead>(
        serde_json::to_vec(&fact).expect("encodes"),
        WorldTime::from_seconds(HOUR),
        mineworld_contracts::Visibility::Entities([town.id("ida")].into()),
        vec![],
        vec![],
    );
    let lessons = ArchiveSystem.teaches(&read, &fact, town.id("ida"));
    assert_eq!(lessons.len(), 1);
    let said = ArchiveSystem
        .words_lesson(&read, town.id("ida"), &lessons[0])
        .expect("worded");
    assert_eq!(
        said.text(),
        "I read \"Quiet on the quay\" under Rules in Harbour books."
    );
    assert!(
        ArchiveSystem
            .teaches(&read, &fact, town.id("office"))
            .is_empty(),
        "nobody else learns it"
    );
    assert!(
        ArchiveSystem
            .word_fact(&fact, town.id("ida"), &read)
            .is_some()
    );
}
