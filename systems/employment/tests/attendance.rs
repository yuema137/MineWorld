//! Who is at work (`ARC-413`; `pr-asleep-acts.md` AC-AA-1 to 7, 16 and 19), with states this repository does not ship: a
//! reverie takes whoever stands at one end of the room, a fog whoever stands at the other, and the corner has both. No
//! sleep anywhere, so nothing of it can be written into this pack. The fog has no words of its own.
//!
//! Alice alone is employed, 08:00–12:00, and is in the workplace from genesis. Every number is worked out by hand.
//!
//! ```text
//! 08:00        12:00
//! idle ─ 08:40 work ──   late 2 400 s at that second; paid for 3 h 20 min
//! idle ───────────────   absent, no pay, no goods
//! work ─ idle ─ work ─   no complaint, one hour less
//! ```

mod support;

use std::sync::Once;

use mineworld_authoring::{AuthoredSection, Seeding};
use mineworld_contracts::{
    ActionId, ActionIntent, ActionRecord, ActionResult, EntityId, EntityType, Event, EventEnvelope,
    EventTypeId, LocalPosition, Location, Millimetres, PlaceId, RejectionCode, SystemId,
    Visibility,
};
use mineworld_employment::{EmploymentSystem, LateForShift, ShiftEnded, ShiftStarted, WageDue};
use mineworld_inventory::ItemsProduced;
use mineworld_kernel::{Emission, WorldRead};
use mineworld_movement::Move;
use mineworld_presence::{Arrived, Closed, ClosedChange, ClosesPeople, Presence, register_closers};
use mineworld_sdk::SystemPack;
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use serde::Deserialize;
use support::{GENESIS, HOUR, Town, compose, job, key, of, t};

/// Where Alice stands, in millimetres: awake to the room, in the reverie, in the fog, in both.
const CLEAR: (i32, i32) = (1_000, 1_000);
const REVERIE: (i32, i32) = (2_100, 1_000);
const FOG: (i32, i32) = (1_000, 1_900);
const BOTH: (i32, i32) = (2_100, 1_900);

const MINUTE: i64 = 60;

/// A state of whoever stands in `takes`, as `why`.
struct Spell {
    id: &'static str,
    why: &'static str,
    words: Option<&'static str>,
    takes: fn(LocalPosition) -> bool,
}

impl Spell {
    fn on(&self, location: Location) -> bool {
        location.local().is_some_and(self.takes)
    }

    const fn code(&self) -> RejectionCode {
        RejectionCode::from_static(self.why)
    }
}

impl ClosesPeople for Spell {
    fn closed_by(&self) -> SystemId {
        SystemId::from_static(self.id)
    }

    fn closed_in(&self, world: &WorldRead<'_>) -> Vec<(EntityId, Closed, RejectionCode)> {
        world
            .components::<Presence>()
            .filter(|(_, presence)| self.on(presence.location()))
            .map(|(person, _)| (person, Closed::TakingPart, self.code()))
            .collect()
    }

    fn change(&self, fact: &EventEnvelope) -> Vec<ClosedChange> {
        let Ok(payload) = fact.payload().payload_for::<Arrived>() else {
            return Vec::new();
        };
        let arrived: Arrived = serde_json::from_slice(payload).expect("presence's own payload");
        let person = arrived.person().entity_id();
        vec![if self.on(arrived.location()) {
            ClosedChange::closes(person, Closed::TakingPart, self.code())
        } else {
            ClosedChange::opens(person, Closed::TakingPart)
        }]
    }

    fn kinds(&self) -> Vec<EventTypeId> {
        vec![Arrived::EVENT_TYPE]
    }

    fn words(&self, reason: &RejectionCode) -> Option<&'static str> {
        (*reason == self.code()).then_some(self.words).flatten()
    }
}

