//! A place that refuses an entry, routed by movement (`DECISIONS.md` `ARC-394`): `move` is refused
//! with the refusing pack's own code, and a walk whose next stride enters the place ends
//! `walk-ended { turned-away }` at the door, nobody moved and the walk removed.
//!
//! This process registers one synthetic resolver, `test-door`: a place tagged `cafe` admits nobody
//! from outside once [`LIMIT`] people are in it (`test-full`). No wayfinder is registered, so every leg
//! is the straight segment (`walk.rs`), and every number below is the layout's:
//!
//! ```text
//! cafe     the doorway at (4600, 2000)  ─┐   alice at (1200, 1000): one of LIMIT = 2
//! street   the doorway at (0, 2000)     ─┘   visitor at (600, 2000), stranger at (600, 3000)
//! ```

mod support;

use mineworld_contracts::{
    ActionRecord, ActionResult, EntityId, EntityType, Event, EventEnvelope, PersonId, Rejection,
    RejectionCode, SystemId,
};
use mineworld_kernel::WorldRead;
use mineworld_movement::{Destination, Ended, WalkEnded, WalkStep, WalkTo, is_walking};
use mineworld_presence::{
    ArrivalResolver, Arrived, Arriving, Presence, Resolution, arrival, register_resolvers,
};
use support::{CAFE_DOOR, Layout, Movement, NOW, STREET_DOOR, Town, at, encode};

const LIMIT: usize = 2;
const FULL: RejectionCode = RejectionCode::from_static("test-full");

struct Door;

impl ArrivalResolver for Door {
    fn resolver_of(&self) -> SystemId {
        SystemId::from_static("test-door")
    }

    fn resolve(&self, _: &WorldRead<'_>, _: &Arriving, so_far: Resolution) -> Resolution {
        so_far
    }

    fn admits(&self, world: &WorldRead<'_>, arriving: &Arriving) -> Result<(), Rejection> {
        let place = arriving.to().place();
        let is_cafe = world
            .entity(place.entity_id())
            .is_some_and(|entity| entity.tags().iter().any(|tag| tag.as_str() == "cafe"));
        let present = world
            .components::<Presence>()
            .filter(|(_, presence)| presence.location().place() == place)
            .count();
        if is_cafe && present >= LIMIT {
            return Err(Rejection::System {
                code: FULL,
                detail: None,
            });
        }
        Ok(())
    }
}

fn person(entity: EntityId) -> PersonId {
    PersonId::new(entity, EntityType::Person).expect("a person")
}

/// The town, with the stranger placed in the street too.
fn town() -> Town {
    register_resolvers(vec![Box::new(Door) as Box<dyn ArrivalResolver>]);
    let (mut town, mut facts) = Town::assemble(Movement::Enabled, Layout::Joined, |town| {
        at(town.street, 600, 2_000)
    });
    let stranger = arrival(
        &town.world.read(),
        person(town.stranger),
        at(town.street, 600, 3_000),
    )
    .expect("the stranger is placed");
    facts.push(stranger);
    town.genesis = town.world.genesis(NOW, facts).expect("the town begins");
    town
}

fn walk_to_cafe(town: &mut Town, who: EntityId) -> ActionResult {
    let to = Destination::Place(at(town.cafe, 4_000, 2_000));
    town.submit(who, ActionRecord::new::<WalkTo>(encode(&WalkTo::new(to))))
        .0
}

fn step(town: &mut Town, who: EntityId) -> (ActionResult, Vec<EventEnvelope>) {
    town.submit(
        who,
        ActionRecord::new::<WalkStep>(encode(&WalkStep::default())),
    )
}

fn ended(events: &[EventEnvelope]) -> Option<Ended> {
    events
        .iter()
        .find(|fact| *fact.event_type() == WalkEnded::EVENT_TYPE)
        .map(|fact| {
            let payload = fact
                .payload()
                .payload_for::<WalkEnded>()
                .expect("movement's fact");
            serde_json::from_slice::<WalkEnded>(payload)
                .expect("it decodes")
                .outcome()
        })
}

fn arrived_count(events: &[EventEnvelope]) -> usize {
    events
        .iter()
        .filter(|fact| *fact.event_type() == Arrived::EVENT_TYPE)
        .count()
}

/// Walks `who` until the walk ends, at most `limit` strides; returns every stride's facts.
fn walk_out(town: &mut Town, who: EntityId, limit: usize) -> Vec<Vec<EventEnvelope>> {
    let mut strides = Vec::new();
    for _ in 0..limit {
        let (result, events) = step(town, who);
        assert!(
            matches!(result, ActionResult::Accepted { .. }),
            "a stride of a recorded walk is accepted: {result:?}"
        );
        let done = ended(&events).is_some();
        strides.push(events);
        if done {
            return strides;
        }
    }
    panic!("the walk did not end in {limit} strides");
}

