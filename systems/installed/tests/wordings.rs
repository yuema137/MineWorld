//! The wording gate (`ARC-396`; PR FR-1 C2, invariant I-FR-6): every kind of fact an installed pack can state to a
//! Person is worded by its owner, or is on the frozen, shrinking pending list, or is on the untold list with the reason
//! why its owner has nothing to tell of it (`wordings-untold.txt`), or is declared internal (and then the
//! kernel refuses any emission of it that is not `SystemInternal`).
//!
//! "Worded" is tested, not declared: the owner's own sample of the fact (`SystemPack::wording_samples`) must be
//! worded for its actor **and** for one other perceiver (N2), with different text where the sample says the
//! perspectives differ. The two lists together must equal exactly what is neither internal nor worded, and share no
//! kind, so a kind leaves the pending list only by being worded or judged (M1, M2, M17).
//!
//! The gate also writes the **wording fingerprint** (the PR design's §9.4): every sample's wording, one line per
//! `(pack, kind, perspective)`, sorted, in `wordings.fingerprint`. A wording is a language-model seat's input, so a
//! wording change must show in review; the test fails while the file is stale. A research run manifest records the
//! SHA-256 of that file beside its build commit.

use std::collections::{BTreeMap, BTreeSet};

use mineworld_contracts::{EventTypeId, SystemId, Wording};
use mineworld_installed_systems::AVAILABLE;
use mineworld_sdk::__private::ProviderContexts;
use mineworld_sdk::wording::wording_faults;

const PENDING: &str = include_str!("wordings-pending.txt");
const UNTOLD: &str = include_str!("wordings-untold.txt");
const FINGERPRINT: &str = include_str!("wordings.fingerprint");

/// `pack<TAB>kind<TAB>phase` per line; `#` starts a comment.
fn pending() -> BTreeSet<(String, String)> {
    listed(PENDING, |phase| phase.starts_with("FR-"))
}

/// `pack<TAB>kind<TAB>reason` per line.
fn untold() -> BTreeSet<(String, String)> {
    listed(UNTOLD, |reason| !reason.trim().is_empty())
}

fn listed(list: &str, third: impl Fn(&str) -> bool) -> BTreeSet<(String, String)> {
    list.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let mut fields = line.split('\t');
            let pack = fields.next().unwrap_or_default().to_owned();
            let kind = fields.next().unwrap_or_default().to_owned();
            assert!(
                fields.next().is_some_and(&third),
                "each line names the FR phase that words it, or why there is nothing to tell: {line:?}"
            );
            (pack, kind)
        })
        .collect()
}

/// Every kind of fact some installed pack emits, under its vocabulary owner, and whether every emitter of it
/// declares it internal.
fn owned_kinds() -> BTreeMap<(SystemId, EventTypeId), bool> {
    let mut kinds: BTreeMap<(SystemId, EventTypeId), bool> = BTreeMap::new();
    for capability in AVAILABLE {
        let declaration = capability.declaration();
        for kind in declaration.emits() {
            let owner = declaration
                .emits_owned_by_others()
                .iter()
                .find(|(borrowed, _)| borrowed == kind)
                .map_or_else(|| declaration.system().clone(), |(_, owner)| owner.clone());
            let internal = declaration.is_internal(kind);
            kinds
                .entry((owner, kind.clone()))
                .and_modify(|all| *all &= internal)
                .or_insert(internal);
        }
    }
    kinds
}

struct Judged {
    worded: BTreeSet<(String, String)>,
    lines: Vec<String>,
    problems: Vec<String>,
}

