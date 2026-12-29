//! How this pack words a thing that was moved and a person who was shoved or stepped aside, for one observer
//! (`docs/DECISIONS.md` `ARC-396`). Who did it and to what: never why it lay there or why they did it.
//!
//! ```text
//! object-moved     I pushed a box aside as I moved.  /  {0} pushed a box aside as they moved.
//!                  I kicked a ball.  /  {0} kicked a ball.     I threw a ball.  /  {0} threw a ball.
//! person-shoved    I shoved {0}.  /  {0} shoved me.  /  {0} shoved {1}.
//! gave-way         I stepped aside for {0}.  /  {0} stepped aside for me.  /  {0} stepped aside for {1}.
//! ```
//!
//! "As I moved", not "as I walked": a push is stated for every arrival, and a person who is shoved or steps aside
//! pushes what stands there too (step-11 SD-O8). A loose thing is no kind and has no name, so it is called what its file
//! calls its shape, a box or a ball ([`BodyShape`]).

use mineworld_contracts::{
    EntityId, EntityKey, EntityRole, EntityType, Event, EventEnvelope, ItemId, LocalPosition,
    Millimetres, PersonId, PlaceId, Visibility, Wording, WordingRef, WorldTime,
};
use mineworld_kernel::{Emission, World, WorldRead};
use mineworld_sdk::wording::{WordingSample, sample_fact, words};

use crate::codec::event_payload;
use crate::component::BodyShape;
use crate::event::{
    GaveWay, How, Movement, ObjectMoved, PersonShoved, gave_way, object_moved, person_shoved,
};

/// This pack's wording of `fact` for `observer`, or `None` for a kind it does not word yet (FR-3).
pub(crate) fn fact(
    fact: &EventEnvelope,
    observer: EntityId,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    let kind = fact.event_type();
    if *kind == ObjectMoved::EVENT_TYPE {
        moved(&event_payload(fact.payload()).ok()?, observer, world)
    } else if *kind == PersonShoved::EVENT_TYPE {
        let shoved: PersonShoved = event_payload(fact.payload()).ok()?;
        between(shoved.by(), "shoved", shoved.person(), observer)
    } else if *kind == GaveWay::EVENT_TYPE {
        let gave: GaveWay = event_payload(fact.payload()).ok()?;
        between(gave.person(), "stepped aside for", gave.walker(), observer)
    } else {
        None
    }
}

fn person(id: PersonId) -> WordingRef {
    WordingRef::Entity {
        id: id.entity_id(),
        role: EntityRole::Person,
    }
}

/// `who` `did` something with `whom`, as either of them or anybody else reads it.
fn between(who: PersonId, did: &str, whom: PersonId, observer: EntityId) -> Option<Wording> {
    if who.entity_id() == observer {
        words(format!("I {did} {{0}}."), vec![person(whom)])
    } else if whom.entity_id() == observer {
        words(format!("{{0}} {did} me."), vec![person(who)])
    } else {
        words(
            format!("{{0}} {did} {{1}}."),
            vec![person(who), person(whom)],
        )
    }
}

fn moved(moved: &ObjectMoved, observer: EntityId, world: &WorldRead<'_>) -> Option<Wording> {
    let (who, they, refs) = if moved.by().entity_id() == observer {
        ("I", "I", Vec::new())
    } else {
        ("{0}", "they", vec![person(moved.by())])
    };
    let thing = called(moved.object(), world);
    let text = match moved.how() {
        How::Pushed => format!("{who} pushed {thing} aside as {they} moved."),
        How::Kicked => format!("{who} kicked {thing}."),
        How::Thrown => format!("{who} threw {thing}."),
    };
    words(text, refs)
}

/// What a loose thing is called: its file's word for its shape.
fn called(object: ItemId, world: &WorldRead<'_>) -> &'static str {
    match world.component::<BodyShape>(object.entity_id()) {
        Some(BodyShape::Box(_)) => "a box",
        Some(BodyShape::Ball(_)) => "a ball",
        None => "something",
    }
}

/// Ada pushes, kicks and throws a thing, shoves Ben and steps aside for him, for the installed set's wording gate
/// (I-FR-6). Its world has no state, so the thing has no shape there; `tests/wording.rs` reads real facts.
pub(crate) fn samples() -> Vec<WordingSample> {
    let zero = Millimetres::new(0);
    let floor = LocalPosition::new(zero, zero, zero);
    let moved = |how: How| {
        sample::<ObjectMoved>(move |scene| {
            object_moved(Movement {
                object: scene.thing,
                place: scene.place,
                from: floor,
                to: floor,
                how,
                by: scene.ada,
                path: Vec::new(),
            })
        })
    };
    vec![
        moved(How::Pushed),
        moved(How::Kicked),
        moved(How::Thrown),
        sample::<PersonShoved>(|scene| person_shoved(scene.ada, scene.ben, scene.place)),
        sample::<GaveWay>(|scene| gave_way(scene.ada, scene.ben, scene.place)),
    ]
}

/// Whom and what the samples are about.
struct Scene {
    ada: PersonId,
    ben: PersonId,
    place: PlaceId,
    thing: ItemId,
}

/// The fact this pack states about the scene, as both people of it read it.
fn sample<E: Event>(state: impl FnOnce(&Scene) -> Emission) -> WordingSample {
    let mut world = World::new();
    let mut entity = |key: &str, kind| {
        world
            .create_entity(EntityKey::new(key).expect("a key"), kind)
            .expect("an entity")
    };
    let mut person =
        |key| PersonId::new(entity(key, EntityType::Person), EntityType::Person).expect("a person");
    let (ada, ben) = (person("ada"), person("ben"));
    let scene = Scene {
        ada,
        ben,
        place: PlaceId::new(entity("cafe", EntityType::Place), EntityType::Place).expect("a place"),
        thing: ItemId::new(entity("box", EntityType::Item), EntityType::Item).expect("an item"),
    };
    let stated = state(&scene);
    let payload = stated
        .record()
        .payload_for::<E>()
        .expect("the kind asked for");
    let (ada, ben) = (ada.entity_id(), ben.entity_id());
    let fact = sample_fact::<E>(
        payload.to_vec(),
        WorldTime::from_seconds(11 * 3_600),
        Visibility::Place(scene.place),
        vec![ada],
        vec![ada, ben],
    );
    WordingSample {
        world,
        fact,
        actor: ada,
        other: ben,
        perspectives_differ: true,
    }
}
