//! Scheduled, ballot-free enact and repeal (`ARC-385`; `pr-g20-b-scheduled-provisions.md` §3), through worlds
//! built by the real World Pack loader with this pack in the installed set.

mod support;

use mineworld_contracts::{EventEnvelope, Visibility, WorldTime};
use mineworld_governance::{
    BallotOpened, By, Change, Choice, NoChange, ProvisionEnacted, ProvisionRepealed,
    ScheduledChangePassedOver,
};
use mineworld_persistence::{
    Creation, Durability, PersistenceBackend, PersistentWorld, SqliteBackend,
};
use mineworld_worldpack::WorldPack;
use support::{HOUR, Town, of, pack, refusal};

/// Two provisions; `quiet` enacted at 02:00 and repealed at 04:00 by the schedule, with `extra` added.
fn file(scheduled: &str) -> String {
    format!(
        "provisions:\n  quiet: {{ quorum: 1, pass_permille: 501, voting_minutes: 15 }}\n  \
         levy: {{ quorum: 1, pass_permille: 501, voting_minutes: 15 }}\nscheduled:\n{scheduled}"
    )
}

const ENACT_REPEAL: &str = "  - { provision: quiet, change: enact, day: 0, at: \"02:00\" }
  - { provision: quiet, change: repeal, day: 0, at: \"04:00\" }
";

fn kinds(facts: &[EventEnvelope]) -> Vec<(i64, String)> {
    facts
        .iter()
        .filter(|fact| {
            matches!(
                fact.event_type().as_str(),
                "provision-enacted" | "provision-repealed" | "scheduled-change-passed-over"
            )
        })
        .map(|fact| (fact.at().seconds(), fact.event_type().as_str().to_owned()))
        .collect()
}

/// §3.1: enacted at 02:00 and repealed at 04:00 by the schedule, with no ballot, `by: schedule`, Public,
/// caused by the provisions Process; the records follow.
#[test]
fn a_scheduled_change_enacts_and_repeals_with_no_ballot() {
    let mut town = Town::begun("sched-enact-repeal", &file(ENACT_REPEAL));
    town.advance(3 * HOUR);
    let enacted = of::<ProvisionEnacted>(&town.facts);
    assert_eq!(enacted.len(), 1);
    let (envelope, enacted) = &enacted[0];
    assert_eq!(envelope.at().seconds(), 2 * HOUR);
    assert_eq!(*envelope.visibility(), Visibility::Public);
    assert!(matches!(
        envelope.caused_by(),
        mineworld_contracts::Causation::Process(_)
    ));
    assert_eq!((enacted.0.ballot(), enacted.0.by()), (None, By::Schedule));
    assert_eq!(
        town.records("ada")["provisions"][1]["in_force"],
        serde_json::json!(true)
    );
    town.advance(5 * HOUR);
    let repealed = of::<ProvisionRepealed>(&town.facts);
    assert_eq!(repealed.len(), 1);
    assert_eq!(repealed[0].0.at().seconds(), 4 * HOUR);
    assert_eq!(repealed[0].1.0.by(), By::Schedule);
    assert!(
        of::<BallotOpened>(&town.facts).is_empty(),
        "no ballot anywhere"
    );
    assert_eq!(
        town.records("ada")["provisions"][1]["in_force"],
        serde_json::json!(false)
    );
}

/// §3.4: enacting what is in force, or repealing what is not, states `scheduled-change-passed-over`.
#[test]
fn a_change_that_makes_no_difference_is_passed_over_with_its_reason() {
    let mut town = Town::begun(
        "sched-no-op",
        &file(
            "  - { provision: quiet, change: repeal, day: 0, at: \"01:00\" }
  - { provision: quiet, change: enact, day: 0, at: \"02:00\" }
  - { provision: quiet, change: enact, day: 0, at: \"03:00\" }
",
        ),
    );
    town.advance(4 * HOUR);
    let passed = of::<ScheduledChangePassedOver>(&town.facts);
    assert_eq!(passed.len(), 2);
    assert_eq!(
        (passed[0].1.entry(), passed[0].1.reason()),
        (0, NoChange::NotInForce)
    );
    assert_eq!(
        (passed[1].1.entry(), passed[1].1.reason()),
        (2, NoChange::AlreadyInForce)
    );
    assert_eq!(
        of::<ProvisionEnacted>(&town.facts).len(),
        1,
        "only the 02:00 one"
    );
}

/// §3.6: at one instant, changes to different provisions are stated in list order; swapping them in the list
/// swaps the facts and nothing else.
#[test]
fn changes_at_one_instant_follow_list_order() {
    let order = |first: &str, second: &str, name: &str| -> Vec<String> {
        let text = file(&format!(
            "  - {{ provision: {first}, change: enact, day: 0, at: \"02:00\" }}\n  \
             - {{ provision: {second}, change: enact, day: 0, at: \"02:00\" }}\n"
        ));
        let mut town = Town::begun(name, &text);
        town.advance(3 * HOUR);
        of::<ProvisionEnacted>(&town.facts)
            .iter()
            .map(|(_, enacted)| enacted.0.provision().as_str().to_owned())
            .collect()
    };
    assert_eq!(order("quiet", "levy", "sched-order-a"), ["quiet", "levy"]);
    assert_eq!(order("levy", "quiet", "sched-order-b"), ["levy", "quiet"]);
}

/// §3.3: refused at load by name; a change not after genesis refused at genesis.
#[test]
fn bad_scheduled_changes_are_refused_by_name() {
    let unknown = refusal(&pack(
        "sched-unknown",
        &file("  - { provision: quieter, change: enact, day: 0, at: \"02:00\" }\n"),
    ));
    assert!(
        unknown.contains("scheduled[0] is on 'quieter'"),
        "{unknown}"
    );
    let twice = refusal(&pack(
        "sched-twice",
        &file(
            "  - { provision: quiet, change: enact, day: 0, at: \"02:00\" }
  - { provision: quiet, change: repeal, day: 0, at: \"02:00\" }
",
        ),
    ));
    assert!(
        twice.contains("scheduled[0] and scheduled[1] both change 'quiet'"),
        "{twice}"
    );
    for (name, at) in [
        ("sched-race-open", "01:00"),
        ("sched-race-inside", "01:10"),
        ("sched-race-close", "01:15"),
    ] {
        let text = file(&format!(
            "  - {{ provision: quiet, change: enact, day: 0, at: \"{at}\" }}\n"
        )) + "ballots:\n  - { provision: quiet, change: enact, day: 0, at: \"01:00\" }\n";
        let race = refusal(&pack(name, &text));
        assert!(race.contains("within ballots[0]'s window"), "{at}: {race}");
    }
    let early = WorldPack::read(pack("sched-early", &file(ENACT_REPEAL)).path())
        .expect("reads")
        .load(WorldTime::from_seconds(3 * HOUR))
        .map(|_| ())
        .expect_err("refused")
        .to_string();
    assert!(
        early.contains("ballot-not-after-genesis") && early.contains("scheduled[0]"),
        "{early}"
    );
}

/// Ballots and changes on one provision are read together: what a ballot may ask follows from the last of either
/// before it. A mix that fits loads and runs; one that does not is refused.
#[test]
fn a_ballot_is_read_after_the_changes_before_it() {
    let ballots = |first: &str, second: &str| {
        format!(
            "ballots:\n  - {{ provision: quiet, change: {first}, day: 0, at: \"01:00\" }}\n  \
             - {{ provision: quiet, change: {second}, day: 0, at: \"03:00\" }}\n"
        )
    };
    let change = |change: &str, at: &str| {
        file(&format!(
            "  - {{ provision: quiet, change: {change}, day: 0, at: \"{at}\" }}\n"
        ))
    };
    let mut town = Town::begun(
        "sched-mixed",
        &(change("repeal", "02:00") + &ballots("enact", "enact")),
    );
    town.advance(HOUR);
    let _ = town.vote("ada", Choice::Yes, HOUR);
    town.advance(4 * HOUR);
    let told: Vec<(i64, String)> = kinds(&town.facts);
    assert_eq!(
        told,
        [
            (HOUR + 900, "provision-enacted".to_owned()),
            (2 * HOUR, "provision-repealed".to_owned()),
        ]
    );
    assert_eq!(
        of::<BallotOpened>(&town.facts).len(),
        2,
        "both ballots open"
    );

    // Before the first ballot there is no earlier one to start from: the latest change alone decides.
    let first = |change: &str| {
        format!("ballots:\n  - {{ provision: quiet, change: {change}, day: 0, at: \"01:00\" }}\n")
    };
    let enacted = change("enact", "00:20");
    let ended = "  - { provision: quiet, change: repeal, day: 0, at: \"00:40\" }\n";
    for (name, text) in [
        ("sched-first-repeal", enacted.clone() + &first("repeal")),
        ("sched-first-enact", enacted + ended + &first("enact")),
    ] {
        let mut town = Town::begun(name, &text);
        town.advance(HOUR);
        assert_eq!(of::<BallotOpened>(&town.facts).len(), 1, "{name}: it opens");
    }

    for (name, text, state) in [
        // Enacted by the first ballot and repealed by the change: a second repeal has nothing to end.
        (
            "sched-mixed-repeal",
            change("repeal", "02:00") + &ballots("enact", "repeal"),
            "not in force",
        ),
        // A change that makes no difference leaves it in force.
        (
            "sched-mixed-no-op",
            change("enact", "02:00") + &ballots("enact", "enact"),
            "in force",
        ),
        // The change comes after both ballots, so it does not count.
        (
            "sched-mixed-after",
            change("repeal", "05:00") + &ballots("enact", "enact"),
            "in force",
        ),
        // Before both: the first ballot is the later word.
        (
            "sched-mixed-before",
            change("repeal", "00:30") + &ballots("enact", "enact"),
            "in force",
        ),
    ] {
        let said = refusal(&pack(name, &text));
        assert!(
            said.contains(&format!("which is {state} at that point of the schedule"))
                && said.contains("ballots[1]"),
            "{name}: {said}"
        );
    }
}

/// `scheduled:` holds at most 64 entries, on days 0 to 36 500.
#[test]
fn the_bounds_of_a_schedule_are_held() {
    let days = |days: std::ops::Range<u32>| {
        file(
            &days
                .map(|day| {
                    format!(
                        "  - {{ provision: quiet, change: enact, day: {day}, at: \"02:00\" }}\n"
                    )
                })
                .collect::<String>(),
        )
    };
    let loads = |name: &str, text: &str| {
        WorldPack::read(pack(name, text).path())
            .expect("reads")
            .load(WorldTime::EPOCH)
            .expect("loads");
    };
    loads("sched-most", &days(0..64));
    let many = refusal(&pack("sched-many", &days(0..65)));
    assert!(
        many.contains("scheduled lists at most 64 entries, not 65"),
        "{many}"
    );
    loads("sched-last-day", &days(36_500..36_501));
    let late = refusal(&pack("sched-late-day", &days(36_501..36_502)));
    assert!(
        late.contains("scheduled[0].day is 0 … 36500, not 36501"),
        "{late}"
    );
}

/// §3.7: a save stopped exactly at a scheduled instant, or one second short of it, resumes to the
/// uninterrupted history byte for byte.
#[test]
fn a_restart_at_or_just_before_a_scheduled_instant_continues_as_uninterrupted() {
    let scratch = pack("sched-restart", &file(ENACT_REPEAL));
    let world_pack = WorldPack::read(scratch.path()).expect("reads");
    let create = |save: &mineworld_test_support::Scratch| {
        let assembled = world_pack.assemble().expect("assembles");
        let backend = SqliteBackend::create(save, Durability::ProcessCrash).expect("creates");
        PersistentWorld::create(
            Box::new(backend),
            assembled.world,
            Creation {
                instance: 0x5eed_0000_0000_0000_0000_0000_0000_b0b0,
                pack: "governance-scheduled".to_owned(),
                at: WorldTime::EPOCH,
                facts: assembled.facts,
            },
        )
        .expect("created")
        .0
    };
    let end = WorldTime::from_seconds(6 * HOUR);
    let straight_save = mineworld_test_support::scratch!(empty "sched-straight");
    let mut straight = create(&straight_save);
    let straight_facts = straight.advance_to(end).expect("advances").into_events();
    for (name, stop) in [("at", 2 * HOUR), ("short", 2 * HOUR - 1)] {
        let save = mineworld_test_support::scratch!(empty name);
        let mut first = create(&save);
        let mut facts = first
            .advance_to(WorldTime::from_seconds(stop))
            .expect("advances")
            .into_events();
        drop(first);
        let backend: Box<dyn PersistenceBackend> =
            Box::new(SqliteBackend::open(&save, Durability::ProcessCrash).expect("opens"));
        let composed = world_pack.compose().expect("composes").world;
        let (mut second, _) = PersistentWorld::resume(backend, composed).expect("resumes");
        facts.extend(second.advance_to(end).expect("advances").into_events());
        assert_eq!(kinds(&facts), kinds(&straight_facts), "{name}");
        assert_eq!(
            serde_json::to_vec(&facts).expect("encodes"),
            serde_json::to_vec(&straight_facts).expect("encodes"),
            "stopped {name} the instant: the history equals the uninterrupted one"
        );
    }
    let _ = Change::Enact;
}
