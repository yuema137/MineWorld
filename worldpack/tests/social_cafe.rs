//! Loading the real World Pack, and asserting the world it produced.
//!
//! Not a parser test. `worlds/social-cafe` is the pack the vertical slice ships, this file loads *that
//! directory* off the disk, and every assertion is about the world that came out: who exists, what
//! identity each authored key got, where the people are, what the log says about how they got there,
//! and what the world answers when somebody speaks. A test that read a YAML string and compared it to
//! a struct would pass while the world was wrong.
//!
//! ```text
//! A1  the pack loads, and the world is the one the YAML describes
//! A2  entity keys resolve to ids deterministically, twice identically
//! ```
//!
//! A3 — refusals — is `refusals.rs`. A4 — the command — is `tools/cli/tests/`.

use std::collections::BTreeMap;
use std::path::Path;

use mineworld_appearance::{Appeared, Look};
use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, Causation, EntityId, EntityKey,
    EntityType, Event, EventTypeId, LifecycleState, Location, PersonId, Rejection, Tag, WorldTime,
};
use mineworld_conversation::{ConversationHistory, ConversationSystem, Speaking, Talk, Utterance};
use mineworld_kernel::SystemIdentity;
use mineworld_naming::{DisplayName, Named};
use mineworld_presence::{PerceptionProvider, Presence, PresenceSystem, observe, present_in};
use mineworld_worldpack::{Capability, LoadedWorld, WorldPack};

/// The pack every test in this file loads: the real one, from the repository.
const PACK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../worlds/social-cafe");

fn key(value: &str) -> EntityKey {
    EntityKey::new(value).expect("a legal authoring key")
}

fn tag(value: &str) -> Tag {
    Tag::new(value).expect("a legal tag")
}

fn pack() -> WorldPack {
    WorldPack::read(PACK).expect("the repository's own World Pack reads")
}

fn loaded() -> LoadedWorld {
    pack()
        .load(WorldTime::EPOCH)
        .expect("the repository's own World Pack loads")
}

/// Where the loaded world says somebody is.
fn where_is(world: &LoadedWorld, who: &str) -> Option<Location> {
    let id = world.id(&key(who))?;
    world
        .world()
        .read()
        .component::<Presence>(id)
        .map(Presence::location)
}

#[test]
fn the_pack_says_what_world_it_is() {
    let pack = pack();

    assert_eq!(pack.id(), "social-cafe", "a pack's id is its directory");
    assert_eq!(pack.name(), "Social Café");
    assert_eq!(
        pack.systems(),
        [
            Capability::Presence,
            Capability::Movement,
            Capability::Conversation,
            Capability::GroupActivity,
            Capability::Relationships,
            Capability::Naming,
            Capability::Schedule,
            Capability::Bodies,
            Capability::Persona,
            Capability::Appearance,
            Capability::Calendar,
            Capability::Posture,
            Capability::Home,
        ],
        "in the order the pack states, which is installation order",
    );
    assert_eq!(
        pack.places().keys().cloned().collect::<Vec<_>>(),
        [
            "apartments",
            "cafe",
            "park",
            "station",
            "station-platform",
            "station-tickets",
            "store",
            "street",
            "workplace",
        ]
        .map(key),
    );
    assert_eq!(
        pack.people().keys().cloned().collect::<Vec<_>>(),
        [
            "alice", "bob", "carol", "dev", "erin", "felix", "grace", "hana", "ivan", "otto",
            "visitor", "wanderer",
        ]
        .map(key),
    );
    assert_eq!(
        pack.seats().iter().cloned().collect::<Vec<_>>(),
        [
            "alice", "bob", "carol", "dev", "erin", "felix", "grace", "hana", "ivan", "visitor",
            "wanderer",
        ]
        .map(key),
        "every Person but one is a seat: the Persons a client occupies, the one an agent drives and \
         the town a headless run drives — nothing about the world distinguishes them (INV-1)",
    );
}

