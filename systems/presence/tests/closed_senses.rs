//! The rule of closed senses with packs this repository does not ship (`DECISIONS.md` `ARC-408`): a chapel that takes
//! vows of silence and a mine whose dust blinds. Neither is sleep, and presence knows neither.
//!
//! The catalog is written once per process, so this file holds exactly one `#[test]`, which walks the rules in
//! sequence, as `resolver_catalog.rs` does.

use std::panic::{AssertUnwindSafe, catch_unwind};

use mineworld_contracts::{
    Causation, EntityId, EntityKey, EntityType, Event, EventEnvelope, EventId, EventRecord,
    EventSchemaVersion, EventTypeId, Location, PersonId, PlaceId, Provenance, RejectionCode,
    SystemId, Visibility, WorldTime,
};
use mineworld_kernel::{World, WorldRead};
use mineworld_presence::audience::{Whereabouts, admits};
use mineworld_presence::{
    Closed, ClosedChange, ClosesPeople, PresenceSystem, arrival, register_closers,
    registered_closers, require_closers, senses_open,
};

/// A test pack's fact: something closed or opened for the raw id in its payload.
#[derive(serde::Serialize, serde::Deserialize)]
struct Turned;

impl Event for Turned {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("turned");
    const OWNER: SystemId = SystemId::from_static("chapel");
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

/// A pack that closes `what`, and has closed it from the start for the persons whose key begins with `marked`.
struct Closer {
    id: &'static str,
    what: Closed,
    marked: &'static str,
}

const WHY: RejectionCode = RejectionCode::from_static("away-from-the-world");

impl ClosesPeople for Closer {
    fn closed_by(&self) -> SystemId {
        SystemId::from_static(self.id)
    }

    fn closed_in(&self, world: &WorldRead<'_>) -> Vec<(EntityId, Closed, RejectionCode)> {
        world
            .entities()
            .filter(|entity| entity.key().as_str().starts_with(self.marked))
            .map(|entity| (entity.id(), self.what, WHY))
            .collect()
    }

    fn change(&self, fact: &EventEnvelope) -> Vec<ClosedChange> {
        let Ok(payload) = fact.payload().payload_for::<Turned>() else {
            return Vec::new();
        };
        let (pack, person, shut): (String, u64, bool) =
            serde_json::from_slice(payload).expect("the test's own payload");
        if pack != self.id {
            return Vec::new();
        }
        let person = EntityId::from_raw(person);
        vec![if shut {
            ClosedChange::closes(person, self.what, WHY)
        } else {
            ClosedChange::opens(person, self.what)
        }]
    }

    fn kinds(&self) -> Vec<EventTypeId> {
        vec![Turned::EVENT_TYPE]
    }

    fn words(&self, reason: &RejectionCode) -> Option<&'static str> {
        (*reason == WHY).then_some("I was away from the world")
    }
}

fn closers(ids: &[&'static str]) -> Vec<Box<dyn ClosesPeople>> {
    ids.iter()
        .map(|id| {
            let (what, marked) = match *id {
                "chapel" => (Closed::Senses, "novice"),
                "mine" => (Closed::Senses, "nobody"),
                _ => (Closed::TakingPart, "nobody"),
            };
            Box::new(Closer { id, what, marked }) as Box<dyn ClosesPeople>
        })
        .collect()
}

fn turned(pack: &str, person: EntityId, shut: bool) -> EventEnvelope {
    let payload = serde_json::to_vec(&(pack, person.raw(), shut)).expect("encodes");
    fact(payload, Visibility::SystemInternal)
}

fn fact(payload: Vec<u8>, visibility: Visibility) -> EventEnvelope {
    EventEnvelope::new(
        EventId::from_raw(1),
        WorldTime::from_seconds(0),
        EventRecord::new::<Turned>(payload),
        Causation::WorldGenesis,
        visibility,
        Provenance::new(SystemId::from_static("chapel")),
    )
}

/// The message a call panicked with; fails the test if it did not panic.
fn panic_of(call: impl FnOnce()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(call)).expect_err("this call must panic");
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
        .expect("a panic message")
}

