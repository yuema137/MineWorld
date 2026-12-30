//! The stride clock (`DECISIONS.md` `ARC-391`; RP-a a2, `pr-research-parity.md` §4.11): walks take
//! world time at the walker's speed, every walker strides once a world second in `ARC-333` rank
//! order, the clock exists only while somebody walks, and a save resumed mid-walk continues the same
//! strides and replays byte for byte.
//!
//! Every expected instant and position is hand-computed from the layout and the speeds named in each
//! test, never read back from the code under test (`ARC-23` rule 2).

mod support;

use mineworld_contracts::{
    ActionRecord, ActionResult, EntityId, EntityType, Event, EventEnvelope, Location, PersonId,
    WorldTime,
};
use mineworld_kernel::World;
use mineworld_movement::{
    Destination, Gait, GaitDeclared, MovementConfiguration, MovementConfigured, WalkEnded, WalkTo,
    WalkingSpeed,
};
use mineworld_persistence::{
    Creation, Durability, PersistenceBackend, PersistentWorld, SqliteBackend, verify,
};
use mineworld_presence::arrival;
use support::{Layout, Movement, NOW, Town, at, compose, encode};

fn person(entity: EntityId) -> PersonId {
    PersonId::new(entity, EntityType::Person).expect("a person")
}

fn t(offset: i64) -> WorldTime {
    WorldTime::from_seconds(NOW.seconds() + offset)
}

fn walk_to(town: &mut Town, who: EntityId, to: Location) {
    let (result, _) = town.submit(
        who,
        ActionRecord::new::<WalkTo>(encode(&WalkTo::new(Destination::Place(to)))),
    );
    assert!(
        matches!(result, ActionResult::Accepted { .. }),
        "{result:?}"
    );
}

/// The town with extra genesis facts — a gait, a configured speed, the stranger placed — stated.
fn town_with(
    visitor_at: impl FnOnce(&Town) -> Location,
    extra: impl FnOnce(&Town) -> Vec<mineworld_kernel::Emission>,
) -> Town {
    let (mut town, mut facts) = Town::assemble(Movement::Enabled, Layout::Joined, visitor_at);
    facts.extend(extra(&town));
    town.genesis = town.world.genesis(NOW, facts).expect("the town begins");
    town
}

/// The instants of `kind` facts about `who` among `events`.
fn instants(events: &[EventEnvelope], kind: &str, who: EntityId) -> Vec<i64> {
    events
        .iter()
        .filter(|fact| fact.event_type().as_str() == kind && fact.subjects().contains(&who))
        .map(|fact| fact.at().seconds() - NOW.seconds())
        .collect()
}

/// The running stride-clock ticks.
fn ticks(world: &World) -> usize {
    world
        .processes()
        .iter()
        .filter(|process| process.process_type().as_str() == "stride-clock")
        .count()
}

fn configured(movement_yaml: &str) -> MovementConfiguration {
    serde_saphyr::from_str(movement_yaml).expect("a configuration")
}

fn speed(mm_s: u32) -> WalkingSpeed {
    WalkingSpeed::new(mm_s).expect("in range")
}

/// (i) An open-place walk of L = 4 000 mm at the default 1 340 mm/s ends `arrived` at started +
/// ceil(4 000 / 1 340) = 3 s: strides of 1 340, 1 340, then the last 1 320.
#[test]
fn an_open_walk_takes_ceil_length_over_speed_seconds() {
    let mut town = Town::joined(|town| at(town.cafe, 500, 5_000));
    let (cafe, visitor) = (town.cafe, town.visitor);
    walk_to(&mut town, visitor, at(cafe, 4_500, 5_000));
    let mut trail = Vec::new();
    let mut events = Vec::new();
    for _ in 0..5 {
        events.extend(town.tick());
        trail.push(town.presence(visitor).expect("placed"));
    }
    assert_eq!(
        trail,
        [
            at(cafe, 1_840, 5_000),
            at(cafe, 3_180, 5_000),
            at(cafe, 4_500, 5_000),
            at(cafe, 4_500, 5_000),
            at(cafe, 4_500, 5_000)
        ]
    );
    assert_eq!(instants(&events, "arrived", visitor), [1, 2, 3]);
    assert_eq!(instants(&events, "walk-ended", visitor), [3]);
    let ended = events
        .iter()
        .find(|fact| *fact.event_type() == WalkEnded::EVENT_TYPE)
        .expect("ended");
    assert!(
        matches!(
            ended.caused_by(),
            mineworld_contracts::Causation::Event(_) | mineworld_contracts::Causation::Process(_)
        ),
        "caused by the clock's stride, not a request: {:?}",
        ended.caused_by()
    );
    let arrived = events
        .iter()
        .find(|fact| fact.event_type().as_str() == "arrived")
        .expect("a stride");
    assert!(
        matches!(
            arrived.caused_by(),
            mineworld_contracts::Causation::Process(_)
        ),
        "a stride is the stride clock's: {:?}",
        arrived.caused_by()
    );
}