#[test]
fn the_world_is_the_one_the_yaml_describes() {
    let world = loaded();
    let read = world.world().read();

    let pack = pack();
    assert_eq!(
        world.world().entities().len(),
        pack.places().len() + pack.people().len() + 4,
        "every place and person the pack declares, and the four loose objects",
    );
    let systems = world.world().systems();
    for system in [PresenceSystem::ID, ConversationSystem::ID] {
        assert!(
            systems.is_installed(&system) && systems.is_enabled(&system),
            "{system} is installed and enabled",
        );
    }

    let cafe = read
        .entity(world.id(&key("cafe")).expect("the café resolves"))
        .expect("the café exists");
    assert_eq!(cafe.entity_type(), EntityType::Place);
    assert!(
        cafe.tags().contains(&tag("cafe")) && cafe.tags().contains(&tag("public")),
        "the place carries the tags the pack authored: {:?}",
        cafe.tags(),
    );

    let alice = read
        .entity(world.id(&key("alice")).expect("alice resolves"))
        .expect("alice exists");
    assert_eq!(alice.entity_type(), EntityType::Person);
    assert_eq!(alice.lifecycle(), LifecycleState::Active);
    assert!(alice.tags().contains(&tag("barista")));

    // Provenance, so that a world that came out wrong can be traced back to the files that wrote it.
    let provenance = alice
        .metadata()
        .expect("an authored entity records where it came from");
    assert_eq!(provenance.source_pack, "social-cafe");
    assert_eq!(provenance.source_path, "people/alice.yaml");
    assert_eq!(
        provenance.authoring_note.as_deref(),
        Some("Runs the counter. Speaks to whoever comes in."),
    );
}

#[test]
fn entity_keys_resolve_to_ids_deterministically() {
    let first = loaded();
    let second = loaded();

    // Pinned as literals, not merely compared between the two loads: a test that only compared two
    // runs would pass if both were wrong in the same way, and the ids are what every event in this
    // world's log refers to.
    let expected: BTreeMap<EntityKey, EntityId> = [
        (key("apartments"), EntityId::from_raw(1)),
        (key("cafe"), EntityId::from_raw(2)),
        (key("park"), EntityId::from_raw(3)),
        (key("station"), EntityId::from_raw(4)),
        (key("station-platform"), EntityId::from_raw(5)),
        (key("station-tickets"), EntityId::from_raw(6)),
        (key("store"), EntityId::from_raw(7)),
        (key("street"), EntityId::from_raw(8)),
        (key("workplace"), EntityId::from_raw(9)),
        (key("alice"), EntityId::from_raw(10)),
        (key("bob"), EntityId::from_raw(11)),
        (key("carol"), EntityId::from_raw(12)),
        (key("dev"), EntityId::from_raw(13)),
        (key("erin"), EntityId::from_raw(14)),
        (key("felix"), EntityId::from_raw(15)),
        (key("grace"), EntityId::from_raw(16)),
        (key("hana"), EntityId::from_raw(17)),
        (key("ivan"), EntityId::from_raw(18)),
        (key("otto"), EntityId::from_raw(19)),
        (key("visitor"), EntityId::from_raw(20)),
        (key("wanderer"), EntityId::from_raw(21)),
        // The loose objects (step-11 §19.6): items come after people, in key order.
        (key("cafe-ball"), EntityId::from_raw(22)),
        (key("cafe-box"), EntityId::from_raw(23)),
        (key("street-ball"), EntityId::from_raw(24)),
        (key("street-box"), EntityId::from_raw(25)),
    ]
    .into_iter()
    .collect();

    assert_eq!(
        *first.ids(),
        expected,
        "places in key order, then people, then items, each in key order — the order load.rs states",
    );
    assert_eq!(
        first.ids(),
        second.ids(),
        "the same pack loaded twice resolves the same keys to the same ids (AC-12)",
    );
}

#[test]
fn the_same_pack_loaded_twice_produces_the_same_history() {
    let history = |world: &LoadedWorld| -> Vec<(u64, EventTypeId, Causation, Vec<u8>)> {
        world
            .genesis()
            .iter()
            .map(|event| {
                (
                    event.id().raw(),
                    event.event_type().clone(),
                    event.caused_by().clone(),
                    event.payload().payload().to_vec(),
                )
            })
            .collect()
    };

    let first = loaded();
    let second = loaded();

    assert_eq!(
        history(&first),
        history(&second),
        "identical event identities, kinds, causes and payload bytes — the AC-12 claim at this layer",
    );
    // No literal count: it moved with every content PR. What each fact is, and in which order, is held
    // by the tests that read them (the passages and arrivals first, the sections after them, below).
    assert!(
        !first.genesis().is_empty(),
        "the pack states its genesis: passages, arrivals, then each section's facts",
    );
}

