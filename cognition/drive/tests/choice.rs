//! T-4 and T-5: the decision list on Observations built by hand, its ties, and its refusals at load.

mod support;

use mineworld_decision::Seed;
use mineworld_drive::DriveParameters;
use support::{BO, CAFE, CY, FLOWERS, HOME, PEN, SCARF, SOUP, STORE, Scene, TEA, did, parameters};

#[test]
fn the_strongest_band_wins_and_precedence_breaks_a_tie() {
    let both = |food, sleep| {
        Scene::at(HOME)
            .urge("food", food)
            .urge("sleep", sleep)
            .item_offer("eat", SOUP)
            .offer("sleep-until", None)
    };
    assert_eq!(both(3, 2).chosen(), did("eat", None));
    assert_eq!(both(2, 3).chosen(), did("sleep-until", None));
    assert_eq!(
        both(2, 2).chosen(),
        did("sleep-until", None),
        "sleep comes first in a tie"
    );
    let food_first =
        parameters(r#"{"choice": {"precedence": ["food", "sleep", "solitude", "company"]}}"#)
            .expect("accepted");
    assert_eq!(
        both(2, 2).chosen_with(&food_first, support::SEED),
        did("eat", None)
    );
}

#[test]
fn nothing_is_done_below_act_from_nor_about_a_motive_the_world_has_not() {
    let peckish = Scene::at(HOME).urge("food", 1).item_offer("eat", SOUP);
    assert_eq!(peckish.chosen(), None);
    assert_eq!(Scene::at(HOME).item_offer("eat", SOUP).chosen(), None);
}

#[test]
fn an_unavailable_offer_is_passed_over_and_the_next_motive_is_tried() {
    let scene = Scene::at(HOME)
        .urge("sleep", 3)
        .urge("food", 2)
        .refused("sleep-until", None);
    assert_eq!(scene.chosen(), None);
    assert_eq!(scene.item_offer("eat", SOUP).chosen(), did("eat", None));
}

#[test]
fn what_i_am_doing_is_kept_until_another_motive_is_a_band_stronger() {
    let together = |company, food| {
        Scene::at(CAFE)
            .urge("company", company)
            .urge("food", food)
            .taking_part()
            .item_offer("eat", SOUP)
            .open_offer("invite", Some(BO))
    };
    assert_eq!(together(2, 2).chosen(), None);
    assert_eq!(together(1, 2).chosen(), did("eat", None));
    // Company is over: solitude at its first band takes them out.
    let enough = Scene::at(CAFE)
        .urge("company", 0)
        .urge("solitude", 1)
        .taking_part()
        .offer("leave-group-activity", None);
    assert_eq!(enough.chosen(), did("leave-group-activity", None));
    let stubborn = parameters(r#"{"choice": {"keep_margin_bands": 2}}"#).expect("accepted");
    assert_eq!(enough.chosen_with(&stubborn, support::SEED), None);
}

#[test]
fn a_walk_that_serves_the_strongest_motive_is_kept() {
    let hungry = Scene::at(support::STREET)
        .urge("food", 2)
        .door(CAFE, &["cafe"])
        .shop(CAFE, true, &[]);
    assert_eq!(hungry.chosen(), did("walk-to", Some(CAFE)));
    assert_eq!(hungry.clone().walking(CAFE).chosen(), None);
    // A band more tired, they turn for home, which is a doorway away.
    let tired = hungry
        .walking(CAFE)
        .urge("sleep", 3)
        .door(HOME, &["residential"]);
    assert_eq!(tired.chosen(), did("walk-to", Some(HOME)));
}

#[test]
fn a_walk_into_a_shop_that_has_closed_is_stopped() {
    let late = Scene::at(support::STREET)
        .urge("food", 2)
        .door(CAFE, &["cafe"])
        .shop(CAFE, false, &[])
        .walking(CAFE);
    assert_eq!(late.chosen(), did("move", None));
}

#[test]
fn a_sleeper_decides_nothing() {
    let famished = Scene::at(HOME)
        .urge("food", 3)
        .item_offer("eat", SOUP)
        .record(
            "asleep",
            1,
            serde_json::json!({ "asleep": true, "since": 80_000 }),
        );
    assert_eq!(famished.chosen(), None);
}

#[test]
fn only_what_nourishes_is_bought_or_eaten() {
    let scene = |item| Scene::at(CAFE).urge("food", 2).item_offer("buy", item);
    assert_eq!(scene(TEA).chosen(), None);
    assert_eq!(scene(SOUP).chosen(), did("buy", None));
    let tea = Scene::at(CAFE).urge("food", 2).item_offer("drink", TEA);
    assert_eq!(tea.chosen(), None);
}

/// F-MT2-50: of the foods in front of them, a hungry person takes the one that takes away most hunger.
mod most_filling {
    use super::*;

    /// Kinds of no bundled world, and what one of each takes from hunger.
    const DUMPLING: u64 = 71;
    const RICE_CAKE: u64 = 72;
    const STEW: u64 = 73;
    const PEAR: u64 = 74;

    /// Hungry, with `offered` in this order, in a place that is no shop of the other tests.
    fn hungry(act: &'static str, offered: &[u64]) -> Scene {
        let mut scene = Scene::at(77).in_a("night-market").urge("food", 2);
        scene.kinds = vec![(PEAR, 41), (STEW, 333), (DUMPLING, 95), (RICE_CAKE, 95)];
        offered
            .iter()
            .fold(scene, |scene, kind| scene.item_offer(act, *kind))
    }

    #[test]
    fn it_is_taken_whatever_its_place_in_the_list_and_whoever_i_am() {
        for act in ["eat", "drink", "pick-up", "buy"] {
            for offered in [[PEAR, DUMPLING, STEW], [STEW, PEAR, DUMPLING]] {
                let scene = hungry(act, &offered);
                for seed in 0..40 {
                    assert_eq!(scene.item_with(Seed::new(seed)), Some(STEW), "{act}");
                }
            }
        }
    }

    /// What is sold out or dearer than the purse is not offered: the next one is taken, and nobody goes without.
    #[test]
    fn the_next_one_is_taken_when_it_cannot_be_had() {
        for code in ["out-of-stock", "insufficient-funds"] {
            let scene = hungry("buy", &[PEAR, DUMPLING]).item_refused("buy", STEW, code);
            assert_eq!(scene.item(), Some(DUMPLING), "{code}");
        }
        assert_eq!(hungry("buy", &[PEAR]).item(), Some(PEAR));
    }

    /// Each act on its own: the pear in the hand is eaten before the stew is bought.
    #[test]
    fn food_in_the_hand_still_comes_before_the_shop() {
        let scene = hungry("buy", &[STEW]).item_offer("eat", PEAR);
        assert_eq!(scene.item(), Some(PEAR));
    }

    #[test]
    fn two_that_fill_alike_are_a_tie_for_the_hash_and_never_for_the_instant() {
        let at = |instant, seed| {
            let mut scene = hungry("buy", &[PEAR, RICE_CAKE, DUMPLING]);
            scene.at = instant;
            scene.item_with(Seed::new(seed))
        };
        let first = at(86_400, 7);
        assert!((0..50).all(|step| at(86_400 + step * 901, 7) == first));
        let chosen: std::collections::BTreeSet<_> = (0..50).map(|seed| at(86_400, seed)).collect();
        assert_eq!(chosen, [Some(DUMPLING), Some(RICE_CAKE)].into());
    }
}

/// #962: Erin, famished, held six gifts and walked between two shops 2,782 times in two days.
mod refused_for_my_own_reasons {
    use super::*;

    /// Hungry in an open shop, with another one a door away.
    fn hungry_in_a_shop() -> Scene {
        Scene::at(STORE)
            .in_a("grocery")
            .urge("food", 2)
            .shop(STORE, true, &[SOUP])
            .shop(CAFE, true, &[SOUP])
            .door(CAFE, &["cafe"])
    }

    #[test]
    fn with_full_hands_i_put_down_what_does_not_feed_me() {
        let full = hungry_in_a_shop()
            .item_refused("buy", SOUP, "cannot-carry")
            .holding(&[(TEA, 6)])
            .item_offer("put-down", TEA)
            .item_offer("put-down", SOUP);
        assert_eq!(full.item(), Some(TEA));
        assert_eq!(full.chosen(), did("put-down", None));
        // With a hand free the food is bought, and nothing is put down for its own sake.
        let free = hungry_in_a_shop()
            .item_offer("buy", SOUP)
            .item_offer("put-down", TEA);
        assert_eq!(free.chosen(), did("buy", None));
        let nothing_here = hungry_in_a_shop().item_offer("put-down", TEA);
        assert_eq!(nothing_here.chosen(), did("walk-to", Some(CAFE)));
    }

    /// A list that cannot free a hand: hunger leads nowhere, in the shop and outside, and the rest of life goes on.
    #[test]
    fn hands_that_stay_full_leave_my_day_to_my_other_wants() {
        let no_room = parameters(
            r#"{"choice": {"serves": {"food": ["eat", {"buy": {"nourishes": true}}, {"walk-to": {"shop": "open", "tags": ["cafe", "grocery"]}}]}}}"#,
        )
        .expect("accepted");
        let full = |scene: Scene| {
            scene
                .holding(&[(FLOWERS, 6)])
                .urge("company", 1)
                .door(support::PARK, &["park"])
        };
        let in_the_shop = full(hungry_in_a_shop()).item_refused("buy", SOUP, "cannot-carry");
        let outside = full(
            Scene::at(support::STREET)
                .urge("food", 2)
                .shop(STORE, true, &[SOUP])
                .door(STORE, &["grocery"]),
        );
        for scene in [outside, in_the_shop] {
            let (act, to) = scene
                .chosen_with(&no_room, support::SEED)
                .expect("goes out for company");
            assert_eq!(act, "walk-to");
            assert_ne!(to, Some(STORE));
        }
        // One hand free, hunger leads again.
        let free = Scene::at(support::STREET)
            .urge("food", 2)
            .urge("company", 1)
            .holding(&[(FLOWERS, 5)])
            .shop(STORE, true, &[SOUP])
            .door(STORE, &["grocery"])
            .door(support::PARK, &["park"]);
        assert_eq!(
            free.chosen_with(&no_room, support::SEED),
            did("walk-to", Some(STORE))
        );
    }

    #[test]
    fn a_spare_one_goes_before_the_only_one() {
        let full = |held: &[(u64, u32)]| {
            held.iter().fold(
                hungry_in_a_shop()
                    .item_refused("buy", SOUP, "cannot-carry")
                    .holding(held),
                |scene, (item, _)| scene.item_offer("put-down", *item),
            )
        };
        for spare in [FLOWERS, PEN, SCARF] {
            let held = [FLOWERS, PEN, SCARF].map(|item| (item, if item == spare { 4 } else { 1 }));
            assert_eq!(full(&held).item(), Some(spare));
        }
        // More loaves than flowers: the food stays.
        assert_eq!(full(&[(SOUP, 5), (FLOWERS, 1)]).item(), Some(FLOWERS));
    }

    #[test]
    fn with_nothing_but_food_in_hand_i_eat_and_put_nothing_down() {
        let full = hungry_in_a_shop()
            .item_refused("buy", SOUP, "cannot-carry")
            .holding(&[(SOUP, 6)])
            .item_offer("put-down", SOUP);
        assert_eq!(full.chosen(), None, "and I do not walk off");
        assert_eq!(full.item_offer("eat", SOUP).chosen(), did("eat", None));
    }

    /// Prices and shelves differ from shop to shop, so only my own full hands hold for the next one too.
    #[test]
    fn what_this_shop_refuses_me_the_next_one_may_sell() {
        let other = [
            (SOUP, "insufficient-funds"),
            (SOUP, "out-of-stock"),
            (TEA, "cannot-carry"),
        ];
        for (item, code) in other {
            let shop = hungry_in_a_shop().item_refused("buy", item, code);
            assert_eq!(shop.chosen(), did("walk-to", Some(CAFE)), "{code}");
        }
        let full = hungry_in_a_shop()
            .item_refused("buy", SOUP, "cannot-carry")
            .holding(&[(FLOWERS, 6)]);
        assert_eq!(full.chosen(), None);
    }

    /// At night no shop could sell me anything: I keep my things.
    #[test]
    fn with_every_shop_closed_nothing_is_put_down() {
        let at_home = |open: bool| {
            Scene::at(HOME)
                .urge("food", 2)
                .holding(&[(FLOWERS, 6)])
                .item_offer("put-down", FLOWERS)
                .shop(STORE, open, &[SOUP])
                .door(STORE, &["grocery"])
        };
        assert_eq!(at_home(false).chosen(), None);
        assert_eq!(at_home(true).chosen(), did("put-down", None));
    }

    /// The same person at the shop, whatever its reason, and lonely: outside, hunger would bring them back.
    #[test]
    fn a_weaker_motive_does_not_walk_me_away_from_where_a_stronger_one_brings_me() {
        let only_shop = || {
            Scene::at(STORE)
                .in_a("grocery")
                .urge("food", 2)
                .shop(STORE, true, &[SOUP])
                .door(support::PARK, &["park"])
        };
        let lonely = |scene: Scene| scene.urge("company", 1);
        let sold_out = lonely(only_shop().item_refused("buy", SOUP, "out-of-stock"));
        let poor = lonely(only_shop().item_refused("buy", SOUP, "insufficient-funds"));
        assert_eq!(sold_out.chosen(), None);
        assert_eq!(poor.chosen(), None);
        // What needs no walk is still done, and a stronger motive leads them away.
        let with_bo = sold_out.clone().open_offer("invite", Some(BO));
        assert_eq!(with_bo.chosen(), did("invite", Some(BO)));
        let exhausted = sold_out.urge("sleep", 3).door(HOME, &["residential"]);
        assert_eq!(exhausted.chosen(), did("walk-to", Some(HOME)));
        // The shop closes: it is no longer where hunger leads.
        let closed = lonely(
            Scene::at(STORE)
                .in_a("grocery")
                .urge("food", 2)
                .shop(STORE, false, &[SOUP])
                .door(support::PARK, &["park"]),
        );
        assert_eq!(closed.chosen(), did("walk-to", Some(support::PARK)));
    }

    /// The refusal is about food. A list that walks for something else goes on to its other places.
    #[test]
    fn it_keeps_me_from_no_walk_in_another_list() {
        let strolling = parameters(
            r#"{"choice": {"serves": {"company": [{"walk-to": {"tags": ["grocery", "park"]}}]}}}"#,
        )
        .expect("accepted");
        let lonely = Scene::at(STORE)
            .in_a("grocery")
            .urge("company", 1)
            .item_refused("buy", SOUP, "cannot-carry")
            .holding(&[(FLOWERS, 6)])
            .door(support::PARK, &["park"]);
        assert_eq!(
            lonely.chosen_with(&strolling, support::SEED),
            did("walk-to", Some(support::PARK))
        );
    }
}

/// #936: food that lies beside a hungry person.
mod lying_here {
    use super::*;

    /// Hungry at home at night, every shop shut.
    fn at_home() -> Scene {
        Scene::at(HOME)
            .urge("food", 2)
            .shop(STORE, false, &[SOUP])
            .door(STORE, &["grocery"])
    }

    #[test]
    fn it_is_picked_up_and_then_eaten() {
        let beside = at_home()
            .item_offer("pick-up", TEA)
            .item_offer("pick-up", SOUP);
        assert_eq!(beside.chosen(), did("pick-up", None));
        assert_eq!(beside.item(), Some(SOUP), "what does not nourish stays");
        let in_hand = beside.holding(&[(SOUP, 1)]).item_offer("eat", SOUP);
        assert_eq!(in_hand.chosen(), did("eat", None), "one is enough");
        // Somebody else took it.
        assert_eq!(at_home().item_offer("pick-up", TEA).chosen(), None);
    }

    #[test]
    fn it_comes_before_buying_and_walking_and_after_hunger() {
        let in_the_shop = Scene::at(CAFE)
            .shop(CAFE, true, &[SOUP])
            .shop(STORE, true, &[SOUP])
            .door(STORE, &["grocery"])
            .item_offer("buy", SOUP)
            .item_offer("pick-up", SOUP);
        assert_eq!(
            in_the_shop.clone().urge("food", 2).chosen(),
            did("pick-up", None)
        );
        assert_eq!(in_the_shop.urge("food", 1).chosen(), None, "not hungry yet");
    }

    /// The shops are shut, but a free hand is enough here.
    #[test]
    fn full_hands_put_one_thing_down_for_it() {
        let full = |item, held: &[(u64, u32)]| {
            at_home()
                .holding(held)
                .item_refused("pick-up", item, "cannot-carry")
                .item_offer("put-down", FLOWERS)
        };
        assert_eq!(full(SOUP, &[(FLOWERS, 6)]).item(), Some(FLOWERS));
        assert_eq!(full(SOUP, &[(FLOWERS, 6)]).chosen(), did("put-down", None));
        assert_eq!(full(TEA, &[(FLOWERS, 6)]).chosen(), None);
        // The flowers now lie beside the soup, and are left there.
        let freed = at_home()
            .holding(&[(FLOWERS, 5)])
            .item_offer("pick-up", FLOWERS)
            .item_offer("pick-up", SOUP);
        assert_eq!(freed.item(), Some(SOUP));
    }

    #[test]
    fn a_list_without_it_leaves_it_and_keeps_its_things() {
        let list = parameters(r#"{"choice": {"serves": {"food": ["eat", "make-room"]}}}"#)
            .expect("accepted");
        let with = |scene: Scene| scene.chosen_with(&list, support::SEED);
        assert_eq!(with(at_home().item_offer("pick-up", SOUP)), None);
        let full = at_home()
            .holding(&[(FLOWERS, 6)])
            .item_refused("pick-up", SOUP, "cannot-carry")
            .item_offer("put-down", FLOWERS);
        assert_eq!(with(full), None);
    }
}

/// The operator's ruling of 2026-12-22 (F-MT2-9): the inviter sees what they asked, and waits.
mod waiting {
    use super::*;

    fn lonely() -> Scene {
        Scene::at(CAFE)
            .urge("company", 1)
            .open_offer("invite", Some(BO))
            .open_offer("invite", Some(CY))
            .door(support::PARK, &["park"])
    }

    #[test]
    fn nobody_else_is_asked_while_an_answer_is_awaited() {
        assert_eq!(lonely().chosen().map(|(act, _)| act), Some("invite".into()));
        assert_eq!(lonely().asked(BO, false).chosen(), None);
    }

    #[test]
    fn somebody_who_declined_is_not_asked_again_and_another_is() {
        assert_eq!(lonely().asked(BO, true).chosen(), did("invite", Some(CY)));
        assert_eq!(lonely().asked(CY, true).chosen(), did("invite", Some(BO)));
    }

    #[test]
    fn an_invitation_that_comes_meanwhile_is_accepted() {
        let invited = lonely()
            .asked(BO, false)
            .offer("accept-invitation", Some(CY));
        assert_eq!(invited.chosen(), did("accept-invitation", Some(CY)));
    }

    /// The margin is 0: an equal band earlier in `precedence` is enough, a later one is not.
    #[test]
    fn a_need_that_comes_before_company_ends_the_wait() {
        let food_from_one =
            parameters(r#"{"choice": {"act_from": {"food": 1}}}"#).expect("accepted");
        let hungry = |parameters: &DriveParameters| {
            lonely()
                .asked(BO, false)
                .urge("food", 1)
                .item_offer("eat", SOUP)
                .chosen_with(parameters, support::SEED)
        };
        assert_eq!(hungry(&food_from_one), did("eat", None));
        let company_first = parameters(
            r#"{"choice": {"act_from": {"food": 1},
                "precedence": ["company", "food", "sleep", "solitude"]}}"#,
        )
        .expect("accepted");
        assert_eq!(hungry(&company_first), None);
    }
}

/// The operator's ruling of 2026-12-23 (F-MT2-43): who does not want to may say no.
mod declining {
    use super::*;
    use serde_json::json;

    fn invited() -> Scene {
        Scene::at(CAFE)
            .in_a("cafe")
            .shop(CAFE, true, &[])
            .offer("accept-invitation", Some(BO))
            .offer("decline-invitation", Some(BO))
    }

    #[test]
    fn whoever_does_not_want_company_says_no_and_whoever_does_accepts() {
        assert_eq!(
            invited().urge("company", 0).chosen(),
            did("decline-invitation", Some(BO))
        );
        assert_eq!(
            invited().urge("company", 1).chosen(),
            did("accept-invitation", Some(BO))
        );
    }

    #[test]
    fn a_more_pressing_need_comes_first_and_the_answer_when_it_is_under_way() {
        let hungry = invited()
            .urge("company", 1)
            .urge("food", 2)
            .door(STORE, &["grocery"])
            .shop(STORE, true, &[]);
        let on_the_way = hungry.clone().walking(STORE);
        assert_eq!(
            hungry.item_offer("eat", SOUP).chosen(),
            did("eat", None),
            "one act at a time"
        );
        assert_eq!(on_the_way.chosen(), did("decline-invitation", Some(BO)));
    }

    /// On the way to look for company, an invitation is what they were looking for.
    #[test]
    fn an_invitation_met_on_the_way_to_company_is_accepted_and_the_walk_ends() {
        let looking = |scene: Scene| scene.urge("company", 1).door(support::PARK, &["park"]);
        let met = looking(invited()).walking(support::PARK);
        assert_eq!(met.chosen(), did("accept-invitation", Some(BO)));
        let together = looking(Scene::at(CAFE))
            .walking(support::PARK)
            .taking_part();
        assert_eq!(together.chosen(), did("move", None));
        let fetching = together
            .urge("food", 2)
            .door(STORE, &["grocery"])
            .shop(STORE, true, &[]);
        let mut fetching = fetching;
        fetching
            .mine
            .retain(|(component, ..)| *component != "walking");
        assert_eq!(
            fetching.walking(STORE).chosen(),
            None,
            "a walk for something else goes on"
        );
    }

    #[test]
    fn who_asked_and_how_often_is_nothing_to_it() {
        let two = invited()
            .urge("company", 0)
            .offer("decline-invitation", Some(CY));
        let first = two.chosen().expect("one of them is answered");
        assert_eq!(first.0, "decline-invitation");
    }

    #[test]
    fn a_list_may_leave_them_unanswered() {
        let silent = parameters(
            r#"{"choice": {"unwanted_invitations": "ignore", "takes_company_from": "as-sought"}}"#,
        )
        .expect("accepted");
        let scene = invited().urge("company", 0);
        assert_eq!(scene.chosen_with(&silent, support::SEED), None);
        assert!(parameters(r#"{"choice": {"unwanted_invitations": "scold"}}"#).is_err());
    }

    #[test]
    fn somebody_asleep_is_not_asked() {
        let mut night = Scene::at(HOME)
            .urge("company", 1)
            .open_offer("invite", Some(BO));
        night.people.push(BO);
        assert_eq!(night.chosen(), did("invite", Some(BO)));
        let asleep = night.about(BO, "asleep", json!({ "asleep": true, "since": 80_000 }));
        assert_eq!(asleep.chosen(), None);
    }
}

/// Item 45a (F-MT2-49): somebody whom nothing else has takes company they are offered while they would rather have more of it
/// than less. A made-up world: its own places, and marks of its own in the bands, which begin at 500.
mod welcome {
    use super::*;

    const TEAHOUSE: u64 = 91;
    const PIER: u64 = 92;

    fn from_200() -> DriveParameters {
        parameters(r#"{"choice": {"takes_company_from": 200}}"#).expect("accepted")
    }

    /// Asked by Bo, content, with this wish for company.
    fn asked(wish: u16) -> Scene {
        let mut scene = Scene::at(TEAHOUSE)
            .in_a("teahouse")
            .offer("accept-invitation", Some(BO))
            .offer("decline-invitation", Some(BO));
        scene.urges = vec![("company", 0, wish), ("solitude", 0, 0), ("food", 1, 400)];
        scene
    }

    fn yes() -> Option<(String, Option<u64>)> {
        did("accept-invitation", Some(BO))
    }

    fn no() -> Option<(String, Option<u64>)> {
        did("decline-invitation", Some(BO))
    }

    #[test]
    fn a_content_person_takes_it_from_the_worlds_own_point_on() {
        for (wish, answer) in [
            (0, no()),
            (150, no()),
            (199, no()),
            (200, yes()),
            (450, yes()),
        ] {
            assert_eq!(
                asked(wish).chosen_with(&from_200(), support::SEED),
                answer,
                "{wish}"
            );
        }
    }

    #[test]
    fn by_default_the_point_is_the_middle_and_as_sought_is_the_older_rule() {
        assert_eq!(asked(1).chosen(), yes());
        assert_eq!(asked(0).chosen(), no());
        let sought =
            parameters(r#"{"choice": {"takes_company_from": "as-sought"}}"#).expect("accepted");
        assert_eq!(asked(499).chosen_with(&sought, support::SEED), no());
        let mut lonely = asked(500);
        lonely.urges[0].1 = 1;
        assert_eq!(lonely.chosen_with(&sought, support::SEED), yes());
    }

    #[test]
    fn whoever_something_else_has_does_not() {
        let mut hungry = asked(450);
        hungry.urges[2] = ("food", 2, 700);
        assert_eq!(hungry.chosen(), no());
        let mut tired = asked(450);
        tired.urges.push(("sleep", 1, 700));
        assert_eq!(tired.chosen(), no());
        assert_eq!(asked(450).taking_part().chosen(), no());
        let for_food = asked(450)
            .door(PIER, &["cafe"])
            .shop(PIER, true, &[])
            .walking(PIER);
        assert_eq!(for_food.chosen(), no(), "on the way to eat");
        let strolling = asked(450).door(PIER, &["pier"]).walking(PIER);
        assert_eq!(
            strolling.chosen(),
            yes(),
            "a walk that serves nothing they want"
        );
    }

    /// Asking is another matter: that still begins where company is sought.
    #[test]
    fn a_content_person_asks_nobody() {
        let mut scene = asked(450).open_offer("invite", Some(CY));
        scene
            .offers
            .retain(|(act, ..)| !act.ends_with("-invitation"));
        assert_eq!(scene.chosen(), None);
    }

    #[test]
    fn what_makes_no_sense_is_refused_and_named() {
        for written in ["0", "1001", "-3", "\"never\""] {
            let (message, _) = parameters(&format!(
                r#"{{"choice": {{"takes_company_from": {written}}}}}"#
            ))
            .expect_err("refused");
            assert!(message.contains("as-sought"), "{message}");
        }
        let (message, _) =
            parameters(r#"{"choice": {"unwanted_invitations": "ignore"}}"#).expect_err("refused");
        assert!(message.contains("takes_company_from"), "{message}");
    }
}

/// The operator's ruling of 2026-12-23 (F-MT2-44): somebody lonely may walk up to somebody here.
mod approaching {
    use super::*;
    use serde_json::json;

    fn room() -> Scene {
        Scene::at(CAFE)
            .in_a("cafe")
            .urge("company", 1)
            .door(support::PARK, &["park"])
            .shop(CAFE, true, &[])
            .across_the_room(BO)
    }

    #[test]
    fn somebody_too_far_off_to_invite_is_walked_up_to_and_then_it_is_decided() {
        assert_eq!(room().chosen(), did("walk-to", Some(BO)));
        assert_eq!(
            room().walking_up_to(BO).chosen(),
            None,
            "one walk is enough"
        );
        let near = Scene::at(CAFE)
            .in_a("cafe")
            .urge("company", 1)
            .open_offer("invite", Some(BO));
        assert_eq!(near.chosen(), did("invite", Some(BO)));
        let mut content = near;
        content.urges[0].1 = 0;
        assert_eq!(content.chosen(), None, "nothing obliges them to ask");
    }

    /// Walking up to somebody is something they are doing for company: sleep comes before company at an equal
    /// band, and still has to be a band stronger to end the walk.
    #[test]
    fn walking_up_to_somebody_is_kept_until_another_motive_is_a_band_stronger() {
        let on_the_way = room().walking_up_to(BO).offer("sleep-until", None);
        assert_eq!(on_the_way.clone().urge("sleep", 1).chosen(), None);
        assert_eq!(
            on_the_way.urge("sleep", 2).chosen(),
            did("sleep-until", None)
        );
    }

    #[test]
    fn somebody_within_reach_is_invited_first() {
        let both = room().open_offer("invite", Some(CY));
        assert_eq!(both.chosen(), did("invite", Some(CY)));
    }

    #[test]
    fn nobody_is_walked_up_to_who_declined_sleeps_or_is_with_others() {
        assert_eq!(room().asked(BO, true).chosen(), None);
        let asleep = json!({ "asleep": true, "since": 80_000 });
        assert_eq!(room().about(BO, "asleep", asleep).chosen(), None);
        let busy = json!({ "activity": "77", "kind": "coffee", "since": 86_000 });
        let with_others = room().about(BO, "participation", busy);
        assert_eq!(with_others.clone().chosen(), None);
        assert_eq!(
            with_others.offer("join-group-activity", Some(BO)).chosen(),
            did("join-group-activity", Some(BO)),
            "they are joined instead, from where one stands"
        );
    }

    #[test]
    fn whoever_wants_no_company_or_has_a_stronger_need_does_not_go() {
        let mut content = room();
        content.urges[0].1 = 0;
        assert_eq!(content.chosen(), None);
        let hungry = room()
            .walking_up_to(BO)
            .urge("food", 2)
            .item_offer("eat", SOUP);
        assert_eq!(hungry.chosen(), did("eat", None));
    }
}

/// T-5.
#[test]
fn ties_are_broken_by_person_and_seed_and_never_by_the_instant() {
    let two = |at| {
        let mut scene = Scene::at(support::STREET)
            .urge("food", 2)
            .door(CAFE, &["cafe"])
            .door(STORE, &["grocery"]);
        scene.at = at;
        scene
    };
    let chosen = |at, seed| two(at).chosen_with(&DriveParameters::default(), Seed::new(seed));
    let first = chosen(86_400, 7);
    assert!((0..200).all(|step| chosen(86_400 + step * 901, 7) == first));
    assert!(
        (0..50).any(|seed| chosen(86_400, seed) != first),
        "another seed may choose the other shop"
    );
}

#[test]
fn the_block_is_refused_by_name_where_it_is_wrong() {
    let serves = |entry: &str| {
        format!("{{\n\"choice\": {{\n\"serves\": {{\n\"company\": [\n{entry}\n]\n}}\n}}\n}}")
    };
    let cases = [
        (
            "{\n\"choice\": {\n\"act_from\": {\n\"company\": 3\n}\n}\n}".to_owned(),
            "ActFromOutOfRange",
            4,
        ),
        (
            "{\n\"choice\": {\n\"act_from\": {\n\"thirst\": 1\n}\n}\n}".to_owned(),
            "UnknownMotive",
            4,
        ),
        (serves("\"fly\""), "UnknownAct", 5),
        (serves("\"talk\""), "UnperceivedEffect", 5),
        (serves("\"invite\""), "KindMissing", 5),
        (
            serves("{ \"eat\": { \"tags\": [\"cafe\"] } }"),
            "FilterNotApplicable",
            5,
        ),
        (serves("\"pick-up\""), "FilterMissing", 5),
        (
            serves("{ \"pick-up\": { \"nourishes\": false } }"),
            "nourishes",
            5,
        ),
        (serves("{ \"walk-to\": {} }"), "FilterMissing", 5),
        (serves("\"walk-to\""), "FilterMissing", 5),
        (
            serves("{ \"walk-to\": { \"people\": \"present\" } }"),
            "people",
            5,
        ),
        (
            serves("{ \"walk-to\": { \"stay\": true } }"),
            "FilterMissing",
            5,
        ),
    ];
    for (text, name, line) in cases {
        let (message, at) = parameters(&text).expect_err("refused");
        assert!(message.contains(name), "{name}: {message}");
        assert!(
            at.abs_diff(line) <= 1,
            "{name} at line {at}, written on {line}"
        );
    }
    for text in [
        r#"{"choice": {"precedence": ["sleep", "food"]}}"#,
        r#"{"choice": {"precedence": ["sleep", "sleep", "food", "company"]}}"#,
        r#"{"choice": {"keep_margin_bands": 4}}"#,
        r#"{"consult": {"lattice": "sometimes"}}"#,
        r#"{"rate": 3}"#,
        r#"{"choice": {}, "choice": {}}"#,
    ] {
        assert!(parameters(text).is_err(), "{text} is accepted");
    }
}

/// What the block writes back decodes to the same block, so a resolved list can be saved and read.
#[test]
fn the_defaults_and_their_canonical_form_are_one_block() {
    let defaults = parameters("{}").expect("accepted");
    assert_eq!(defaults, DriveParameters::default());
    let written = serde_json::to_string(&defaults).expect("encodes");
    assert_eq!(
        parameters(&written).expect("accepted"),
        defaults,
        "{written}"
    );
}

#[test]
fn what_i_am_told_of_my_own_state_changes_no_decision() {
    let line =
        |text: &str| serde_json::json!({ "words": { "text": text, "refs": [], "rule": null } });
    let lines = serde_json::json!([line("With me: nothing."), line("I am eating.")]);
    for scene in [
        Scene::at(HOME).urge("food", 3).item_offer("eat", SOUP),
        Scene::at(HOME).urge("sleep", 3).offer("sleep-until", None),
        Scene::at(support::STREET)
            .urge("food", 2)
            .door(CAFE, &["cafe"])
            .shop(CAFE, true, &[]),
    ] {
        let chosen = scene.chosen();
        assert!(chosen.is_some());
        assert_eq!(scene.record("own-state", 1, lines.clone()).chosen(), chosen);
    }
}
