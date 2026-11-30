//! Nearby offers (S34-c3 SD-c3-2, Q-S34c3-1; AC-c3-2, AC-c3-4): a standing person is offered `sit` only for
//! the sit points of their place within 5 000 mm of them, in key order, each with the verdict dispatch gives;
//! every point is still disclosed, and a far point's `sit` is still answered `TooFarAway`.
//!
//! The variant is generated here: one 30 × 26 m place holding the cap, 512 sit points on a 1 200 mm lattice,
//! and observers on a 2 500 mm lattice over it, plus one person with no position. Every expected value is
//! computed from this file's own layout numbers, never from posture's code (`ARC-23`).

mod support;

use std::collections::BTreeSet;

use mineworld_contracts::{ActionResult, Rejection};
use support::{Layout, Town, sit};

/// The lattice the 512 points stand on.
const PITCH: i32 = 1_200;
const COLUMNS: i32 = 25;
const POINTS: i32 = 512;
/// The offer radius the ruling fixed (Q-S34c3-1), written here as a literal.
const RADIUS: i64 = 5_000;
/// The reach the world below configures: the largest a list may set (AC-c3-4).
const REACH: i64 = 1_500;
/// Observers stand on this lattice, offset from the points'.
const OBSERVER_PITCH: i32 = 2_500;

fn key(index: i32) -> String {
    format!("seat.{:02}.{:02}", index / COLUMNS, index % COLUMNS)
}

fn spot(index: i32) -> (i32, i32) {
    (
        300 + (index % COLUMNS) * PITCH,
        300 + (index / COLUMNS) * PITCH,
    )
}

fn observers() -> Vec<(String, i32, i32)> {
    let mut found = Vec::new();
    for row in 0..11 {
        for column in 0..12 {
            found.push((
                format!("ob-{row:02}-{column:02}"),
                1_100 + column * OBSERVER_PITCH,
                1_100 + row * OBSERVER_PITCH,
            ));
        }
    }
    found
}

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

fn layout() -> Layout {
    layout_with(&observers(), 1_500)
}

/// The hall with its 512 points, these observers, and a list setting `reach`.
fn layout_with(observers: &[(String, i32, i32)], reach: i64) -> Layout {
    let mut place = String::from("tags: [hall]\nsit-points:\n");
    for index in 0..POINTS {
        let (x, y) = spot(index);
        place.push_str(&format!(
            "  - {{ key: {}, at: {{ x: {x}, y: {y} }}, facing: 0 }}\n",
            key(index)
        ));
    }
    let mut people: Vec<(&'static str, &'static str, i32, i32)> = observers
        .iter()
        .map(|(name, x, y)| (leak(name.clone()), "hall", *x, *y))
        .collect();
    people.sort();
    Layout {
        systems: vec!["presence", "movement", "posture"],
        places: vec![("hall", leak(place))],
        people: Box::leak(people.into_boxed_slice()),
        posture: None,
    }
    .configured(&format!("parameters:\n  - {{ reach: {reach} }}\n"))
}

fn near(x: i32, y: i32, limit: i64) -> BTreeSet<String> {
    (0..POINTS)
        .filter(|&index| {
            let (px, py) = spot(index);
            let (dx, dy) = (i64::from(px - x), i64::from(py - y));
            dx * dx + dy * dy <= limit * limit
        })
        .map(key)
        .collect()
}

fn sit_offers(town: &Town, who: &str) -> Vec<(String, Option<Rejection>)> {
    town.observation(who, 1)
        .affordances()
        .iter()
        .filter(|offer| offer.action_type().as_str() == "sit")
        .map(|offer| {
            let point = offer
                .payload()
                .and_then(|p| p.get("point"))
                .and_then(|p| p.as_str());
            (
                point.expect("a sit offer names its point").to_owned(),
                offer.unavailable_reason().cloned(),
            )
        })
        .collect()
}

