//! A ballot says what the rule would do (PR BT-a, `ARC-412`): what a voter reads while a ballot is open, and that
//! the sentence means what the rule then does. Every expected text and amount is written by hand from the sentence,
//! never through the function under test.
//!
//! ```text
//! 06:00  ballot 1 opens; Alice, who has no job unless a test gives her one, reads its lines and votes yes at 06:01
//! 06:15  it closes, and the provision is enacted (or repealed)
//! 08:00  the shift begins; whoever comes late or never is charged, or offered to the manager
//! ```

mod support;

use mineworld_authoring::{
    Attached, AuthoredSection, ConfigurationContext, EntityClasses, Seeding,
};
use mineworld_contracts::{
    ActionId, ActionIntent, ActionRecord, ActionResult, EntityRole, EventEnvelope, Visibility,
    WordingRef,
};
use mineworld_employment::{EmploymentSystem, LateForShift, Penalize, WageDeductionDue, WageDue};
use mineworld_governance::{BallotId, Ballots, Choice, GovernanceSystem, Vote, register_effects};
use mineworld_kernel::{Emission, World};
use mineworld_presence::PerceptionProvider;
use mineworld_sdk::SystemPack;
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use serde::Deserialize;
use support::{GENESIS, HOUR, Town, compose, job, key, of};

const MINUTE: i64 = 60;
const READING: i64 = 6 * HOUR + 1;

const EIGHT_HOURS: &str =
    "{ employer: cafe-company, workplace: cafe, from: \"08:00\", until: \"16:00\", wage: 120 }";
const FORTY_MINUTES: &str =
    "{ employer: cafe-company, workplace: cafe, from: \"08:00\", until: \"08:40\", wage: 120 }";
const AT_THE_STREET: &str =
    "{ employer: cafe-company, workplace: street, from: \"08:00\", until: \"16:00\", wage: 120 }";
const MANAGER: &str = "{ employer: cafe-company, workplace: cafe, from: \"08:00\", until: \"16:00\", wage: 120, \
     manages: true }";

const ENACT: &str = "provisions:
  lateness-fines:
    title: Fines for lateness
    show_effects: true
    quorum: 1
    pass_permille: 501
    voting_minutes: 15
ballots:
  - { provision: lateness-fines, change: enact, day: 0, at: \"06:00\" }
";

/// Fines of 5 a minute, at most 300, while the provision is in force.
const FINES: &str = r#"{ "parameters": [
    { "while": "lateness-fines", "deduction_enabled": true, "per_late_minute": 5, "cap_per_shift": 300 } ] }"#;

/// The same, after 10 minutes' grace that holds with and without the provision.
const FINES_AFTER_GRACE: &str = r#"{ "parameters": [ { "grace_minutes": 10 },
    { "while": "lateness-fines", "deduction_enabled": true, "per_late_minute": 5, "cap_per_shift": 300 } ] }"#;

/// The café with governance and employment, these people employed, and nobody else.
fn town(jobs: &[(&str, &str)], section: &str, governance: &str) -> Town {
    register_effects(vec![Box::new(EmploymentSystem::default())]);
    let mut world = compose(true);
    world
        .install(GovernanceSystem)
        .expect("governance installs");
    let (mut world, keys, mut facts): (World, _, _) = Town::assemble(world, false);
    {
        let read = world.read();
        let seeding = Seeding::new(&read, &keys);
        for (person, yaml) in jobs {
            facts.extend(
                EmploymentSystem::seed(&seeding, keys[&key(person)], &job(yaml).expect("a job"))
                    .expect("seeded"),
            );
        }
        let decoded = serde_saphyr::with_deserializer_from_str(governance, |file| {
            GovernanceSystem::decode_configuration(file)
        })
        .expect("the configuration decodes");
        facts.extend(
            decoded
                .seed(
                    &seeding,
                    &ConfigurationContext::new(&EntityClasses::default(), &Attached::none()),
                )
                .expect("seeds"),
        );
    }
    let section: Section<EmploymentSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(section)).expect("decodes");
    let resolved = interactions::resolve(&section, &EntityClasses::default()).expect("resolves");
    facts.push(Emission::new::<SectionConfigured<EmploymentSystem>>(
        <EmploymentSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    ));
    let genesis = world.genesis(GENESIS, facts).expect("begins");
    Town {
        world,
        keys,
        genesis,
    }
}

