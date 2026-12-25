//! T-15 for schedule (`pr-mt2-drive-occasions.md` §4; `ARC-398`): what a Person is shown of their day moves on
//! exactly when the provider says, and somebody without a routine is answered never.

mod support;

use mineworld_presence::OccasionProvider;
use mineworld_schedule::ScheduleSystem;
use mineworld_test_support::occasions::check;
use support::{Town, t};

const HOUR: i64 = 3_600;

/// Alice's day turns at 06:00 and 18:00; two days from midnight, across the part that wraps past it.
#[test]
fn a_day_moves_on_at_the_answered_instants() {
    let (mut town, _) = Town::begun();
    let alice = town.alice;
    let turns = check(0, 48 * HOUR - 1, 400, true, |at| {
        let _ = town.world.advance_to(t(at)).expect("advances");
        let next = ScheduleSystem.next_occasion(&town.world.read(), alice, t(at));
        let seen = town.observation(alice, t(at));
        let view = serde_json::to_value(seen.entities()).expect("encodes");
        (view, next.map(|next| next.seconds()))
    });
    let expected = [6, 18, 30, 42].map(|hour| hour * HOUR);
    assert_eq!(turns, expected);
}

#[test]
fn a_person_without_a_routine_is_answered_never() {
    let (town, _) = Town::begun();
    let next = ScheduleSystem.next_occasion(&town.world.read(), town.bob, t(0));
    assert_eq!(next, None);
}
