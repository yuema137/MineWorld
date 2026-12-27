//! A tie from before the world: the `knows:` section, its genesis fact, its reduction, and what its holder is
//! told (`pr-relationships-initial.md` §6; `docs/decisions/ARC-400.md`).
//!
//! ```text
//! T-1   both ways: the authored values, both edges; each level's lowest values, read back as that level
//! T-2   one-way: the other direction stays empty
//! T-3   nobody met and nothing changed, at genesis and at the first talk
//! T-4   every refusal, by name
//! T-5   an unconditional `acquaint` rule refuses the pair and names the holder
//! T-6   today's grammar has no conditional or placed `acquaint` rule (when it gains one, an authored tie must
//!       load under it, and this test must say so)
//! T-7   fading counts from the world's start
//! T-8   told to the holder alone, in the fact and in their record
//! T-13  the words follow the tie: after a declined invitation, and after a fade
//! T-14  each side is worded from its own values, and nobody says "we"
//! T-17  at the cap an authored tie is forgotten like any other, and forms afresh when the two meet again
//! ```

mod support;

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionTypeId, Causation, EntityId, EntityKey,
    EntityType, Event, EventEnvelope, PersonId, Rejection, SystemId, Visibility, Wording,
    WordingRef, WorldTime,
};
use mineworld_kernel::{
    Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, World,
    WorldView,
};
use mineworld_relationships::{
    AcquaintanceAuthored, AcquaintanceForgotten, Acquaintances, AuthoredKnows, Level,
    RelationshipsSystem, code,
};
use mineworld_sdk::SystemPack;
use mineworld_sdk::interactions::Section;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use support::{ALL, Cafe, GENESIS, configured, of_type, seeded};

const DAY: i64 = 86_400;

fn spouses() -> Cafe {
    Cafe::begin(
        ALL,
        None,
        &[],
        &[
            ("alice", "[{ person: bob, level: close }]"),
            ("bob", "[{ person: alice, level: friend }]"),
        ],
    )
    .expect("begins")
}

/// What `observer`'s own record says of `about`, as their observation carries it.
fn disclosed(cafe: &Cafe, observer: EntityId, about: EntityId) -> Value {
    let record = cafe
        .observation(observer)
        .entity(observer)
        .expect("themself")
        .components()
        .iter()
        .find(|record| record.component_type().as_str() == "acquaintances")
        .expect("disclosed")
        .payload()
        .clone();
    let about = serde_json::to_value(cafe.person(about)).expect("encodes");
    record["known"]
        .as_array()
        .expect("a list")
        .iter()
        .find(|entry| entry["counterpart"] == about)
        .expect("known")
        .clone()
}

/// The text of a disclosed entry's words; every reference must be the counterpart.
fn words(cafe: &Cafe, observer: EntityId, about: EntityId) -> String {
    let entry = disclosed(cafe, observer, about);
    let words: Wording = serde_json::from_value(entry["words"].clone()).expect("worded");
    assert!(matches!(words.refs(), [WordingRef::Entity { id, .. }] if *id == about));
    words.text().to_owned()
}

/// The genesis facts, as the world recorded them.
fn authored(knows: &[(&str, &str)]) -> Vec<Emission> {
    let cafe = Cafe::begin(ALL, None, &["carol"], &[]).expect("begins");
    knows
        .iter()
        .flat_map(|(holder, yaml)| seeded(&cafe.world, holder, yaml).expect("seeds"))
        .collect()
}

#[test]
fn each_side_begins_with_what_its_own_file_says() {
    let cafe = spouses();
    let (alice, bob) = (cafe.alice, cafe.bob);
    let of_bob = cafe.values(alice, bob).expect("alice knows bob");
    let of_alice = cafe.values(bob, alice).expect("bob knows alice");
    assert_eq!(
        (of_bob.familiarity(), of_bob.regard(), of_bob.level()),
        (900, 600, Level::Close)
    );
    assert_eq!(
        (of_alice.familiarity(), of_alice.regard(), of_alice.level()),
        (600, 300, Level::Friend)
    );
    assert_eq!((of_bob.exchanges(), of_bob.activities_shared()), (0, 0));
    assert_eq!((of_bob.first_met(), of_bob.last_contact()), (None, GENESIS));
    assert_eq!(cafe.edges().len(), 2);
    assert_eq!(cafe.entries(), vec![(alice, bob), (bob, alice)]);
}

