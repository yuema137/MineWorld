//! Employment answers Provisions (`ARC-380`; `pr-gov-a-provisions.md` §3.3, C4), over the support café
//! with `governance` installed beside it. The script is the support day: Carol walks in late at 11:00,
//! Dave never comes and is complained about at 12:00, the shift's end.
//!
//! ```text
//! 11:00  Carol late       before the enactment: no deduction
//! 11:30  ballot 1 opens   Alice votes yes; closes 11:45 passed → provision-enacted → provision-applied
//! 12:00  Dave absent      after it: wage-deduction-due, caused by the complaint, 600 (capped)
//! 12:30  ballot 2 opens   repeal; Alice votes yes; closes 12:45 → provision-repealed → provision-lifted
//! day 1  12:00            Bob and Dave absent after the repeal: no deduction
//! ```

mod support;

use mineworld_authoring::{
    Attached, AuthoredSection, ConfigurationContext, EntityClasses, Seeding,
};
use mineworld_contracts::{
    ActionId, ActionIntent, ActionRecord, ActionResult, Causation, EntityId, EntityRole,
    EventEnvelope, Visibility, WordingRef,
};
use mineworld_employment::{
    EmploymentSystem, LateForShift, ProvisionApplied, ProvisionLifted, WHILE_UNDECLARED,
    WageDeductionDue,
};
use mineworld_governance::{BallotId, Choice, GovernanceSystem, ProvisionEnacted, Vote};
use mineworld_kernel::{Emission, KernelError, SystemIdentity, World};
use mineworld_sdk::SystemPack;
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use serde::Deserialize;
use support::{GENESIS, HOUR, PLACED, Town, compose, job, key, of, t};

const DAY: i64 = 86_400;

const GOVERNANCE: &str = "provisions:
  lateness-fines: { quorum: 1, pass_permille: 501, voting_minutes: 15 }
ballots:
  - { provision: lateness-fines, change: enact, day: 0, at: \"11:30\" }
  - { provision: lateness-fines, change: repeal, day: 0, at: \"12:30\" }
";

/// Off, and on while `lateness-fines` is in force.
const FINES: &str = r#"{ "parameters": [ { "deduction_enabled": false },
    { "while": "lateness-fines", "deduction_enabled": true } ] }"#;

fn section_fact(section: &str) -> Emission {
    let section: Section<EmploymentSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(section)).expect("decodes");
    let classes = EntityClasses::default();
    let resolved = interactions::resolve(&section, &classes).expect("resolves");
    Emission::new::<SectionConfigured<EmploymentSystem>>(
        <EmploymentSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    )
}

/// The café with governance: every job seeded, then the two configured facts — the section's first
/// when `section_first`, as a world whose `configure:` lists employment before governance states them.
fn town(section: &str, governance: &str, section_first: bool) -> Result<Town, KernelError> {
    let mut world = compose(true);
    world
        .install(GovernanceSystem)
        .expect("governance installs: it depends on nothing");
    let (mut world, keys, mut facts): (World, _, _) = Town::assemble(world, false);
    let configured = {
        let read = world.read();
        let seeding = Seeding::new(&read, &keys);
        for (person, _) in PLACED {
            facts.extend(
                EmploymentSystem::seed(
                    &seeding,
                    keys[&key(person)],
                    &job(support::JOB).expect("a job"),
                )
                .expect("seeded"),
            );
        }
        let decoded = serde_saphyr::with_deserializer_from_str(governance, |file| {
            GovernanceSystem::decode_configuration(file)
        })
        .expect("the configuration decodes");
        decoded
            .seed(
                &seeding,
                &ConfigurationContext::new(&EntityClasses::default(), &Attached::none()),
            )
            .expect("seeds")
    };
    if section_first {
        facts.push(section_fact(section));
        facts.extend(configured);
    } else {
        facts.extend(configured);
        facts.push(section_fact(section));
    }
    let genesis = world.genesis(GENESIS, facts)?;
    Ok(Town {
        world,
        keys,
        genesis,
    })
}

fn vote(town: &mut Town, ballot: u32, at: i64, id: u64) -> Vec<EventEnvelope> {
    let mut facts = town.advance(at);
    let intent = ActionIntent::new(
        ActionId::from_raw(id),
        town.id("alice"),
        ActionRecord::new::<Vote>(
            serde_json::to_vec(&Vote::new(BallotId::new(ballot), Choice::Yes)).expect("encodes"),
        ),
        t(at),
    );
    let done = town
        .world
        .dispatch(&intent, t(at))
        .expect("dispatch answers");
    assert!(
        matches!(done.result(), ActionResult::Accepted { .. }),
        "{:?}",
        done.result()
    );
    facts.extend(done.events().iter().cloned());
    facts
}