/// (ii) A person's own `gait` of 1 000 mm/s takes ceil(4 000 / 1 000) = 4 s; a world configured to
/// 2 000 mm/s takes the person without a gait ceil(4 000 / 2 000) = 2 s.
#[test]
fn a_gait_and_a_configured_default_set_the_speed() {
    let mut town = town_with(
        |town| at(town.cafe, 500, 5_000),
        |town| {
            vec![
                MovementConfigured::new(configured("walking_speed_mm_s: 2000\n")).emission(),
                GaitDeclared::new(person(town.visitor), Gait::new(speed(1_000))).emission(),
                arrival(
                    &town.world.read(),
                    person(town.stranger),
                    at(town.cafe, 500, 8_000),
                )
                .expect("placed"),
            ]
        },
    );
    let (cafe, visitor, stranger) = (town.cafe, town.visitor, town.stranger);
    walk_to(&mut town, visitor, at(cafe, 4_500, 5_000));
    walk_to(&mut town, stranger, at(cafe, 4_500, 8_000));
    let mut events = Vec::new();
    for _ in 0..6 {
        events.extend(town.tick());
    }
    assert_eq!(instants(&events, "arrived", visitor), [1, 2, 3, 4]);
    assert_eq!(instants(&events, "walk-ended", visitor), [4]);
    assert_eq!(instants(&events, "arrived", stranger), [1, 2]);
    assert_eq!(instants(&events, "walk-ended", stranger), [2]);
    assert_eq!(town.presence(visitor), Some(at(cafe, 4_500, 5_000)));
    assert_eq!(town.presence(stranger), Some(at(cafe, 4_500, 8_000)));
    // The walker learns their own speed (`gait`, about themself).
    let told = town.observation(visitor);
    let gait = told
        .entity(visitor)
        .and_then(|entity| {
            entity
                .components()
                .iter()
                .find(|record| record.component_type().as_str() == "gait")
        })
        .map(|record| record.payload().clone())
        .expect("told");
    assert_eq!(
        gait,
        serde_json::json!({ "speed_mm_s": 1_000, "fastest_mm_s": 2_250 })
    );
}

/// (iii) Three walkers started at different instants stride, at a shared instant, in rank order:
/// the earlier `walk-started` first, the lower id on a tie (`ARC-333` R1). The stranger set out at
/// NOW; the visitor and Alice at NOW + 1, the visitor's id being the lower. Entity-id order would be
/// visitor, Alice, stranger.
#[test]
fn walkers_stride_in_rank_order_at_a_shared_instant() {
    let mut town = town_with(
        |town| at(town.cafe, 500, 5_000),
        |town| {
            vec![
                arrival(
                    &town.world.read(),
                    person(town.stranger),
                    at(town.cafe, 500, 8_000),
                )
                .expect("placed"),
            ]
        },
    );
    let (cafe, visitor, alice, stranger) = (town.cafe, town.visitor, town.alice, town.stranger);
    assert!(visitor < alice && alice < stranger, "ids in creation order");
    walk_to(&mut town, stranger, at(cafe, 8_000, 8_000));
    town.tick();
    walk_to(&mut town, alice, at(cafe, 8_000, 1_000));
    walk_to(&mut town, visitor, at(cafe, 8_000, 5_000));
    let shared = town.tick();
    let order: Vec<EntityId> = shared
        .iter()
        .filter(|fact| fact.event_type().as_str() == "arrived")
        .flat_map(|fact| fact.subjects().iter().copied())
        .collect();
    assert_eq!(order, [stranger, visitor, alice]);
}