#[test]
fn every_persons_first_agenda_is_the_part_of_their_authored_day_in_force_at_midnight() {
    let world = loaded();
    let mut located = 0;
    for person in [
        "alice", "bob", "carol", "dev", "erin", "felix", "grace", "hana", "ivan", "otto",
        "visitor", "wanderer",
    ] {
        // The oracle reads the person's own file with a literal reader of its `- { from, place,
        // label }` lines, never schedule's code (rules §25). Every boundary is after midnight, so at
        // 00:00 the day's last segment — begun the evening before — is in force.
        let text = std::fs::read_to_string(Path::new(PACK).join(format!("people/{person}.yaml")))
            .expect("the person's file");
        let segments: Vec<(String, String)> = text
            .lines()
            .filter(|line| line.trim_start().starts_with("- { from:"))
            .map(|line| {
                let field = |name: &str| {
                    let start = line.find(&format!("{name}: ")).expect("a field") + name.len() + 2;
                    line[start..]
                        .split([',', ' ', '}'])
                        .next()
                        .expect("a value")
                        .trim_matches('"')
                        .to_owned()
                };
                (field("place"), field("label"))
            })
            .collect();
        let (place, label) = segments.last().expect("a routine").clone();
        let id = world.id(&key(person)).expect("resolves");
        let first = world
            .genesis()
            .iter()
            .filter(|fact| fact.event_type().as_str() == "agenda-changed")
            .map(|fact| {
                let changed: mineworld_schedule::AgendaChanged = serde_json::from_slice(
                    fact.payload()
                        .payload_for::<mineworld_schedule::AgendaChanged>()
                        .expect("schedule's fact"),
                )
                .expect("decodes");
                changed
            })
            .find(|changed| changed.person().entity_id() == id)
            .unwrap_or_else(|| panic!("{person} has a first agenda at genesis"));
        assert_eq!(
            Some(first.place().entity_id()),
            world.id(&key(&place)),
            "{person}'s agenda at midnight is the evening's place, {place}"
        );
        assert_eq!(first.label().as_str(), label, "{person}'s label");
        located += 1;
    }
    assert_eq!(located, 12);
}

#[test]
fn every_person_is_named_by_the_owner_of_the_name_section_after_everything_else() {
    let world = loaded();
    let read = world.world().read();
    // Located, not assumed to sit at an index: every `named` fact, decoded with naming's own type.
    let named: Vec<(usize, Named)> = world
        .genesis()
        .iter()
        .enumerate()
        .filter(|(_, fact)| *fact.event_type() == Named::EVENT_TYPE)
        .map(|(at, fact)| {
            let payload = fact
                .payload()
                .payload_for::<Named>()
                .expect("naming's fact");
            (at, serde_json::from_slice(payload).expect("decodes"))
        })
        .collect();
    let authored = [
        ("alice", "Alice Moreau"),
        ("bob", "Bob Achterberg"),
        ("carol", "Carol Mensah"),
        ("dev", "Dev Raman"),
        ("erin", "Erin Walsh"),
        ("felix", "Felix Okafor"),
        ("grace", "Grace Liu"),
        ("hana", "Hana Sato"),
        ("ivan", "Ivan Petrov"),
        ("otto", "Otto Brandt"),
        ("visitor", "Vera Lindgren"),
        ("wanderer", "Wes Calloway"),
    ];
    assert_eq!(named.len(), authored.len(), "one name per person");
    for ((at, fact), (person, name)) in named.iter().zip(authored) {
        let id = world.id(&key(person)).expect("resolves");
        assert_eq!(fact.person().entity_id(), id, "people in key order");
        assert_eq!(fact.name().as_str(), name, "{person}'s authored name");
        assert!(*at >= 17, "after every passage and arrival: index {at}");
        assert_eq!(
            world.genesis()[*at].provenance().emitted_by().as_str(),
            "naming",
            "stated as the owner of the section"
        );
        assert_eq!(
            read.component::<DisplayName>(id)
                .map(|held| held.name().as_str()),
            Some(name),
            "and reduced by naming into {person}'s display name"
        );
        assert_ne!(name.to_lowercase(), person, "a name is not its key");
    }
}