#[test]
fn a_person_whose_senses_a_pack_closed_learns_only_what_names_them() {
    // Never registered: nobody's senses are closed, and a pack that needs the catalog is refused by name.
    assert!(registered_closers().is_empty());
    let message = panic_of(|| require_closers(&SystemId::from_static("chapel")));
    assert!(
        message.contains("'chapel'") && message.contains("register_closers"),
        "{message}"
    );

    // One answer per system; the same list twice does nothing; a different one is refused.
    let message = panic_of(|| register_closers(closers(&["mine", "mine"])));
    assert!(message.contains("two answers for 'mine'"), "{message}");
    register_closers(closers(&["stage", "mine", "chapel"]));
    register_closers(closers(&["chapel", "stage", "mine"]));
    let ids: Vec<SystemId> = registered_closers()
        .iter()
        .map(|closer| closer.closed_by())
        .collect();
    assert_eq!(ids, ["chapel", "mine", "stage"].map(SystemId::from_static));
    let message = panic_of(|| register_closers(closers(&["chapel"])));
    assert!(message.contains("already registered"), "{message}");
    require_closers(&SystemId::from_static("chapel"));

    // A running world: the chapel's novice is closed from the start, read off the world.
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence installs");
    let mut create = |key: &str, kind| {
        world
            .create_entity(EntityKey::new(key).expect("a key"), kind)
            .expect("created")
    };
    let cloister =
        PlaceId::new(create("cloister", EntityType::Place), EntityType::Place).expect("a place");
    let quarry =
        PlaceId::new(create("quarry", EntityType::Place), EntityType::Place).expect("a place");
    let novice = create("novice-odo", EntityType::Person);
    let abbess = create("abbess", EntityType::Person);
    let miner = create("miner", EntityType::Person);
    let arrivals: Vec<_> = [(novice, cloister), (abbess, cloister), (miner, quarry)]
        .into_iter()
        .map(|(person, place)| {
            let person = PersonId::new(person, EntityType::Person).expect("a person");
            arrival(&world.read(), person, Location::in_place(place)).expect("admitted")
        })
        .collect();
    world
        .genesis(WorldTime::from_seconds(0), arrivals)
        .expect("begins");
    let mut state = Whereabouts::from_world(&world.read());
    assert!(!state.senses_open(novice) && !senses_open(&world.read(), novice));
    assert!(state.senses_open(abbess) && senses_open(&world.read(), abbess));

    // The rule, audience by audience.
    let here = fact(Vec::new(), Visibility::Place(cloister));
    let public = fact(Vec::new(), Visibility::Public);
    let named = |visibility: Visibility| {
        (
            fact(Vec::new(), visibility.clone()).with_participants(vec![novice]),
            fact(Vec::new(), visibility).about(vec![novice]),
        )
    };
    assert!(!admits(&state, &here, novice) && admits(&state, &here, abbess));
    assert!(!admits(&state, &public, novice) && admits(&state, &public, miner));
    for visibility in [Visibility::Place(cloister), Visibility::Public] {
        let (taking_part, spoken_of) = named(visibility);
        assert!(admits(&state, &taking_part, novice), "{taking_part:?}");
        assert!(admits(&state, &spoken_of, novice), "{spoken_of:?}");
    }
    let (taking_part, _) = named(Visibility::Participants);
    assert!(admits(&state, &taking_part, novice));
    let addressed = fact(Vec::new(), Visibility::Entities([novice].into()));
    assert!(admits(&state, &addressed, novice));
    assert!(!admits(&state, &addressed, abbess));
    let internal = fact(Vec::new(), Visibility::SystemInternal).with_participants(vec![novice]);
    assert!(!admits(&state, &internal, novice));

    // Two packs close one person: opening by one leaves the other's.
    state.apply(&turned("mine", novice, true));
    state.apply(&turned("chapel", novice, false));
    assert!(!state.senses_open(novice), "the mine's dust is still there");
    state.apply(&turned("mine", novice, false));
    assert!(state.senses_open(novice));
    assert!(admits(&state, &here, novice), "and learns the room again");

    // What closes something else than the senses changes nothing here.
    let before = state.clone();
    state.apply(&turned("stage", abbess, true));
    assert_eq!(state, before);
}