/// Alice's town, with `wage` an hour and the section `section`.
fn town(wage: u32, section: Option<&str>) -> Town {
    static REGISTERED: Once = Once::new();
    REGISTERED.call_once(|| {
        register_closers(vec![
            Box::new(Spell {
                id: "reverie",
                why: "adrift",
                words: Some("I was miles away"),
                takes: |at| at.x() == Millimetres::new(REVERIE.0),
            }),
            Box::new(Spell {
                id: "weather-of-the-mind",
                why: "fogbound",
                words: None,
                takes: |at| at.y() == Millimetres::new(FOG.1),
            }),
        ]);
    });
    let (mut world, keys, mut facts) = Town::assemble(compose(true), false);
    {
        let read = world.read();
        let seeding = Seeding::new(&read, &keys);
        let authored = job(&format!(
            "{{ employer: cafe-company, workplace: cafe, from: \"08:00\", until: \"12:00\", wage: {wage}, \
             produces: {{ coffee: 4 }} }}"
        ))
        .expect("a job");
        facts.extend(
            EmploymentSystem::seed(&seeding, keys[&key("alice")], &authored).expect("seeded"),
        );
    }
    if let Some(section) = section {
        let section: Section<EmploymentSystem> =
            Section::deserialize(&mut serde_json::Deserializer::from_str(section))
                .expect("decodes");
        let classes = serde_json::from_str("[]").expect("no classes");
        let resolved = interactions::resolve(&section, &classes).expect("resolves");
        facts.push(Emission::new::<SectionConfigured<EmploymentSystem>>(
            <EmploymentSystem as InteractionSection>::encode(&resolved),
            Visibility::SystemInternal,
        ));
    }
    let genesis = world.genesis(GENESIS, facts).expect("begins");
    Town {
        world,
        keys,
        genesis,
    }
}

/// Alice goes to each place in turn, at each instant in seconds; then the day runs to 13:00. Every fact after genesis.
fn day(town: &mut Town, steps: &[(i64, &str, (i32, i32))]) -> Vec<EventEnvelope> {
    let mut facts = Vec::new();
    for (index, (at, place, (x, y))) in steps.iter().enumerate() {
        facts.extend(town.advance(*at));
        let place = PlaceId::new(town.id(place), EntityType::Place).expect("a place");
        let to = Location::in_place(place).with_local(LocalPosition::on_ground(
            Millimetres::new(*x),
            Millimetres::new(*y),
        ));
        let intent = ActionIntent::new(
            ActionId::from_raw(u64::try_from(index).expect("small") + 1),
            town.id("alice"),
            ActionRecord::new::<Move>(serde_json::to_vec(&Move::new(to)).expect("encodes")),
            t(*at),
        );
        let done = town.world.dispatch(&intent, t(*at)).expect("answered");
        assert!(
            matches!(done.result(), ActionResult::Accepted { .. }),
            "{:?}",
            done.result()
        );
        facts.extend(done.events().iter().cloned());
    }
    facts.extend(town.advance(13 * HOUR));
    facts
}

fn only<E: Event + serde::de::DeserializeOwned>(facts: &[EventEnvelope]) -> (E, EventEnvelope) {
    let mut found = of::<E>(facts);
    assert_eq!(found.len(), 1, "one {}", E::EVENT_TYPE);
    found.remove(0)
}

fn codes(ended: &ShiftEnded) -> Vec<&str> {
    ended.why().iter().map(RejectionCode::as_str).collect()
}

/// What Alice reads of `fact`: the text with its `{n}` for what the reader names.
fn read_by_alice(town: &Town, fact: &EventEnvelope) -> String {
    EmploymentSystem::default()
        .word_fact(fact, town.id("alice"), &town.world.read())
        .expect("worded")
        .text()
        .to_owned()
}

#[test]
fn whoever_is_there_and_takes_no_part_is_late_until_they_do_and_unpaid_until_then() {
    // 125 an hour does not divide the time evenly: 3 h 20 min are 416.67, the whole shift is 500.
    let mut town = town(125, None);
    let facts = day(
        &mut town,
        &[
            (7 * HOUR, "cafe", REVERIE),
            (8 * HOUR + 40 * MINUTE, "cafe", CLEAR),
        ],
    );
    let (started, fact) = only::<ShiftStarted>(&facts);
    assert!(!started.present());
    assert_eq!(started.why(), [RejectionCode::from_static("adrift")]);
    assert_eq!(
        read_by_alice(&town, &fact),
        "My shift at {0} began; I was there but did not work: I was miles away."
    );

    let (late, fact) = only::<LateForShift>(&facts);
    assert_eq!((late.late_by(), late.absent()), (2_400, false));
    assert_eq!(
        fact.at(),
        t(8 * HOUR + 40 * MINUTE),
        "stated when work begins"
    );

    let (ended, fact) = only::<ShiftEnded>(&facts);
    assert_eq!((ended.worked(), ended.unpaid()), (12_000, 2_400));
    assert_eq!(codes(&ended), ["adrift"]);
    let paid = only::<WageDue>(&facts).0.amount();
    assert_eq!(
        (paid, ended.unpaid_amount()),
        (416, 84),
        "together the 500 of the whole shift"
    );
    assert_eq!(
        read_by_alice(&town, &fact),
        "My shift at {0} ended; I worked {1} of it. I was there for another {2}, which is not paid, {3} less: I was \
         miles away."
    );
    let made: Vec<u32> = of::<ItemsProduced>(&facts)
        .iter()
        .map(|(made, _)| made.count())
        .collect();
    assert_eq!(made, [3], "3 h 20 min of a shift that makes 4");
}

