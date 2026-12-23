//! T-6: which places a walk goes to, from what the Person is told and nothing else.

mod support;

use support::{CAFE, HOME, PARK, SOUP, STORE, STREET, Scene, did};

#[test]
fn a_hungry_person_walks_to_an_open_shop_and_never_to_a_closed_one() {
    let town = |cafe, store| {
        Scene::at(STREET)
            .urge("food", 2)
            .door(CAFE, &["cafe"])
            .door(STORE, &["grocery"])
            .door(PARK, &["park"])
            .shop(CAFE, cafe, &[SOUP])
            .shop(STORE, store, &[SOUP])
    };
    assert_eq!(town(true, false).chosen(), did("walk-to", Some(CAFE)));
    assert_eq!(town(false, true).chosen(), did("walk-to", Some(STORE)));
    assert_eq!(town(false, false).chosen(), None);
}

/// C1: that an open shop is sold out is learned by going there. Telling it from afar would be omniscience.
#[test]
fn a_sold_out_shop_is_found_out_by_going_there() {
    let from_street = |stocked: &[u64]| {
        Scene::at(STREET)
            .urge("food", 2)
            .door(CAFE, &["cafe"])
            .shop(CAFE, true, stocked)
            .chosen()
    };
    assert_eq!(from_street(&[]), did("walk-to", Some(CAFE)));
    assert_eq!(from_street(&[]), from_street(&[SOUP]));
    // Inside, nothing is offered: on to the next open shop, never to the one they stand in.
    let inside = Scene::at(CAFE)
        .urge("food", 2)
        .door(STORE, &["grocery"])
        .shop(CAFE, true, &[])
        .shop(STORE, true, &[SOUP]);
    assert_eq!(inside.chosen(), did("walk-to", Some(STORE)));
}

#[test]
fn home_is_ones_own_and_only_when_it_is_disclosed() {
    let tired = Scene::at(STREET)
        .urge("sleep", 2)
        .door(HOME, &["residential"])
        .door(CAFE, &["cafe"]);
    assert_eq!(tired.chosen(), did("walk-to", Some(HOME)));
    let mut homeless = tired.clone();
    homeless.mine.clear();
    assert_eq!(homeless.chosen(), None);
    let mut there = tired;
    there.here = HOME;
    assert_eq!(there.chosen(), None, "one does not walk to where one is");
}
