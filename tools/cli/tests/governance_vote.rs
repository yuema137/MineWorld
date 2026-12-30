//! GOV-a acceptance (`pr-gov-a-provisions.md` C6; `docs/DECISIONS.md` `ARC-380`): a vote that changes a
//! rule, answered by its owner, in a governed Market Town run headless with no model.
//!
//! ```text
//! variant   Market Town + governance; `lateness-fines` voted on from day 0 18:00 for 900 minutes (it
//!           closes on day 1 at 09:00, after the day-1 save boundary); employment's section deducts while
//!           it is in force; nine resident seats, `rule` and two `motivated`, commuting `at-boundary` so
//!           that workers are late
//! arms      yes-all (base 1 000), no-all (base 0), mixed (the pilot's base, below)
//! every     one ballot-closed with yes + no ≥ quorum; never no-quorum (review M2)
//! AC-GA-1   yes-all passes and enacts on seeds 1, 7, 42; no-all fails (not no-quorum) and enacts nothing
//! AC-GA-2   mixed: at least one passed and one failed among seeds 1, 3, 7, 11, 42
//! AC-GA-3   enacted: no wage-deduction-due before provision-applied, at least one after, each answered by
//!           money-transferred or deduction-unpaid; failed: none
//! AC-GA-4   saved at day 1 with the ballot open, resumed to day 4 = an uninterrupted 4-day run, byte for
//!           byte, for an enacted and a failed seed
//! AC-GA-5   `mineworld replay` verifies both saves
//! refusals  an undeclared `while:` id: run refused, no save made, `validate` refuses it too; governance
//!           left out while the section names `while:`: refused by name
//! ```
//!
//! Facts are read as JSON, so this test links neither governance nor employment (`ARC-35` item 3).

mod headless;
mod social;
mod variants;

use std::collections::BTreeMap;
use std::path::Path;

use mineworld_contracts::{Causation, EventEnvelope};
use serde_json::Value;

use headless::{Tables, fresh, mineworld};

const GOVERNANCE: &str = "provisions:
  lateness-fines:
    title: Fines for lateness
    electorate: { tag: resident }
    quorum: 3
    pass_permille: 501
    voting_minutes: 900
