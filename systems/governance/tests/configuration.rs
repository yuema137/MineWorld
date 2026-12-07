//! At assembly, through the real World Pack loader with this pack in the installed set, a bad
//! `configure/governance.yaml` is refused by name, naming the file and what is wrong; a scheduled
//! ballot that does not open after the world begins is refused at genesis (`pr-gov-a-provisions.md`
//! §3.1, C3).

mod support;

use support::{file, pack, refusal};

fn refused_with(name: &str, text: &str, expected: &[&str]) {
    let message = refusal(&pack(name, text));
    for part in expected {
        assert!(message.contains(part), "{name}: {message}\nlacks: {part}");
    }
}

#[test]
fn overlapping_windows_on_one_provision_are_refused() {
    let text = file(1, 501, "").replace(
        "ballots:\n",
        "ballots:\n  - { provision: fines, change: repeal, day: 0, at: \"01:30\" }\n",
    );
    refused_with(
        "gov-overlap",
        &text,
        &[
            "governance.yaml",
            "ballots[1] and ballots[0] on 'fines' overlap",
        ],
    );
}

#[test]
fn an_unknown_provision_an_inapplicable_change_and_a_bound_are_refused() {
    let unknown = file(1, 501, "").replace("provision: fines", "provision: fine");
    refused_with(
        "gov-unknown",
        &unknown,
        &["ballots[0] is on 'fine', which provisions does not declare"],
    );
    let repeal = file(1, 501, "").replace("change: enact", "change: repeal");
    refused_with(
        "gov-inapplicable",
        &repeal,
        &["ballots[0] asks to repeal 'fines', which is not in force"],
    );
    refused_with(
        "gov-bound",
        &file(1, 1_001, ""),
        &["provisions.fines.pass_permille is 1 … 1000, not 1001"],
    );
    let typo = file(1, 501, "").replace("quorum:", "quorom:");
    refused_with("gov-typo", &typo, &["quorom", "line"]);
}

/// Two ballots on one provision that alternate, back to back, are accepted.
#[test]
fn alternating_ballots_that_do_not_overlap_are_accepted() {
    let text = file(1, 501, "").replace(
        "ballots:\n",
        "ballots:\n  - { provision: fines, change: repeal, day: 0, at: \"02:00\" }\n",
    );
    let scratch = pack("gov-alternating", &text);
    mineworld_worldpack::WorldPack::read(scratch.path())
        .expect("reads")
        .load(mineworld_contracts::WorldTime::EPOCH)
        .expect("loads");
}

/// The world begins at day 0 03:00 here, after the ballot's 01:00: the author's error, refused at
/// genesis by the domain-neutral kernel error, naming the entry.
#[test]
fn a_ballot_not_after_genesis_is_refused_at_genesis() {
    let scratch = pack("gov-early", &file(1, 501, ""));
    let message = mineworld_worldpack::WorldPack::read(scratch.path())
        .expect("reads")
        .load(mineworld_contracts::WorldTime::from_seconds(3 * 3_600))
        .map(|_| ())
        .expect_err("refused")
        .to_string();
    assert!(
        message.contains("ballot-not-after-genesis") && message.contains("ballots[0]"),
        "{message}"
    );
}