/// (iv) The clock exists iff somebody walks: one tick per walker, none in an idle world, and none
/// left after a walk ends — arrived, replaced or stopped.
#[test]
fn the_clock_exists_while_somebody_walks() {
    let mut town = Town::joined(|town| at(town.cafe, 500, 5_000));
    let (cafe, visitor, alice) = (town.cafe, town.visitor, town.alice);
    assert_eq!(ticks(&town.world), 0, "an idle world");
    walk_to(&mut town, visitor, at(cafe, 3_000, 5_000));
    walk_to(&mut town, alice, at(cafe, 1_200, 6_000));
    assert_eq!(ticks(&town.world), 2);
    // A new walk replacing the old one: still one tick for the visitor.
    walk_to(&mut town, visitor, at(cafe, 4_000, 5_000));
    assert_eq!(ticks(&town.world), 2);
    town.tick();
    assert_eq!(ticks(&town.world), 2);
    // Alice stops with a move.
    let (moved, _) = town.r#move(alice, at(cafe, 1_200, 2_000));
    assert!(matches!(moved, ActionResult::Accepted { .. }), "{moved:?}");
    assert_eq!(ticks(&town.world), 1);
    // 3 500 mm from (500, 5 000): the visitor arrives at the third second's stride; at every second
    // the clock has exactly one tick per walker — none left over once the walk has ended.
    for second in 2..=6 {
        town.tick();
        let walking = town
            .world
            .components()
            .iter::<mineworld_movement::Walking>()
            .count();
        assert_eq!(
            ticks(&town.world),
            walking,
            "second {second}: one tick per walker"
        );
    }
    assert_eq!(town.presence(visitor), Some(at(cafe, 4_000, 5_000)));
    assert_eq!(ticks(&town.world), 0, "nobody walks: no clock");
}

/// A walker who arrives ends a tick, and never the one another walker is still to stride by at that instant: the
/// visitor (first in rank) arrives at the second second, 2 680 mm away, before Alice's stride of that second. Alice,
/// 6 800 mm from where she goes, still strides at every second from the first to the sixth.
#[test]
fn a_walker_who_arrives_costs_the_next_walker_no_second() {
    let mut town = Town::joined(|town| at(town.cafe, 500, 5_000));
    let (cafe, visitor, alice) = (town.cafe, town.visitor, town.alice);
    walk_to(&mut town, visitor, at(cafe, 3_180, 5_000));
    walk_to(&mut town, alice, at(cafe, 8_000, 1_000));
    let mut events = Vec::new();
    for _ in 0..7 {
        events.extend(town.tick());
    }
    assert_eq!(instants(&events, "arrived", visitor), [1, 2]);
    assert_eq!(instants(&events, "walk-ended", visitor), [2]);
    assert_eq!(instants(&events, "arrived", alice), [1, 2, 3, 4, 5, 6]);
    assert_eq!(instants(&events, "walk-ended", alice), [6]);
}

/// The stride clock, run uninterrupted from a save, as the trail of the visitor's positions.
struct Scratch(mineworld_test_support::Scratch);

fn walk_saved(scratch: &Scratch) -> (Vec<Location>, PersistentWorld, EntityId) {
    let (town, facts) = Town::assemble(Movement::Enabled, Layout::Joined, |town| {
        at(town.cafe, 2_600, 2_000)
    });
    let (street, visitor) = (town.street, town.visitor);
    let backend = SqliteBackend::create(&scratch.0, Durability::ProcessCrash).expect("creates");
    let (mut persisted, _) = PersistentWorld::create(
        Box::new(backend),
        town.world,
        Creation {
            instance: 0x5eed_0000_0000_0000_0000_0000_0000_0391,
            pack: "movement-test".to_owned(),
            at: NOW,
            facts,
        },
    )
    .expect("a save is created");
    let intent = mineworld_contracts::ActionIntent::new(
        mineworld_contracts::ActionId::from_raw(1),
        visitor,
        ActionRecord::new::<WalkTo>(encode(&WalkTo::new(Destination::Place(at(
            street, 1_000, 2_000,
        ))))),
        NOW,
    );
    let _ = persisted.dispatch(&intent, NOW).expect("dispatches");
    let mut trail = Vec::new();
    for second in 1..=2 {
        let _ = persisted.advance_to(t(second)).expect("advances");
        trail.push(presence(persisted.world(), visitor));
    }
    (trail, persisted, visitor)
}

