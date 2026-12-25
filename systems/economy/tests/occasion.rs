//! T-15 for economy (`pr-mt2-drive-occasions.md` §4; `ARC-398`; mutant M-15): nothing a Person is shown or
//! offered by this pack changes before the instant its provider answers, and something changes at it.
//!
//! The store of `support` with its hours changed, seen through presence's real `observe`. Oracles are
//! instants computed by hand from the authored hours, on days 0 … 2.

mod support;

use mineworld_economy::occasion::{next_hours_change, next_proposal_lapse};
use mineworld_economy::{EconomySystem, ProposePrice};
use mineworld_presence::OccasionProvider;
use mineworld_test_support::occasions::check;
use serde_json::Value;
use support::{HOUR, SHOP, Setup, Town, t};

const DAY: i64 = 86_400;

/// The store's `economy:` with an `hours:` line, or none.
fn store(hours: Option<&str>) -> Setup {
    let hours = hours.map_or_else(String::new, |hours| format!(", hours: {hours}"));
    Setup::store(SHOP).with_economy(
        "corner-store",
        &format!(
            "{{ wallet: 1000, shop: {{ at: store, prices: {{ apple: 100, bread: 300, juice: 200 }}, \
             keepers: [felix]{hours} }} }}"
        ),
    )
}

/// Everything `who` is shown and offered at the world's now.
fn seen(town: &Town, who: &str) -> (Value, Value) {
    let observation = town.observation(who, town.world.now());
    let json = |value: serde_json::Result<Value>| value.expect("encodes");
    (
        json(serde_json::to_value(observation.entities())),
        json(serde_json::to_value(observation.affordances())),
    )
}

/// Walks three days with `hours`, asking for `who`; the provider's answers.
fn walked(hours: Option<&str>, who: &str) -> Vec<i64> {
    let mut town = Town::build(&store(hours), |_| {}).expect("begins");
    let id = town.id(who);
    check(0, 3 * DAY, 120, true, |at| {
        let _ = town.world.advance_to(t(at)).expect("advances");
        let next = EconomySystem.next_occasion(&town.world.read(), id, t(at));
        (seen(&town, who), next.map(|next| next.seconds()))
    })
}

/// The instants of the day `of_day`, on days 0, 1 and 2, in order.
fn daily(of_day: &[i64]) -> Vec<i64> {
    (0..3)
        .flat_map(|day| of_day.iter().map(move |second| day * DAY + second))
        .collect()
}

/// A boundary is an occasion for a customer in the store, for its keeper and for somebody on the street:
/// the sign is told to all of them (`ARC-364` N1-I6).
#[test]
fn a_shops_daytime_hours_are_exact_for_everybody() {
    let hours = Some("[{ from: \"08:00\", until: \"20:00\" }]");
    for who in ["alice", "felix", "carol"] {
        assert_eq!(walked(hours, who), daily(&[8 * HOUR, 20 * HOUR]), "{who}");
    }
}

/// Past midnight, split across the day, and two intervals that touch (at 12:00 and at midnight), where
/// nothing opens or closes and so nothing is answered.
#[test]
fn hours_past_midnight_split_and_touching_are_exact() {
    assert_eq!(
        walked(Some("[{ from: \"22:00\", until: \"06:00\" }]"), "alice"),
        daily(&[6 * HOUR, 22 * HOUR])
    );
    assert_eq!(
        walked(
            Some("[{ from: \"08:00\", until: \"12:00\" }, { from: \"14:00\", until: \"18:00\" }]"),
            "alice"
        ),
        daily(&[8 * HOUR, 12 * HOUR, 14 * HOUR, 18 * HOUR])
    );
    assert_eq!(
        walked(
            Some(
                "[{ from: \"08:00\", until: \"12:00\" }, { from: \"12:00\", until: \"14:00\" }, \
                 { from: \"20:00\", until: \"00:00\" }, { from: \"00:00\", until: \"02:00\" }]"
            ),
            "alice"
        ),
        daily(&[2 * HOUR, 8 * HOUR, 14 * HOUR, 20 * HOUR])
    );
}

