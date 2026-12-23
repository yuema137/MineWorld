//! T-4 and T-5: the decision list on Observations built by hand, its ties, and its refusals at load.

mod support;

use mineworld_decision::Seed;
use mineworld_drive::DriveParameters;
use support::{BO, CAFE, CY, HOME, SOUP, STORE, Scene, TEA, did, parameters};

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
        (serves("{ \"walk-to\": {} }"), "FilterMissing", 5),
        (serves("\"walk-to\""), "FilterMissing", 5),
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
