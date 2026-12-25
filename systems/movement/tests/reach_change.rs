//! T-17 (`pr-mt2-drive-occasions.md` §4; `ARC-398`): movement publishes nothing on the host-only
//! scheduling channel, because nothing it owns changes for anybody without a fact that gives them an
//! occasion. Since `ARC-391` a walk is one `arrived` a world second, heard in the walker's place, so
//! somebody coming into or going out of reach is a fact — not, as the design assumed, a change between two
//! facts that a provider would have to predict.
//!
//! ```text
//! a view changes at t   a fact the observer perceives at t      they are consulted at t + 1
//!                       or one they perceived at t − 1          they are consulted at t, after the strides
//! ```
//!
//! The second line is a departure: the `arrived` of a stride through a doorway is heard in the place
//! entered, and the people left behind are told nothing. They perceived the walker's stride, or the walk
//! beginning, a second earlier, so they are consulted at the very instant the walker is gone.
//!
//! Three hundred seeded towns of three walkers, every second of each walk, every observer.

mod support;

use std::collections::BTreeMap;

use mineworld_contracts::{
    ActionRecord, ActionResult, EntityId, EventEnvelope, Location, PersonId,
};
use mineworld_movement::{Destination, WalkTo};
use mineworld_presence::arrival;
use mineworld_presence::audience::{Whereabouts, admits};
use serde_json::Value;
use support::{Layout, Movement, NOW, Town, at, encode};

/// The longest any walk here lasts, in seconds, with a margin: under 13 m at 1.34 m/s, and waits.
const SECONDS: i64 = 40;

/// A small linear congruential sequence: the towns are a function of the seed alone.
struct Seeded(u64);

impl Seeded {
    fn below(&mut self, bound: i32) -> i32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i32::try_from((self.0 >> 33) % u64::try_from(bound).expect("positive")).expect("in range")
    }

    fn spot(&mut self, town: &Town) -> Location {
        let place = if self.below(3) == 0 {
            town.street
        } else {
            town.cafe
        };
        at(place, self.below(4_600), self.below(6_000))
    }
}

/// Everything an observer's Observation holds but its instant, and whether `talk` to each person in the
/// place is within reach.
fn view(town: &Town, who: EntityId) -> (Value, BTreeMap<EntityId, bool>) {
    let seen = town.observation(who);
    let reach = seen
        .affordances()
        .iter()
        .filter(|offer| offer.action_type().as_str() == "talk")
        .filter_map(|offer| Some((offer.target()?, offer.is_available())))
        .collect();
    let whole = serde_json::to_value((seen.entities(), seen.affordances())).expect("encodes");
    (whole, reach)
}

/// What the walks of one town showed.
#[derive(Default)]
struct Seen {
    /// Changes at an instant the observer perceives a fact at.
    told: usize,
    /// Changes explained only by what they perceived a second earlier.
    a_second_before: usize,
    /// Changes nothing they perceived explains.
    unexplained: Vec<(u64, EntityId, i64)>,
    /// Times somebody came into, or went out of, somebody's reach.
    reach: usize,
}

/// Walks the town of `seed`; with `deaf`, observers perceive no `arrived` (the control).
fn walked(seed: u64, deaf: bool, seen: &mut Seen) {
    let mut random = Seeded(seed);
    let (mut town, mut facts) =
        Town::assemble(Movement::Enabled, Layout::Joined, |town| random.spot(town));
    let stranger =
        PersonId::new(town.stranger, mineworld_contracts::EntityType::Person).expect("a person");
    let spot = random.spot(&town);
    facts.push(arrival(&town.world.read(), stranger, spot).expect("admitted"));
    town.world.genesis(NOW, facts).expect("the town begins");

    let people = [town.visitor, town.alice, town.stranger];
    let mut whereabouts = Whereabouts::from_world(&town.world.read());
    let mut perceived = |facts: &[EventEnvelope]| -> Vec<EntityId> {
        let mut told = Vec::new();
        for fact in facts {
            whereabouts.apply(fact);
            if deaf && fact.event_type().as_str() == "arrived" {
                continue;
            }
            told.extend(
                people
                    .into_iter()
                    .filter(|who| admits(&whereabouts, fact, *who)),
            );
        }
        told
    };
    let mut asked = Vec::new();
    for who in people {
        let walk = WalkTo::new(Destination::Place(random.spot(&town)));
        let (result, facts) = town.submit(who, ActionRecord::new::<WalkTo>(encode(&walk)));
        assert!(
            matches!(result, ActionResult::Accepted { .. }),
            "{result:?}"
        );
        asked.extend(facts);
    }
    let mut before = perceived(&asked);
    let mut views = people.map(|who| view(&town, who));
    for second in 1..=SECONDS {
        let now = perceived(&town.tick());
        for (who, last) in people.into_iter().zip(&mut views) {
            let next = view(&town, who);
            if next.0 != last.0 {
                match (now.contains(&who), before.contains(&who)) {
                    (true, _) => seen.told += 1,
                    (false, true) => seen.a_second_before += 1,
                    (false, false) => seen.unexplained.push((seed, who, second)),
                }
            }
            seen.reach += last
                .1
                .iter()
                .filter(|(other, near)| next.1.get(other).is_some_and(|now| now != *near))
                .count();
            *last = next;
        }
        before = now;
    }
}

#[test]
fn every_change_a_walk_makes_falls_on_an_occasion_of_whoever_sees_it() {
    let mut seen = Seen::default();
    for seed in 0..300 {
        walked(seed, false, &mut seen);
    }
    assert!(seen.unexplained.is_empty(), "{:?}", seen.unexplained);
    // The walks exercise what the claim is about: reach changing, and people being left behind.
    assert!(seen.reach > 100, "reach changed {} times", seen.reach);
    assert!(
        seen.a_second_before > 20,
        "{} departures seen by somebody left behind",
        seen.a_second_before
    );
    assert!(seen.told > 1_000, "{} changes told", seen.told);
}

/// The control: were strides not heard, the walks' changes would be unexplained, and this would say so.
#[test]
fn without_the_strides_facts_the_changes_are_unexplained() {
    let mut seen = Seen::default();
    for seed in 0..10 {
        walked(seed, true, &mut seen);
    }
    assert!(!seen.unexplained.is_empty());
}
