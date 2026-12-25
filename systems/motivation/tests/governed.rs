//! T-9 (`pr-mt1-traits-social.md` D-MT1-3; I-MT1-2; M-8): a `while: <provision>` entry on the alone
//! half-life applies while the provision is in force (governance's ballots in the fixture) and is lifted
//! after; `motivation` states no fact of its own while running.
//!
//! Bo (no trait) is alone all day: base half-life 378 min; 189 min while `quiet-hours` is in force (09:15 …
//! 11:15, after two ballots of 15 minutes).

mod support;

use mineworld_contracts::ActionResult;
use mineworld_governance::{BallotId, Choice, Vote};
use support::{Cafe, HOUR, Scratch, Setup, t};

const GOVERNANCE: &str = r#"{ "provisions": { "quiet-hours": { "quorum": 1, "pass_permille": 501,
    "voting_minutes": 15 } },
  "ballots": [ { "provision": "quiet-hours", "change": "enact", "day": 0, "at": "09:00" },
               { "provision": "quiet-hours", "change": "repeal", "day": 0, "at": "11:00" } ] }"#;

const GOVERNED: &str = r#"{ "parameters": [ { "alone_half_life_minutes": 378 },
    { "while": "quiet-hours", "alone_half_life_minutes": 189 } ] }"#;

const UNGOVERNED: &str = r#"{ "parameters": [ { "alone_half_life_minutes": 378 } ] }"#;

/// Bo's company at each quarter hour from 07:00 to 14:00.
fn run(section: &str, name: &str) -> (Vec<u64>, Vec<String>) {
    let scratch = Scratch::new(format!("motivation-t9-{name}"));
    let setup = Setup {
        section: Some(section.to_owned()),
        traits: Vec::new(),
        governance: Some(GOVERNANCE.to_owned()),
        needs: None,
    };
    let mut cafe = Cafe::begin(&scratch, setup);
    let mut company = Vec::new();
    for quarter in 0..=28 {
        let at = quarter * 900;
        for (ballot, when) in [(1, 2 * HOUR + 300), (2, 4 * HOUR + 300)] {
            if when > at - 900 && when <= at {
                let vote = Vote::new(BallotId::new(ballot), Choice::Yes);
                let result = cafe.request("ivy", None, &vote, t(when));
                assert!(
                    matches!(result, ActionResult::Accepted { .. }),
                    "{result:?}"
                );
            }
        }
        cafe.advance(t(at));
        company.push(cafe.intensity("bo", "company"));
    }
    let kinds = cafe
        .log
        .iter()
        .map(|event| event.event_type().as_str().to_owned())
        .collect();
    (company, kinds)
}

/// `1 000 − (1 000 − x) · 2^(−s/h)`: the oracle for the alone curve (floating point, test only).
fn alone(from: u64, seconds: f64, half_life: f64) -> f64 {
    1_000.0 - (1_000.0 - from as f64) * (-seconds / half_life).exp2()
}

#[test]
fn a_provision_shortens_the_half_life_only_while_in_force() {
    let (governed, kinds) = run(GOVERNED, "governed");
    let (plain, _) = run(UNGOVERNED, "plain");
    assert!(
        kinds.iter().any(|kind| kind == "provision-enacted"),
        "{kinds:?}"
    );
    assert!(kinds.iter().any(|kind| kind == "provision-repealed"));
    assert!(
        kinds
            .iter()
            .all(|kind| !kind.starts_with("motivation-")
                || kind == "motivation-interactions-configured"),
        "motivation states only its configured fact: {kinds:?}"
    );
    // Before the enactment (quarters 0 … 9, up to 09:15) the two worlds agree.
    assert_eq!(governed[..=9], plain[..=9]);
    // In force (09:15 … 11:15): the shorter half-life. Quarter 10 is 09:30.
    for quarter in 10..=17 {
        let expected = alone(governed[quarter - 1], 900.0, 189.0 * 60.0);
        assert!(
            (governed[quarter] as f64 - expected).abs() <= 1.0,
            "{quarter}: {governed:?}"
        );
        assert!(governed[quarter] > plain[quarter]);
    }
    // Lifted after 11:15: the base half-life again, from wherever the level stood.
    for quarter in 18..=28 {
        let expected = alone(governed[quarter - 1], 900.0, 378.0 * 60.0);
        assert!(
            (governed[quarter] as f64 - expected).abs() <= 1.0,
            "{quarter}: {governed:?}"
        );
    }
}

/// T-18 (red team on #860, N3; M-N3). A `while:` provision scoped to a region — the G-20 A1 form — cannot
/// reach `motivation`'s parameters at all: the half-lives are scoped by the person alone (no place role),
/// and a region's parameter entries never carry `while:` (`ARC-380`, `ARC-384`). So the section that would
/// apply a café-only provision is refused as it loads, at its line and column, and the folded set can never
/// be applied town-wide. Both halves are refused on their own.
#[test]
fn a_region_scoped_provision_on_a_half_life_is_refused_at_load() {
    use mineworld_motivation::MotivationSystem;
    use mineworld_sdk::interactions::Section;
    use serde::Deserialize;
    let decode = |json: &str| {
        Section::<MotivationSystem>::deserialize(&mut serde_json::Deserializer::from_str(json))
            .map(|_| ())
            .map_err(|error| error.to_string())
    };
    let conditional = r#"{ "regions": { "cafe": { "parameters": [
        { "while": "quiet-hours", "alone_half_life_minutes": 189 } ] } } }"#;
    let refusal = decode(conditional).expect_err("refused");
    assert!(refusal.contains("line"), "{refusal}");
    let plain =
        r#"{ "regions": { "cafe": { "parameters": [ { "alone_half_life_minutes": 189 } ] } } }"#;
    let refusal = decode(plain).expect_err("a half-life is not a place's to set");
    assert!(
        refusal.contains("a region may not set 'alone_half_life_minutes'"),
        "{refusal}"
    );
}