#[test]
fn every_person_has_the_look_their_file_authors() {
    let world = loaded();
    let read = world.world().read();
    // Located, not assumed to sit at an index: every `appeared` fact, decoded with appearance's own type.
    let appeared: Vec<(usize, Appeared)> = world
        .genesis()
        .iter()
        .enumerate()
        .filter(|(_, fact)| *fact.event_type() == Appeared::EVENT_TYPE)
        .map(|(at, fact)| {
            let payload = fact
                .payload()
                .payload_for::<Appeared>()
                .expect("appearance's fact");
            (at, serde_json::from_slice(payload).expect("decodes"))
        })
        .collect();
    let authored = [
        ("alice", "alice-moreau"),
        ("bob", "bob-achterberg"),
        ("carol", "carol-mensah"),
        ("dev", "dev-raman"),
        ("erin", "erin-walsh"),
        ("felix", "felix-okafor"),
        ("grace", "grace-liu"),
        ("hana", "hana-sato"),
        ("ivan", "ivan-petrov"),
        ("otto", "otto-brandt"),
        ("visitor", "vera-lindgren"),
        ("wanderer", "wes-calloway"),
    ];
    assert_eq!(appeared.len(), authored.len(), "one look per person");
    for ((at, fact), (person, look)) in appeared.iter().zip(authored) {
        let id = world.id(&key(person)).expect("resolves");
        assert_eq!(fact.person().entity_id(), id, "people in key order");
        assert_eq!(fact.look().as_str(), look, "{person}'s authored look");
        assert!(*at >= 17, "after every passage and arrival: index {at}");
        assert_eq!(
            world.genesis()[*at].provenance().emitted_by().as_str(),
            "appearance",
            "stated as the owner of the section"
        );
        assert_eq!(
            read.component::<Look>(id).map(|held| held.look().as_str()),
            Some(look),
            "and reduced by appearance into {person}'s look"
        );
        assert_ne!(look, person, "a look is not its key");
    }
}

#[test]
fn sections_do_not_move_the_facts_stated_before_them() {
    // The same pack without `naming`, `schedule`, `bodies`, `persona`, `appearance`, `home` and `calendar`, and
    // without their sections (a world that does not enable a section's owner refuses the section; the loose objects
    // are then inert items): the bare pack's genesis facts (its passages and arrivals) must be the same bytes with or without
    // sections — passages and arrivals keep their event ids (ARC-31).
    let root = mineworld_test_support::scratch!("unnamed").within("social-cafe");
    for directory in ["people", "places", "items"] {
        std::fs::create_dir_all(root.join(directory)).expect("writable");
        for entry in std::fs::read_dir(Path::new(PACK).join(directory)).expect("readable") {
            let entry = entry.expect("an entry");
            let text = std::fs::read_to_string(entry.path()).expect("a file");
            // `body:` is the last section of a place or an object file: it and every line after it go.
            // Each other section goes with the indented lines that continue it (a place's `name:` has
            // `default:` and `forms:` under it since PDN, ARC-363).
            let mut inside = false;
            let kept: Vec<&str> = text
                .lines()
                .take_while(|line| !line.starts_with("body:"))
                .filter(|line| {
                    if ["name:", "routine:", "appearance:", "persona:", "home:"]
                        .iter()
                        .any(|key| line.starts_with(key))
                    {
                        inside = true;
                        return false;
                    }
                    if inside && (line.starts_with(' ') || line.starts_with('-')) {
                        return false;
                    }
                    inside = false;
                    true
                })
                .collect();
            std::fs::write(
                root.join(directory).join(entry.file_name()),
                kept.join("\n"),
            )
            .expect("writable");
        }
    }
    let manifest = std::fs::read_to_string(Path::new(PACK).join("world.yaml")).expect("readable");
    std::fs::write(
        root.join("world.yaml"),
        manifest
            .replace("  - naming\n", "")
            .replace("  - schedule\n", "")
            .replace("  - bodies\n", "")
            .replace("  - persona\n", "")
            .replace("  - appearance\n", "")
            // `home` (ARC-388, HOME-b) goes with its `home:` sections; its genesis facts follow theirs.
            .replace("  - home\n", "")
            // `calendar` (ARC-269) and its configuration go too: its genesis fact follows the sections.
            .replace("configure:\n  - calendar\n", "")
            .replace("  - calendar\n", ""),
    )
    .expect("writable");

    let bare = WorldPack::read(&root)
        .expect("the pack without names reads")
        .load(WorldTime::EPOCH)
        .expect("and loads");
    let full = loaded();
    let n = bare.genesis().len();
    assert!(
        n > 0
            && bare.genesis().iter().all(|fact| {
                ["passage-opened", "arrived"].contains(&fact.event_type().as_str())
            }),
        "passages and arrivals only"
    );
    let bytes = |fact: &mineworld_contracts::EventEnvelope| {
        (
            fact.id(),
            fact.event_type().clone(),
            fact.payload().payload().to_vec(),
        )
    };
    assert_eq!(
        bare.genesis().iter().map(bytes).collect::<Vec<_>>(),
        full.genesis()[..n].iter().map(bytes).collect::<Vec<_>>(),
        "the facts before the sections are byte-identical, ids included"
    );
}

