//! G20-A1 acceptance in a governed Market Town (`pr-g20-a1-region-while.md` §5.3; `ARC-384`): a café talk ban
//! that applies only while `cafe-quiet` is in force, enacted by a ballot opened at day 2, 07:00 (open four hours,
//! so residents waking across the morning can vote), over four days, `rule` seats.
//!
//! ```text
//! on arm    every resident votes yes: no `spoke` at the café after conversation-provision-applied; talk
//!           elsewhere goes on; the save replays. (A `rule` stance cannot vote a repeal through after voting
//!           the enactment, so the repeal is the crate test's, `systems/conversation/tests/provisions.rs`.)
//! off arm   every resident votes no: the fact log equals that of the same world whose conversation section
//!           has no `while:` rule, but for that configured fact itself
//! ```
//!
//! Facts are read as JSON, so this test links neither governance nor conversation (`ARC-35` item 3).

mod headless;
mod social;
mod variants;

use mineworld_contracts::{EventEnvelope, WorldTime};

use headless::{Tables, fresh, mineworld};

const GOVERNANCE: &str = "provisions:
  cafe-quiet:
    title: A quiet café
    electorate: { tag: resident }
    quorum: 3
    pass_permille: 501
    voting_minutes: 240
ballots:
  - { provision: cafe-quiet, change: enact, day: 2, at: \"07:00\" }
";

const QUIET: &str = "regions:
  cafe: { rules: [ { action: talk, effect: forbid, while: cafe-quiet } ] }
";

const DAYS: &str = "4";

/// Every seat `rule`, voting by one stance on `cafe-quiet`: yes on the enactment at 1 000, no at 0.
fn decisions(base: i32) -> String {
    format!(
        "models:\n  rule:\n    parameters:\n      needs: {{ chance_spend_permille: 0, wake_spread_minutes: 180 }}\n      \
         governance: {{ stances: [ {{ provision: cafe-quiet, base: {base} }} ] }}\ndefault: rule\n"
    )
}

/// A run of the quiet-café world with `conversation` as its section and the stance `base`: the save's facts.
fn run(
    name: &str,
    conversation: &str,
    base: i32,
) -> (variants::Variant, headless::Scratch, Vec<EventEnvelope>) {
    let world = variants::quiet_cafe(GOVERNANCE, conversation);
    let scratch = fresh(&format!("a1-{name}"));
    std::fs::create_dir_all(&scratch).expect("writable");
    let list = scratch.join("decisions.yaml");
    std::fs::write(&list, decisions(base)).expect("writable");
    let save = scratch.join("save");
    let output = mineworld(&[
        "run",
        world.path(),
        "--headless",
        "--seed",
        "1",
        "--days",
        DAYS,
        "--save",
        save.to_str().expect("a path"),
        "--decisions",
        list.to_str().expect("a path"),
    ]);
    assert!(
        output.status.success(),
        "run: {}",
        headless::stderr(&output)
    );
    let facts = social::facts_of(&Tables::read(&save));
    (world, scratch, facts)
}

fn cafe_id(world: &variants::Variant) -> u64 {
    let loaded = mineworld_worldpack::WorldPack::read(&world.path)
        .expect("reads")
        .load(WorldTime::EPOCH)
        .expect("loads");
    loaded.ids()[&mineworld_contracts::EntityKey::new("cafe").expect("a key")].raw()
}

fn first(facts: &[EventEnvelope], kind: &str) -> Option<u64> {
    facts
        .iter()
        .find(|fact| fact.event_type().as_str() == kind)
        .map(|fact| fact.id().raw())
}

#[test]
fn a_quiet_cafe_forbids_talk_there_only_while_the_provision_holds() {
    let (world, scratch, facts) = run("on", QUIET, 1_000);
    let cafe = cafe_id(&world);
    let applied = first(&facts, "conversation-provision-applied").expect("enacted and applied");
    let lifted = u64::MAX;
    let spoke = |fact: &&EventEnvelope| fact.event_type().as_str() == "spoke";
    let at_cafe =
        |fact: &&EventEnvelope| fact.place().map(|place| place.entity_id().raw()) == Some(cafe);
    let window = |fact: &&EventEnvelope| applied < fact.id().raw() && fact.id().raw() < lifted;
    let in_cafe = facts
        .iter()
        .filter(spoke)
        .filter(at_cafe)
        .filter(window)
        .count();
    let elsewhere = facts
        .iter()
        .filter(spoke)
        .filter(|fact| !at_cafe(fact))
        .filter(window)
        .count();
    let before = facts
        .iter()
        .filter(spoke)
        .filter(at_cafe)
        .filter(|fact| fact.id().raw() < applied)
        .count();
    println!(
        "spoke at the café before {before}, while quiet {in_cafe}; elsewhere while quiet {elsewhere}"
    );
    assert_eq!(in_cafe, 0, "no spoke at the café while cafe-quiet holds");
    assert!(
        before > 0,
        "people talk at the café otherwise (the arm is not vacuous)"
    );
    assert!(elsewhere > 0, "talk elsewhere goes on");
    let output = mineworld(&[
        "replay",
        world.path(),
        "--save",
        scratch.join("save").to_str().expect("a path"),
    ]);
    assert!(
        output.status.success(),
        "replay: {}",
        headless::stderr(&output)
    );
}

#[test]
fn a_failing_ballot_leaves_the_world_as_if_the_rule_were_not_written() {
    let (_, _, ruled) = run("off", QUIET, 0);
    let (_, _, plain) = run("off-plain", "regions: {}\n", 0);
    assert!(first(&ruled, "conversation-provision-applied").is_none());
    let without = |facts: &[EventEnvelope]| -> Vec<Vec<u8>> {
        facts
            .iter()
            .filter(|fact| fact.event_type().as_str() != "conversation-interactions-configured")
            .map(|fact| serde_json::to_vec(fact).expect("encodes"))
            .collect()
    };
    assert_eq!(ruled.len(), plain.len());
    assert!(
        without(&ruled) == without(&plain),
        "the fact logs differ only in the configured section"
    );
}