/// The support day with both ballots voted through, then day 1 to 13:00.
fn two_days(section: &str) -> (Town, Vec<EventEnvelope>) {
    let mut town = town(section, GOVERNANCE, false).expect("begins");
    let mut facts = town.walk("bob", "street", 10 * HOUR, 1);
    facts.extend(town.walk("carol", "cafe", 11 * HOUR, 2));
    facts.extend(vote(&mut town, 1, 11 * HOUR + 31 * 60, 3));
    facts.extend(vote(&mut town, 2, 12 * HOUR + 31 * 60, 4));
    facts.extend(town.advance(DAY + 13 * HOUR));
    (town, facts)
}

/// Each deduction as (instant, amount).
fn deductions(facts: &[EventEnvelope]) -> Vec<(i64, u64)> {
    of::<WageDeductionDue>(facts)
        .into_iter()
        .map(|(due, envelope)| (envelope.at().seconds(), due.amount()))
        .collect()
}

#[test]
fn a_lateness_costs_money_only_while_the_provision_is_in_force() {
    let (_, facts) = two_days(FINES);
    let late: Vec<i64> = of::<LateForShift>(&facts)
        .iter()
        .map(|(_, envelope)| envelope.at().seconds())
        .collect();
    assert_eq!(
        late,
        [11 * HOUR, 12 * HOUR, DAY + 12 * HOUR, DAY + 12 * HOUR],
        "Carol before, Dave after the enactment; Bob and Dave after the repeal"
    );
    assert_eq!(
        deductions(&facts),
        [(12 * HOUR, 600)],
        "only Dave's absence, between enactment and repeal, costs"
    );
    // The cause chain: late-for-shift → wage-deduction-due, with provision-applied earlier in the log,
    // itself caused by governance's provision-enacted.
    let (_, due) = &of::<WageDeductionDue>(&facts)[0];
    let (_, dave) = &of::<LateForShift>(&facts)[1];
    assert_eq!(*due.caused_by(), Causation::Event(dave.id()));
    let applied = of::<ProvisionApplied>(&facts);
    assert_eq!(applied.len(), 1);
    let (applied_fact, applied) = &applied[0];
    assert_eq!(applied_fact.provision().as_str(), "lateness-fines");
    assert!(applied.id() < due.id(), "applied before the deduction");
    let (_, enacted) = &of::<ProvisionEnacted>(&facts)[0];
    assert_eq!(*applied.caused_by(), Causation::Event(enacted.id()));
    assert_eq!(*applied.visibility(), Visibility::SystemInternal);
    assert_eq!(of::<ProvisionLifted>(&facts).len(), 1);
}

/// Specificity first: an actor-scoped unconditional entry keeps everybody exempt while the provision is
/// in force; a conditional entry naming the same role reaches them.
#[test]
fn precedence_is_specificity_first_then_condition() {
    let exempt = r#"{ "parameters": [ { "actor": "person", "deduction_enabled": false },
        { "while": "lateness-fines", "deduction_enabled": true } ] }"#;
    assert!(deductions(&two_days(exempt).1).is_empty());
    let reached = r#"{ "parameters": [ { "actor": "person", "deduction_enabled": false },
        { "while": "lateness-fines", "actor": "person", "deduction_enabled": true } ] }"#;
    assert_eq!(deductions(&two_days(reached).1), [(12 * HOUR, 600)]);
}

/// A section that does not name the provision answers nothing: no provision-applied, no deduction.
#[test]
fn a_provision_the_section_does_not_name_is_not_answered() {
    let (_, facts) = two_days(r#"{ "parameters": [ { "per_late_minute": 5 } ] }"#);
    assert_eq!(
        of::<ProvisionEnacted>(&facts).len(),
        1,
        "governance enacted it"
    );
    assert!(of::<ProvisionApplied>(&facts).is_empty());
    assert!(deductions(&facts).is_empty());
}

/// An id governance does not declare is the author's error at genesis, whichever genesis fact comes
/// second, naming the id and the nearest declared one.
#[test]
fn an_undeclared_while_id_is_refused_at_genesis_in_either_order() {
    let typo = r#"{ "parameters": [ { "while": "lateness-fine", "deduction_enabled": true } ] }"#;
    for section_first in [true, false] {
        match town(typo, GOVERNANCE, section_first) {
            Err(KernelError::InvalidGenesisContent {
                system,
                subject,
                code,
                detail,
                ..
            }) => {
                assert_eq!(system, EmploymentSystem::ID);
                assert_eq!(subject.as_str(), "lateness-fine");
                assert_eq!(code, WHILE_UNDECLARED);
                assert!(
                    detail.contains("nearest declared: lateness-fines"),
                    "{detail}"
                );
            }
            Err(other) => panic!("section first {section_first}: {other:?}"),
            Ok(_) => panic!("section first {section_first}: accepted"),
        }
    }
    town(FINES, GOVERNANCE, true).expect("a declared id begins in either order");
}

/// The section names `while:`, so it requires governance; one without does not.
#[test]
fn a_section_naming_while_requires_governance() {
    let section: Section<EmploymentSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(FINES)).expect("decodes");
    assert_eq!(
        <EmploymentSystem as InteractionSection>::requires(&section),
        [GovernanceSystem::ID]
    );
    assert!(<EmploymentSystem as InteractionSection>::requires(&Section::empty()).is_empty());
}