#[test]
fn taking_no_part_all_shift_is_an_absence_without_pay_or_goods() {
    let mut town = town(120, None);
    let facts = day(&mut town, &[(7 * HOUR, "cafe", FOG)]);
    let (late, fact) = only::<LateForShift>(&facts);
    assert_eq!((late.late_by(), late.absent()), (14_400, true));
    assert_eq!(fact.at(), t(12 * HOUR));
    assert_eq!(
        read_by_alice(&town, &fact),
        "I did not work my shift at {0} on {1}."
    );
    let bob = EmploymentSystem::default()
        .word_fact(&fact, town.id("bob"), &town.world.read())
        .expect("worded");
    assert_eq!(bob.text(), "{0} did not work their shift at {1} on {2}.");

    let (ended, fact) = only::<ShiftEnded>(&facts);
    assert_eq!(
        (ended.worked(), ended.unpaid(), ended.unpaid_amount()),
        (0, 14_400, 480)
    );
    assert_eq!(
        read_by_alice(&town, &fact),
        "My shift at {0} ended; I did not work any of it. I was there for {1}, which is not paid, {2} less, for another \
         reason."
    );
    assert!(of::<WageDue>(&facts).is_empty() && of::<ItemsProduced>(&facts).is_empty());
}

#[test]
fn an_hour_away_from_the_work_is_unpaid_and_no_complaint() {
    let mut town = town(120, None);
    let facts = day(
        &mut town,
        &[(9 * HOUR, "cafe", REVERIE), (10 * HOUR, "cafe", CLEAR)],
    );
    assert!(only::<ShiftStarted>(&facts).0.present());
    assert!(of::<LateForShift>(&facts).is_empty());
    let (ended, _) = only::<ShiftEnded>(&facts);
    assert_eq!(
        (ended.worked(), ended.unpaid(), ended.unpaid_amount()),
        (10_800, 3_600, 120)
    );
    assert_eq!(only::<WageDue>(&facts).0.amount(), 360);
}

/// The reverie 09:00–10:00 and the fog 09:30–10:30 are ninety minutes, not two hours, and both are named. Out of the room
/// from 11:00 to 11:30 is neither worked nor unpaid.
#[test]
fn two_reasons_at_once_count_every_second_once_and_leaving_ends_them() {
    let mut town = town(120, None);
    let facts = day(
        &mut town,
        &[
            (9 * HOUR, "cafe", REVERIE),
            (9 * HOUR + 30 * MINUTE, "cafe", BOTH),
            (10 * HOUR, "cafe", FOG),
            (10 * HOUR + 30 * MINUTE, "cafe", CLEAR),
            (10 * HOUR + 45 * MINUTE, "cafe", REVERIE),
            (11 * HOUR, "street", CLEAR),
            (11 * HOUR + 30 * MINUTE, "cafe", CLEAR),
        ],
    );
    let (ended, fact) = only::<ShiftEnded>(&facts);
    assert_eq!((ended.worked(), ended.unpaid()), (6_300, 6_300));
    assert_eq!(codes(&ended), ["adrift", "fogbound"]);
    assert!(
        read_by_alice(&town, &fact).ends_with(": I was miles away, and for another reason."),
        "{}",
        read_by_alice(&town, &fact)
    );
    assert!(of::<LateForShift>(&facts).is_empty());
}