/// The `ballots` record as `who` is disclosed it, or none.
fn ballots(town: &Town, who: &str) -> Option<serde_json::Value> {
    let me = town.id(who);
    GovernanceSystem
        .discloses(&town.world.read(), me, me)
        .into_iter()
        .find(|record| record.component_type().as_str() == "ballots")
        .map(|record| record.payload().clone())
}

/// The lines of the `n`th open ballot, read by `who`, with references written out: money as `$0.05`, a duration in
/// minutes, a place by its key.
fn lines(town: &Town, who: &str, n: usize) -> Vec<String> {
    let shown: Ballots =
        serde_json::from_value(ballots(town, who).expect("an open ballot")).expect("decodes");
    shown.0[n]
        .effects
        .iter()
        .map(|line| {
            let mut text = line.text().to_owned();
            for (index, reference) in line.refs().iter().enumerate() {
                let said = match reference {
                    WordingRef::Amount { value, unit } => {
                        assert_eq!(unit, "money");
                        format!("${}.{:02}", value / 100, value % 100)
                    }
                    WordingRef::Duration(seconds) => format!("{} minutes", seconds / 60),
                    WordingRef::Entity {
                        id,
                        role: EntityRole::Place,
                    } => town
                        .keys
                        .iter()
                        .find(|(_, known)| *known == id)
                        .map(|(key, _)| format!("the {key}"))
                        .expect("a known place"),
                    other => panic!("a ballot's line refers to {other:?}"),
                };
                text = text.replace(&format!("{{{index}}}"), &said);
            }
            text
        })
        .collect()
}

fn vote(town: &mut Town, who: &str, ballot: u32, at: i64) -> Vec<EventEnvelope> {
    let mut facts = town.advance(at);
    let intent = ActionIntent::new(
        ActionId::from_raw(1_000 + u64::from(ballot)),
        town.id(who),
        ActionRecord::new::<Vote>(
            serde_json::to_vec(&Vote::new(BallotId::new(ballot), Choice::Yes)).expect("encodes"),
        ),
        support::t(at),
    );
    let done = town
        .world
        .dispatch(&intent, support::t(at))
        .expect("dispatch answers");
    assert!(
        matches!(done.result(), ActionResult::Accepted { .. }),
        "{:?}",
        done.result()
    );
    facts.extend(done.events().iter().cloned());
    facts
}

/// Each deduction as (who, amount), in fact order.
fn deductions(town: &Town, facts: &[EventEnvelope]) -> Vec<(String, u64)> {
    of::<WageDeductionDue>(facts)
        .into_iter()
        .map(|(due, _)| (name(town, due.employee().entity_id()), due.amount()))
        .collect()
}

fn name(town: &Town, id: mineworld_contracts::EntityId) -> String {
    town.keys
        .iter()
        .find(|(_, known)| **known == id)
        .map(|(key, _)| key.as_str().to_owned())
        .expect("a known entity")
}

/// Meaning, without a grace. The sentence: 15 minutes late is 15 × $0.05 = $0.75. A missed eight-hour shift is
/// 480 × $0.05 = $24.00, so the cap: $3.00.
#[test]
fn without_a_grace_every_minute_counts_and_a_missed_shift_reaches_the_cap() {
    let mut town = town(
        &[("carol", EIGHT_HOURS), ("dave", EIGHT_HOURS)],
        FINES,
        ENACT,
    );
    town.advance(READING);
    let told = [
        "If it passes, for 2 employees at the cafe: a shift started late or missed costs $0.05 for each started \
         minute, at most $3.00 a shift.",
        "Now, for the same 2 employees: nothing is deducted for lateness.",
    ];
    assert_eq!(lines(&town, "alice", 0), told, "a voter without a job");
    assert_eq!(lines(&town, "carol", 0), told, "an employee reads the same");

    let mut facts = vote(&mut town, "alice", 1, 6 * HOUR + MINUTE);
    assert_eq!(lines(&town, "alice", 0), told, "still there after voting");
    facts.extend(town.advance(6 * HOUR + 16 * MINUTE));
    assert!(ballots(&town, "alice").is_none(), "gone at the close");
    facts.extend(town.walk("carol", "cafe", 8 * HOUR + 15 * MINUTE, 1));
    facts.extend(town.advance(17 * HOUR));
    assert_eq!(
        deductions(&town, &facts),
        [("carol".to_owned(), 75), ("dave".to_owned(), 300)]
    );
}