fn presence(world: &World, who: EntityId) -> Location {
    world
        .components()
        .get::<mineworld_presence::Presence>(who)
        .map(mineworld_presence::Presence::location)
        .expect("placed")
}

fn open(scratch: &Scratch) -> Box<dyn PersistenceBackend> {
    Box::new(SqliteBackend::open(&scratch.0, Durability::ProcessCrash).expect("opens"))
}

/// (v) and (vi): a save resumed mid-walk continues the same strides as the uninterrupted world, and
/// the whole history replays byte for byte from genesis.
#[test]
fn a_save_resumed_mid_walk_continues_the_same_strides_and_replays_byte_for_byte() {
    // Uninterrupted: two seconds, then four more.
    let whole = Scratch(mineworld_test_support::scratch!(empty "whole"));
    let (mut expected, mut uninterrupted, visitor) = walk_saved(&whole);
    for second in 3..=6 {
        let _ = uninterrupted.advance_to(t(second)).expect("advances");
        expected.push(presence(uninterrupted.world(), visitor));
    }

    // Interrupted after two seconds: dropped, resumed by a freshly composed world, then four more.
    let cut = Scratch(mineworld_test_support::scratch!(empty "cut"));
    let (mut trail, persisted, _) = walk_saved(&cut);
    drop(persisted);
    let (mut resumed, _) = PersistentWorld::resume(open(&cut), compose(Movement::Enabled).0)
        .expect("resumes mid-walk");
    for second in 3..=6 {
        let _ = resumed.advance_to(t(second)).expect("advances");
        trail.push(presence(resumed.world(), visitor));
    }
    println!("trail: {trail:?}");
    assert_eq!(trail, expected, "the same strides");
    // To the café door (4 600, 2 000): 2 000 mm, 1 340 then 660; the crossing; then 1 000 east.
    assert_eq!(trail.len(), 6);

    let verified =
        verify(open(&cut).as_ref(), compose(Movement::Enabled).0).expect("replays from genesis");
    println!("verified: {verified:?}");
}

/// Negative: a configured speed outside 300 … 2 000 mm/s, or not an integer, is refused when the
/// configuration is read, naming the bound; a pre-RP save is refused by name (`tools/cli` resume tests).
#[test]
fn a_speed_outside_the_range_is_refused_when_read() {
    for bad in ["0", "-5", "2001", "2500", "1.5", "\"fast\""] {
        let yaml = format!("walking_speed_mm_s: {bad}\n");
        let refused = serde_saphyr::from_str::<MovementConfiguration>(&yaml).expect_err("refused");
        println!("{bad}: {refused}");
        let text = refused.to_string();
        assert!(
            text.contains("walking_speed_mm_s") || text.contains("300 … 2000"),
            "names the key or the bound: {text}"
        );
    }
    let good = serde_saphyr::from_str::<MovementConfiguration>("walking_speed_mm_s: 1340\n");
    assert!(good.is_ok(), "{good:?}");
    for bad in ["9", "601", "-1", "2.5"] {
        let refused =
            serde_saphyr::from_str::<MovementConfiguration>(&format!("waits_max: {bad}\n"))
                .expect_err("refused")
                .to_string();
        println!("{bad}: {refused}");
        assert!(
            refused.contains("waits_max") || refused.contains("10 … 600"),
            "names the key or the bound: {refused}"
        );
    }
    // Either key may stand alone.
    for alone in ["waits_max: 10\n", "waits_max: 600\n", "{}\n"] {
        let good = serde_saphyr::from_str::<MovementConfiguration>(alone);
        assert!(good.is_ok(), "{alone}: {good:?}");
    }
    let unknown = serde_saphyr::from_str::<MovementConfiguration>("walking_speed: 1340\n");
    assert!(unknown.is_err(), "an unknown key is refused");
}
