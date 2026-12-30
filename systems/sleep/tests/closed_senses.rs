//! What a sleeper learns (`DECISIONS.md` `ARC-408`; `pr-asleep-perception.md` D1, D2, D4, D5; T1, T3, T5, T6), on worlds
//! no pack ships. Which facts somebody perceived is presence's own audience rule over the whole log.

mod support;

use mineworld_contracts::{EntityId, EntityType, EventEnvelope, PersonId};
use mineworld_kernel::World;
use mineworld_movement::{Destination, WalkTo};
use mineworld_presence::audience::{Whereabouts, admits};
use mineworld_sleep::AlarmSet;
use support::{Kind, Town, accepted, facts_of, record};

/// `flat-and-park` where only travellers go on perceiving while asleep, and talk does not wake.
const TRAVELLERS_PERCEIVE: &str = r#"{
  "parameters": [
    { "woken_by_talk": false },
    { "actor": "traveller", "perceives_while_asleep": true }
  ]
}"#;
const CLASSES: &str = r#"[ { "class": "traveller", "of": "person", "tag": "traveller" } ]"#;
/// The same world, and everybody perceives while asleep: the world before the rule.
const ALL_PERCEIVE: &str = r#"{ "parameters": [ { "perceives_while_asleep": true } ] }"#;

/// The ids of the facts `who` learned, over the whole log.
fn learned(town: &Town, who: &str) -> Vec<u64> {
    let person = town.person(who);
    mineworld_presence::audience::perceived_by(town.log.iter(), person, None)
        .map(|fact| fact.id().raw())
        .collect()
}

fn has(ids: &[u64], facts: &[EventEnvelope], kind: &str) -> bool {
    facts
        .iter()
        .filter(|fact| fact.event_type().as_str() == kind)
        .any(|fact| ids.contains(&fact.id().raw()))
}

fn closed(facts: &[EventEnvelope]) -> Vec<bool> {
    facts_of::<AlarmSet>(facts)
        .iter()
        .map(|(_, set)| set.senses_closed())
        .collect()
}

/// Somebody walks into the room where one person sleeps and another is awake.
#[test]
fn a_sleeper_does_not_learn_who_came_in_and_the_one_awake_beside_them_does() {
    let mut town = Town::new(Kind::FlatAndPark);
    let (result, slept) = town.sleep("ana", 60);
    assert!(accepted(&result));
    assert_eq!(closed(&slept), [true]);
    let (_, came) = town.walk("cy", "flat");
    let (ana, ben) = (learned(&town, "ana"), learned(&town, "ben"));
    assert!(has(&ben, &came, "arrived"), "ben sees cy come in");
    assert!(!has(&ana, &came, "arrived"), "ana sleeps through it");
    for own in ["fell-asleep", "alarm-set"] {
        assert!(has(&ana, &slept, own), "her own {own} is hers");
    }

    // Another sleeper beside her falls asleep and wakes: nothing to her.
    let (_, other) = town.sleep("ben", 30);
    let rang = town.pass(30 * 60);
    let ana = learned(&town, "ana");
    assert!(!has(&ana, &other, "fell-asleep") && !has(&ana, &rang, "woke"));

    // Her alarm: she learns that she woke, and what happens in the room from then on.
    let woke = town.pass(3_600);
    let (_, left) = town.walk("cy", "street");
    let (_, back) = town.walk("cy", "flat");
    let ana = learned(&town, "ana");
    assert!(has(&ana, &woke, "woke"));
    assert!(has(&ana, &back, "arrived"), "{:?}", support::kinds(&left));
}

/// A line to a sleeper reaches them, whether or not it wakes them; what others say to each other does not.
#[test]
fn a_line_to_the_sleeper_is_learned_and_what_others_say_is_not() {
    for (kind, wakes) in [(Kind::FlatAndPark, true), (Kind::Hostel, false)] {
        let mut town = Town::new(kind);
        assert!(accepted(&town.sleep("ana", 60).0));
        town.walk("cy", if wakes { "flat" } else { "dorm" });
        let ben = PersonId::new(town.person("ben"), EntityType::Person).expect("a person");
        let to_ben = WalkTo::new(Destination::Person(ben));
        let (result, _) = town.submit(town.person("cy"), None, record(&to_ben));
        assert!(accepted(&result), "{result:?}");
        town.pass(20);
        let (result, between) = town.talk("cy", "ben");
        assert!(accepted(&result), "{result:?}");
        assert!(!has(&learned(&town, "ana"), &between, "spoke"));
        let (result, to_her) = town.talk("ben", "ana");
        assert!(accepted(&result), "{result:?}");
        assert!(has(&learned(&town, "ana"), &to_her, "spoke"), "{kind:?}");
        assert_eq!(town.asleep("ana").is_none(), wakes, "{kind:?}");
        // Her own line has to end before cy speaks again.
        town.pass(20);
        let (result, after) = town.talk("cy", "ben");
        assert!(accepted(&result), "{result:?}");
        assert_eq!(
            has(&learned(&town, "ana"), &after, "spoke"),
            wakes,
            "{kind:?}: awake she overhears, asleep she does not"
        );
    }
}

