//! What a walker keeps of what they came up against, where nobody and nothing can be named and where several are
//! (`DECISIONS.md` `ARC-432`). People and things among real bodies: `systems/bodies/tests/way_barred.rs`.
//!
//! This process registers one synthetic resolver, `test-lane`:
//!
//! ```text
//! lane      whoever goes along y = 5 000 stops 500 mm before anybody on it, and before its ends at x = 0 and 8 000
//! push      whoever steps north or south to within 500 mm of somebody pushes them 200 mm east
//! cafe      visitor on the lane y = 5 000; alice and the stranger beside it
//! ```

mod support;

use mineworld_contracts::{
    ActionRecord, ActionResult, EntityId, EntityType, EventEnvelope, LocalPosition, Location,
    PersonId, SystemId, Visibility,
};
use mineworld_kernel::WorldRead;
use mineworld_movement::{
    Barred, Destination, DisclosedBarred, InTheWay, Move, MovementConfiguration,
    MovementConfigured, WalkTo, WayCleared, is_walking,
};
use mineworld_presence::{
    ArrivalResolver, Arriving, Presence, Resolution, arrival, register_resolvers,
};
use support::{Layout, Movement, NOW, Town, at, encode};

const LANE: i32 = 5_000;
const EAST_WALL: i32 = 8_000;
const APART: i32 = 500;

struct Lane;

fn xy(at: LocalPosition) -> (i32, i32) {
    (at.x().value(), at.y().value())
}

impl ArrivalResolver for Lane {
    fn resolver_of(&self) -> SystemId {
        SystemId::from_static("test-lane")
    }

    fn resolve(
        &self,
        world: &WorldRead<'_>,
        arriving: &Arriving,
        so_far: Resolution,
    ) -> Resolution {
        let (Some(from), to) = (arriving.from().and_then(|at| at.local()), arriving.to()) else {
            return so_far;
        };
        let (Some(aim), from) = (to.local().map(xy), xy(from)) else {
            return so_far;
        };
        let others = world
            .components::<Presence>()
            .filter(|(who, there)| {
                *who != arriving.person().entity_id() && there.location().place() == to.place()
            })
            .filter_map(|(who, there)| Some((who, xy(there.location().local()?))));
        if aim.1 != from.1 {
            return others
                .filter(|(_, at)| (at.0 - aim.0).pow(2) + (at.1 - aim.1).pow(2) < APART * APART)
                .fold(so_far, |so_far, (who, (x, y))| {
                    let who = PersonId::new(who, EntityType::Person).expect("a person");
                    so_far.displacing(who, support::at(to.place(), x + 200, y))
                });
        }
        if from.1 != LANE {
            return so_far;
        }
        let east = aim.0 > from.0;
        let ahead = |x: i32| if east { x > from.0 } else { x < from.0 };
        let mut stops: Vec<(i32, Option<EntityId>)> = others
            .filter(|(_, at)| at.1 == from.1 && ahead(at.0))
            .map(|(who, at)| (at.0, Some(who)))
            .collect();
        stops.push((if east { EAST_WALL } else { 0 }, None));
        let nearest = stops.into_iter().min_by_key(|(x, _)| (x - from.0).abs());
        let (x, by) = nearest.expect("a wall");
        let last = if east { x - APART } else { x + APART };
        if (east && aim.0 > last) || (!east && aim.0 < last) {
            return so_far.stopped_at(at(to.place(), last, from.1), by);
        }
        so_far
    }
}

fn person(entity: EntityId) -> PersonId {
    PersonId::new(entity, EntityType::Person).expect("a person")
}

struct Room {
    town: Town,
    facts: Vec<EventEnvelope>,
}

/// The visitor at `x` on the lane, Alice at (1 200, 1 000), the stranger at (1 200, 8 000), and what the world states.
fn room(x: i32, movement_yaml: &str) -> Room {
    register_resolvers(vec![Box::new(Lane) as Box<dyn ArrivalResolver>]);
    let (mut town, mut facts) = Town::assemble(Movement::Enabled, Layout::Joined, |town| {
        at(town.cafe, x, LANE)
    });
    let stranger = arrival(
        &town.world.read(),
        person(town.stranger),
        at(town.cafe, 1_200, 8_000),
    );
    facts.push(stranger.expect("admitted"));
    if !movement_yaml.is_empty() {
        let read: MovementConfiguration = serde_saphyr::from_str(movement_yaml).expect("reads");
        facts.push(MovementConfigured::new(read).emission());
    }
    town.genesis = town.world.genesis(NOW, facts).expect("the town begins");
    Room {
        town,
        facts: Vec::new(),
    }
}

impl Room {
    fn lane(&self, x: i32) -> Location {
        at(self.town.cafe, x, LANE)
    }