/// The in-force set fails closed (review of #706, item 3): a world whose `employment-provisions` record
/// cannot be decoded refuses to reduce the next lateness rather than read it as "nothing in force" — a
/// deduction never applies, or fails to apply, because a record could not be read.
#[test]
fn an_unreadable_in_force_record_is_an_error_not_an_empty_set() {
    let mut town = town(FINES, GOVERNANCE, false).expect("begins");
    town.walk("bob", "street", 10 * HOUR, 1);
    let mut snapshot =
        serde_json::to_value(town.world.snapshot().expect("a snapshot")).expect("encodes");
    let mut corrupted = 0;
    for process in snapshot["time"]["processes"]
        .as_array_mut()
        .expect("the processes")
    {
        if process.to_string().contains("employment-provisions") {
            process["state"] = serde_json::json!([110, 111, 116, 32, 106, 115, 111, 110]);
            corrupted += 1;
        }
    }
    assert_eq!(corrupted, 1, "one employment-provisions process");
    let mut world = compose(true);
    world.install(GovernanceSystem).expect("installs");
    world
        .restore(serde_json::from_value(snapshot).expect("decodes"))
        .expect("restores");
    let mut corrupt = Town {
        world,
        keys: town.keys.clone(),
        genesis: Vec::new(),
    };
    // Carol walks in late at 11:00: the complaint needs the parameters, which need the in-force set.
    let place = mineworld_contracts::PlaceId::new(
        corrupt.id("cafe"),
        mineworld_contracts::EntityType::Place,
    )
    .expect("a place");
    let _ = corrupt.advance(11 * HOUR);
    let intent = ActionIntent::new(
        ActionId::from_raw(2),
        corrupt.id("carol"),
        ActionRecord::new::<mineworld_movement::Move>(
            serde_json::to_vec(&mineworld_movement::Move::new(
                mineworld_contracts::Location::in_place(place).with_local(
                    mineworld_contracts::LocalPosition::on_ground(
                        mineworld_contracts::Millimetres::new(500),
                        mineworld_contracts::Millimetres::new(500),
                    ),
                ),
            ))
            .expect("encodes"),
        ),
        t(11 * HOUR),
    );
    let answered = corrupt.world.dispatch(&intent, t(11 * HOUR));
    let refused = match answered {
        Err(error) => format!("{error:?}"),
        Ok(done) => format!("{:?}", done.result()),
    };
    assert!(
        refused.contains("ProcessNotRunning"),
        "the unreadable record is an explicit error: {refused}"
    );
}

/// `lateness-fines` in force when the world begins, with no ballot (#769).
const IN_FORCE: &str = "provisions:
  lateness-fines: { in_force: true, quorum: 1, pass_permille: 501, voting_minutes: 15 }
";

/// `lateness-fines` out of force, enacted by a ballot from 00:30 (closing 00:45), before the first shift.
const ENACTED_EARLY: &str = "provisions:
  lateness-fines: { quorum: 1, pass_permille: 501, voting_minutes: 15 }