/// No hours, closed all day, and open all day in two touching halves: never, and nothing changes.
#[test]
fn a_shop_that_never_opens_or_closes_answers_never() {
    for hours in [
        None,
        Some("[]"),
        Some("[{ from: \"00:00\", until: \"12:00\" }, { from: \"12:00\", until: \"00:00\" }]"),
    ] {
        assert_eq!(walked(hours, "alice"), Vec::<i64>::new(), "{hours:?}");
    }
}

/// Nobody but a living Person is answered: a place, or the organization that runs the shop.
#[test]
fn only_a_living_person_is_answered() {
    let town = Town::build(
        &store(Some("[{ from: \"08:00\", until: \"20:00\" }]")),
        |_| {},
    )
    .expect("begins");
    for who in ["store", "corner-store"] {
        assert_eq!(
            next_hours_change(&town.world.read(), town.id(who), t(0)),
            None,
            "{who}"
        );
    }
}

/// The store with no hours, where Grace asks bread, pen, apple and juice.
fn haggling() -> Town {
    let setup = store(None)
        .with_economy(
            "grace",
            "{ wallet: 1000, asks: { bread: 300, pen: 150, apple: 120, juice: 200 } }",
        )
        .carrying("grace", "{ bread: 2, pen: 1, apple: 2, juice: 1 }");
    Town::build(&setup, |_| {}).expect("begins")
}

/// `buyer` proposes 100 to Grace for `item` at second `at`; when the proposal lapses.
fn propose(town: &mut Town, buyer: &str, item: &str, at: u64) -> i64 {
    let action = ProposePrice::new(town.item(item), 100);
    let done = town
        .request(buyer, Some("grace"), &action, at)
        .expect("answers");
    let fact = done
        .events()
        .iter()
        .find(|fact| fact.event_type().as_str() == "price-proposed")
        .unwrap_or_else(|| panic!("{buyer} proposes for {item}: {:?}", done.result()));
    let payload: Value = serde_json::from_slice(fact.payload().payload()).expect("JSON");
    payload["valid_until"].as_i64().expect("an instant")
}

/// Walks from second 20 for two hours, asking for `who`.
fn haggled(town: &mut Town, who: &str, exact: bool) -> Vec<i64> {
    let id = town.id(who);
    check(20, 7_220, 120, exact, |at| {
        let _ = town.world.advance_to(t(at)).expect("advances");
        let next = next_proposal_lapse(&town.world.read(), id, t(at));
        (seen(town, who), next.map(|next| next.seconds()))
    })
}

/// A proposal lapses with no fact: the buyer loses its line and `withdraw-proposal`, the seller the
/// answers. The instant is the one the recorded proposal carries.
#[test]
fn a_proposals_lapse_is_exact_for_its_buyer_and_its_seller() {
    for who in ["bob", "grace"] {
        let mut town = haggling();
        let lapses = propose(&mut town, "bob", "bread", 10);
        assert!(lapses > 20, "still live when the walk begins: {lapses}");
        assert_eq!(haggled(&mut town, who, true), vec![lapses], "{who}");
    }
}

/// Eight live proposals fill a seller. Erin made none, yet what she is offered changes when the first of
/// them lapses; carol, on the street, is answered the same instants and shown nothing: a lower bound.
#[test]
fn a_full_sellers_first_lapse_reaches_somebody_who_proposed_nothing() {
    let mut town = haggling();
    let mut lapses = Vec::new();
    for (buyer, item) in [
        ("alice", "bread"),
        ("alice", "pen"),
        ("alice", "apple"),
        ("bob", "bread"),
        ("bob", "pen"),
        ("bob", "apple"),
        ("alice", "juice"),
        ("bob", "juice"),
    ] {
        let at = u64::try_from(lapses.len()).expect("small") + 1;
        lapses.push(propose(&mut town, buyer, item, at));
    }
    let before = seen(&town, "erin");
    assert_eq!(haggled(&mut town, "erin", false), lapses);
    assert_ne!(
        seen(&town, "erin"),
        before,
        "the seller is no longer full for her"
    );
}