#[test]
fn a_one_way_tie_leaves_the_other_direction_empty() {
    let cafe = Cafe::begin(
        ALL,
        None,
        &[],
        &[("alice", "[{ person: bob, familiarity: 700, regard: -200 }]")],
    )
    .expect("begins");
    let values = cafe.values(cafe.alice, cafe.bob).expect("known");
    assert_eq!((values.familiarity(), values.regard()), (700, -200));
    assert_eq!(cafe.values(cafe.bob, cafe.alice), None);
    assert_eq!(cafe.edges(), vec![(cafe.alice, cafe.bob)]);
}

#[test]
fn nobody_met_and_nothing_changed_at_the_worlds_start_nor_at_the_first_talk() {
    let mut cafe = spouses();
    let stated = |facts: &[EventEnvelope]| {
        of_type(facts, "became-acquainted").len() + of_type(facts, "relationship-changed").len()
    };
    let (alice, bob) = (cafe.alice, cafe.bob);
    let (_, facts) = cafe.talk(alice, bob);
    assert_eq!(of_type(&facts, "spoke").len(), 1);
    assert_eq!(stated(&facts), 0, "{facts:?}");
    let after = cafe.values(alice, bob).expect("known");
    assert_eq!((after.exchanges(), after.first_met()), (1, None));
    assert_eq!(after.last_contact(), cafe.now());
}

#[test]
fn genesis_states_one_fact_per_entry_and_nothing_else() {
    let mut world = World::new();
    world.install(RelationshipsSystem).expect("installs alone");
    let mut create = |key: &str| {
        world
            .create_entity(EntityKey::new(key).expect("key"), EntityType::Person)
            .expect("created")
    };
    let (ann, _) = (create("ann"), create("ben"));
    let nobody = seeded(&world, "ben", "[]").expect("seeds");
    assert!(
        nobody.is_empty(),
        "an empty list states nothing: {nobody:?}"
    );
    let facts = seeded(&world, "ann", "[{ person: ben, level: friendly }]").expect("seeds");
    let recorded = world.genesis(WorldTime::EPOCH, facts).expect("begins");
    let [fact] = recorded.as_slice() else {
        panic!("one fact: {recorded:?}");
    };
    assert_eq!(*fact.event_type(), AcquaintanceAuthored::EVENT_TYPE);
    assert_eq!(*fact.caused_by(), Causation::WorldGenesis);
    // The holder is its only participant and subject, so nobody else can perceive it (INV-13).
    assert_eq!(*fact.visibility(), Visibility::Participants);
    assert_eq!(
        (fact.participants(), fact.subjects()),
        (&[ann][..], &[ann][..])
    );
    assert!(RelationshipsSystem::BIOGRAPHICAL.contains(fact.event_type()));
}

#[test]
fn a_section_that_does_not_say_what_it_means_is_refused_at_its_line() {
    for (yaml, says) in [
        ("- { person: bob }", "needs a `level`"),
        (
            "- { person: bob, level: close, regard: 5 }",
            "a level and a number",
        ),
        (
            "- { person: bob, familiarity: 5 }",
            "only one of `familiarity` and `regard`",
        ),
        (
            "- { person: bob, regard: 5 }",
            "only one of `familiarity` and `regard`",
        ),
        (
            "- { person: bob, familiarity: 1001, regard: 0 }",
            "`familiarity` is 1001",
        ),
        (
            "- { person: bob, familiarity: -1, regard: 0 }",
            "`familiarity` is -1",
        ),
        (
            "- { person: bob, familiarity: 0, regard: 1001 }",
            "`regard` is 1001",
        ),
        (
            "- { person: bob, familiarity: 0, regard: -1001 }",
            "`regard` is -1001",
        ),
        ("- { person: bob, level: married }", "married"),
        ("- { person: bob, level: close, since: 3 }", "since"),
        (
            "- { person: carol, level: close }\n- { person: carol, level: friend }",
            "'carol' is listed twice",
        ),
    ] {
        let refused = serde_saphyr::from_str::<AuthoredKnows>(yaml)
            .expect_err(yaml)
            .to_string();
        assert!(refused.contains(says), "{yaml}: {refused}");
        let line = yaml.lines().count();
        assert!(
            refused.contains(&format!("line {line}")),
            "{yaml}: {refused}"
        );
    }
}