/// What lateness means where there is no fine: nothing is deducted, and pay is still lost, because the wage is paid by
/// the second worked. $1.20 an hour for eight hours is $9.60; without the first 15 minutes it is $9.30; a missed shift
/// earns nothing. No line may tell a voter otherwise (I-BT-3).
#[test]
fn without_a_fine_lateness_deducts_nothing_and_still_loses_pay() {
    let jobs = [
        ("bob", EIGHT_HOURS),
        ("carol", EIGHT_HOURS),
        ("dave", EIGHT_HOURS),
    ];
    let mut town = town(&jobs, FINES, ENACT);
    // Nobody votes, so the fine never comes into force.
    let mut facts = town.walk("carol", "cafe", 8 * HOUR + 15 * MINUTE, 1);
    facts.extend(town.advance(17 * HOUR));
    let late: Vec<String> = of::<LateForShift>(&facts)
        .into_iter()
        .map(|(late, _)| name(&town, late.employee().entity_id()))
        .collect();
    assert_eq!(late, ["carol", "dave"]);
    assert!(deductions(&town, &facts).is_empty());
    let wages: Vec<(String, u64)> = of::<WageDue>(&facts)
        .into_iter()
        .map(|(due, _)| (name(&town, due.employee().entity_id()), due.amount()))
        .collect();
    assert_eq!(wages, [("bob".to_owned(), 960), ("carol".to_owned(), 930)]);
}

/// Meaning, with a grace of 10 minutes. The sentence: 15 minutes late is 5 started minutes after the grace, $0.25,
/// not $0.75; exactly 10 minutes late is not more than 10, so nothing. A missed 40-minute shift is every minute of
/// it, 40 × $0.05 = $2.00, not the $1.50 that would be left after the grace.
#[test]
fn a_grace_is_not_charged_except_in_a_missed_shift() {
    let mut town = town(
        &[
            ("bob", EIGHT_HOURS),
            ("carol", EIGHT_HOURS),
            ("dave", FORTY_MINUTES),
        ],
        FINES_AFTER_GRACE,
        ENACT,
    );
    town.advance(READING);
    assert_eq!(
        lines(&town, "alice", 0),
        [
            "If it passes, for 3 employees at the cafe: a shift started more than 10 minutes late costs $0.05 for \
             each started minute after that, or for every minute of a missed shift, at most $3.00 a shift.",
            "Now, for the same 3 employees: nothing is deducted for lateness.",
        ]
    );
    let mut facts = vote(&mut town, "alice", 1, 6 * HOUR + MINUTE);
    facts.extend(town.walk("bob", "street", 7 * HOUR, 1));
    facts.extend(town.walk("bob", "cafe", 8 * HOUR + 10 * MINUTE, 2));
    facts.extend(town.walk("carol", "cafe", 8 * HOUR + 15 * MINUTE, 3));
    facts.extend(town.advance(17 * HOUR));
    assert_eq!(
        deductions(&town, &facts),
        [("carol".to_owned(), 25), ("dave".to_owned(), 200)]
    );
}

