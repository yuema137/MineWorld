//! Presence's admission question (`DECISIONS.md` `ARC-394`, amending `ARC-39`): one function,
//! [`admission`], asked by a deciding system's `validate` and by every arrival build, which asks each
//! registered resolver's `admits` only for an arrival that **enters** a place.
//!
//! This process registers two synthetic resolvers, keyed on a place's tags so that each is inert in a
//! place without its tag:
//!
//! ```text
//! a-gate   a place tagged `gate-a` admits nobody else once one person is in it, and one tagged
//!          `a-closed` admits nobody: `a-full`
//! b-gate   a place tagged `gate-b` admits nobody at all, with a kernel code (`PermissionDenied`)
//! ```
//!
//! The catalog is one per process (`resolver_catalog.rs`), so every test here registers the same list.

use mineworld_contracts::{
    EntityKey, EntityType, LocalPosition, Location, Millimetres, PersonId, PlaceId, Rejection,
    RejectionCode, SystemId, Tag, Tags, WorldTime,
};
use mineworld_kernel::{World, WorldRead};
use mineworld_presence::{
    ArrivalResolver, Arriving, Presence, PresenceSystem, Resolution, admission, admit, arrival,
    arrivals, register_resolvers,
};

const A_FULL: RejectionCode = RejectionCode::from_static("a-full");

fn tagged(world: &WorldRead<'_>, place: PlaceId, tag: &str) -> bool {
    world
        .entity(place.entity_id())
        .is_some_and(|entity| entity.tags().iter().any(|t| t.as_str() == tag))
}

fn present(world: &WorldRead<'_>, place: PlaceId) -> usize {
    world
        .components::<Presence>()
        .filter(|(_, presence)| presence.location().place() == place)
        .count()
}

struct AGate;

impl ArrivalResolver for AGate {
    fn resolver_of(&self) -> SystemId {
        SystemId::from_static("a-gate")
    }

    fn resolve(&self, _: &WorldRead<'_>, _: &Arriving, so_far: Resolution) -> Resolution {
        so_far
    }

    fn admits(&self, world: &WorldRead<'_>, arriving: &Arriving) -> Result<(), Rejection> {
        let place = arriving.to().place();
        if tagged(world, place, "a-closed")
            || (tagged(world, place, "gate-a") && present(world, place) >= 1)
        {
            return Err(Rejection::System {
                code: A_FULL,
                detail: Some("one at a time".to_owned()),
            });
        }
        Ok(())
    }
}

struct BGate;

impl ArrivalResolver for BGate {
    fn resolver_of(&self) -> SystemId {
        SystemId::from_static("b-gate")
    }

    fn resolve(&self, _: &WorldRead<'_>, _: &Arriving, so_far: Resolution) -> Resolution {
        so_far
    }

    fn admits(&self, world: &WorldRead<'_>, arriving: &Arriving) -> Result<(), Rejection> {
        if tagged(world, arriving.to().place(), "gate-b") {
            return Err(Rejection::PermissionDenied);
        }
        Ok(())
    }
}

/// A resolver that never overrides `admits`: the trait's default.
struct Silent;

impl ArrivalResolver for Silent {
    fn resolver_of(&self) -> SystemId {
        SystemId::from_static("c-silent")
    }

    fn resolve(&self, _: &WorldRead<'_>, _: &Arriving, so_far: Resolution) -> Resolution {
        so_far
    }
}

fn register() {
    register_resolvers(vec![
        Box::new(Silent) as Box<dyn ArrivalResolver>,
        Box::new(BGate),
        Box::new(AGate),
    ]);
}

struct Town {
    world: World,
    street: PlaceId,
    a: PlaceId,
    ab: PlaceId,
    b: PlaceId,
    alice: PersonId,
    bob: PersonId,
}

fn at(place: PlaceId, x: i32) -> Location {
    Location::in_place(place).with_local(LocalPosition::on_ground(
        Millimetres::new(x),
        Millimetres::new(1_000),
    ))
}