#[test]
fn an_authored_position_is_a_recorded_fact_rather_than_a_write() {
    let world = loaded();

    // The passages come first — facts about places, which exist before anybody is in them — and they
    // are movement's, stated by movement: one per passage the pack declares, however many places it has
    // (S29 added the station's three).
    let doors = world
        .genesis()
        .iter()
        .take_while(|fact| fact.event_type().as_str() == "passage-opened")
        .count();
    assert!(doors > 0, "the passages come first");
    for door in &world.genesis()[..doors] {
        assert_eq!(
            *door.event_type(),
            EventTypeId::new("passage-opened").expect("a legal event type")
        );
        assert_eq!(door.provenance().emitted_by().as_str(), "movement");
        assert_eq!(*door.caused_by(), Causation::WorldGenesis);
    }

    for (nth, person) in ["alice", "bob", "carol"].into_iter().enumerate() {
        let event = &world.genesis()[nth + doors];
        assert_eq!(
            *event.event_type(),
            EventTypeId::new("arrived").expect("a legal event type"),
            "the pack's placements are arrivals, stated by the pack that owns location",
        );
        assert_eq!(
            *event.caused_by(),
            Causation::WorldGenesis,
            "initial state is caused by the world coming into existence (AC-9)",
        );
        assert_eq!(
            event.provenance().controller_decision(),
            None,
            "and by no request: nothing invents an ActionId to seed a world",
        );
        assert_eq!(
            event.provenance().emitted_by(),
            &PresenceSystem::ID,
            "the fact belongs to the system that owns the state it becomes",
        );
        assert_eq!(
            event.subjects(),
            [world.id(&key(person)).expect("the person resolves")],
            "in the pack's own order: {person} is the {nth}th person in key order",
        );
    }

    // And the state that followed from those facts.
    let cafe = world.id(&key("cafe")).expect("the café resolves");
    let alice = where_is(&world, "alice").expect("alice was placed");
    assert_eq!(alice.place().entity_id(), cafe);
    let position = alice.local().expect("the pack authored a position");
    assert_eq!(
        (
            position.x().value(),
            position.y().value(),
            position.z().value()
        ),
        (6000, 8000, 0),
        "millimetres exactly as authored — integers, so a replay elsewhere agrees",
    );
    assert!(
        alice.facing().is_some(),
        "and the orientation the pack authored",
    );

    assert!(
        world
            .world()
            .read()
            .relations_of_type(&present_in())
            .count()
            == 12,
        "the presence pack's own edge for each person it placed",
    );
}

#[test]
fn a_pack_seeds_only_what_it_authored() {
    let world = loaded();

    // `conversation` is installed and owns a history component; nobody has one, because the pack
    // authored no conversations. A loader that "initialised" every component of every enabled system
    // would be inventing content the author did not write.
    for person in ["alice", "bob", "visitor"] {
        let id = world.id(&key(person)).expect("the person resolves");
        assert!(
            world
                .world()
                .read()
                .component::<ConversationHistory>(id)
                .is_none(),
            "{person} starts with nothing remembered",
        );
    }
}

#[test]
fn the_authored_geometry_is_what_the_world_answers_with() {
    let mut world = loaded();
    let alice = world.id(&key("alice")).expect("alice resolves");
    let bob = world.id(&key("bob")).expect("bob resolves");
    let visitor = world.id(&key("visitor")).expect("the visitor resolves");

    // The strongest form of "the world is the one the YAML describes": the positions in the files
    // decide what the world permits. Bob is 2.4 m from Alice and the visitor is 8.6 m away, against
    // conversation's three-metre range — and no test here computes that distance, the world does.
    let mut speak = |actor: EntityId, target: EntityId, nth: u64| -> ActionResult {
        let request = ActionIntent::new(
            ActionId::from_raw(nth),
            actor,
            ActionRecord::new::<Talk>(
                serde_json::to_vec(&Talk::new(
                    Utterance::new("good morning").expect("a legal utterance"),
                ))
                .expect("a payload encodes"),
            ),
            WorldTime::EPOCH,
        )
        .with_target(target);
        world
            .world_mut()
            .dispatch(&request, WorldTime::EPOCH)
            .expect("the conversation system resolves its own action")
            .result()
            .clone()
    };

    assert!(
        matches!(speak(bob, alice, 1), ActionResult::Accepted { .. }),
        "bob is within reach of alice, as the pack placed them",
    );
    assert_eq!(
        speak(visitor, alice, 2),
        ActionResult::Rejected(Rejection::TooFarAway),
        "the visitor starts at the door, out of reach — decided by the system, not by this test",
    );
}