ballots:
  - { provision: lateness-fines, change: enact, day: 0, at: \"18:00\" }
";

const EMPLOYMENT: &str = "parameters:
  - { deduction_enabled: false }
  - { while: lateness-fines, deduction_enabled: true, per_late_minute: 5, cap_per_shift: 300 }
";

/// The mixed arm's stance, fixed after the recorded pilot (ledger, C6) and never tuned in code.
const MIXED_BASE: i32 = 500;
const MIXED_PER_LATENESS: i32 = 0;

const QUORUM: u64 = 3;
const DAYS: u64 = 4;

/// The decision list of an arm: every seat `rule` but Bob, Grace and `motivated`'s, `motivated`; all
/// commuting at the boundary; one stance on `lateness-fines`.
fn decisions(base: i32, per_lateness: i32, motivated: &[&str]) -> String {
    let more: String = motivated
        .iter()
        .map(|seat| format!("  - {{ seat: {seat}, model: motivated }}\n"))
        .collect();
    let stance = format!(
        "governance: {{ stances: [ {{ provision: lateness-fines, base: {base}, \
         per_own_lateness: {per_lateness} }} ] }}"
    );
    format!(
        "models:\n  rule:\n    parameters:\n      commute: {{ mode: at-boundary }}\n      \
         needs: {{ chance_spend_permille: 0, wake_spread_minutes: 180 }}\n      {stance}\n  \
         motivated:\n    parameters:\n      commute: {{ mode: at-boundary }}\n      {stance}\n\
         default: rule\nassign:\n  - {{ seat: bob, model: motivated }}\n  - {{ seat: grace, model: motivated }}\n{more}"
    )
}

/// One fact, as JSON.
struct Fact {
    id: u64,
    kind: String,
    payload: Value,
    cause: Option<u64>,
}

fn facts(save: &Path) -> Vec<Fact> {
    social::facts_of(&Tables::read(save))
        .iter()
        .map(|fact: &EventEnvelope| Fact {
            id: fact.id().raw(),
            kind: fact.event_type().as_str().to_owned(),
            payload: serde_json::from_slice(fact.payload().payload()).unwrap_or(Value::Null),
            cause: match fact.caused_by() {
                Causation::Event(event) => Some(event.raw()),
                _ => None,
            },
        })
        .collect()
}

/// A governed world and an arm's decision list, kept alive together.
struct Arm {
    world: variants::Variant,
    _scratch: headless::Scratch,
    list: std::path::PathBuf,
}

impl Arm {
    fn new(name: &str, base: i32, per_lateness: i32) -> Self {
        Self::with(name, base, per_lateness, &[])
    }

    /// An arm with `motivated` seats driven by `motivated` besides Bob and Grace.
    fn with(name: &str, base: i32, per_lateness: i32, motivated: &[&str]) -> Self {
        Self::governed_by(name, GOVERNANCE, base, per_lateness, motivated)
    }

    /// An arm over the governed world whose `configure/governance.yaml` is `governance`.
    fn governed_by(
        name: &str,
        governance: &str,
        base: i32,
        per_lateness: i32,
        motivated: &[&str],
    ) -> Self {
        let world = variants::governed(governance, EMPLOYMENT, ["governance", "employment"]);
        let scratch = fresh(&format!("gov-decisions-{name}"));
        std::fs::create_dir_all(&scratch).expect("writable");
        let list = scratch.join("decisions.yaml");
        std::fs::write(&list, decisions(base, per_lateness, motivated)).expect("writable");
        Self {
            world,
            _scratch: scratch,
            list,
        }
    }

    /// `run` to `days` with `seed`, into `save`; panics unless it succeeds.
    fn run(&self, seed: u64, days: u64, save: &Path) {
        let (seed, days) = (seed.to_string(), days.to_string());
        let output = mineworld(&[
            "run",
            self.world.path(),
            "--headless",
            "--seed",
            &seed,
            "--days",
            &days,
            "--save",
            save.to_str().expect("a printable path"),
            "--decisions",
            self.list.to_str().expect("a printable path"),
        ]);
        assert!(
            output.status.success(),
            "run: {}",
            headless::stderr(&output)
        );
    }
}

/// What one run's ballot came to: (yes, no, outcome).
fn tallies(facts: &[Fact]) -> (u64, u64, String) {
    let closed: Vec<&Fact> = facts.iter().filter(|f| f.kind == "ballot-closed").collect();
    assert_eq!(closed.len(), 1, "one ballot closed");
    let payload = &closed[0].payload;
    let count = |key: &str| payload[key].as_u64().expect("a tally");
    (
        count("yes"),
        count("no"),
        payload["outcome"].as_str().expect("an outcome").to_owned(),
    )
}

/// Every arm, every seed: quorum reached, never `no-quorum` (review M2). Returns the outcome.
fn counted(facts: &[Fact], what: &str) -> String {
    let (yes, no, outcome) = tallies(facts);
    println!("{what}: yes {yes}, no {no}, {outcome}");
    assert!(yes + no >= QUORUM, "{what}: quorum reached ({yes} + {no})");
    assert_ne!(outcome, "no-quorum", "{what}");
    outcome
}

/// AC-GA-3 on one run: deductions only after `provision-applied` and each answered by economy; none at
/// all when nothing was enacted.
fn deductions_follow_enactment(facts: &[Fact], enacted: bool, what: &str) {
    let applied = facts
        .iter()
        .find(|f| f.kind == "provision-applied")
        .map(|f| f.id);
    let due: Vec<&Fact> = facts
        .iter()
        .filter(|f| f.kind == "wage-deduction-due")
        .collect();
    if !enacted {
        assert!(applied.is_none(), "{what}: nothing applied");
        assert!(due.is_empty(), "{what}: no deduction");
        return;
    }
    let applied = applied.expect("applied once enacted");
    assert!(
        due.iter().all(|f| f.id > applied),
        "{what}: no deduction before provision-applied"
    );
    assert!(!due.is_empty(), "{what}: at least one deduction after it");
    let answers: BTreeMap<u64, &str> = facts
        .iter()
        .filter(|f| matches!(f.kind.as_str(), "money-transferred" | "deduction-unpaid"))
        .filter_map(|f| f.cause.map(|cause| (cause, f.kind.as_str())))
        .collect();
    for fact in &due {
        assert!(
            answers.contains_key(&fact.id),
            "{what}: deduction {} answered by economy",
            fact.id
        );
    }
    let late_causes = due.iter().all(|fact| {
        fact.cause
            .and_then(|cause| facts.iter().find(|f| f.id == cause))
            .is_some_and(|cause| cause.kind == "late-for-shift")
    });
    assert!(late_causes, "{what}: each caused by a late-for-shift");
    println!(
        "{what}: {} deduction(s) after provision-applied #{applied}",
        due.len()
    );
}

fn enacted(facts: &[Fact]) -> bool {
    facts.iter().any(|f| f.kind == "provision-enacted")
}

/// One run of an arm with `seed`: its facts.
fn one(arm: &Arm, name: &str, seed: u64) -> Vec<Fact> {
    let save = fresh(&format!("gov-{name}-{seed}"));
    arm.run(seed, DAYS, &save);
    facts(&save)
}

#[test]
fn ac_ga_1_and_3_yes_all_enacts_and_no_all_fails() {
    let yes = Arm::new("yes-all", 1_000, 0);
    for seed in [1, 7, 42] {
        let facts = one(&yes, "yes-all", seed);
        let what = format!("yes-all seed {seed}");
        assert_eq!(counted(&facts, &what), "passed");
        assert!(enacted(&facts), "{what}: provision-enacted");
        deductions_follow_enactment(&facts, true, &what);
    }
    let no = Arm::new("no-all", 0, 0);
    for seed in [1, 7, 42] {
        let facts = one(&no, "no-all", seed);
        let what = format!("no-all seed {seed}");
        assert_eq!(counted(&facts, &what), "failed");
        assert!(!enacted(&facts), "{what}");
        deductions_follow_enactment(&facts, false, &what);
    }
}

#[test]
fn ac_ga_2_a_mixed_stance_passes_on_some_seeds_and_fails_on_others() {
    let mixed = Arm::new("mixed", MIXED_BASE, MIXED_PER_LATENESS);
    let mut outcomes = Vec::new();
    for seed in [1, 3, 7, 11, 42] {
        let facts = one(&mixed, "mixed", seed);
        let what = format!("mixed seed {seed}");
        let outcome = counted(&facts, &what);
        deductions_follow_enactment(&facts, outcome == "passed", &what);
        outcomes.push(outcome);
    }
    assert!(
        outcomes.iter().any(|o| o == "passed") && outcomes.iter().any(|o| o == "failed"),
        "both outcomes among the seeds: {outcomes:?}"
    );
}

/// AC-GA-4 and AC-GA-5 for one arm and seed: stopped at day 1 with the ballot open, resumed to day 4,
/// equal to the uninterrupted run; both saves replay.
fn resumes_and_replays(arm: &Arm, name: &str, seed: u64, expected: &str) {
    let straight = fresh(&format!("gov-straight-{name}-{seed}"));
    arm.run(seed, DAYS, &straight);
    let stopped = fresh(&format!("gov-stopped-{name}-{seed}"));
    arm.run(seed, 1, &stopped);
    let at_stop = facts(&stopped);
    assert!(
        at_stop.iter().any(|f| f.kind == "ballot-opened")
            && !at_stop.iter().any(|f| f.kind == "ballot-closed"),
        "{name} seed {seed}: the ballot is open at the stop"
    );
    arm.run(seed, DAYS, &stopped);
    let resumed = facts(&stopped);
    assert_eq!(
        counted(&resumed, &format!("{name} seed {seed} resumed")),
        expected
    );
    Tables::read(&stopped).assert_same_history(
        &Tables::read(&straight),
        &format!("{name} seed {seed}: resumed at day 1 vs uninterrupted"),
    );
    for save in [&straight, &stopped] {
        let output = mineworld(&[
            "replay",
            arm.world.path(),
            "--save",
            save.to_str().expect("a printable path"),
        ]);
        assert!(
            output.status.success(),
            "replay: {}",
            headless::stderr(&output)
        );
    }
}

#[test]
fn ac_ga_4_and_5_a_restart_mid_vote_replays_byte_for_byte() {
    resumes_and_replays(&Arm::new("resume-yes", 1_000, 0), "yes-all", 1, "passed");
    resumes_and_replays(&Arm::new("resume-no", 0, 0), "no-all", 1, "failed");
}

/// PR BT-a (`ARC-412`): `rule`, `motivated` and `drive` seats live the same days whether or not their ballots say what
/// the rule would do. Every fact is the same but the configuration that holds the switch.
#[test]
fn showing_what_a_ballot_would_change_moves_no_decision() {
    let shown = GOVERNANCE.replace("    quorum", "    show_effects: true\n    quorum");
    let lived = |governance: &str, name: &str| -> Vec<(u64, String, Value, Option<u64>)> {
        let arm = Arm::governed_by(name, governance, MIXED_BASE, MIXED_PER_LATENESS, &[]);
        // `drive` compares motives, which `motivation` holds, and shops for food in this town.
        let yaml = arm.world.path.join("world.yaml");
        let text = std::fs::read_to_string(&yaml).expect("readable");
        assert_eq!(text.matches("  - governance\n\n").count(), 1);
        let text = text.replace("  - governance\n\n", "  - governance\n  - motivation\n\n");
        std::fs::write(&yaml, text).expect("writable");
        let list = decisions(MIXED_BASE, MIXED_PER_LATENESS, &[]).replace(
            "\ndefault: rule\n",
            "\n  drive:\n    parameters:\n      choice:\n        serves:\n          food: [eat, drink, \
             { buy: { nourishes: true } }, { walk-to: { shop: open, tags: [cafe, store] } }]\n\
             default: rule\n",
        );
        std::fs::write(&arm.list, list + "  - { seat: dev, model: drive }\n").expect("writable");
        let save = fresh(&format!("gov-{name}"));
        arm.run(7, 2, &save);
        facts(&save)
            .into_iter()
            .map(|fact| (fact.id, fact.kind, fact.payload, fact.cause))
            .collect()
    };
    let (plain, told) = (
        lived(GOVERNANCE, "effects-off"),
        lived(&shown, "effects-on"),
    );
    assert_eq!(plain.len(), told.len());
    assert!(plain.iter().any(|fact| fact.1 == "ballot-closed"));
    // Dev lives by `drive`, and not only lies in bed: he goes to places and has meals.
    let dev = plain
        .iter()
        .find(|fact| {
            fact.1 == "named"
                && fact.2["name"]
                    .as_str()
                    .is_some_and(|name| name.starts_with("Dev "))
        })
        .map(|fact| fact.2["person"]["entity"].clone())
        .expect("Dev is named");
    for kind in ["person-entered-place", "meal-ended"] {
        let his = plain
            .iter()
            .filter(|fact| fact.1 == kind && fact.2["person"]["entity"] == dev);
        assert!(his.count() > 1, "{kind}");
    }
    let differing: Vec<&str> = plain
        .iter()
        .zip(&told)
        .filter(|(a, b)| a != b)
        .map(|(a, _)| a.1.as_str())
        .collect();
    assert_eq!(differing, ["governance-configured"]);
}

/// An undeclared `while:` id: `run` is refused at genesis and leaves no save, whichever of the two
/// configurations comes first, and `validate` refuses the same world. Governance left out while the
/// section names `while:`: refused by name.
#[test]
fn an_undeclared_while_id_and_a_missing_governance_are_refused() {
    let typo = EMPLOYMENT.replace("while: lateness-fines", "while: lateness-fine");
    for order in [["governance", "employment"], ["employment", "governance"]] {
        let world = variants::governed(GOVERNANCE, &typo, order);
        let save = fresh("gov-typo");
        let output = mineworld(&[
            "run",
            world.path(),
            "--headless",
            "--seed",
            "1",
            "--days",
            "1",
            "--save",
            save.to_str().expect("a printable path"),
        ]);
        let said = headless::stderr(&output);
        assert!(!output.status.success(), "{order:?}: refused");
        assert!(
            said.contains("while-undeclared") && said.contains("lateness-fine"),
            "{order:?}: {said}"
        );
        assert!(
            !mineworld_persistence::SqliteBackend::exists(&save),
            "{order:?}: no save is made"
        );
        let validated = mineworld(&["validate", world.path()]);
        assert!(
            !validated.status.success(),
            "{order:?}: validate refuses it"
        );
        assert!(headless::stderr(&validated).contains("while-undeclared"));
    }
    let world = variants::governed(GOVERNANCE, EMPLOYMENT, ["governance", "employment"]);
    let yaml = world.path.join("world.yaml");
    let text = std::fs::read_to_string(&yaml).expect("readable");
    let without = text
        .replacen("  - home\n  - governance\n", "  - home\n", 1)
        .replacen("  - governance\n  - employment\n", "  - employment\n", 1);
    std::fs::write(&yaml, without).expect("writable");
    std::fs::remove_file(world.path.join("configure/governance.yaml")).expect("removable");
    let validated = mineworld(&["validate", world.path()]);
    let said = headless::stderr(&validated);
    assert!(!validated.status.success(), "refused without governance");
    assert!(said.contains("governance"), "{said}");
}

/// The id of a fact payload's person (`{ "entity": "…" }` or a bare id).
fn person_id(value: &Value) -> Option<u64> {
    let entity = value.get("entity").unwrap_or(value);
    entity.as_u64().or_else(|| entity.as_str()?.parse().ok())
}

/// The entity id of the person `key` in the governed world.
fn id_of(world: &variants::Variant, key: &str) -> u64 {
    let loaded = mineworld_worldpack::WorldPack::read(&world.path)
        .expect("reads")
        .load(mineworld_contracts::WorldTime::EPOCH)
        .expect("loads");
    loaded.ids()[&mineworld_contracts::EntityKey::new(key).expect("a key")].raw()
}

/// R1 (review of #706): residents vote from their own disclosed situation, end to end. With base 1 000
/// and `per_own_lateness` −1 000, a voter whose own `late-for-shift` was stated before its vote votes no,
/// and every other voter yes — read per voter from the save's `voted` facts. Felix (shift from 08:00) is
/// late on day 0 at the boundary commute before the 18:00 ballot; he is a `rule` seat in one run and a
/// `motivated` seat in the other, so both models read their own `employment.late`.
#[test]
fn r1_each_voter_votes_from_its_own_disclosed_lateness() {
    for (name, motivated) in [
        ("lateness-rule", &[][..]),
        ("lateness-motivated", &["felix"][..]),
    ] {
        let arm = Arm::with(name, 1_000, -1_000, motivated);
        let felix = id_of(&arm.world, "felix");
        let facts = one(&arm, name, 1);
        let mut late_voters = Vec::new();
        let mut voters = 0;
        for vote in facts.iter().filter(|f| f.kind == "voted") {
            let voter = person_id(&vote.payload["voter"]).expect("a voter");
            let late = facts.iter().any(|f| {
                f.kind == "late-for-shift"
                    && f.id < vote.id
                    && person_id(&f.payload["employee"]) == Some(voter)
            });
            let expected = if late { "no" } else { "yes" };
            assert_eq!(
                vote.payload["choice"].as_str(),
                Some(expected),
                "{name}: voter #{voter}, late before voting: {late}"
            );
            voters += 1;
            if late {
                late_voters.push(voter);
            }
        }
        println!("{name}: {voters} voters, late voters {late_voters:?} (felix #{felix})");
        assert!(voters >= 3, "{name}: quorum of voters");
        assert!(
            late_voters.contains(&felix),
            "{name}: felix, late on day 0, voted no from his own record"
        );
        assert!(
            voters > late_voters.len(),
            "{name}: on-time voters voted yes"
        );
    }
}

/// D-GA-10 pinned end to end: Market Town's own decision list (no governance) digests in `run`'s header
/// exactly as on main before `ARC-380` (`a2a0e779a366a6e1`). A deliberate change to `decisions.yaml` moves
/// this value and updates it here.
#[test]
fn market_towns_decision_digest_is_unchanged_by_arc_380() {
    let output = mineworld(&[
        "run",
        variants::MARKET,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
    ]);
    assert!(output.status.success(), "{}", headless::stderr(&output));
    let header = headless::stdout(&output);
    let header = header.lines().next().unwrap_or_default();
    assert!(
        header.ends_with("decisions a2a0e779a366a6e1 (11 rule)"),
        "{header}"
    );
}

/// #769 end to end: `lateness-fines` declared in force at genesis, with no ballot. Employment answers it at
/// genesis with `provision-applied`, the workers' latenesses then cost (each deduction after it, caused by a
/// `late-for-shift` and answered by economy), and a save stopped at day 1 resumes to the uninterrupted
/// history byte for byte and replays.
#[test]
fn a_provision_in_force_at_genesis_applies_and_survives_a_restart() {
    let in_force = GOVERNANCE
        .replace(
            "    title: Fines for lateness\n",
            "    title: Fines for lateness\n    in_force: true\n",
        )
        .replace(
            "ballots:\n  - { provision: lateness-fines, change: enact, day: 0, at: \"18:00\" }\n",
            "",
        );
    assert!(in_force.contains("in_force: true") && !in_force.contains("ballots"));
    let arm = Arm::governed_by("in-force", &in_force, 0, 0, &[]);
    let straight = fresh("gov-in-force-straight");
    arm.run(1, DAYS, &straight);
    let all = facts(&straight);
    let applied: Vec<&Fact> = all
        .iter()
        .filter(|f| f.kind == "provision-applied")
        .collect();
    assert_eq!(applied.len(), 1, "answered once");
    assert!(
        !all.iter()
            .any(|f| f.kind == "ballot-opened" || f.kind == "provision-enacted"),
        "no ballot: in force from genesis"
    );
    deductions_follow_enactment(&all, true, "in force at genesis");
    let first_late = all
        .iter()
        .find(|f| f.kind == "late-for-shift")
        .map(|f| f.id)
        .expect("a lateness");
    assert!(
        all.iter()
            .any(|f| f.kind == "wage-deduction-due" && f.cause == Some(first_late)),
        "the very first lateness already costs"
    );
    let stopped = fresh("gov-in-force-stopped");
    arm.run(1, 1, &stopped);
    arm.run(1, DAYS, &stopped);
    Tables::read(&stopped).assert_same_history(
        &Tables::read(&straight),
        "in force at genesis: resumed at day 1 vs uninterrupted",
    );
    for save in [&straight, &stopped] {
        let output = mineworld(&[
            "replay",
            arm.world.path(),
            "--save",
            save.to_str().expect("a printable path"),
        ]);
        assert!(
            output.status.success(),
            "replay: {}",
            headless::stderr(&output)
        );
    }
}

/// G20-B (`ARC-385`) end to end: `lateness-fines` enacted by the schedule at day 1, 07:00 — the instant a
/// `--days 1` run stops at — and repealed at day 3, 07:00, with no ballot. Employment answers both; fines
/// fall only between them; a save stopped exactly at the enactment's instant resumes to the uninterrupted
/// history byte for byte, and both saves replay.
#[test]
fn a_scheduled_change_is_answered_and_survives_a_restart_at_its_instant() {
    let scheduled = GOVERNANCE.replace(
        "ballots:\n  - { provision: lateness-fines, change: enact, day: 0, at: \"18:00\" }\n",
        "scheduled:\n  - { provision: lateness-fines, change: enact, day: 1, at: \"07:00\" }\n  \
             - { provision: lateness-fines, change: repeal, day: 3, at: \"07:00\" }\n",
    );
    assert!(scheduled.contains("scheduled:") && !scheduled.contains("ballots"));
    let arm = Arm::governed_by("scheduled", &scheduled, 0, 0, &[]);
    let straight = fresh("gov-scheduled-straight");
    arm.run(1, DAYS, &straight);
    let all = facts(&straight);
    let kind = |name: &str| {
        all.iter()
            .filter(|f| f.kind == name)
            .map(|f| f.id)
            .collect::<Vec<_>>()
    };
    assert!(kind("ballot-opened").is_empty(), "no ballot");
    let (applied, lifted) = (kind("provision-applied"), kind("provision-lifted"));
    assert_eq!((applied.len(), lifted.len()), (1, 1), "answered once each");
    let enacted = all
        .iter()
        .find(|f| f.kind == "provision-enacted")
        .expect("enacted");
    assert_eq!(enacted.payload["by"], serde_json::json!("schedule"));
    assert!(enacted.payload.get("ballot").is_none());
    let due = kind("wage-deduction-due");
    assert!(!due.is_empty(), "fines while in force");
    assert!(
        due.iter().all(|id| applied[0] < *id && *id < lifted[0]),
        "fines only between the scheduled enactment and repeal"
    );
    let stopped = fresh("gov-scheduled-stopped");
    arm.run(1, 1, &stopped);
    arm.run(1, DAYS, &stopped);
    Tables::read(&stopped).assert_same_history(
        &Tables::read(&straight),
        "scheduled: stopped at the enactment's instant vs uninterrupted",
    );
    for save in [&straight, &stopped] {
        let output = mineworld(&[
            "replay",
            arm.world.path(),
            "--save",
            save.to_str().expect("a printable path"),
        ]);
        assert!(
            output.status.success(),
            "replay: {}",
            headless::stderr(&output)
        );
    }
}

/// G20-B §3.2 (Q-B-1): a save whose `governance` is version 1, as every build before G20-B wrote it, is refused by
/// `run` and by `replay` naming `governance`, saved 1 and running 2; every row stays as it was; `inspect` still reads
/// it. The save is this build's with that one number set back, so no other pack's next version can be named first.
#[test]
fn a_save_from_before_g20b_is_refused_by_name_and_left_as_it_was() {
    const BALLOT_ROOM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/ballot-room");
    let save = fresh("gov-pre-g20b");
    let path = save.to_str().expect("a printable path");
    let run = || {
        mineworld(&[
            "run",
            BALLOT_ROOM,
            "--headless",
            "--seed",
            "1",
            "--days",
            "1",
            "--save",
            path,
        ])
    };
    let written = run();
    assert!(written.status.success(), "{}", headless::stderr(&written));
    {
        let file = mineworld_persistence::SqliteBackend::file(&save);
        let connection = rusqlite::Connection::open(file).expect("the save opens");
        let body: Vec<u8> = connection
            .query_row("SELECT body FROM manifest", [], |row| row.get(0))
            .expect("a manifest");
        let body = String::from_utf8(body).expect("JSON");
        let (now, then) = (
            r#""system":"governance","version":2"#,
            r#""system":"governance","version":1"#,
        );
        assert_eq!(body.matches(now).count(), 1, "{body}");
        connection
            .execute(
                "UPDATE manifest SET body = ?1",
                [body.replace(now, then).into_bytes()],
            )
            .expect("set back");
    }
    let before = Tables::read(&save);
    let replayed = mineworld(&["replay", BALLOT_ROOM, "--save", path]);
    for (what, output) in [("run", &run()), ("replay", &replayed)] {
        let said = headless::stderr(output);
        assert!(!output.status.success(), "{what} refuses");
        assert!(
            said.contains(
                "system 'governance' is v2 here, but the save was written by the older v1"
            ),
            "{what}: {said}"
        );
    }
    let after = Tables::read(&save);
    after.assert_same_history(&before, "the refused save is left as it was");
    assert_eq!(after.manifest, before.manifest, "its manifest too");
    let inspected = mineworld(&["inspect", path, "--last", "1"]);
    assert!(
        inspected.status.success(),
        "{}",
        headless::stderr(&inspected)
    );
    assert!(headless::stdout(&inspected).contains("governance v1"));
}
