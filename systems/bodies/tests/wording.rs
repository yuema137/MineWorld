//! What a person reads of a thing moved and of a person shoved or stepping aside, from the facts the real packs state
//! (`ARC-396`): the one who did it, the one it was done to, and somebody who saw it.

mod support;

use mineworld_bodies::{BodiesSystem, GaveWay, Kick, ObjectMoved, PersonShoved, Shove, Throw};
use mineworld_contracts::{ActionRecord, EntityRole, Event, EventEnvelope, WordingRef};
use mineworld_sdk::SystemPack;
use support::{Moved, Plan, Thing, Xy, Yard, ball, cafe, cube, encode};

/// "seer" stands far off, sees all of it and takes no part.
fn yard(people: &[(&'static str, Xy)], objects: Vec<Thing>) -> Yard {
    let people = [people, &[("seer", (7_000, 9_000))]].concat();
    Yard::new(&Plan {
        objects,
        ..Plan::room(cafe(), &people)
    })
}

/// The one fact of kind `E` in what the request recorded.
fn only<E: Event>(moved: &Moved) -> &EventEnvelope {
    assert!(moved.accepted(), "{:?}", moved.result);
    let mut found = moved
        .events
        .iter()
        .filter(|event| *event.event_type() == E::EVENT_TYPE);
    let fact = found.next().expect("stated");
    assert!(found.next().is_none(), "stated once");
    fact
}

/// The sentence `reader` gets, each person in it by key.
fn read(yard: &Yard, fact: &EventEnvelope, reader: &str) -> String {
    let wording = BodiesSystem
        .word_fact(fact, yard.people[reader], &yard.world.read())
        .expect("worded");
    let mut text = wording.text().to_owned();
    for (n, reference) in wording.refs().iter().enumerate() {
        let WordingRef::Entity {
            id,
            role: EntityRole::Person,
        } = reference
        else {
            panic!("only people are referred to, not {reference:?}");
        };
        text = text.replace(&format!("{{{n}}}"), yard.key_of(*id));
    }
    text
}

#[test]
fn whoever_walks_into_a_box_reads_that_they_pushed_it() {
    let mut yard = yard(
        &[("ada", (2_800, 5_000))],
        vec![("box", cube(200), "room", (3_500, 5_000))],
    );
    let to = yard.at("room", (3_290, 5_000));
    let moved = yard.walk("ada", to);
    let fact = only::<ObjectMoved>(&moved);
    assert_eq!(read(&yard, fact, "ada"), "I pushed a box aside as I moved.");
    assert_eq!(
        read(&yard, fact, "seer"),
        "ada pushed a box aside as they moved."
    );
}

/// The walker makes ben step aside, and ben, who did not walk, pushes the ball beside him (`tests/objects.rs`, e).
#[test]
fn whoever_steps_aside_reads_for_whom_and_what_they_pushed() {
    let mut yard = yard(
        &[("ada", (2_000, 5_000)), ("ben", (3_000, 5_250))],
        vec![("ball", ball(110), "room", (3_374, 5_271))],
    );
    let to = yard.at("room", (2_600, 5_000));
    let moved = yard.walk("ada", to);
    let aside = only::<GaveWay>(&moved);
    assert_eq!(read(&yard, aside, "ben"), "I stepped aside for ada.");
    assert_eq!(read(&yard, aside, "ada"), "ben stepped aside for me.");
    assert_eq!(read(&yard, aside, "seer"), "ben stepped aside for ada.");
    let pushed = only::<ObjectMoved>(&moved);
    assert_eq!(
        read(&yard, pushed, "ben"),
        "I pushed a ball aside as I moved."
    );
    assert_eq!(
        read(&yard, pushed, "ada"),
        "ben pushed a ball aside as they moved."
    );
}

#[test]
fn a_kick_a_throw_and_a_shove_say_who_did_it_and_to_what() {
    let room = || {
        yard(
            &[("ada", (3_300, 5_000)), ("ben", (4_000, 5_000))],
            vec![("ball", ball(110), "room", (2_700, 5_000))],
        )
    };
    let mut kicking = room();
    let kick = Kick::new(kicking.items["ball"]);
    let kicked = kicking.submit("ada", ActionRecord::new::<Kick>(encode(&kick)));
    let fact = only::<ObjectMoved>(&kicked);
    assert_eq!(read(&kicking, fact, "ada"), "I kicked a ball.");
    assert_eq!(read(&kicking, fact, "seer"), "ada kicked a ball.");

    let mut throwing = room();
    let throw = Throw::new(throwing.items["ball"], None);
    let thrown = throwing.submit("ada", ActionRecord::new::<Throw>(encode(&throw)));
    let fact = only::<ObjectMoved>(&thrown);
    assert_eq!(read(&throwing, fact, "ada"), "I threw a ball.");
    assert_eq!(read(&throwing, fact, "seer"), "ada threw a ball.");

    let mut shoving = room();
    let shove = ActionRecord::new::<Shove>(encode(&Shove {}));
    let ben = shoving.people["ben"];
    let shoved = shoving.submit_at("ada", shove, ben);
    let fact = only::<PersonShoved>(&shoved);
    assert_eq!(read(&shoving, fact, "ada"), "I shoved ben.");
    assert_eq!(read(&shoving, fact, "ben"), "ada shoved me.");
    assert_eq!(read(&shoving, fact, "seer"), "ada shoved ben.");
}
