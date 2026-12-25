//! T-6: which places a walk goes to, from what the Person is told and nothing else.

mod support;

use support::{BO, CAFE, HOME, PARK, SOUP, STORE, STREET, Scene, did, parameters};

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

/// Whoever has just woken is still sleepy, and the next morning is too far off for `sleep-until`. They stay in:
/// with company alone to choose by they would go out, be sent home by sleepiness, and go out again.
#[test]
fn somebody_sleepy_at_home_stays_there_though_no_sleep_is_offered() {
    let groggy = |sleep| {
        Scene::at(HOME)
            .in_a("residential")
            .urge("sleep", sleep)
            .urge("company", 1)
            .refused("sleep-until", None)
            .door(PARK, &["park"])
    };
    assert_eq!(groggy(1).chosen(), None);
    assert_eq!(groggy(0).chosen(), did("walk-to", Some(PARK)));
    let hungry = groggy(1)
        .urge("food", 2)
        .door(STORE, &["grocery"])
        .shop(STORE, true, &[]);
    assert_eq!(hungry.chosen(), did("walk-to", Some(STORE)));
}

/// Staying keeps nobody from what they can do where they are; it keeps them from walking out for less.
#[test]
fn whoever_stays_still_does_what_a_weaker_need_asks_if_they_need_not_leave() {
    let sleepier = Scene::at(HOME)
        .in_a("residential")
        .urge("sleep", 3)
        .urge("food", 2)
        .refused("sleep-until", None)
        .door(STORE, &["grocery"])
        .shop(STORE, true, &[SOUP]);
    assert_eq!(sleepier.chosen(), None);
    assert_eq!(sleepier.item_offer("eat", SOUP).chosen(), did("eat", None));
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

/// The operator's ruling of 2026-12-22 (F-MT2-36): a person knows what kind of place each place they can walk
/// to is, so hunger at home, two doorways from the café, takes them out.
#[test]
fn a_place_beyond_the_next_door_is_chosen_by_the_tags_its_way_carries() {
    let home = |tags| {
        Scene::at(HOME)
            .urge("food", 2)
            .door(STREET, &["street"])
            .way(STREET, &["street"])
            .way(CAFE, tags)
            .shop(CAFE, true, &[])
    };
    assert_eq!(home(&["cafe"]).chosen(), did("walk-to", Some(CAFE)));
    assert_eq!(home(&["office"]).chosen(), None);
}

/// The operator's ruling of 2026-12-22 (F-MT2-37): somebody lonely goes to an open café or the park, and stays
/// until somebody comes, a stronger need arises or the place closes.
mod company {
    use super::*;

    fn in_the_cafe(open: bool) -> Scene {
        Scene::at(CAFE)
            .in_a("cafe")
            .urge("company", 1)
            .door(PARK, &["park"])
            .way(STORE, &["grocery"])
            .shop(CAFE, open, &[])
    }

    #[test]
    fn a_lonely_person_goes_out_without_knowing_who_is_there() {
        let out = |cafe| {
            Scene::at(HOME)
                .urge("company", 1)
                .way(CAFE, &["cafe"])
                .shop(CAFE, cafe, &[])
        };
        assert_eq!(out(true).chosen(), did("walk-to", Some(CAFE)));
        assert_eq!(out(false).chosen(), None, "its sign says closed");
        assert_eq!(
            out(false).way(PARK, &["park"]).chosen(),
            did("walk-to", Some(PARK)),
            "a park has no sign and is never closed"
        );
    }

    #[test]
    fn they_stay_until_the_place_closes() {
        assert_eq!(in_the_cafe(true).chosen(), None);
        assert_eq!(in_the_cafe(false).chosen(), did("walk-to", Some(PARK)));
        let wanderer = parameters(
            r#"{"choice": {"serves": {"company": [{"walk-to": {"tags": ["cafe", "park"]}}]}}}"#,
        )
        .expect("accepted");
        assert_eq!(
            in_the_cafe(true).chosen_with(&wanderer, support::SEED),
            did("walk-to", Some(PARK)),
            "without `stay` they walk between the two for ever"
        );
    }

    #[test]
    fn somebody_who_comes_is_invited_and_an_invitation_is_accepted() {
        let met = in_the_cafe(true).open_offer("invite", Some(BO));
        assert_eq!(met.chosen(), did("invite", Some(BO)));
        assert_eq!(
            met.offer("accept-invitation", Some(BO)).chosen(),
            did("accept-invitation", Some(BO))
        );
    }

    #[test]
    fn a_stronger_need_takes_them_away_and_a_weaker_one_does_not() {
        let hungry = in_the_cafe(true).urge("food", 2).shop(STORE, true, &[SOUP]);
        assert_eq!(hungry.chosen(), did("walk-to", Some(STORE)));
        let mut lonelier = in_the_cafe(true)
            .urge("sleep", 1)
            .door(HOME, &["residential"]);
        assert_eq!(
            lonelier.chosen(),
            did("walk-to", Some(HOME)),
            "sleep comes first in a tie"
        );
        lonelier.urges[0].1 = 2;
        assert_eq!(lonelier.chosen(), None);
    }
}
