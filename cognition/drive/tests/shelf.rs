//! What a remembered shelf does to a hungry person's choice (`pr-drive-remembers-shops.md` §7, T-3, T-4, T-6 to T-8 at the
//! level of one consult; `ARC-424`). The look, the sign and the purse are written by hand; every instant is worked out here.
//!
//! Two shops of a made-up town: the smokery opens 09:10 to 17:20 with goods at 13:40, the kiosk never closes and expects
//! none. Now is 15:00 on day 2.

mod support;

use mineworld_drive::{DriveParameters, Motive, View, outlook};
use support::{HOME, SOUP, STREET, Scene, TEA, parameters};

const SMOKERY: u64 = 71;
const KIOSK: u64 = 72;
const DAY: i64 = 86_400;

const fn day(day: i64, hours: i64, minutes: i64) -> i64 {
    day * DAY + hours * 3_600 + minutes * 60
}

const NOW: i64 = day(2, 15, 0);

/// Very hungry on the street, 50 in the purse; both shops are open and sell food by their tags.
fn hungry() -> Scene {
    let mut scene = Scene::at(STREET)
        .urge("food", 3)
        .door(SMOKERY, &["cafe"])
        .door(KIOSK, &["grocery"])
        .shop(SMOKERY, true, &[])
        .shop(KIOSK, true, &[])
        .sign(SMOKERY, &[("09:10", "17:20")], &["13:40"])
        .sign(KIOSK, &[], &[])
        .purse(50);
    scene.at = NOW;
    scene
}

/// The places somebody might walk to for food, whichever the hash would take first.
fn goes_to(scene: &Scene) -> Vec<u64> {
    (0..40)
        .filter_map(|seed| {
            let (act, place) = scene.chosen_with(
                &parameters("{}").expect("accepted"),
                mineworld_decision::Seed::new(seed),
            )?;
            assert_eq!(act, "walk-to");
            place
        })
        .collect::<std::collections::BTreeSet<u64>>()
        .into_iter()
        .collect()
}

const AFTER_GOODS: i64 = day(2, 14, 0);

#[test]
fn a_shop_with_nothing_for_me_is_not_gone_to_again() {
    assert_eq!(goes_to(&hungry()), [SMOKERY, KIOSK], "nothing is known yet");
    let empty = hungry().looked(SMOKERY, AFTER_GOODS, 9, 0, &[]);
    assert_eq!(goes_to(&empty), [KIOSK]);
    let neither = empty.clone().looked(KIOSK, day(0, 1, 0), 3, 0, &[]);
    assert_eq!(
        neither.chosen(),
        None,
        "nothing is left, and they stay hungry where they are"
    );
    let tea = hungry().looked(SMOKERY, AFTER_GOODS, 9, 1, &[(TEA, 5, 9)]);
    assert_eq!(goes_to(&tea), [KIOSK], "tea does not feed");
    let dear = hungry().looked(SMOKERY, AFTER_GOODS, 9, 1, &[(SOUP, 51, 9)]);
    assert_eq!(goes_to(&dear), [KIOSK], "they have 50");
}

#[test]
fn a_shop_that_had_something_for_me_is() {
    let soup = hungry().looked(SMOKERY, AFTER_GOODS, 9, 2, &[(TEA, 5, 9), (SOUP, 50, 9)]);
    assert_eq!(goes_to(&soup), [SMOKERY, KIOSK]);
}

/// T-3: the soup of an earlier look is gone, though the row is still there.
#[test]
fn an_older_row_does_not_count() {
    let gone = hungry().looked(SMOKERY, AFTER_GOODS, 9, 0, &[(SOUP, 5, 6)]);
    assert_eq!(goes_to(&gone), [KIOSK]);
}

/// T-4: a row of the last look was forgotten, or never listed: whoever does not know goes and looks.
#[test]
fn a_look_that_is_not_whole_rules_nothing_out() {
    let forgotten = hungry().looked(SMOKERY, AFTER_GOODS, 9, 1, &[]);
    assert_eq!(goes_to(&forgotten), [SMOKERY, KIOSK]);
    let listed_in_part = hungry().looked(SMOKERY, AFTER_GOODS, 9, 3, &[(TEA, 5, 9), (SOUP, 90, 9)]);
    assert_eq!(goes_to(&listed_in_part), [SMOKERY, KIOSK]);
}

