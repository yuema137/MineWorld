//! Several people want the same few square metres at once, and every one of them gets through
//! (`DECISIONS.md` `ARC-427`, amendment 1).
//!
//! ```text
//! asked aside       a walker of lower rank who has just made room does not walk back into the stride the other is
//!                   waiting to take, for as long as the world lets them wait
//! no two for ever   only the lower rank yields, so two never wait for each other; three in a chain come free too
//! ```
//!
//! Walks started at one instant rank by entity id: the person listed first ranks higher.

mod support;

use std::collections::BTreeMap;

use mineworld_contracts::{ActionRecord, Location};
use mineworld_movement::{Destination, Ended, WalkEnded, WalkTo};
use mineworld_presence::StoppedShort;
use support::{Plan, Side, Yard, encode, shape};

type Xy = (i32, i32);

/// What came of a scene: for each walker, the longest row of seconds they waited.
type Waited = BTreeMap<&'static str, usize>;

const SECONDS: usize = 60;

/// Everybody sets off in the given order at one instant; every walk must end `arrived`.
fn all_arrive(plan: &Plan, walks: &[(&'static str, Side)], scene: &str) -> Waited {
    let mut yard = Yard::new(plan);
    for (who, (place, at)) in walks {
        let to = if plan
            .places
            .iter()
            .any(|(key, shape)| key == place && shape.is_some())
        {
            yard.at(place, *at)
        } else {
            Location::in_place(yard.places[place])
        };
        let walk = ActionRecord::new::<WalkTo>(encode(&WalkTo::new(Destination::Place(to))));
        let asked = yard.submit(who, walk);
        assert!(asked.accepted(), "{scene}, {who}: {:?}", asked.result);
    }
    let mut row: Waited = walks.iter().map(|(who, _)| (*who, 0)).collect();
    let mut longest = row.clone();
    let mut open: Vec<&str> = walks.iter().map(|(who, _)| *who).collect();
    for second in 0..SECONDS {
        let moved = yard.tick();
        let mut waiting = Vec::new();
        for event in &moved.events {
            if let Ok(bytes) = event.payload().payload_for::<StoppedShort>() {
                let stopped: StoppedShort = serde_json::from_slice(bytes).expect("decodes");
                if stopped.waits_until().is_some() {
                    waiting.push(yard.key_of(stopped.person().entity_id()));
                }
            }
            if let Ok(bytes) = event.payload().payload_for::<WalkEnded>() {
                let ended: WalkEnded = serde_json::from_slice(bytes).expect("decodes");
                let who = yard.key_of(ended.person().entity_id());
                assert_eq!(
                    ended.outcome(),
                    Ended::Arrived,
                    "{scene}: {who}, second {second}, waited {longest:?}"
                );
                open.retain(|walker| *walker != who);
            }
        }
        for (who, count) in &mut row {
            *count = if waiting.contains(who) { *count + 1 } else { 0 };
            let most = longest.get_mut(who).expect("a walker");
            *most = (*most).max(*count);
        }
        if open.is_empty() {
            return longest;
        }
    }
    panic!("{scene}: still walking after {SECONDS} seconds: {open:?}, waited {longest:?}");
}

const DOOR: Xy = (4_000, 400);

/// A hall with one doorway at [`DOOR`] into the street.
fn hall(people: &[(&'static str, Xy)]) -> Plan {
    let mut plan = Plan::room(shape((0, 0, 8_000, 6_000), &[]), people);
    plan.places.push(("street", None));
    plan.passages = vec![(("room", DOOR), ("street", (0, 0)))];
    plan
}

const STREET: Side = ("street", (0, 0));

/// "near" stands at the doorway or beside it, "far" comes from further in and ranks higher. Both want out. "near" is
/// asked aside and keeps aside until "far" has gone, also where a world lets people wait three seconds.
#[test]
fn whoever_made_room_at_a_door_does_not_walk_back_into_it() {
    for wait in [1, 3] {
        let mut waited = 0;
        for x in (2_800_i32..=5_200).step_by(400) {
            for y in [1_200_i32, 1_700, 2_300] {
                for near in [(4_000, 400), (4_100, 700), (3_700, 1_000)] {
                    if (x - near.0).pow(2) + (y - near.1).pow(2) < 520 * 520 {
                        continue;
                    }
                    let mut plan = hall(&[("far", (x, y)), ("near", near)]);
                    plan.make_room_wait = Some(wait);
                    let scene = format!("wait {wait}, far {:?}, near {near:?}", (x, y));
                    let longest = all_arrive(&plan, &[("far", STREET), ("near", STREET)], &scene);
                    let most = usize::try_from(wait).expect("small") + 2;
                    assert!(
                        longest.values().all(|row| *row <= most),
                        "{scene}: {longest:?}"
                    );
                    waited += usize::from(longest["far"] > 0);
                }
            }
        }
        assert!(waited >= 5, "located: \"far\" asked for room: {waited}");
    }
}

/// Two whose ways meet at every angle and at every pair of speeds: one of them yields, never both for long.
#[test]
fn two_never_wait_for_each_other() {
    const AROUND: [Xy; 8] = [
        (3_000, 0),
        (2_120, 2_120),
        (0, 3_000),
        (-2_120, 2_120),
        (-3_000, 0),
        (-2_120, -2_120),
        (0, -3_000),
        (2_120, -2_120),
    ];
    let at = |(x, y): Xy| (5_000 + x, 5_000 + y);
    let mut waited = 0;
    for (from, start) in AROUND.iter().enumerate() {
        for (other, theirs) in AROUND.iter().enumerate() {
            if from == other {
                continue;
            }
            for speeds in [(1_340, 1_340), (1_340, 500), (500, 1_340)] {
                let people = [("first", at(*start)), ("second", at(*theirs))];
                let mut plan = Plan::room(shape((0, 0, 10_000, 10_000), &[]), &people);
                plan.gaits = vec![("first", speeds.0), ("second", speeds.1)];
                let across = |(x, y): Xy| ("room", at((-x, -y)));
                let walks = [("first", across(*start)), ("second", across(*theirs))];
                let longest = all_arrive(&plan, &walks, &format!("{from} and {other}, {speeds:?}"));
                assert!(
                    longest.values().all(|row| *row <= 5),
                    "{from} and {other}, {speeds:?}: {longest:?}"
                );
                waited += longest.values().sum::<usize>();
            }
        }
    }
    assert!(waited >= 50, "located: they meet: {waited}");
}

/// Three in a chain, each on the spot the one before wants: in a row to one door with the lowest rank nearest to it, and
/// in a ring, where the third wants the spot of the first.
#[test]
fn three_in_a_chain_come_free() {
    let mut waited = 0;
    for apart in [520, 700, 900, 1_300] {
        let row = [("a", 2), ("b", 1), ("c", 0)].map(|(who, n)| (who, (4_000, 400 + n * apart)));
        let walks = row.map(|(who, _)| (who, STREET));
        let longest = all_arrive(&hall(&row), &walks, &format!("a row, {apart}"));
        assert!(
            longest.values().all(|row| *row <= 6),
            "{apart}: {longest:?}"
        );
        waited += longest.values().sum::<usize>();

        let spots = [
            (4_000, 3_000),
            (4_000 + apart, 3_000),
            (4_000 + apart / 2, 3_000 + apart),
        ];
        let ring = [("a", spots[0]), ("b", spots[1]), ("c", spots[2])];
        let walks = [
            ("a", ("room", spots[1])),
            ("b", ("room", spots[2])),
            ("c", ("room", spots[0])),
        ];
        let longest = all_arrive(&hall(&ring), &walks, &format!("a ring, {apart}"));
        assert!(
            longest.values().all(|row| *row <= 6),
            "{apart}: {longest:?}"
        );
        waited += longest.values().sum::<usize>();
    }
    assert!(
        waited >= 8,
        "located: they are in each other's way: {waited}"
    );
}

/// Two doorways 1.1 m apart, and four people who each want the one that is not in front of them.
#[test]
fn two_doors_side_by_side_let_everybody_through() {
    let mut waited = 0;
    for (deep, apart) in [(900, 600), (1_400, 600), (1_400, 1_000), (2_200, 700)] {
        let people = [
            ("a", (3_450, deep + apart)),
            ("b", (4_550, deep + apart)),
            ("c", (3_450, deep)),
            ("d", (4_550, deep)),
        ];
        let mut plan = Plan::room(shape((0, 0, 8_000, 6_000), &[]), &people);
        plan.places.push(("street", None));
        plan.places.push(("yard", None));
        plan.passages = vec![
            (("room", (3_450, 400)), ("street", (0, 0))),
            (("room", (4_550, 400)), ("yard", (0, 0))),
        ];
        let yard = ("yard", (0, 0));
        let walks = [("a", yard), ("b", STREET), ("c", yard), ("d", STREET)];
        let longest = all_arrive(&plan, &walks, &format!("{deep}, {apart}"));
        assert!(longest.values().all(|row| *row <= 8), "{longest:?}");
        waited += longest.values().sum::<usize>();
    }
    assert!(
        waited >= 4,
        "located: they are in each other's way: {waited}"
    );
}