/// A street, `a` (gate-a), `ab` (a-closed and gate-b), `b` (gate-b); alice in the street, bob in `a`.
/// `ab` is closed to everybody by both gates.
fn town() -> Town {
    register();
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence installs");
    let mut place = |key: &str, tags: &[&str]| {
        let id = world
            .create_authored_entity(
                EntityKey::new(key).expect("a key"),
                EntityType::Place,
                Tags::new(tags.iter().map(|tag| Tag::new(*tag).expect("a tag"))),
                None,
            )
            .expect("a place");
        PlaceId::new(id, EntityType::Place).expect("a place")
    };
    let street = place("street", &[]);
    let a = place("a", &["gate-a"]);
    let ab = place("ab", &["a-closed", "gate-b"]);
    let b = place("b", &["gate-b"]);
    let mut person = |key: &str| {
        let id = world
            .create_entity(EntityKey::new(key).expect("a key"), EntityType::Person)
            .expect("a person");
        PersonId::new(id, EntityType::Person).expect("a person")
    };
    let alice = person("alice");
    let bob = person("bob");
    // Genesis builds every placement before it applies any, so nobody is "present" while they are
    // built: a first placement into a gated place is admitted here, as it is in a World Pack.
    let facts = vec![
        arrival(&world.read(), alice, at(street, 1_000)).expect("alice placed"),
        arrival(&world.read(), bob, at(a, 1_000)).expect("bob placed"),
    ];
    world
        .genesis(WorldTime::EPOCH, facts)
        .expect("genesis is accepted");
    Town {
        world,
        street,
        a,
        ab,
        b,
        alice,
        bob,
    }
}

#[test]
fn an_entry_is_asked_and_refused_with_the_resolvers_own_code() {
    let town = town();
    let read = town.world.read();
    let refused = admission(&read, town.alice, at(town.a, 2_000));
    assert!(
        matches!(&refused, Err(Rejection::System { code, .. }) if *code == A_FULL),
        "{refused:?}"
    );
    assert_eq!(
        arrivals(&read, town.alice, at(town.a, 2_000)).map(|_| ()),
        refused,
        "the arrival build asks the same question and gets the same answer"
    );
    assert_eq!(
        arrival(&read, town.alice, at(town.a, 2_000)).map(|_| ()),
        refused,
        "and so does a placement"
    );
    assert_eq!(
        admit(&read, town.alice, at(town.a, 2_000)),
        Ok(()),
        "presence's own admit is unchanged: it answers only whether the place can be named"
    );
}

#[test]
fn the_first_refusal_in_system_id_order_is_the_answer() {
    let town = town();
    let read = town.world.read();
    assert!(
        matches!(
            admission(&read, town.alice, at(town.ab, 2_000)),
            Err(Rejection::System { code, .. }) if code == A_FULL
        ),
        "a-gate is asked before b-gate"
    );
    assert_eq!(
        admission(&read, town.alice, at(town.b, 2_000)),
        Err(Rejection::PermissionDenied),
        "a refusal that is not a System code is passed through, not re-coded"
    );
}

#[test]
fn an_arrival_within_one_place_is_never_asked() {
    let town = town();
    let read = town.world.read();
    // a-gate refuses anybody arriving into `a` while one person is in it, and bob is: asked, it would
    // refuse bob himself.
    assert_eq!(admission(&read, town.bob, at(town.a, 2_000)), Ok(()));
    assert!(arrivals(&read, town.bob, at(town.a, 2_000)).is_ok());
}

#[test]
fn where_no_resolver_has_state_admission_is_admit() {
    let town = town();
    let read = town.world.read();
    for (person, to) in [
        (town.bob, at(town.street, 2_000)),
        (town.alice, at(town.street, 3_000)),
    ] {
        assert_eq!(admission(&read, person, to), Ok(()));
        assert_eq!(admission(&read, person, to), admit(&read, person, to));
        assert_eq!(
            arrivals(&read, person, to).expect("admitted"),
            vec![arrival(&read, person, to).expect("admitted")],
            "an admitted arrival is built exactly as before"
        );
    }
}
