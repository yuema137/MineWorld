//! T-15 for sleep (`pr-mt2-drive-occasions.md` §4; `ARC-398`): the `sleep-until` offer changes with time
//! alone exactly at the instants the provider answers.
//!
//! Oracles by hand from the parameters: a morning at 07:00, at most `longest_minutes` ahead and strictly
//! more than `shortest_minutes` ahead.
//!
//! ```text
//! flat-and-park  840 / 15   available from 17:00 (07:00 − 14 h); the next morning's from 06:45
//! naps           60 / 120   the longest is under the shortest: never available, but the morning moves
//! ```

mod support;

use mineworld_presence::OccasionProvider;
use mineworld_sleep::SleepSystem;
use mineworld_test_support::occasions::check;
use serde_json::Value;
use support::{Kind, Town};

const DAY: i64 = 86_400;
const HOUR: i64 = 3_600;

/// `who`'s offers with no target, without a refusal's detail: its text names the instant it was asked at.
fn offered(town: &Town, who: &str) -> Vec<Value> {
    town.observation(who)
        .affordances()
        .iter()
        .filter(|affordance| affordance.target().is_none())
        .map(|affordance| {
            let mut offer = serde_json::to_value(affordance).expect("encodes");
            strip_detail(&mut offer);
            offer
        })
        .collect()
}

fn strip_detail(value: &mut Value) {
    if let Value::Object(fields) = value {
        fields.remove("detail");
        fields.values_mut().for_each(strip_detail);
    }
}

/// Walks three days from 02:00, asking for `who`; the answers.
fn walked(town: &mut Town, who: &str, until: i64) -> Vec<i64> {
    let person = town.person(who);
    check(town.now().seconds(), until, 120, true, |at| {
        town.pass_to(mineworld_contracts::WorldTime::from_seconds(at));
        let next = SleepSystem.next_occasion(&town.world.read(), person, town.now());
        (offered(town, who), next.map(|next| next.seconds()))
    })
}

/// Awake: available from 17:00, and at 06:45 the offer moves to the next day's morning, out of reach
/// again. Ana may sleep at home; Cy, on the street, may not, and his refusal's reason moves the same way.
#[test]
fn awake_the_offer_changes_at_17_00_and_06_45() {
    let daily = |second: i64| (0..3).map(move |day| day * DAY + second);
    let mut expected: Vec<i64> = daily(17 * HOUR).chain(daily(6 * HOUR + 45 * 60)).collect();
    expected.sort_unstable();
    for who in ["ana", "cy"] {
        let mut town = Town::new(Kind::FlatAndPark);
        assert_eq!(walked(&mut town, who, 3 * DAY), expected, "{who}");
    }
}

/// Asleep: every offer is refused until `woke`, a fact, so the provider answers never and nothing changes.
#[test]
fn asleep_nothing_changes_with_time_alone() {
    let mut town = Town::new(Kind::FlatAndPark);
    let (_, facts) = town.sleep("ana", 600);
    assert!(!facts.is_empty() && town.asleep("ana").is_some());
    let until = town.now().seconds() + 600 * 60 - 1;
    assert_eq!(walked(&mut town, "ana", until), Vec::<i64>::new());
}

/// A longest sleep shorter than the shortest: `sleep-until` is never available, and the only change is
/// the morning's, at 05:00 (07:00 − 120 min), not at 06:00 (07:00 − 60 min).
#[test]
fn an_offer_that_is_never_available_still_moves_with_its_morning() {
    let section = r#"{ "parameters": [ { "longest_minutes": 60, "shortest_minutes": 120 } ] }"#;
    let mut town = Town::configured(section, "[]");
    let person = town.person("ana");
    let next = SleepSystem.next_occasion(&town.world.read(), person, town.now());
    assert_eq!(next.map(|next| next.seconds()), Some(5 * HOUR));
    // Refused before and after for the same reason: no visible change, so a lower bound only.
    let answers = check(town.now().seconds(), DAY, 120, false, |at| {
        town.pass_to(mineworld_contracts::WorldTime::from_seconds(at));
        let next = SleepSystem.next_occasion(&town.world.read(), person, town.now());
        (offered(&town, "ana"), next.map(|next| next.seconds()))
    });
    assert_eq!(answers, vec![5 * HOUR]);
}
