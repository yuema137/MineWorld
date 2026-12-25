//! T-15 for needs (`pr-mt2-drive-occasions.md` §4; `ARC-398`): no felt word of hunger, tiredness or
//! sleepiness changes with time alone before the instant the provider answers, and one changes at it.
//!
//! In consumption's tests with the other needs tests (they eat through this pack). Each world of
//! `needs_world` is walked awake, asleep, and after a meal, under every hunger and tiredness model; the
//! oracle is the `needs` record's own `words` and `felt`, as disclosed at every sampled second.

mod needs_world;

use mineworld_contracts::{ActionResult, WorldTime};
use mineworld_needs::NeedsSystem;
use mineworld_needs::occasion::HORIZON_SECONDS;
use mineworld_presence::OccasionProvider;
use mineworld_test_support::occasions::check;
use needs_world::{HOUR, Kind, Town};
use serde_json::Value;

/// The words `who` feels now.
fn felt(town: &Town, who: &str) -> (Value, Value) {
    let record = town.disclosed(who, who).expect("a needs record");
    (record["words"].clone(), record["felt"].clone())
}

/// Walks `hours` from now, asking for `who`; the answers.
fn walked(town: &mut Town, who: &str, hours: i64) -> Vec<i64> {
    let person = town.id(who);
    let start = town.now().seconds();
    check(start, start + hours * HOUR, 1_200, false, |at| {
        town.pass_to(WorldTime::from_seconds(at));
        let next = NeedsSystem.next_occasion(&town.world.read(), person, town.now());
        (felt(town, who), next.map(|next| next.seconds()))
    })
}

fn accepted(result: &ActionResult) -> bool {
    matches!(result, ActionResult::Accepted { .. })
}

/// Awake under the linear models, the answers are the instants the authored rates reach each threshold,
/// computed by hand from the starting levels (hunger 300, tiredness 700 at instant 0):
///
/// ```text
/// ana  400/600/900, hunger 120/h  3 000, 9 000, 18 000 s   tiredness 60/h  900 at 12 000 s
/// eli  300/500/800, hunger 120/h  6 000, 15 000 s          tiredness 60/h  800 at 6 000 s, together
/// dee  300/500/800, hunger 90/h   8 000, 20 000 s          tiredness 60/h  800 at 6 000 s
/// ```
#[test]
fn awake_the_linear_answers_are_the_hand_computed_crossings() {
    for (kind, who, crossings) in [
        (Kind::FlatAndCafe, "ana", vec![3_000, 9_000, 12_000, 18_000]),
        (Kind::NightShift, "eli", vec![6_000, 15_000]),
        (Kind::NightShift, "dee", vec![6_000, 8_000, 20_000]),
    ] {
        let mut town = Town::new(kind);
        let answers = walked(&mut town, who, 48);
        // After the last crossing nothing changes: the horizon, an instant to ask again.
        let changes: Vec<i64> = answers.into_iter().filter(|at| *at <= 24 * HOUR).collect();
        assert_eq!(changes, crossings, "{kind:?} {who}");
    }
}

/// Awake under three-process, sleepiness rises and falls with the hour: every answer within two days is a
/// word changing at that very second, and it changes both ways.
#[test]
fn awake_every_three_process_answer_is_a_word_changing() {
    let mut town = Town::new(Kind::ThreeProcess);
    let mut again = Town::new(Kind::ThreeProcess);
    let answers = walked(&mut town, "ana", 48);
    assert!(answers.len() >= 4, "{answers:?}");
    for at in answers {
        again.pass_to(WorldTime::from_seconds(at - 1));
        let before = felt(&again, "ana");
        again.pass_to(WorldTime::from_seconds(at));
        assert_ne!(felt(&again, "ana"), before, "at {at}");
    }
}

/// Asleep: tiredness falls (linear), and under three-process sleepiness is not felt at all; hunger goes on
/// rising in both. The sleep ends by a fact, so the walk stops a minute before the alarm.
#[test]
fn asleep_nothing_changes_before_the_answer() {
    for kind in [Kind::FlatAndCafe, Kind::ThreeProcess] {
        let mut town = Town::new(kind);
        town.pass_to(WorldTime::from_seconds(HOUR));
        assert!(accepted(&town.sleep("ana", 600)), "{kind:?}");
        let answers = walked(&mut town, "ana", 9);
        assert!(
            !answers.is_empty(),
            "{kind:?}: a word changes in nine hours"
        );
    }
}

/// A meal moves the answer: asked just after eating, it is later than what was answered just before.
#[test]
fn a_meal_moves_the_next_change() {
    let mut town = Town::new(Kind::FlatAndCafe);
    town.pass_to(WorldTime::from_seconds(12 * HOUR));
    let (person, ask) = (town.id("ana"), |town: &Town, person| {
        NeedsSystem.next_occasion(&town.world.read(), person, town.now())
    });
    let before = ask(&town, person).expect("answered");
    assert!(accepted(&town.eat("ana", "soup")));
    let after = ask(&town, person).expect("answered");
    assert_ne!(before, after);
    let answers = walked(&mut town, "ana", 24);
    assert_eq!(answers.first().copied(), Some(after.seconds()));
}

/// A Person without needs is answered never; one whose words are all at their last band is answered the
/// horizon, an instant to ask again, never "never".
#[test]
fn without_needs_never_and_saturated_the_horizon() {
    let mut town = Town::new(Kind::FlatAndCafe);
    let read = |town: &Town, who: &str| {
        NeedsSystem.next_occasion(&town.world.read(), town.id(who), town.now())
    };
    assert_eq!(read(&town, "cy"), None);
    town.pass_to(WorldTime::from_seconds(40 * 24 * HOUR));
    assert_eq!(
        read(&town, "ana"),
        Some(WorldTime::from_seconds(
            town.now().seconds() + HORIZON_SECONDS
        ))
    );
}