/// The parameter decides per person, when they fall asleep; written nowhere, a sleep's fact has the bytes it had.
#[test]
fn the_world_decides_who_perceives_while_asleep() {
    let mut town = Town::configured(TRAVELLERS_PERCEIVE, CLASSES);
    let (result, ana) = town.sleep("ana", 60);
    assert!(accepted(&result));
    assert_eq!(closed(&ana), [true], "ana is no traveller");

    let mut before = Town::configured(ALL_PERCEIVE, CLASSES);
    let (_, slept) = before.sleep("ana", 60);
    assert_eq!(closed(&slept), [false]);
    let alarm = slept
        .iter()
        .find(|fact| fact.event_type().as_str() == "alarm-set")
        .expect("stated");
    let payload: serde_json::Value = serde_json::from_slice(
        alarm
            .payload()
            .payload_for::<AlarmSet>()
            .expect("its own type"),
    )
    .expect("decodes");
    let mut keys: Vec<&String> = payload.as_object().expect("an object").keys().collect();
    keys.sort();
    assert_eq!(keys, ["alarm", "person"], "the bytes of before the rule");
    let (_, came) = before.walk("cy", "flat");
    assert!(
        has(&learned(&before, "ana"), &came, "arrived"),
        "where the world lets a sleeper perceive, they do"
    );

    // The hostel's travellers perceive; a guest in the bed beside them does not.
    let mut hostel = Town::travellers_perceive_in_the_hostel();
    let (_, guest) = hostel.sleep("ana", 60);
    let (_, traveller) = hostel.sleep("ben", 60);
    assert_eq!(
        (closed(&guest), closed(&traveller)),
        (vec![true], vec![false])
    );
    let (_, came) = hostel.walk("cy", "dorm");
    assert!(has(&learned(&hostel, "ben"), &came, "arrived"));
    assert!(!has(&learned(&hostel, "ana"), &came, "arrived"));
}

/// The state read off the running world equals the one folded from the facts, after every step, and both readings give
/// every person the same facts. An offline reader and a live server never disagree about who learned what.
#[test]
fn the_seed_from_the_world_equals_the_fold_of_the_facts_at_every_step() {
    for mut town in [
        Town::new(Kind::FlatAndPark),
        Town::new(Kind::Hostel),
        Town::travellers_perceive_in_the_hostel(),
    ] {
        let mut fold = Whereabouts::new();
        let mut read = 0;
        let mut closed_at_some_time = 0;
        let bed = if town.places.contains_key("flat") {
            "flat"
        } else {
            "dorm"
        };
        let steps: [fn(&mut Town, &str); 9] = [
            |town, _| drop(town.sleep("ana", 60)),
            |town, bed| drop(town.walk("cy", bed)),
            |town, _| drop(town.sleep("ben", 45)),
            |town, _| drop(town.talk("cy", "ana")),
            |town, _| drop(town.pass(1_800)),
            |town, _| drop(town.wake("ben")),
            |town, _| drop(town.sleep("cy", 15)),
            |town, bed| drop(town.walk("ben", if bed == "flat" { "street" } else { "hall" })),
            |town, _| drop(town.pass(7_200)),
        ];
        for step in steps {
            step(&mut town, bed);
            for fact in &town.log[read..] {
                fold.apply(fact);
            }
            read = town.log.len();
            assert_eq!(fold, Whereabouts::from_world(&town.world.read()));
            closed_at_some_time += usize::from(sleepers(&town.world, &fold) > 0);
        }
        assert!(
            closed_at_some_time >= 3,
            "somebody slept while it was compared"
        );
        assert_eq!(sleepers(&town.world, &fold), 0, "everybody woke");
    }
}

fn sleepers(world: &World, state: &Whereabouts) -> usize {
    let read = world.read();
    let people: Vec<EntityId> = read
        .components::<mineworld_presence::Presence>()
        .map(|(person, _)| person)
        .collect();
    people
        .into_iter()
        .filter(|person| !state.senses_open(*person))
        .count()
}

/// A fact is judged after it is applied: the line that wakes somebody is theirs, and so is everything after `woke`.
#[test]
fn the_edges_are_exact() {
    let mut town = Town::new(Kind::FlatAndPark);
    town.sleep("ana", 60);
    town.talk("ben", "ana");
    let ana = town.person("ana");
    let mut state = Whereabouts::new();
    let mut slept = false;
    for fact in &town.log {
        state.apply(fact);
        match fact.event_type().as_str() {
            "alarm-set" => slept = true,
            "woke" => slept = false,
            _ => {}
        }
        assert_eq!(state.senses_open(ana), !slept, "{fact:?}");
        if ["fell-asleep", "alarm-set", "spoke", "woke"].contains(&fact.event_type().as_str()) {
            assert!(admits(&state, fact, ana), "{fact:?}");
        }
    }
}