/// The refusal of a genesis whose file for `alice` is contradictory: code, field and detail.
fn contradiction(result: Result<Cafe, KernelError>) -> (String, String, String) {
    match result {
        Err(KernelError::InvalidGenesisContent {
            system,
            subject,
            code,
            field,
            detail,
        }) => {
            assert_eq!(
                (system.as_str(), subject.as_str()),
                ("relationships", "alice")
            );
            (code.to_string(), field.into(), detail.into())
        }
        Err(other) => panic!("another refusal: {other}"),
        Ok(_) => panic!("began"),
    }
}

#[test]
fn a_person_does_not_know_themself() {
    let cafe = Cafe::new(ALL);
    let refused =
        seeded(&cafe.world, "alice", "[{ person: alice, level: close }]").expect_err("refused");
    assert!(
        matches!(&refused, Rejection::System { code, .. } if *code == code::KNOWS_ONESELF),
        "{refused:?}"
    );
}

#[test]
fn more_ties_than_a_person_keeps_are_refused_and_never_evicted() {
    let others = ["c1", "c2", "c3", "c4", "c5"];
    let section = || {
        Some(configured(
            r#"{ "parameters": [ { "known_at_most": 5 } ] }"#,
            "[]",
        ))
    };
    let list = |many: usize| {
        others[..many]
            .iter()
            .map(|key| format!("- {{ person: {key}, level: friend }}\n"))
            .collect::<String>()
    };
    let five = Cafe::begin(ALL, section(), &others, &[("alice", &list(5))]).expect("five fit");
    assert_eq!(five.entries().len(), 5);
    let six = format!("{}- {{ person: bob, level: close }}\n", list(5));
    let (code, field, detail) =
        contradiction(Cafe::begin(ALL, section(), &others, &[("alice", &six)]));
    assert_eq!((code.as_str(), field.as_str()), ("knows-too-many", "knows"));
    assert_eq!(
        detail,
        "'bob' is one more than the 5 people they keep (`known_at_most`)"
    );
}

/// I-RI-3: Alice keeps five people and begins with five, `c2` the weakest. Meeting Bob makes six, so `c2` is
/// forgotten; meeting `c2` again is a first meeting, and the tie from before the world is gone with its words.
#[test]
fn a_tie_from_before_the_world_is_forgotten_at_the_cap_and_forms_afresh() {
    let mut cafe = Cafe::begin(
        ALL,
        Some(configured(
            r#"{ "parameters": [ { "known_at_most": 5 } ] }"#,
            "[]",
        )),
        &["c1", "c2", "c3", "c4", "c5"],
        &[(
            "alice",
            "[{ person: c1, level: friend }, { person: c2, level: friendly }, { person: c3, level: friend }, \
             { person: c4, level: friend }, { person: c5, level: close }]",
        )],
    )
    .expect("begins");
    let (alice, bob, weakest) = (cafe.alice, cafe.bob, cafe.others["c2"]);
    assert_eq!(
        words(&cafe, alice, weakest),
        "I already knew {0} when day 1 began. I feel friendly towards {0}."
    );
    let forgotten = |facts: &[EventEnvelope]| -> Vec<EntityId> {
        of_type(facts, "acquaintance-forgotten")
            .iter()
            .map(|fact| {
                let lost: AcquaintanceForgotten =
                    serde_json::from_slice(fact.payload().payload()).expect("decodes");
                assert_eq!(lost.person().entity_id(), alice, "only she is at her cap");
                lost.counterpart().entity_id()
            })
            .collect()
    };

    let (_, met_bob) = cafe.talk(alice, bob);
    assert_eq!(forgotten(&met_bob), [weakest]);
    assert_eq!(cafe.values(alice, weakest), None);
    assert!(!cafe.edges().contains(&(alice, weakest)));

    let (_, met_again) = cafe.talk(alice, weakest);
    let formed = of_type(&met_again, "became-acquainted");
    assert!(
        formed.iter().any(|fact| fact.subjects() == [alice]),
        "{met_again:?}"
    );
    assert_eq!(forgotten(&met_again), [bob], "now he is the weakest");
    let entry = disclosed(&cafe, alice, weakest);
    assert_eq!(entry["values"]["first_met"], cafe.now().seconds());
    assert!(entry.get("words").is_none(), "{entry}");
    assert!(cafe.edges().contains(&(alice, weakest)));
}