#[test]
fn an_observer_perceives_the_world_through_the_systems_the_pack_enabled() {
    let world = loaded();
    let visitor = world.id(&key("visitor")).expect("the visitor resolves");
    let providers: Vec<&dyn PerceptionProvider> = vec![&PresenceSystem, &ConversationSystem];

    let observation = observe(world.world(), visitor, WorldTime::EPOCH, &providers);

    let perceived: Vec<EntityId> = observation.entities().iter().map(|e| e.id()).collect();
    assert_eq!(
        perceived.len(),
        5,
        "the place, and the four people in it: {perceived:?}",
    );
    assert!(
        observation.self_location().is_some(),
        "and where the observer is, because the pack placed them",
    );

    let talk = Talk::ACTION_TYPE;
    let offered: Vec<(bool, Option<EntityId>)> = observation
        .affordances()
        .iter()
        .filter(|affordance| *affordance.action_type() == talk)
        .map(|affordance| (affordance.is_available(), affordance.target()))
        .collect();
    assert_eq!(
        offered.len(),
        3,
        "talk is offered against the three other people: {offered:?}",
    );
    assert!(
        offered.iter().all(|(available, _)| !*available),
        "and refused for both, because the pack put the visitor at the door: {offered:?}",
    );
}

#[test]
fn a_seat_is_a_person_the_world_can_resolve() {
    let world = loaded();

    for seat in pack().seats() {
        let resolved = world
            .world()
            .read()
            .resolve_key(seat)
            .expect("a seat the pack offers must name an entity the world has");
        let entity = world.world().read().entity(resolved).expect("it exists");
        assert!(
            PersonId::new(entity.id(), entity.entity_type()).is_ok(),
            "and it must be a Person, or a client would connect as something that cannot act",
        );
    }
}

/// `step-09-social.md` SD-3: the town is a star — every place opens onto the street and nothing else —
/// so any place is at most two doors from any other. Read from the doors the movement system recorded
/// at genesis, which are what decides whether a walk between two places is possible, not from the
/// YAML.
#[test]
fn every_place_is_at_most_two_doors_from_any_other() {
    use mineworld_movement::Passages;

    // The rule holds for the places some routine of the pack visits (operator ruling 2026-10-20; step-09
    // SD-3): a stateless controller walks between those. A place no routine names, such as a station's
    // platform or ticket bay behind its hall, may lie further in. The routines are read from the people's
    // files, so no place is named here.
    let pack = pack();
    let mut visited: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for person in pack.people().keys() {
        let file = pack
            .root()
            .join("people")
            .join(format!("{}.yaml", person.as_str()));
        let text = std::fs::read_to_string(&file).expect("a person file reads");
        let value: serde_json::Value = serde_saphyr::from_str(&text).expect("a person file parses");
        for segment in value["routine"].as_array().into_iter().flatten() {
            if let Some(place) = segment["place"].as_str() {
                visited.insert(place.to_owned());
            }
        }
    }
    assert!(
        visited.len() >= 2,
        "the pack's routines visit places: {visited:?}"
    );

    let world = loaded();
    let read = world.world().read();
    let places: Vec<(EntityKey, EntityId)> = pack
        .places()
        .keys()
        .filter(|place| visited.contains(place.as_str()))
        .map(|place| (place.clone(), world.id(place).expect("declared")))
        .collect();
    let name = |id: EntityId| {
        pack.places()
            .keys()
            .find(|key| world.id(key) == Some(id))
            .map(|key| key.as_str().to_owned())
            .expect("a declared place")
    };
    let doors = |id: EntityId| -> Vec<EntityId> {
        read.component::<Passages>(id)
            .map(|passages| passages.iter().map(|p| p.to().entity_id()).collect())
            .unwrap_or_default()
    };

    for (key, id) in &places {
        println!(
            "{key:>10} opens onto {:?}",
            doors(*id).into_iter().map(name).collect::<Vec<_>>()
        );
    }
    for (from, a) in &places {
        for (to, b) in &places {
            let one = doors(*a).contains(b);
            let two = doors(*a).iter().any(|middle| doors(*middle).contains(b));
            assert!(
                a == b || one || two,
                "{from} reaches {to} through at most two doors",
            );
        }
    }
    let street = world.id(&key("street")).expect("declared");
    for (to, b) in &places {
        assert!(
            *b == street || doors(street).contains(b),
            "the street opens onto every place a routine visits: {to}",
        );
    }
}