/// Asks each pack to word each of its samples for the actor and for the other perceiver.
fn judge_samples() -> Judged {
    let mut judged = Judged {
        worded: BTreeSet::new(),
        lines: Vec::new(),
        problems: Vec::new(),
    };
    let contexts = ProviderContexts::none();
    for capability in AVAILABLE {
        let pack = capability.id();
        let words = capability.wording(&contexts);
        for sample in capability.wording_samples() {
            let kind = sample.fact.event_type().clone();
            let read = sample.world.read();
            let actor = words.fact(&sample.fact, sample.actor, &read);
            let other = words.fact(&sample.fact, sample.other, &read);
            let name = format!("{pack} {kind}");
            match (&actor, &other) {
                (Some(actor), Some(other)) => {
                    if sample.perspectives_differ && actor.text() == other.text() {
                        judged.problems.push(format!(
                            "{name}: the actor and the other perceiver read the same text, though the sample \
                             says the perspectives differ"
                        ));
                    }
                    for (perspective, wording) in [("actor", actor), ("other", other)] {
                        judged.lines.push(line(&name, perspective, wording));
                    }
                    judged
                        .worded
                        .insert((pack.as_str().to_owned(), kind.as_str().to_owned()));
                }
                _ => judged.problems.push(format!(
                    "{name}: worded for the actor: {}, for the other perceiver: {} — both are required (N2)",
                    actor.is_some(),
                    other.is_some()
                )),
            }
        }
    }
    // What lateness costs, as notices and ballots say it: no fact of employment's, so no sample above holds it.
    for (name, wording) in mineworld_employment::terms_wordings() {
        judged
            .lines
            .push(line("employment", &format!("terms {name}"), &wording));
    }
    judged.lines.sort();
    judged
}

fn line(name: &str, perspective: &str, wording: &Wording) -> String {
    let rule = wording
        .rule()
        .map_or(String::new(), |rule| format!(" [rule {}]", rule.provision));
    format!("{name} {perspective}\t{}{rule}", wording.text())
}

#[test]
fn every_person_perceivable_kind_is_worded_pending_or_internal() {
    let before = wording_faults();
    let judged = judge_samples();
    let mut problems = judged.problems;
    let mut unworded = BTreeSet::new();
    for ((owner, kind), internal) in owned_kinds() {
        let key = (owner.as_str().to_owned(), kind.as_str().to_owned());
        if internal {
            if judged.worded.contains(&key) {
                problems.push(format!(
                    "{owner} {kind}: declared internal, so nobody perceives it, yet it is worded"
                ));
            }
            continue;
        }
        if !judged.worded.contains(&key) {
            unworded.insert(key);
        }
    }
    let (pending, untold) = (pending(), untold());
    for (pack, kind) in pending.intersection(&untold) {
        problems.push(format!("{pack} {kind}: both pending and untold"));
    }
    let listed: BTreeSet<_> = pending.union(&untold).cloned().collect();
    for (pack, kind) in listed.difference(&unworded) {
        problems.push(format!(
            "{pack} {kind}: listed as pending or untold, but it is worded, internal or no longer emitted — remove it"
        ));
    }
    for (pack, kind) in unworded.difference(&listed) {
        problems.push(format!(
            "{pack} {kind}: a person can perceive it, and it is neither worded (no sample worded for both \
             perspectives), nor declared internal, nor listed as pending or untold"
        ));
    }
    assert_eq!(
        wording_faults(),
        before,
        "a sample's wording was shortened, malformed or panicked"
    );
    assert!(
        problems.is_empty(),
        "the wording gate (I-FR-6):\n  {}",
        problems.join("\n  ")
    );
}

#[test]
fn the_wording_fingerprint_is_current() {
    let judged = judge_samples();
    let mut written = String::from(
        "# The wording fingerprint (pr-fr-worded-facts.md §9.4): every sample wording, sorted. Generated by\n\
         # systems/installed/tests/wordings.rs; a run manifest records the SHA-256 of this file.\n",
    );
    for line in &judged.lines {
        written.push_str(line);
        written.push('\n');
    }
    assert!(
        FINGERPRINT == written,
        "systems/installed/tests/wordings.fingerprint is stale. If the wording change is intended, replace the \
         file's content by hand with:\n{written}"
    );
}