const NOT_BOB: &str = r#"{ "rules": [ { "action": "acquaint", "actor": "she", "target": "he", "effect": "forbid" } ] }"#;
const CLASSES: &str = r#"[ { "class": "she", "of": "person", "tag": "alice" }, { "class": "he", "of": "person", "tag": "bob" } ]"#;

#[test]
fn a_pair_the_worlds_rules_forbid_is_refused_in_the_forbidden_direction_only() {
    let rules = || Some(configured(NOT_BOB, CLASSES));
    let (code, field, detail) = contradiction(Cafe::begin(
        ALL,
        rules(),
        &[],
        &[("alice", "[{ person: bob, level: close }]")],
    ));
    assert_eq!(
        (code.as_str(), field.as_str()),
        ("acquaint-forbidden", "knows")
    );
    assert_eq!(
        detail,
        "the world's `acquaint` rules forbid them to know 'bob'"
    );
    let other = Cafe::begin(
        ALL,
        rules(),
        &[],
        &[("bob", "[{ person: alice, level: close }]")],
    )
    .expect("bob may know alice");
    assert_eq!(other.entries(), vec![(other.bob, other.alice)]);
}

#[test]
fn an_acquaint_rule_still_cannot_be_placed_or_conditional() {
    for section in [
        r#"{ "regions": { "cafe": { "rules": [ { "action": "acquaint", "effect": "forbid" } ] } } }"#,
        r#"{ "rules": [ { "action": "acquaint", "place": "cafe", "effect": "forbid" } ] }"#,
        r#"{ "rules": [ { "action": "acquaint", "while": "curfew", "effect": "forbid" } ] }"#,
    ] {
        let decoded = serde_json::from_str::<Section<RelationshipsSystem>>(section);
        assert!(
            decoded.is_err(),
            "now allowed: {section}. An authored tie must load under it (§3.1)"
        );
    }
}

#[test]
fn a_pair_is_authored_once() {
    let twice = authored(&[
        ("alice", "[{ person: bob, level: close }]"),
        ("alice", "[{ person: bob, level: friend }]"),
    ]);
    let (code, ..) = contradiction(Cafe::begin_with(ALL, twice));
    assert_eq!(code, "already-known");
}

#[test]
fn a_tie_fades_from_the_worlds_start() {
    let half = r#"{ "parameters": [ { "familiarity_decay": "half-life", "familiarity_decay_days": 1 } ] }"#;
    let mut cafe = Cafe::begin(
        ALL,
        Some(configured(half, "[]")),
        &[],
        &[("alice", "[{ person: bob, level: close }]")],
    )
    .expect("begins");
    let (alice, bob) = (cafe.alice, cafe.bob);
    assert_eq!(
        words(&cafe, alice, bob),
        "I already knew {0} when day 1 began. I feel close to {0}."
    );
    cafe.pass(DAY);
    let entry = disclosed(&cafe, alice, bob);
    assert_eq!(entry["values"]["familiarity"], 450, "900 halved once");
    // 450 / 600 reads Friendly: what she is told follows the fade, and the stored tie has not moved.
    assert_eq!(
        words(&cafe, alice, bob),
        "I already knew {0} when day 1 began. I feel friendly towards {0}."
    );
    assert_eq!(cafe.values(alice, bob).expect("known").familiarity(), 900);
}

#[test]
fn the_tie_is_told_to_its_holder_and_to_nobody_else() {
    let cafe = spouses();
    let (alice, bob) = (cafe.alice, cafe.bob);
    assert_eq!(
        words(&cafe, alice, bob),
        "I already knew {0} when day 1 began. I feel close to {0}."
    );
    assert_eq!(
        words(&cafe, bob, alice),
        "I already knew {0} when day 1 began. I think of {0} as a friend."
    );
    let seen_by_bob = cafe.observation(bob);
    let of_alice = seen_by_bob.entity(alice).expect("he sees her");
    assert!(
        of_alice
            .components()
            .iter()
            .all(|record| record.component_type().as_str() != "acquaintances")
    );
}