#[test]
fn a_move_into_a_full_place_is_refused_with_the_refusing_packs_code() {
    let mut town = town();
    let (visitor, stranger) = (town.visitor, town.stranger);
    // The visitor stands 600 mm from the street door; the move is the crossing to the café door.
    let (first, _) = town.r#move(visitor, at(town.street, STREET_DOOR.0, STREET_DOOR.1));
    assert!(matches!(first, ActionResult::Accepted { .. }), "{first:?}");
    let (crossing, events) = town.r#move(visitor, at(town.cafe, CAFE_DOOR.0, CAFE_DOOR.1));
    assert!(
        matches!(crossing, ActionResult::Accepted { .. }),
        "alice alone: the café holds one of two, so the visitor is admitted: {crossing:?}"
    );
    assert_eq!(arrived_count(&events), 1);

    let (to_door, _) = town.r#move(stranger, at(town.street, 0, 2_600));
    assert!(matches!(to_door, ActionResult::Accepted { .. }));
    let before = town.snapshot_bytes();
    let (refused, events) = town.r#move(stranger, at(town.cafe, CAFE_DOOR.0, CAFE_DOOR.1 + 600));
    assert_eq!(
        refused,
        ActionResult::Rejected(Rejection::System {
            code: FULL,
            detail: None
        }),
        "the café holds two: the stranger is refused at the door, with the door's own code"
    );
    assert!(events.is_empty(), "a refusal records nothing");
    assert_eq!(town.snapshot_bytes(), before, "and changes nothing");
    assert_eq!(
        town.presence(stranger).map(|at| at.place()),
        Some(town.street)
    );
}

#[test]
fn a_walk_into_a_full_place_ends_turned_away_at_the_door() {
    let mut town = town();
    let (visitor, stranger) = (town.visitor, town.stranger);
    // Fill the café: the visitor crosses first.
    town.r#move(visitor, at(town.street, STREET_DOOR.0, STREET_DOOR.1));
    let (crossed, _) = town.r#move(visitor, at(town.cafe, CAFE_DOOR.0, CAFE_DOOR.1));
    assert!(matches!(crossed, ActionResult::Accepted { .. }));

    // Setting out towards a full place is allowed: it may empty on the way (§3.1).
    let set_out = walk_to_cafe(&mut town, stranger);
    assert!(
        matches!(set_out, ActionResult::Accepted { .. }),
        "{set_out:?}"
    );
    let strides = walk_out(&mut town, stranger, 20);
    let last = strides.last().expect("one stride at least");
    assert_eq!(ended(last), Some(Ended::TurnedAway));
    assert_eq!(
        arrived_count(last),
        0,
        "the refused stride moves nobody: no arrived beside the walk's end"
    );
    let outside = town.presence(stranger).expect("placed");
    assert_eq!(outside.place(), town.street, "the stranger stays outside");
    assert!(
        !is_walking(&town.world.read(), person(stranger)),
        "the walk is removed, so no host steps it again"
    );
    let (again, _) = step(&mut town, stranger);
    assert_eq!(
        again,
        ActionResult::Rejected(Rejection::PreconditionFailed),
        "with no walk recorded, a stride is refused"
    );
}

#[test]
fn of_two_entrants_at_one_instant_only_the_first_takes_the_last_place() {
    let mut town = town();
    let (visitor, stranger) = (town.visitor, town.stranger);
    // Both walk to the café; the café holds one of two. Strides alternate, every one at NOW.
    assert!(matches!(
        walk_to_cafe(&mut town, visitor),
        ActionResult::Accepted { .. }
    ));
    assert!(matches!(
        walk_to_cafe(&mut town, stranger),
        ActionResult::Accepted { .. }
    ));
    let mut endings = Vec::new();
    for _ in 0..20 {
        for who in [visitor, stranger] {
            if !is_walking(&town.world.read(), person(who)) {
                continue;
            }
            let (_, events) = step(&mut town, who);
            if let Some(outcome) = ended(&events) {
                endings.push((who, outcome));
            }
        }
        if endings.len() == 2 {
            break;
        }
    }
    let in_cafe: Vec<EntityId> = [visitor, stranger]
        .into_iter()
        .filter(|who| town.presence(*who).map(|at| at.place()) == Some(town.cafe))
        .collect();
    assert_eq!(
        in_cafe.len(),
        1,
        "exactly one of the two takes the café's last place: {endings:?}"
    );
    assert!(
        endings.contains(&(in_cafe[0], Ended::Arrived)),
        "{endings:?}"
    );
    assert!(
        endings
            .iter()
            .any(|(who, outcome)| *who != in_cafe[0] && *outcome == Ended::TurnedAway),
        "the other is turned away: {endings:?}"
    );
}

#[test]
fn people_inside_a_full_place_still_move_within_it() {
    let mut town = town();
    let (visitor, alice) = (town.visitor, town.alice);
    town.r#move(visitor, at(town.street, STREET_DOOR.0, STREET_DOOR.1));
    town.r#move(visitor, at(town.cafe, CAFE_DOOR.0, CAFE_DOOR.1));
    let (moved, events) = town.r#move(alice, at(town.cafe, 1_800, 1_000));
    assert!(
        matches!(moved, ActionResult::Accepted { .. }),
        "the café is full, and alice is in it: a move within it is never asked: {moved:?}"
    );
    assert_eq!(arrived_count(&events), 1);
}
