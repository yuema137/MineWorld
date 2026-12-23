//! T-15 for group-activity (`pr-mt2-drive-occasions.md` §4; `ARC-398`): what a Person is offered and shown
//! about invitations changes with time alone only at the instant the provider answers, one second after
//! the invitation's last.
//!
//! The café of `support`; an invitation is open 1 800 s, its `until` inclusive.

mod support;

use mineworld_group_activity::GroupActivitySystem;
use mineworld_presence::OccasionProvider;
use mineworld_test_support::occasions::check;
use serde_json::Value;
use support::{Cafe, GENESIS, t};

/// Walks from `from` seconds after genesis for an hour, asking for `who`; answers as offsets from genesis.
fn walked(cafe: &mut Cafe, who: mineworld_contracts::EntityId, from: i64) -> Vec<i64> {
    let start = GENESIS.seconds();
    check(start + from, start + 3_600, 400, true, |at| {
        let when = mineworld_contracts::WorldTime::from_seconds(at);
        let _ = cafe.world.advance_to(when).expect("advances");
        let next = GroupActivitySystem.next_occasion(&cafe.world.read(), who, when);
        let seen = cafe.observation(who, at - start);
        let view: (Value, Value) = (
            serde_json::to_value(seen.entities()).expect("encodes"),
            serde_json::to_value(seen.affordances()).expect("encodes"),
        );
        (view, next.map(|next| next.seconds()))
    })
    .into_iter()
    .map(|at| at - start)
    .collect()
}

/// Bob is invited by Alice at 10 and by Carol at 100: each lapses at its own instant, exactly.
#[test]
fn each_invitation_a_person_holds_lapses_at_the_answered_instant() {
    let mut cafe = Cafe::new();
    let (alice, bob, carol) = (cafe.alice, cafe.bob, cafe.carol);
    cafe.invite(10, alice, bob);
    cafe.invite(100, carol, bob);
    let held: Vec<i64> = cafe
        .invitations(bob)
        .expect("two invitations")
        .pending()
        .iter()
        .map(|invitation| invitation.until().seconds() - GENESIS.seconds() + 1)
        .collect();
    let mut expected = held.clone();
    expected.sort_unstable();
    assert_eq!(held.len(), 2);
    assert_eq!(walked(&mut cafe, bob, 101), expected);
}

/// The inviter is shown each invitation they made until it lapses, one of them declined, and somebody with no
/// invitation is answered never and shown nothing new.
#[test]
fn the_inviter_is_answered_too_and_nobody_else() {
    let mut cafe = Cafe::new();
    let (alice, bob, carol) = (cafe.alice, cafe.bob, cafe.carol);
    cafe.invite(10, alice, bob);
    cafe.invite(100, alice, carol);
    cafe.decline(200, bob, alice);
    assert_eq!(walked(&mut cafe, alice, 201), vec![1_811, 1_901]);

    let mut cafe = Cafe::new();
    cafe.invite(10, alice, bob);
    assert_eq!(walked(&mut cafe, carol, 11), Vec::<i64>::new());
    assert_eq!(t(0), GENESIS);
}

/// An invitation accepted: the activity it begins ends by a fact, and the provider names no instant for a
/// change that is one.
#[test]
fn an_accepted_invitation_leaves_nothing_to_wait_for() {
    let mut cafe = Cafe::new();
    let (alice, bob) = (cafe.alice, cafe.bob);
    cafe.invite(10, alice, bob);
    cafe.accept(20, bob, alice);
    assert!(cafe.participation(bob).is_some());
    let next = GroupActivitySystem.next_occasion(&cafe.world.read(), bob, t(20));
    assert_eq!(next, None);
}