#[test]
fn the_words_say_what_the_tie_reads_as() {
    for (tie, says) in [
        ("level: close", " I feel close to {0}."),
        ("level: friend", " I think of {0} as a friend."),
        ("level: friendly", " I feel friendly towards {0}."),
        ("level: acquaintance", ""),
        ("familiarity: 100, regard: 900", ""),
        ("familiarity: 700, regard: -99", ""),
        ("familiarity: 700, regard: -100", " I do not like {0}."),
    ] {
        let cafe = Cafe::begin(
            ALL,
            None,
            &[],
            &[("alice", &format!("[{{ person: bob, {tie} }}]"))],
        )
        .expect("begins");
        assert_eq!(
            words(&cafe, cafe.alice, cafe.bob),
            format!("I already knew {{0}} when day 1 began.{says}"),
            "{tie}"
        );
    }
}

#[test]
fn a_declined_invitation_changes_the_words_and_only_the_inviters() {
    let mut cafe = Cafe::begin(
        ALL,
        None,
        &[],
        &[
            ("alice", "[{ person: bob, level: close }]"),
            ("bob", "[{ person: alice, level: close }]"),
        ],
    )
    .expect("begins");
    let (alice, bob) = (cafe.alice, cafe.bob);
    cafe.invite(alice, bob);
    cafe.decline(bob, alice);
    assert_eq!(cafe.values(alice, bob).expect("known").regard(), 570);
    assert_eq!(
        words(&cafe, alice, bob),
        "I already knew {0} when day 1 began. I think of {0} as a friend."
    );
    assert_eq!(
        words(&cafe, bob, alice),
        "I already knew {0} when day 1 began. I feel close to {0}."
    );
}

#[test]
fn a_tie_formed_in_the_world_carries_no_words() {
    let mut cafe = Cafe::new(ALL);
    let (alice, bob) = (cafe.alice, cafe.bob);
    cafe.talk(alice, bob);
    let entry = disclosed(&cafe, alice, bob);
    let keys: Vec<&String> = entry.as_object().expect("an entry").keys().collect();
    assert_eq!(keys, ["counterpart", "values"]);
    assert!(
        entry["values"]["first_met"].is_i64(),
        "the bare number, as before"
    );
}

/// A test-only dependent pack that states an `acquaintance-authored` from an action (`ARC-26`): the only way a
/// running world could try to author a tie.
struct Matchmaker;

impl SystemIdentity for Matchmaker {
    const ID: SystemId = SystemId::from_static("matchmaker");
}

#[derive(Debug, Serialize, Deserialize)]
struct Introduce {
    a: PersonId,
    b: PersonId,
}

impl Action for Introduce {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("introduce");
    const OWNER: SystemId = Matchmaker::ID;
}

impl System for Matchmaker {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([RelationshipsSystem::ID])
            .providing::<Introduce>()
            .emitting::<AcquaintanceAuthored>()
    }

    fn resolve(
        &self,
        _world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        let pair: Introduce = serde_json::from_slice(intent.payload().payload()).expect("a pair");
        Ok(vec![
            AcquaintanceAuthored::new(pair.a, pair.b, 900, 600).emission(),
        ])
    }
}

#[test]
fn nobody_authors_a_tie_in_a_running_world() {
    let mut world = World::new();
    world.install(RelationshipsSystem).expect("installs");
    world.install(Matchmaker).expect("after relationships");
    let mut create = |key: &str| {
        let id = world
            .create_entity(EntityKey::new(key).expect("key"), EntityType::Person)
            .expect("created");
        PersonId::new(id, EntityType::Person).expect("a person")
    };
    let (ann, ben) = (create("ann"), create("ben"));
    world.genesis(WorldTime::EPOCH, Vec::new()).expect("begins");
    let at = WorldTime::from_seconds(60);
    let payload = serde_json::to_vec(&Introduce { a: ann, b: ben }).expect("encodes");
    let intent = ActionIntent::new(
        ActionId::from_raw(1),
        ann.entity_id(),
        ActionRecord::new::<Introduce>(payload),
        at,
    );
    let refused = world.dispatch(&intent, at).expect_err("refused");
    assert!(
        matches!(
            &refused,
            KernelError::FactRefusedByOwner { reason: Rejection::System { code, .. }, .. }
                if *code == code::AUTHORED_AFTER_GENESIS
        ),
        "{refused}"
    );
    assert!(
        world
            .read()
            .component::<Acquaintances>(ann.entity_id())
            .is_none()
    );
}