/// With a manager nothing is deducted by itself: the manager is offered up to what the sentence says. The manager is
/// not counted among the employees.
#[test]
fn where_there_is_a_manager_the_fine_is_theirs_to_make() {
    let mut town = town(
        &[
            ("alice", MANAGER),
            ("carol", EIGHT_HOURS),
            ("dave", FORTY_MINUTES),
        ],
        FINES_AFTER_GRACE,
        ENACT,
    );
    town.advance(READING);
    assert_eq!(
        lines(&town, "bob", 0),
        [
            "If it passes, for 2 employees at the cafe: for a shift started more than 10 minutes late, their \
             manager may deduct up to $0.05 for each started minute after that, or for every minute of a missed \
             shift, at most $3.00 a shift.",
            "Now, for the same 2 employees: nothing is deducted for lateness.",
        ]
    );
    let mut facts = vote(&mut town, "bob", 1, 6 * HOUR + MINUTE);
    facts.extend(town.walk("carol", "cafe", 8 * HOUR + 15 * MINUTE, 1));
    facts.extend(town.advance(9 * HOUR));
    assert_eq!(
        of::<LateForShift>(&facts).len(),
        2,
        "both were complained about"
    );
    assert_eq!(deductions(&town, &facts), [], "and nobody was charged");
    let mut offered: Vec<(String, u64)> = EmploymentSystem::default()
        .offers(&town.world.read(), town.id("alice"), None)
        .iter()
        .map(|offer| {
            let penalty: Penalize =
                serde_json::from_value(offer.payload().cloned().expect("complete"))
                    .expect("decodes");
            (
                name(&town, penalty.employee().entity_id()),
                penalty.amount(),
            )
        })
        .collect();
    offered.sort();
    assert_eq!(
        offered,
        [("carol".to_owned(), 25), ("dave".to_owned(), 200)]
    );
}

/// For a repeal the clauses change places: what passes is that nothing is deducted.
#[test]
fn a_repeal_says_the_fine_stands_now() {
    let governance = ENACT
        .replace(
            "show_effects: true",
            "show_effects: true\n    in_force: true",
        )
        .replace("change: enact", "change: repeal");
    let mut town = town(&[("carol", EIGHT_HOURS)], FINES, &governance);
    town.advance(READING);
    assert_eq!(
        lines(&town, "alice", 0),
        [
            "If it passes, for 1 employee at the cafe: nothing is deducted for lateness.",
            "Now, for the same employee: a shift started late or missed costs $0.05 for each started minute, at \
             most $3.00 a shift.",
        ]
    );
    let shown = ballots(&town, "alice").expect("an open ballot");
    assert_eq!(shown[0]["change"], "repeal");
}

/// Different terms at two workplaces: two groups, each with its own count and amount, the larger first.
#[test]
fn each_group_reads_its_own_count_and_amount() {
    let section = r#"{ "parameters": [
        { "while": "lateness-fines", "deduction_enabled": true, "per_late_minute": 5, "cap_per_shift": 300 } ],
      "regions": { "street": { "parameters": [ { "per_late_minute": 9 } ] } } }"#;
    let mut town = town(
        &[
            ("bob", AT_THE_STREET),
            ("carol", EIGHT_HOURS),
            ("dave", EIGHT_HOURS),
        ],
        section,
        ENACT,
    );
    town.advance(READING);
    assert_eq!(
        lines(&town, "alice", 0),
        [
            "If it passes, for 2 employees at the cafe: a shift started late or missed costs $0.05 for each \
             started minute, at most $3.00 a shift.",
            "Now, for the same 2 employees: nothing is deducted for lateness.",
            "If it passes, for 1 employee at the street: a shift started late or missed costs $0.09 for each \
             started minute, at most $3.00 a shift.",
            "Now, for the same employee: nothing is deducted for lateness.",
        ]
    );
}