#[test]
fn a_person_is_offered_exactly_the_points_within_five_metres_in_key_order() {
    let town = Town::begin(&layout(), "offers-nearby");
    for (name, x, y) in observers() {
        let offers = sit_offers(&town, &name);
        let keys: Vec<String> = offers.iter().map(|(key, _)| key.clone()).collect();
        let expected: Vec<String> = near(x, y, RADIUS).into_iter().collect();
        assert_eq!(keys, expected, "{name} at ({x}, {y})");
        let reachable = near(x, y, REACH);
        for (key, reason) in &offers {
            let wanted = if reachable.contains(key) {
                None
            } else {
                Some(Rejection::TooFarAway)
            };
            assert_eq!(reason, &wanted, "{name}'s offer for {key}");
        }
        assert!(keys.len() <= 64, "{name} is offered {} sits", keys.len());
    }
}

/// A deterministic stream of draws (a 64-bit LCG, high bits), for the seeded observers and reaches below.
fn draws(seed: u64) -> impl Iterator<Item = u64> {
    std::iter::successors(Some(seed.wrapping_add(0x9E37_79B9_7F4A_7C15)), |s| {
        Some(
            s.wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407),
        )
    })
    .skip(1)
    .map(|s| s >> 33)
}

/// How many worlds AC-c3-4 begins, each with its own seeded `reach`, and how many observers stand in each.
const REACH_WORLDS: u64 = 10;
const OBSERVERS_PER_WORLD: usize = 100;

#[test]
fn no_point_dispatch_would_accept_is_left_unoffered() {
    // AC-c3-4 as frozen: 1 000 seeded observer positions over the 512-point hall and seeded `reach` values in
    // 300 … 1 500 (one per world, set by the list); for every observer, every point it is NOT offered is sat on
    // through dispatch, and dispatch refuses each one. Dispatch is the oracle, not this file's geometry.
    let mut asked = 0_usize;
    for world in 0..REACH_WORLDS {
        let mut draw = draws(world);
        let reach = 300 + i64::try_from(draw.next().expect("a draw") % 1_201).expect("small");
        let observers: Vec<(String, i32, i32)> = (0..OBSERVERS_PER_WORLD)
            .map(|n| {
                let x = i32::try_from(draw.next().expect("a draw") % 29_401).expect("small");
                let y = i32::try_from(draw.next().expect("a draw") % 24_601).expect("small");
                (format!("ob-{n:03}"), x, y)
            })
            .collect();
        let mut town = Town::begin(
            &layout_with(&observers, reach),
            &format!("offers-reach-{world}"),
        );
        for (name, x, y) in &observers {
            let offered: BTreeSet<String> = sit_offers(&town, name)
                .into_iter()
                .map(|(k, _)| k)
                .collect();
            for point in (0..POINTS).map(key).filter(|k| !offered.contains(k)) {
                let (result, facts) = town.submit(2, name, sit(&point));
                asked += 1;
                assert!(
                    matches!(result, ActionResult::Rejected(_)) && facts.is_empty(),
                    "world {world} (reach {reach}): {name} at ({x}, {y}) is not offered {point}, \
                     yet dispatch answered {result:?}"
                );
            }
        }
    }
    // Every observer was asked about the points beyond its offer radius: most of the hall.
    assert!(asked > 400_000, "only {asked} sits were asked");
}

#[test]
fn a_far_point_is_disclosed_and_still_refused_too_far_away() {
    let mut town = Town::begin(&layout(), "offers-far");
    let (name, x, y) = observers().remove(0);
    let far = (0..POINTS)
        .map(key)
        .find(|candidate| !near(x, y, RADIUS).contains(candidate))
        .expect("a point beyond 5 m");
    assert!(sit_offers(&town, &name).iter().all(|(k, _)| *k != far));
    let hall = town.place("hall");
    let disclosed = town
        .observation(&name, 1)
        .entities()
        .iter()
        .find(|entity| entity.id() == hall.entity_id())
        .and_then(|entity| {
            entity
                .components()
                .iter()
                .find(|record| record.component_type().as_str() == "sit-points")
                .map(|record| record.payload().as_array().map_or(0, Vec::len))
        });
    assert_eq!(disclosed, Some(POINTS as usize), "every point is disclosed");
    let (result, facts) = town.submit(2, &name, sit(&far));
    assert_eq!(result, ActionResult::Rejected(Rejection::TooFarAway));
    assert!(facts.is_empty());
}