ballots:
  - { provision: lateness-fines, change: enact, day: 0, at: \"00:30\" }
";

/// The support day after genesis: Bob leaves at 10:00, Carol walks in late at 11:00, Dave never comes.
fn the_day(town: &mut Town) -> Vec<EventEnvelope> {
    let mut facts = town.walk("bob", "street", 10 * HOUR, 1);
    facts.extend(town.walk("carol", "cafe", 11 * HOUR, 2));
    facts.extend(town.advance(13 * HOUR));
    facts
}

/// #769: a provision declared in force at genesis applies from the first shift, answered by the same
/// `provision-applied` an enactment gets, once, whichever genesis fact comes second, and it costs exactly
/// what the same provision enacted before the shift costs.
#[test]
fn a_provision_in_force_at_genesis_applies_from_the_first_shift_in_either_order() {
    for section_first in [true, false] {
        let mut town = town(FINES, IN_FORCE, section_first).expect("begins");
        let applied = of::<ProvisionApplied>(&town.genesis);
        assert_eq!(
            applied.len(),
            1,
            "answered once at genesis (section first: {section_first})"
        );
        assert_eq!(applied[0].0.provision().as_str(), "lateness-fines");
        assert!(
            matches!(applied[0].1.caused_by(), Causation::Event(_)),
            "caused by the genesis fact reduced second"
        );
        let facts = the_day(&mut town);
        assert_eq!(
            deductions(&facts),
            [(11 * HOUR, 600), (12 * HOUR, 600)],
            "Carol's and Dave's latenesses on the first shift cost (section first: {section_first})"
        );
    }
    let mut enacted = town(FINES, ENACTED_EARLY, false).expect("begins");
    let mut facts = vote(&mut enacted, 1, 31 * 60, 9);
    facts.extend(the_day(&mut enacted));
    assert_eq!(of::<ProvisionApplied>(&facts).len(), 1);
    assert_eq!(
        deductions(&facts),
        [(11 * HOUR, 600), (12 * HOUR, 600)],
        "the same costs as in force from genesis"
    );
}

/// #769: the genesis-in-force provision survives a restart — the world is snapshotted after genesis and
/// before any lateness, restored into a fresh composition, and the first shift's latenesses still cost.
#[test]
fn a_provision_in_force_at_genesis_survives_a_restart() {
    let town = town(FINES, IN_FORCE, false).expect("begins");
    let snapshot = town.world.snapshot().expect("a snapshot");
    let mut world = compose(true);
    world.install(GovernanceSystem).expect("installs");
    world.restore(snapshot).expect("restores");
    let mut resumed = Town {
        world,
        keys: town.keys.clone(),
        genesis: Vec::new(),
    };
    let facts = the_day(&mut resumed);
    assert_eq!(deductions(&facts), [(11 * HOUR, 600), (12 * HOUR, 600)]);
}

/// A provision out of force at genesis states nothing at genesis, as before #769.
#[test]
fn a_provision_out_of_force_at_genesis_is_not_applied_at_genesis() {
    let town = town(FINES, ENACTED_EARLY, true).expect("begins");
    assert!(of::<ProvisionApplied>(&town.genesis).is_empty());
}

/// FR-1 C4 (`ARC-396`, principle 2): the deduction names the provision that made lateness cost money, in its
/// payload (schema 2, M12) and in employment's wording of it — for the one docked and for anybody else — and the
/// complaint is worded at the workplace. Expected texts written by hand from the payloads (test rules §25).
#[test]
fn a_deduction_names_its_rule_and_is_worded_from_each_side() {
    let (town, facts) = two_days(FINES);
    let (due, envelope) = of::<WageDeductionDue>(&facts)
        .into_iter()
        .next()
        .expect("Dave's deduction");
    assert_eq!(due.rule().map(|rule| rule.as_str()), Some("lateness-fines"));
    assert_eq!(due.late_by(), 4 * HOUR as u64, "absent: the shift's length");
    let raw: serde_json::Value =
        serde_json::from_slice(envelope.payload().payload()).expect("JSON");
    assert_eq!(raw["rule"], "lateness-fines");
    assert_eq!(envelope.payload().schema_version().get(), 2);

    let read = town.world.read();
    let word = |observer| {
        EmploymentSystem::default()
            .word_fact(&envelope, town.id(observer), &read)
            .expect("worded")
    };
    let dave = word("dave");
    assert_eq!(
        dave.text(),
        "My employer deducted {0} from my pay for being {1} late for my shift on {2}."
    );
    assert_eq!(
        dave.refs(),
        &[
            WordingRef::Amount {
                value: 600,
                unit: "money".to_owned()
            },
            WordingRef::Duration(4 * 3_600),
            WordingRef::Instant(t(12 * HOUR - 4 * HOUR)),
        ]
    );
    let rule = dave.rule().expect("the rule");
    assert_eq!(
        (rule.provision.as_str(), rule.title.as_str()),
        ("lateness-fines", "lateness-fines"),
        "no title is configured, so the id stands in"
    );
    let alice = word("alice");
    assert_eq!(
        alice.text(),
        "{0}'s pay was docked {1} for being {2} late for a shift on {3}."
    );
    assert_eq!(
        alice.refs()[0],
        WordingRef::Entity {
            id: town.id("dave"),
            role: EntityRole::Person
        }
    );

    // The complaint about Carol, to Carol: at the workplace, the café, by reference.
    let (_, carol_late) = of::<LateForShift>(&facts)
        .into_iter()
        .next()
        .expect("Carol's lateness");
    let carol = EmploymentSystem::default()
        .word_fact(&carol_late, town.id("carol"), &read)
        .expect("worded");
    assert_eq!(carol.text(), "I was {0} late for my shift at {1}.");
    assert_eq!(
        carol.refs()[1],
        WordingRef::Entity {
            id: town.id("cafe"),
            role: EntityRole::Place
        }
    );
    // I-FR-5: no id, name or number with a reference kind is spelled into a text.
    for wording in [&dave, &alice, &carol] {
        let bare: String = wording
            .text()
            .split(['{', '}'])
            .enumerate()
            .filter(|(index, _)| index % 2 == 0)
            .map(|(_, part)| part)
            .collect();
        assert!(
            !bare.chars().any(|c| c.is_ascii_digit()),
            "{}",
            wording.text()
        );
        assert!(!bare.contains("Dave") && !bare.contains("cafe-company"));
    }
}

/// A schema-1-shaped payload (no `rule`, no `late_by`) still decodes into the schema-2 type.
#[test]
fn a_schema_one_deduction_payload_decodes_with_no_rule() {
    let v1 = serde_json::json!({
        "employee": { "entity": "11", "entity_type": "person" },
        "employer": { "entity": "48", "entity_type": "organization" },
        "amount": 165,
        "shift": 39_600
    });
    let due: WageDeductionDue = serde_json::from_value(v1).expect("decodes");
    assert_eq!((due.rule(), due.late_by(), due.amount()), (None, 0, 165));
}

// ── FR-1 C5: an employer posts the terms of a provision (`ARC-396` §6) ─────────────────────────────────────────

const NOTICES: &str = "topics:
  staff.rules:
    body: text
    publishers: []
    valid_for: { min: \"1h\", max: \"48h\" }
    per_day: 4
";

/// Two provisions, each enacted by a ballot at 09:00 / 09:30 and the first repealed at 12:30.
const TWO_PROVISIONS: &str = "provisions:
  lateness-fines: { title: Fines for lateness, quorum: 1, pass_permille: 501, voting_minutes: 15 }
  strict-grace: { title: Strict grace, quorum: 1, pass_permille: 501, voting_minutes: 15 }
ballots:
  - { provision: lateness-fines, change: enact, day: 0, at: \"09:00\" }
  - { provision: strict-grace, change: enact, day: 0, at: \"09:30\" }
  - { provision: lateness-fines, change: repeal, day: 0, at: \"12:30\" }
";

/// Terms posted on staff.rules; fines at 5 a started minute (cap 300) while `lateness-fines` holds — 9 at the
/// street, where Carol works (a region: two term sets, C2) — and no grace while `strict-grace` holds.
const ANNOUNCED: &str = r#"{ "parameters": [
    { "deduction_enabled": false, "grace_minutes": 5, "announce_topic": "staff.rules" },
    { "while": "lateness-fines", "deduction_enabled": true, "per_late_minute": 5, "cap_per_shift": 300 },
    { "while": "strict-grace", "grace_minutes": 0 } ],
  "regions": { "street": { "parameters": [ { "per_late_minute": 9 } ] } } }"#;

/// The support café with governance and notices; Carol works at the street; everybody subscribes to staff.rules.
fn announcing_town() -> Town {
    announcing_town_of(TWO_PROVISIONS, ANNOUNCED, "staff.rules", None)
}

/// The same town with other provisions, terms and topic, and `manager` managing the café.
fn announcing_town_of(provisions: &str, section: &str, topic: &str, manager: Option<&str>) -> Town {
    use mineworld_notices::{NoticesSystem, Subscribe, TopicId};

    let mut world = compose(true);
    world
        .install(GovernanceSystem)
        .expect("governance installs");
    world
        .install(NoticesSystem::default())
        .expect("notices installs");
    let (mut world, keys, mut facts): (World, _, _) = Town::assemble(world, false);
    let carol_job = support::JOB.replace("workplace: cafe", "workplace: street");
    {
        let read = world.read();
        let seeding = Seeding::new(&read, &keys);
        for (person, _) in PLACED {
            let job = if person == "carol" {
                carol_job.clone()
            } else if manager == Some(person) {
                support::JOB.replace("wage: 120", "manages: true, wage: 120")
            } else {
                support::JOB.to_owned()
            };
            facts.extend(
                EmploymentSystem::seed(&seeding, keys[&key(person)], &job_of(&job))
                    .expect("seeded"),
            );
        }
        let (classes, attached) = (EntityClasses::default(), Attached::none());
        let context = ConfigurationContext::new(&classes, &attached);
        let governance = serde_saphyr::with_deserializer_from_str(provisions, |file| {
            GovernanceSystem::decode_configuration(file)
        })
        .expect("governance decodes");
        facts.extend(governance.seed(&seeding, &context).expect("seeds"));
        let notices = serde_saphyr::with_deserializer_from_str(
            &NOTICES.replace("staff.rules", topic),
            |file| NoticesSystem::decode_configuration(file),
        )
        .expect("notices decodes");
        facts.extend(notices.seed(&seeding, &context).expect("seeds"));
    }
    facts.push(section_fact(section));
    let genesis = world.genesis(GENESIS, facts).expect("begins");
    let mut town = Town {
        world,
        keys,
        genesis,
    };
    for (n, (person, _)) in PLACED.iter().enumerate() {
        let intent = ActionIntent::new(
            ActionId::from_raw(100 + n as u64),
            town.id(person),
            ActionRecord::new::<Subscribe>(
                serde_json::to_vec(&Subscribe::new(TopicId::new(topic).expect("a topic")))
                    .expect("encodes"),
            ),
            t(60),
        );
        let done = town
            .world
            .dispatch(&intent, t(60))
            .expect("dispatch answers");
        assert!(
            matches!(done.result(), ActionResult::Accepted { .. }),
            "{:?}",
            done.result()
        );
    }
    town
}

fn job_of(yaml: &str) -> mineworld_employment::AuthoredJob {
    job(yaml).expect("a job")
}

/// A-2, C2, C3 and M11: each bound employee perceives one standing notice with their own resolved numbers; a
/// second provision stands beside the first; repealing the first withdraws only its notices, and the standing
/// notice outlives the topic's `valid_for`.
#[test]
fn an_employer_posts_each_groups_terms_and_withdraws_them_on_repeal() {
    use mineworld_notices::{NoticePublished, NoticeWithdrawn, Publisher, board};

    let mut town = announcing_town();
    let mut facts = vote(&mut town, 1, 9 * HOUR + 1, 3);
    facts.extend(vote(&mut town, 2, 9 * HOUR + 31 * 60, 4));
    facts.extend(town.advance(10 * HOUR));
    let posted: Vec<(NoticePublished, EventEnvelope)> = of::<NoticePublished>(&facts);
    let standing: Vec<_> = posted
        .iter()
        .filter(|(published, _)| published.notice().standing().is_some())
        .collect();
    let keys: Vec<&str> = standing
        .iter()
        .map(|(published, _)| published.notice().standing().expect("standing"))
        .collect();
    assert_eq!(
        keys,
        [
            "lateness-fines.1",
            "lateness-fines.2",
            "strict-grace.1",
            "strict-grace.2"
        ],
        "one notice per term set (the café's, the street's), for each provision"
    );
    // The notice's audience (the fact also lists its publisher, the employer, who is nobody's perceiver).
    let audience = |index: usize| -> Vec<EntityId> {
        let (published, envelope) = standing[index];
        let mut people: Vec<EntityId> = published
            .notice()
            .audience()
            .iter()
            .map(|person| person.entity_id())
            .collect();
        people.sort();
        if let Visibility::Entities(set) = envelope.visibility() {
            assert!(people.iter().all(|person| set.contains(person)));
        }
        people
    };
    let mut cafe = vec![town.id("alice"), town.id("bob"), town.id("dave")];
    cafe.sort();
    assert_eq!(audience(0), cafe, "the café's term set");
    assert_eq!(
        audience(1),
        vec![town.id("carol")],
        "Carol's own numbers, and only hers"
    );
    let worded = |index: usize, observer: &str| {
        mineworld_notices::NoticesSystem::default()
            .word_fact(&standing[index].1, town.id(observer), &town.world.read())
            .expect("worded")
    };
    let carol = worded(1, "carol");
    assert_eq!(
        carol.text(),
        "Posted on staff.rules: My employer's rule: while \"Fines for lateness\" is in force, a shift started \
         more than {2} late costs {0} for each started minute after that, or for every minute of a missed shift, at \
         most {1} a shift."
    );
    assert_eq!(
        carol.refs(),
        &[
            WordingRef::Amount {
                value: 9,
                unit: "money".to_owned()
            },
            WordingRef::Amount {
                value: 300,
                unit: "money".to_owned()
            },
            WordingRef::Duration(5 * 60),
        ],
        "her resolved terms: 9 a minute at the street, the 300 cap, 5 minutes' grace"
    );
    assert_eq!(
        worded(0, "alice").refs()[0],
        WordingRef::Amount {
            value: 5,
            unit: "money".to_owned()
        }
    );

    // Both provisions' notices stand at once, past the topic's 48 h; repealing the first withdraws only its own.
    facts = vote(&mut town, 3, 12 * HOUR + 31 * 60, 5);
    facts.extend(town.advance(13 * HOUR));
    let withdrawn: Vec<String> = of::<NoticeWithdrawn>(&facts)
        .into_iter()
        .filter_map(|(gone, _)| gone.notice().standing().map(str::to_owned))
        .collect();
    assert_eq!(withdrawn, ["lateness-fines.1", "lateness-fines.2"]);
    let lifted: Vec<_> = of::<NoticePublished>(&facts)
        .into_iter()
        .filter(|(published, _)| published.notice().standing().is_none())
        .collect();
    assert_eq!(
        lifted.len(),
        1,
        "one notice that the rule no longer applies"
    );
    town.advance(4 * DAY);
    let read = town.world.read();
    let state = board(&read).expect("a board");
    let still: Vec<&str> = state
        .current(read.at())
        .filter_map(|notice| notice.standing())
        .collect();
    assert_eq!(
        still,
        ["strict-grace.1", "strict-grace.2"],
        "M11: standing past valid_for, until withdrawn"
    );
    let employer = match state
        .current(read.at())
        .next()
        .expect("a notice")
        .publisher()
    {
        Publisher::Organization(employer) => employer,
        Publisher::Person(_) => panic!("an employer's notice"),
    };
    assert_eq!(employer.entity_id(), town.id("cafe-company"));
}

/// PR BT-a: the longest notice there can be — an 80-byte title, a manager, a grace, and a topic of 64 bytes or of 4 —
/// is read whole, with every number, both when it is posted and when it is taken down.
#[test]
fn the_longest_notice_is_read_whole_posted_and_withdrawn() {
    use mineworld_notices::{NoticePublished, NoticeWithdrawn, NoticesSystem};

    let title = "T".repeat(80);
    for topic in ["t".repeat(64), "work".to_owned()] {
        let mut town = announcing_town_of(
            &TWO_PROVISIONS.replace("Fines for lateness", &title),
            &ANNOUNCED.replace("staff.rules", &topic),
            &topic,
            Some("alice"),
        );
        let mut facts = vote(&mut town, 1, 9 * HOUR + 1, 3);
        facts.extend(vote(&mut town, 3, 12 * HOUR + 31 * 60, 5));
        facts.extend(town.advance(13 * HOUR));
        let read = town.world.read();
        let word = |fact: &EventEnvelope| {
            NoticesSystem::default()
                .word_fact(fact, town.id("dave"), &read)
                .expect("worded")
        };
        let posted = of::<NoticePublished>(&facts)
            .into_iter()
            .find(|(published, _)| published.notice().standing() == Some("lateness-fines.1"))
            .expect("posted");
        let gone = of::<NoticeWithdrawn>(&facts)
            .into_iter()
            .next()
            .expect("taken down");
        let clause = "for a shift started more than {2} late, my manager may deduct up to {0} for each started \
                      minute after that, or for every minute of a missed shift, at most {1} a shift.";
        for (wording, frame) in [
            (word(&posted.1), format!("Posted on {topic}: ")),
            (
                word(&gone.1),
                format!("A notice on {topic} was taken down: "),
            ),
        ] {
            assert!(wording.text().starts_with(&frame), "{wording}");
            assert!(wording.text().ends_with(clause), "{wording}");
            assert_eq!(wording.refs().len(), 3);
            assert_eq!(
                wording.text().contains("TT…\" is in force"),
                topic == "work",
                "a title only where there is room for one: {wording}"
            );
        }
    }
}

/// A provision that changes how much a shift makes is told in a notice of its own (`ARC-386` §23): to everybody whose
/// job makes goods, the manager too, beside the notice about lateness. A scheduled change (`ARC-385`), with no ballot,
/// is told like a voted one, and so is its end.
#[test]
fn an_employer_posts_how_much_a_shift_makes_and_takes_it_down() {
    use mineworld_notices::{NoticePublished, NoticeWithdrawn};

    let provisions = "provisions:
  short-shifts: { title: Short shifts, quorum: 1, pass_permille: 501, voting_minutes: 15 }
scheduled:
  - { provision: short-shifts, change: enact, day: 0, at: \"09:00\" }
  - { provision: short-shifts, change: repeal, day: 0, at: \"12:30\" }
";
    let section = r#"{ "parameters": [ { "announce_topic": "staff.rules" },
        { "while": "short-shifts", "deduction_enabled": true, "per_late_minute": 5, "cap_per_shift": 300,
          "produce_permille": 500 } ] }"#;
    let mut town = announcing_town_of(provisions, section, "staff.rules", Some("bob"));
    let told =
        |town: &Town, facts: &[EventEnvelope]| -> Vec<(Option<String>, Vec<EntityId>, String)> {
            of::<NoticePublished>(facts)
                .into_iter()
                .map(|(published, envelope)| {
                    let notice = published.notice();
                    let audience = notice.audience().iter().map(|one| one.entity_id());
                    let observer = notice
                        .audience()
                        .iter()
                        .next()
                        .expect("somebody")
                        .entity_id();
                    let worded = mineworld_notices::NoticesSystem::default()
                        .word_fact(&envelope, observer, &town.world.read())
                        .expect("worded");
                    (
                        notice.standing().map(str::to_owned),
                        audience.collect(),
                        worded.text().to_owned(),
                    )
                })
                .collect()
        };
    let people = |town: &Town, names: &[&str]| -> Vec<EntityId> {
        let mut ids: Vec<EntityId> = names.iter().map(|name| town.id(name)).collect();
        ids.sort();
        ids
    };

    let facts = town.advance(10 * HOUR);
    let posted = told(&town, &facts);
    assert_eq!(posted.len(), 2, "{posted:?}");
    let (key, audience, _) = &posted[0];
    assert_eq!(key.as_deref(), Some("short-shifts.1"), "lateness first");
    assert_eq!(*audience, people(&town, &["alice", "carol", "dave"]));
    let (key, audience, text) = &posted[1];
    assert_eq!(key.as_deref(), Some("short-shifts.2"));
    assert_eq!(
        *audience,
        people(&town, &["alice", "bob", "carol", "dave"]),
        "Bob manages: he is never fined, and his shifts make less too"
    );
    assert_eq!(
        text,
        "Posted on staff.rules: My employer's rule: while \"Short shifts\" is in force, each shift that ends makes 50% \
         of its usual goods, rounded down for each kind."
    );

    let facts = town.advance(13 * HOUR);
    let down: Vec<String> = of::<NoticeWithdrawn>(&facts)
        .into_iter()
        .filter_map(|(gone, _)| gone.notice().standing().map(str::to_owned))
        .collect();
    assert_eq!(down, ["short-shifts.1", "short-shifts.2"]);
    let over = told(&town, &facts);
    assert_eq!(over.len(), 1, "{over:?}");
    assert_eq!(over[0].1, people(&town, &["alice", "bob", "carol", "dave"]));
    assert!(
        over[0]
            .2
            .ends_with("rule under \"Short shifts\" no longer applies.")
    );
}

// ---- `produce_permille` (`ARC-386`; `pr-g20-a2-produce-permille.md` §3) -------------------------------------

/// Each `items-produced` line of a day, as (item, count), in fact order.
fn produced(town: &Town, facts: &[EventEnvelope]) -> Vec<(&'static str, u32)> {
    of::<mineworld_inventory::ItemsProduced>(facts)
        .into_iter()
        .map(|(event, _)| {
            let name = if event.item() == town.item("coffee") {
                "coffee"
            } else {
                "croissant"
            };
            (name, event.count())
        })
        .collect()
}

/// §3.2: a static `produce_permille` scales each prorated count, rounded down; a kind scaled to nothing states
/// nothing. Unscaled, the support day yields Alice 4 + 2, Bob 2 + 1, Carol 1 + 0.
#[test]
fn produce_permille_scales_each_prorated_count_rounded_down() {
    let day = |section: &str| {
        let mut town = town(section, IN_FORCE, false).expect("begins");
        let facts = the_day(&mut town);
        produced(&town, &facts)
    };
    assert_eq!(
        day(r#"{ "parameters": [ { "per_late_minute": 10 } ] }"#),
        [
            ("coffee", 4),
            ("croissant", 2),
            ("coffee", 2),
            ("croissant", 1),
            ("coffee", 1)
        ]
    );
    assert_eq!(
        day(r#"{ "parameters": [ { "produce_permille": 500 } ] }"#),
        [("coffee", 2), ("croissant", 1), ("coffee", 1)],
        "half, rounded down: Bob's croissant and Carol's coffee scale to nothing"
    );
    assert!(
        day(r#"{ "parameters": [ { "produce_permille": 0 } ] }"#).is_empty(),
        "0: none"
    );
}

/// §3.3: under `while:`, output halves from the first shift ending after the enactment and is unchanged
/// before: the day-0 shift (ending 12:00) is whole; the day-1 shifts, after an enactment at 13:15, are halved.
#[test]
fn produce_permille_under_while_halves_output_from_the_enactment_on() {
    let governance = "provisions:
  lateness-fines: { quorum: 1, pass_permille: 501, voting_minutes: 15 }
ballots:
  - { provision: lateness-fines, change: enact, day: 0, at: \"13:00\" }
";
    let section = r#"{ "parameters": [ { "while": "lateness-fines", "produce_permille": 500 } ] }"#;
    let mut town = town(section, governance, false).expect("begins");
    let first = the_day(&mut town);
    assert_eq!(
        produced(&town, &first),
        [
            ("coffee", 4),
            ("croissant", 2),
            ("coffee", 2),
            ("croissant", 1),
            ("coffee", 1)
        ],
        "before the enactment: unchanged"
    );
    let mut facts = vote(&mut town, 1, 13 * HOUR + 60, 9);
    facts.extend(town.advance(DAY + 13 * HOUR));
    assert_eq!(
        produced(&town, &facts),
        [
            ("coffee", 2),
            ("croissant", 1),
            ("coffee", 2),
            ("croissant", 1)
        ],
        "day 1, after the enactment: Alice's and Carol's whole shifts each yield half (Bob and Dave absent)"
    );
}

/// §3.4: 2 001 and a negative value are refused at decode, with line and column.
#[test]
fn produce_permille_out_of_bounds_is_refused_at_load() {
    for (json, expected) in [
        (
            r#"{ "parameters": [ { "produce_permille": 2001 } ] }"#,
            "'produce_permille' is 0 … 2000, not 2001",
        ),
        (
            r#"{ "parameters": [ { "produce_permille": -1 } ] }"#,
            "line 1",
        ),
    ] {
        let refused =
            Section::<EmploymentSystem>::deserialize(&mut serde_json::Deserializer::from_str(json))
                .expect_err(json)
                .to_string();
        assert!(
            refused.contains(expected) && refused.contains("line 1"),
            "{refused}"
        );
    }
}