/// What counts as a change is judged on what is said, and what is not said is admitted (§3.4's table).
#[test]
fn what_counts_as_a_change() {
    const SAME: &str =
        "If it passes, what is deducted for lateness stays the same for every employee.";
    const ALSO: &str = "It also changes rules that are not described here.";
    let read = |entries: &str| {
        let mut town = town(
            &[("carol", EIGHT_HOURS)],
            &format!("{{ \"parameters\": [ {entries} ] }}"),
            ENACT,
        );
        town.advance(READING);
        lines(&town, "alice", 0)
    };
    let fines = [
        "If it passes, for 1 employee at the cafe: a shift started late or missed costs $0.05 for each started \
         minute, at most $3.00 a shift.",
        "Now, for the same employee: nothing is deducted for lateness.",
    ];
    // An amount for a fine that is off before and after.
    assert_eq!(
        read(r#"{ "while": "lateness-fines", "per_late_minute": 5 }"#),
        [SAME]
    );
    // A fine of nothing is no fine.
    assert_eq!(
        read(r#"{ "while": "lateness-fines", "deduction_enabled": true, "per_late_minute": 0 }"#),
        [SAME]
    );
    // Where terms are posted is no rule for the staff.
    assert_eq!(
        read(r#"{ "while": "lateness-fines", "announce_topic": "staff.rules" }"#),
        [SAME]
    );
    // Thresholds and the window have no words, alone or beside a fine.
    for hidden in [
        "\"warning_at\": 1",
        "\"final_at\": 9",
        "\"window_days\": 30",
    ] {
        assert_eq!(
            read(&format!("{{ \"while\": \"lateness-fines\", {hidden} }}")),
            [SAME, ALSO],
            "{hidden}"
        );
    }
    assert_eq!(
        read(
            r#"{ "while": "lateness-fines", "deduction_enabled": true, "per_late_minute": 5, "cap_per_shift": 300,
                 "warning_at": 1 }"#
        ),
        [fines[0], fines[1], ALSO]
    );
    // `final_at` below `warning_at` is read as `warning_at` (3 here, before and after): nothing changes.
    assert_eq!(
        read(
            r#"{ "warning_at": 3, "final_at": 3 },
               { "while": "lateness-fines", "final_at": 2 }"#
        ),
        [SAME]
    );
    // The grace decides who is recorded as late, also where nothing is deducted, before or after.
    assert_eq!(
        read(r#"{ "while": "lateness-fines", "grace_minutes": 10 }"#),
        [SAME, ALSO]
    );
    let with_new_grace = read(
        r#"{ "while": "lateness-fines", "deduction_enabled": true, "per_late_minute": 5, "cap_per_shift": 300,
             "grace_minutes": 10 }"#,
    );
    assert_eq!(with_new_grace.len(), 3);
    assert_eq!(with_new_grace[2], ALSO);
    // With a fine before and after, both clauses tell the grace.
    let told = read(
        r#"{ "deduction_enabled": true, "per_late_minute": 5, "cap_per_shift": 300 },
           { "while": "lateness-fines", "grace_minutes": 10 }"#,
    );
    assert_eq!(told.len(), 2);
    assert!(told[0].contains("more than 10 minutes late"));
    assert!(told[1].contains("a shift started late or missed"));
}

/// A manager is never fined, but a new grace still decides whether they are recorded as late.
#[test]
fn a_change_for_the_manager_alone_is_not_hidden() {
    let mut town = town(
        &[("carol", MANAGER)],
        r#"{ "parameters": [ { "while": "lateness-fines", "deduction_enabled": true, "grace_minutes": 10 } ] }"#,
        ENACT,
    );
    town.advance(READING);
    assert_eq!(
        lines(&town, "alice", 0),
        [
            "If it passes, what is deducted for lateness stays the same for every employee.",
            "It also changes rules that are not described here.",
        ]
    );
}

/// The same with a fine before and after: for staff the clauses would tell the new grace, for a manager nothing does.
#[test]
fn a_managers_new_grace_is_not_described_even_beside_a_fine() {
    let section = r#"{ "parameters": [ { "deduction_enabled": true, "per_late_minute": 5, "cap_per_shift": 300 },
        { "while": "lateness-fines", "grace_minutes": 10 } ] }"#;
    let read = |jobs: &[(&str, &str)]| {
        let mut town = town(jobs, section, ENACT);
        town.advance(READING);
        lines(&town, "alice", 0)
    };
    const ALSO: &str = "It also changes rules that are not described here.";
    assert_eq!(
        read(&[("carol", MANAGER)]),
        [
            "If it passes, what is deducted for lateness stays the same for every employee.",
            ALSO
        ]
    );
    let with_staff = read(&[("carol", MANAGER), ("dave", EIGHT_HOURS)]);
    assert_eq!(with_staff.len(), 3);
    assert!(with_staff[0].starts_with("If it passes, for 1 employee at the cafe: "));
    assert!(with_staff[0].contains("more than 10 minutes late"));
    assert_eq!(with_staff[2], ALSO);
}