/// Where a customer stands at the café counter, in the café's frame: 6.0 m along the frontage from the
/// room's inner west face, 6.2 m in from the inner face of the front wall — just short of the
/// counter's customer face at y = 6 570 mm. Derived from the 3D slice's own constants
/// (`clients/3d-spike/scripts/slice/cafe_interior.gd`: the counter runs from 3.86 m to the east wall,
/// `COUNTER_Z` −7.30 m, `COUNTER_D` 0.78 m), not from where the pack happens to put Alice — this is the
/// spot a player in Demo B walks up to.
const AT_THE_COUNTER: (i32, i32) = (6_000, 6_200);

/// The café's doorway on the café side, where the slice binds its door: 1.61 m from the inner west
/// face (`cafe.gd` `DOOR_X` −2.55 m on a 9 m frontage with 0.34 m walls), 0.4 m into the room, where a
/// person fits beside the wall (step-11 §19.6; it was 0.2 m before the café had walls).
const IN_THE_DOORWAY: (i32, i32) = (1_610, 400);

/// `step-09-social.md` §2.5, CP-5 — the check the 3D client failed before S8: a person who walks to the
/// counter can talk to Alice, and the same person standing in the doorway cannot.
///
/// The person walks there as every client and controller does (`ARC-75`): one `walk-to`, for which the
/// movement system plans the route round the café's solids and people (every drawn chair is a solid
/// since ARC-306), then world seconds until the stride clock has walked it (`ARC-391`). Whether `talk` is in reach is decided by
/// the conversation system against `INTERACTION_RANGE`; this test computes no distance to Alice. With
/// the pre-S8 café — Alice at (1 200, 2 400), the door on the east wall — the same walk ends 6.1 m from
/// her and the talk is refused, which is the defect this test exists to keep fixed.
#[test]
fn a_person_at_the_counter_can_talk_to_alice() {
    use mineworld_contracts::{LocalPosition, Millimetres, PlaceId};
    use mineworld_movement::{Destination, WalkTo, Walking};

    let mut world = loaded();
    let alice = world.id(&key("alice")).expect("alice resolves");
    let visitor = world.id(&key("visitor")).expect("the visitor resolves");
    let cafe = PlaceId::new(world.id(&key("cafe")).expect("declared"), EntityType::Place)
        .expect("a place");
    let seated = where_is(&world, "visitor")
        .and_then(|location| location.local())
        .expect("the pack seats the visitor at a position");
    let mut next_action = 0_u64;

    let dispatch = |world: &mut LoadedWorld, id: &mut u64, record: ActionRecord| -> ActionResult {
        *id += 1;
        let now = world.world().now();
        let request = ActionIntent::new(ActionId::from_raw(*id), visitor, record, now);
        world
            .world_mut()
            .dispatch(&request, now)
            .expect("dispatch answers")
            .result()
            .clone()
    };
    let walk_to = |world: &mut LoadedWorld, to: (i32, i32), id: &mut u64| {
        let to = Location::in_place(cafe).with_local(LocalPosition::on_ground(
            Millimetres::new(to.0),
            Millimetres::new(to.1),
        ));
        let planned = dispatch(
            world,
            id,
            ActionRecord::new::<WalkTo>(
                serde_json::to_vec(&WalkTo::new(Destination::Place(to))).expect("encodes"),
            ),
        );
        assert!(
            matches!(planned, ActionResult::Accepted { .. }),
            "the walk to {to:?} is planned: {planned:?}"
        );
        for _ in 0..200 {
            if world.world().components().get::<Walking>(visitor).is_none() {
                return;
            }
            let next = WorldTime::from_seconds(world.world().now().seconds() + 1);
            let _ = world
                .world_mut()
                .advance_to(next)
                .expect("the clock advances");
        }
        panic!("the walk to {to:?} did not end in 200 seconds");
    };
    let talk = |world: &mut LoadedWorld, id: &mut u64| -> ActionResult {
        *id += 1;
        let id = ActionId::from_raw(*id);
        let request = ActionIntent::new(
            id,
            visitor,
            ActionRecord::new::<Talk>(
                serde_json::to_vec(&Talk::new(
                    Utterance::new("a flat white, please").expect("a legal utterance"),
                ))
                .expect("a payload encodes"),
            ),
            world.world().now(),
        )
        .with_target(alice);
        let now = world.world().now();
        world
            .world_mut()
            .dispatch(&request, now)
            .expect("the conversation system resolves its own action")
            .result()
            .clone()
    };

    walk_to(&mut world, AT_THE_COUNTER, &mut next_action);
    let at_counter = talk(&mut world, &mut next_action);
    // A line takes speaking time and its speaker holds the floor (`ARC-393`): the second line is said once the
    // first has ended, so that reach alone decides it.
    let ends = world
        .world()
        .components()
        .get::<Speaking>(visitor)
        .expect("the line at the counter is being said")
        .until();
    let _ = world
        .world_mut()
        .advance_to(ends)
        .expect("the clock advances");
    walk_to(&mut world, IN_THE_DOORWAY, &mut next_action);
    let at_door = talk(&mut world, &mut next_action);
    println!(
        "seated at {:?}; at the counter {AT_THE_COUNTER:?}: {at_counter:?}; in the doorway \
         {IN_THE_DOORWAY:?}: {at_door:?}; alice at {:?}",
        (seated.x().value(), seated.y().value()),
        where_is(&world, "alice").and_then(|l| l.local()),
    );

    assert!(
        matches!(at_counter, ActionResult::Accepted { .. }),
        "a person at the counter can talk to Alice: {at_counter:?}",
    );
    assert_eq!(
        at_door,
        ActionResult::Rejected(Rejection::TooFarAway),
        "and from the doorway Alice is out of reach — decided by the conversation system",
    );
}