/// T-6, T-7: the opening, the goods time and enough money bring them back; an hour, a midnight, a closing, another shop's
/// times and too little money do not.
#[test]
fn only_a_reason_brings_them_back() {
    let looked = |then| goes_to(&hungry().looked(SMOKERY, then, 9, 0, &[]));
    assert_eq!(
        looked(day(2, 13, 40)),
        [KIOSK],
        "they looked as the goods were due"
    );
    assert_eq!(looked(day(2, 13, 39)), [SMOKERY, KIOSK], "the goods time");
    let at = |now, then| {
        let mut scene = hungry().looked(SMOKERY, then, 9, 0, &[]);
        scene.at = now;
        goes_to(&scene)
    };
    assert_eq!(
        at(day(2, 9, 9), day(1, 14, 0)),
        [KIOSK],
        "closed, midnight: no reason"
    );
    assert_eq!(
        at(day(2, 9, 10), day(1, 14, 0)),
        [SMOKERY, KIOSK],
        "it opened"
    );
    let kiosk = hungry().looked(KIOSK, day(0, 0, 0), 3, 0, &[]);
    assert_eq!(
        goes_to(&kiosk),
        [SMOKERY],
        "it expects no goods, and never opens again"
    );
    let mut paid = hungry().looked(SMOKERY, AFTER_GOODS, 9, 1, &[(SOUP, 90, 9)]);
    assert_eq!(goes_to(&paid), [KIOSK]);
    for (purse, expected) in [(89, vec![KIOSK]), (90, vec![SMOKERY, KIOSK])] {
        paid.mine.retain(|(component, ..)| *component != "wallet");
        paid = paid.purse(purse);
        assert_eq!(goes_to(&paid), expected, "{purse}");
    }
}

/// Two intervals that touch at noon: the shop does not open then.
#[test]
fn an_interval_that_begins_where_another_ends_opens_nothing() {
    let mut scene = hungry().looked(SMOKERY, day(2, 11, 0), 9, 0, &[]);
    for (hours, expected) in [
        (vec![("08:00", "12:00"), ("12:00", "18:00")], vec![KIOSK]),
        (
            vec![("08:00", "11:30"), ("12:00", "18:00")],
            vec![SMOKERY, KIOSK],
        ),
    ] {
        scene.signs.clear();
        scene = scene.sign(SMOKERY, &hours, &[]).sign(KIOSK, &[], &[]);
        assert_eq!(goes_to(&scene), expected);
    }
}

/// T-8: in the shop itself, hungry and with nothing for them, the want for sleep takes them home, company keeps them there,
/// and a walk to it is a walk for company.
#[test]
fn the_same_shop_is_still_a_place_for_everything_else() {
    let inside = |band| {
        let mut scene = Scene::at(SMOKERY)
            .in_a("cafe")
            .urge("food", 3)
            .urge("sleep", band)
            .door(HOME, &["residential"])
            .shop(SMOKERY, true, &[])
            .sign(SMOKERY, &[("09:10", "17:20")], &["13:40"]);
        scene.at = NOW;
        scene
    };
    let home = Some(("walk-to".to_owned(), Some(HOME)));
    assert_eq!(
        inside(1).chosen(),
        None,
        "nobody knows yet that there is nothing"
    );
    let looked = |scene: Scene| scene.looked(SMOKERY, AFTER_GOODS, 9, 0, &[]);
    assert_eq!(looked(inside(1)).chosen(), home);

    let mut lonely = looked(inside(0)).urge("company", 1);
    assert_eq!(lonely.chosen(), None, "they stay for company");
    lonely = looked(hungry())
        .looked(KIOSK, NOW, 4, 0, &[])
        .urge("company", 1);
    assert_eq!(lonely.chosen(), Some(("walk-to".to_owned(), Some(SMOKERY))));
    let walking = lonely.walking(SMOKERY);
    assert_eq!(walking.chosen(), None, "and let nothing turn them back");
}

/// T-12: a world without signs remembers nothing here, whatever rows there are.
#[test]
fn without_signs_everything_is_as_before() {
    let mut scene = hungry().looked(SMOKERY, AFTER_GOODS, 9, 0, &[]);
    scene.signs.clear();
    assert_eq!(goes_to(&scene), [SMOKERY, KIOSK]);
}

/// What the run report counts: nowhere to turn only for somebody awake, hungry enough to act, with nothing to eat in hand,
/// to whom every shop is known to have nothing. A world without signs cannot say.
#[test]
fn nowhere_to_turn_is_said_of_nobody_who_has_somewhere() {
    let nowhere = |scene: &Scene| {
        let seen = scene.build();
        let choice = DriveParameters::default().choice;
        outlook(
            &choice,
            support::SEED,
            seen.observer(),
            &View::of(&seen, choice.takes_company_from),
        )
        .into_iter()
        .find(|(motive, _)| *motive == Motive::Food)
        .expect("food is bought by default")
        .1
    };
    let one = hungry().looked(SMOKERY, AFTER_GOODS, 9, 0, &[]);
    let both = one.clone().looked(KIOSK, day(0, 1, 0), 3, 0, &[]);
    assert_eq!(nowhere(&one), Some(false), "the kiosk is not known yet");
    assert_eq!(nowhere(&both), Some(true));
    assert_eq!(
        nowhere(&both.clone().holding(&[(SOUP, 1)])),
        Some(false),
        "they have soup"
    );
    assert_eq!(
        nowhere(&both.clone().holding(&[(TEA, 1)])),
        Some(true),
        "tea does not feed"
    );
    let mut unsigned = both;
    unsigned.signs.clear();
    assert_eq!(nowhere(&unsigned), None);
}