/// Walking out while in the reverie ends it in the street: not at work for a second, and no lateness on the way out.
#[test]
fn a_state_that_ends_by_leaving_is_no_work_and_no_lateness() {
    let mut town = town(120, None);
    let facts = day(
        &mut town,
        &[(7 * HOUR, "cafe", REVERIE), (9 * HOUR, "street", CLEAR)],
    );
    let (late, fact) = only::<LateForShift>(&facts);
    assert!(late.absent(), "absent all shift, not late at 09:00");
    assert_eq!(fact.at(), t(12 * HOUR));
    let (ended, _) = only::<ShiftEnded>(&facts);
    assert_eq!((ended.worked(), ended.unpaid()), (0, 3_600));
}

/// The state ends in the second the shift starts, after the shift has started: at work from that second, and nothing to say.
#[test]
fn taking_part_from_the_second_the_shift_starts_is_on_time() {
    let mut town = town(120, None);
    let facts = day(
        &mut town,
        &[(7 * HOUR, "cafe", REVERIE), (8 * HOUR, "cafe", CLEAR)],
    );
    assert!(
        !only::<ShiftStarted>(&facts).0.present(),
        "located: the shift started first"
    );
    assert!(of::<LateForShift>(&facts).is_empty());
    let (ended, fact) = only::<ShiftEnded>(&facts);
    assert_eq!((ended.worked(), ended.unpaid()), (14_400, 0));
    assert!(ended.why().is_empty());
    assert_eq!(
        read_by_alice(&town, &fact),
        "My shift at {0} ended; I was there for {1} of it."
    );
}

/// Ten minutes of grace, a value the default is not, hold for taking part as they do for arriving; and a job without a
/// wage words no money.
#[test]
fn the_grace_holds_and_without_a_wage_no_money_is_worded() {
    let mut town = town(0, Some(r#"{ "parameters": [ { "grace_minutes": 10 } ] }"#));
    let facts = day(
        &mut town,
        &[
            (7 * HOUR, "cafe", REVERIE),
            (8 * HOUR + 10 * MINUTE, "cafe", CLEAR),
        ],
    );
    assert!(of::<LateForShift>(&facts).is_empty());
    let (ended, fact) = only::<ShiftEnded>(&facts);
    assert_eq!((ended.unpaid(), ended.unpaid_amount()), (600, 0));
    assert!(
        read_by_alice(&town, &fact).contains("for another {2}, which is not paid: I was"),
        "{}",
        read_by_alice(&town, &fact)
    );
}

/// `attendance: place`: the rule and the bytes of before, but for the schema numbers.
#[test]
fn a_world_may_ask_for_the_place_alone() {
    let mut town = town(
        120,
        Some(r#"{ "parameters": [ { "attendance": "place" } ] }"#),
    );
    let facts = day(
        &mut town,
        &[
            (7 * HOUR, "cafe", REVERIE),
            (9 * HOUR, "cafe", BOTH),
            (10 * HOUR, "cafe", CLEAR),
        ],
    );
    assert!(of::<LateForShift>(&facts).is_empty());
    assert_eq!(only::<WageDue>(&facts).0.amount(), 480);
    for (kind, fields) in [
        ("shift-started", ["employee", "present"]),
        ("shift-ended", ["employee", "worked"]),
    ] {
        let fact = facts
            .iter()
            .find(|fact| fact.event_type().as_str() == kind)
            .expect("stated");
        let payload: serde_json::Value =
            serde_json::from_slice(fact.payload().payload()).expect("this pack's payload is JSON");
        let mut keys: Vec<&String> = payload.as_object().expect("an object").keys().collect();
        keys.sort();
        assert_eq!(keys, fields, "{kind}");
    }
}

/// A fact written before the rule is worded as it was: a reader of an old save meets schema 1.
#[test]
fn a_fact_from_before_the_rule_is_worded_as_it_was() {
    let mut town = town(120, None);
    let facts = day(&mut town, &[]);
    for (kind, text) in [
        ("shift-started", "My shift at {0} began; I was there."),
        (
            "shift-ended",
            "My shift at {0} ended; I was there for {1} of it.",
        ),
    ] {
        let fact = facts
            .iter()
            .find(|fact| fact.event_type().as_str() == kind)
            .expect("stated");
        let mut old = serde_json::to_value(fact).expect("a fact encodes");
        assert_eq!(old["payload"]["schema_version"], 2, "located");
        old["payload"]["schema_version"] = 1.into();
        let old: EventEnvelope = serde_json::from_value(old).expect("decodes");
        assert_eq!(read_by_alice(&town, &old), text);
    }
}