    /// `who` goes to (x, y) by steps of their own: along their row, then across.
    fn step(&mut self, who: EntityId, (x, y): (i32, i32)) {
        const HOP: i32 = 1_900;
        loop {
            let there = self.town.presence(who).and_then(|there| there.local());
            let from = xy(there.expect("placed"));
            if from == (x, y) {
                return;
            }
            let hop = |from: i32, to: i32| from + (to - from).clamp(-HOP, HOP);
            let next = if from.0 == x {
                (x, hop(from.1, y))
            } else {
                (hop(from.0, x), from.1)
            };
            let to = at(self.town.cafe, next.0, next.1);
            let (result, facts) = self
                .town
                .submit(who, ActionRecord::new::<Move>(encode(&Move::new(to))));
            assert!(
                matches!(result, ActionResult::Accepted { .. }),
                "{result:?}"
            );
            assert_eq!(self.town.presence(who), Some(to), "nothing in the way");
            self.facts.extend(facts);
        }
    }

    fn set_out(&mut self, to: Location) {
        let walk = ActionRecord::new::<WalkTo>(encode(&WalkTo::new(Destination::Place(to))));
        let (result, _) = self.town.submit(self.town.visitor, walk);
        assert!(
            matches!(result, ActionResult::Accepted { .. }),
            "{result:?}"
        );
    }

    fn walking(&self) -> bool {
        is_walking(&self.town.world.read(), person(self.town.visitor))
    }

    /// The visitor walks to `x` until the walk is over.
    fn try_for(&mut self, x: i32) {
        self.set_out(self.lane(x));
        self.finish();
    }

    fn finish(&mut self) {
        for _ in 0..60 {
            if !self.walking() {
                return;
            }
            let facts = self.town.tick();
            self.facts.extend(facts);
        }
        panic!("still walking after a minute");
    }

    /// What `who` is told of their own: for each way, where on the lane it leads and who is named.
    fn barred(&self, who: EntityId) -> Vec<(i32, Vec<EntityId>)> {
        let seen = self.town.observation(who);
        let told = seen
            .entities()
            .iter()
            .filter_map(|entity| {
                let record = entity
                    .components()
                    .iter()
                    .find_map(|record| record.payload_for::<Barred>().ok())?;
                assert_eq!(entity.id(), who, "told of themself only");
                Some(record.clone())
            })
            .next();
        let Some(told) = told else {
            return Vec::new();
        };
        let told: DisclosedBarred = serde_json::from_value(told).expect("decodes");
        told.ways()
            .iter()
            .map(|way| {
                let Destination::Place(to) = way.destination() else {
                    panic!("only places here");
                };
                let by = way.by().iter().map(|by| match by {
                    InTheWay::Person { person, .. } => person.entity_id(),
                    other => panic!("{other:?}"),
                });
                (to.local().map_or(-1, |at| at.x().value()), by.collect())
            })
            .collect()
    }

    fn mine(&self) -> Vec<(i32, Vec<EntityId>)> {
        self.barred(self.town.visitor)
    }

    fn cleared(&self) -> Vec<&EventEnvelope> {
        self.facts
            .iter()
            .filter(|fact| fact.payload().payload_for::<WayCleared>().is_ok())
            .collect()
    }
}

/// Nobody can be named, so nobody's coming and going opens the way; being a stride away does.
#[test]
fn a_wall_is_kept_until_the_walker_is_elsewhere() {
    let mut room = room(5_000, "");
    room.try_for(9_000);
    assert_eq!(room.mine(), [(9_000, vec![])]);
    let alice = room.town.alice;
    for x in [2_000, 3_000, 4_000] {
        room.step(alice, (x, 1_000));
        room.town.tick();
    }
    assert_eq!(room.mine().len(), 1);
    // He stands at 7 500. Alice pushes him 200 mm east seven times: 1 400 mm, a stride and more.
    for push in 0..7_i32 {
        assert_eq!(room.mine().len(), 1, "push {push}");
        let x = 7_500 + 200 * push;
        room.step(alice, (x - 100, 5_700 - 1_400 * (push % 2)));
        room.step(alice, (x - 100, 5_400 - 800 * (push % 2)));
        room.town.tick();
    }
    assert_eq!(
        room.town.presence(room.town.visitor),
        Some(room.lane(8_900))
    );
    assert_eq!(room.mine(), []);
    assert_eq!(room.cleared().len(), 0, "he feels himself moved");
}

/// Shut at both ends by walls: the walk to the second carries him a stride and more, and the first is open to him again.
#[test]
fn a_failed_walk_that_carries_him_on_lets_him_try_a_wall_again() {
    let mut room = room(6_500, "");
    room.try_for(9_000);
    room.set_out(room.lane(-1_000));
    room.town.tick();
    assert!(room.walking() && room.mine().is_empty(), "a stride away");
    room.finish();
    assert_eq!(room.mine(), [(-1_000, vec![])]);
    assert_eq!(room.cleared().len(), 0, "his own doing is no news to him");
}