/// The section does not name the provision.
#[test]
fn a_provision_no_rule_names_says_so() {
    let mut town = town(
        &[("carol", EIGHT_HOURS)],
        r#"{ "parameters": [ { "deduction_enabled": true } ] }"#,
        ENACT,
    );
    town.advance(READING);
    assert_eq!(
        lines(&town, "alice", 0),
        ["No rule in this world is tied to it."]
    );
}

/// Another provision passes while the ballot is open: both lines follow what is true now.
#[test]
fn the_lines_are_live_while_the_ballot_is_open() {
    let governance = "provisions:
  lateness-fines: { show_effects: true, quorum: 1, pass_permille: 501, voting_minutes: 60 }
  higher-fines: { quorum: 1, pass_permille: 501, voting_minutes: 15 }
ballots:
  - { provision: lateness-fines, change: enact, day: 0, at: \"06:00\" }
  - { provision: higher-fines, change: enact, day: 0, at: \"06:05\" }
";
    let section = r#"{ "parameters": [ { "deduction_enabled": true, "per_late_minute": 2, "cap_per_shift": 300 },
        { "while": "higher-fines", "per_late_minute": 7 },
        { "while": "lateness-fines", "cap_per_shift": 600 } ] }"#;
    let mut town = town(&[("carol", EIGHT_HOURS)], section, governance);
    let expected = |minute: &str| {
        [
            format!(
                "If it passes, for 1 employee at the cafe: a shift started late or missed costs {minute} for each \
                 started minute, at most $6.00 a shift."
            ),
            format!(
                "Now, for the same employee: a shift started late or missed costs {minute} for each started \
                 minute, at most $3.00 a shift."
            ),
        ]
    };
    town.advance(READING);
    assert_eq!(lines(&town, "alice", 0), expected("$0.02"));
    vote(&mut town, "alice", 2, 6 * HOUR + 6 * MINUTE);
    town.advance(6 * HOUR + 21 * MINUTE);
    assert_eq!(lines(&town, "alice", 0), expected("$0.07"));
}

/// Switched off, the record is what it was: no key, not an empty one.
#[test]
fn switched_off_the_record_has_no_effects() {
    let mut town = town(
        &[("carol", EIGHT_HOURS)],
        FINES,
        &ENACT.replace("    show_effects: true\n", ""),
    );
    town.advance(READING);
    assert_eq!(
        ballots(&town, "alice"),
        Some(serde_json::json!([{
            "ballot": 1,
            "provision": "lateness-fines",
            "change": "enact",
            "closes_at": 22_500,
            "voted": false
        }]))
    );
}

/// Acceptance: a voter without a job reads the lines, the world is saved and restored before the close, the same
/// lines are read, the provision is enacted, and the next late shift is charged what the line said.
#[test]
fn a_restart_with_the_ballot_open_keeps_the_lines_and_their_promise() {
    let mut before = town(&[("carol", EIGHT_HOURS)], FINES_AFTER_GRACE, ENACT);
    before.advance(READING);
    let told = lines(&before, "alice", 0);
    let snapshot = before.world.snapshot().expect("a snapshot");
    let mut world = compose(true);
    world.install(GovernanceSystem).expect("installs");
    world.restore(snapshot).expect("restores");
    let mut resumed = Town {
        world,
        keys: before.keys.clone(),
        genesis: Vec::new(),
    };
    assert_eq!(lines(&resumed, "alice", 0), told);
    assert!(told[0].contains("more than 10 minutes late costs $0.05"));
    let mut facts = vote(&mut resumed, "alice", 1, 6 * HOUR + MINUTE);
    facts.extend(resumed.walk("carol", "cafe", 8 * HOUR + 15 * MINUTE, 1));
    assert_eq!(deductions(&resumed, &facts), [("carol".to_owned(), 25)]);
}