/// S6's headline fact in the world the repository ships, not only in a fixture: the visitor walks to
/// the café's front door and out into the street with `move` strides, presence states
/// `person-entered-place` from the café to the street, and the `present-in` edge moves with them.
///
/// Positions are the pack's own literals: the visitor is seated at (1610, 600), the door is at
/// (1610, 400) in the café and (0, 2800) on the street (step-11 §19.6).
#[test]
fn the_visitor_walks_out_of_the_cafe_into_the_street() {
    use mineworld_contracts::{LocalPosition, Millimetres, PlaceId};
    use mineworld_movement::Move;
    use mineworld_presence::PersonEnteredPlace;

    let mut world = loaded();
    let visitor = world.id(&key("visitor")).expect("the visitor resolves");
    let place = |name: &str, world: &LoadedWorld| {
        PlaceId::new(world.id(&key(name)).expect("declared"), EntityType::Place).expect("a place")
    };
    let (cafe, street) = (place("cafe", &world), place("street", &world));
    let at = |place: PlaceId, x: i32, y: i32| {
        Location::in_place(place).with_local(LocalPosition::on_ground(
            Millimetres::new(x),
            Millimetres::new(y),
        ))
    };
    let edges = |world: &LoadedWorld| -> Vec<EntityId> {
        world
            .world()
            .relations()
            .touching(visitor)
            .filter(|edge| *edge.relation_type() == present_in())
            .map(|edge| edge.to())
            .collect()
    };

    let before = edges(&world);
    let mut kinds = Vec::new();
    let mut entered = None;
    for (index, to) in [at(cafe, 1_610, 400), at(street, 500, 2_800)]
        .into_iter()
        .enumerate()
    {
        let request = ActionIntent::new(
            ActionId::from_raw(u64::try_from(index).expect("small") + 1),
            visitor,
            ActionRecord::new::<Move>(serde_json::to_vec(&Move::new(to)).expect("encodes")),
            WorldTime::EPOCH,
        );
        let dispatched = world
            .world_mut()
            .dispatch(&request, WorldTime::EPOCH)
            .expect("dispatch answers");
        assert!(
            matches!(dispatched.result(), ActionResult::Accepted { .. }),
            "{to:?}: {:?}",
            dispatched.result()
        );
        for event in dispatched.events() {
            kinds.push(event.event_type().as_str().to_owned());
            if event.event_type().as_str() == "person-entered-place" {
                entered = Some(event.clone());
            }
        }
    }
    let after = edges(&world);
    println!("facts: {kinds:?}; present-in before {before:?}, after {after:?}");

    assert_eq!(kinds, ["arrived", "arrived", "person-entered-place"]);
    let entered = entered.expect("the occupancy change was recorded");
    assert_eq!(entered.provenance().emitted_by(), &PresenceSystem::ID);
    let fact: PersonEnteredPlace =
        serde_json::from_slice(entered.payload().payload()).expect("it decodes");
    assert_eq!(
        (fact.person().entity_id(), fact.from(), fact.place()),
        (visitor, cafe, street)
    );
    assert_eq!(before, vec![cafe.entity_id()]);
    assert_eq!(after, vec![street.entity_id()]);
    assert_eq!(where_is(&world, "visitor"), Some(at(street, 500, 2_800)));
}