/// Alice, who is named, is kept in mind over the same walk.
#[test]
fn a_failed_walk_does_not_make_him_forget_who_was_named() {
    let mut room = room(6_500, "");
    let alice = room.town.alice;
    room.step(alice, (7_500, LANE));
    room.try_for(9_000);
    room.try_for(-1_000);
    assert_eq!(room.mine(), [(9_000, vec![alice]), (-1_000, vec![])]);
    // His own step of 50 mm is something else.
    room.step(room.town.visitor, (549, LANE));
    assert_eq!(room.mine().len(), 2);
    room.step(room.town.visitor, (550, LANE));
    assert_eq!(room.mine(), []);
}

/// Alice stops him, then the wall does: he names her while she is still near, and nobody once she has gone.
#[test]
fn whoever_stopped_the_walk_is_named_while_they_are_near() {
    for (goes, expected) in [(7_900, true), (3_000, false)] {
        let mut room = room(6_000, "");
        let alice = room.town.alice;
        room.step(alice, (7_900, LANE));
        room.set_out(room.lane(9_000));
        while room.town.presence(room.town.visitor) != Some(room.lane(7_400)) {
            room.town.tick();
        }
        room.step(alice, (7_900, 5_600));
        room.step(alice, (goes, 5_600));
        room.finish();
        let there = room.town.presence(room.town.visitor);
        assert_eq!(there, Some(room.lane(7_500)), "at the wall");
        let named = [(9_000, vec![alice])];
        assert_eq!(room.mine(), if expected { &named[..] } else { &[] });
    }
}

/// A stride that went as asked leaves behind whoever stopped him before it.
#[test]
fn whoever_he_got_past_is_not_named() {
    let mut room = room(4_500, "");
    let alice = room.town.alice;
    room.step(alice, (6_500, LANE));
    room.set_out(room.lane(9_000));
    while room.town.presence(room.town.visitor) != Some(room.lane(6_000)) {
        room.town.tick();
    }
    room.step(alice, (6_900, 5_600));
    room.finish();
    assert_eq!(
        room.mine(),
        [(9_000, vec![])],
        "she stands near, but he got past"
    );
}

/// One person shuts many ways: only he is told, once, with all of them.
#[test]
fn all_that_open_at_once_are_told_once_to_him_alone() {
    let mut room = room(5_000, "");
    let (alice, visitor) = (room.town.alice, room.town.visitor);
    room.step(alice, (6_500, LANE));
    for x in [7_000, 7_100, 7_200] {
        room.try_for(x);
    }
    assert_eq!(room.mine().len(), 3);
    assert_eq!(room.barred(alice), []);
    room.step(alice, (6_500, 6_000));
    assert_eq!(room.mine(), []);
    let cleared = room.cleared();
    assert_eq!(cleared.len(), 1);
    assert_eq!(cleared[0].participants(), [visitor]);
    assert_eq!(*cleared[0].visibility(), Visibility::Participants);
    let told: WayCleared = serde_json::from_slice(
        cleared[0]
            .payload()
            .payload_for::<WayCleared>()
            .expect("checked"),
    )
    .expect("decodes");
    assert_eq!(told.destinations().len(), 3);
}

/// No more ways than the world keeps; the newest stay.
#[test]
fn no_more_is_kept_than_the_world_says() {
    let mut room = room(3_000, "barred: { entries: 2, causes: 1 }\n");
    let alice = room.town.alice;
    room.step(alice, (6_600, LANE));
    for x in [7_000, 7_100, 7_200] {
        room.try_for(x);
    }
    assert_eq!(room.mine(), [(7_100, vec![alice]), (7_200, vec![alice])]);
}

/// Alice stops him, and then the stranger, who steps in front of her: both are named, or the last where the world keeps one.
#[test]
fn everybody_who_stopped_him_is_named_as_far_as_the_world_keeps_them() {
    for (world, both) in [("", true), ("barred: { causes: 1 }\n", false)] {
        let mut room = room(5_800, world);
        let (alice, stranger) = (room.town.alice, room.town.stranger);
        room.step(alice, (6_600, LANE));
        room.set_out(room.lane(7_300));
        room.town.tick();
        room.step(alice, (6_600, 5_600));
        room.step(stranger, (6_650, 5_700));
        room.step(stranger, (6_650, LANE));
        room.finish();
        let named = [alice, stranger];
        let kept = &named[usize::from(!both)..];
        assert_eq!(room.mine(), [(7_300, kept.to_vec())]);
    }
}

#[test]
fn numbers_out_of_bounds_are_refused_by_name() {
    for (bad, named) in [
        ("barred: { entries: 0 }\n", "1 … 128"),
        ("barred: { entries: 129 }\n", "1 … 128"),
        ("barred: { causes: 33 }\n", "1 … 32"),
        ("barred: { named_places: 17 }\n", "1 … 16"),
        ("barred: { shift_mm: 2001 }\n", "1 … 2000"),
        ("barred: { shift: 50 }\n", "shift"),
    ] {
        let refused = serde_saphyr::from_str::<MovementConfiguration>(bad)
            .expect_err("refused")
            .to_string();
        assert!(refused.contains(named), "{bad}: {refused}");
    }
}
