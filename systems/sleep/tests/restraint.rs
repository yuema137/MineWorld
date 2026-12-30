//! What a sleeper may do (`ARC-414`), for the acts of a pack that nobody here has heard of: a raft with its own way of
//! moving people and a horn (`pr-asleep-acts.md` AC-AA-9, 11 to 13, 18).
//!
//! ```text
//! by default   asleep, the raft's acts are refused `asleep`, at dispatch and in the offer; awake, both are open
//! the list     with `drift` in `gets_up_by` the sleeper drifts and is awake; a list replaces the default; a kind
//!              that stands there twice, or that no act could be called, is refused by name
//! the words    the sleeper reads sleep's sentence for the raft's act, not the raft's
//! ```

mod support;

use mineworld_contracts::{
    Action, ActionIntent, ActionResult, ActionTypeId, EntityId, EntityType, Location, PersonId,
    PlaceId, Rejection, SpatialRequirement, SystemId,
};
use mineworld_kernel::{
    Emission, KernelError, System, SystemDeclaration, SystemIdentity, SystemVersion, WorldRead,
    WorldView,
};
use mineworld_movement::{Destination, Move, WalkTo};
use mineworld_presence::{
    Arrived, Offer, PerceptionProvider, PresenceSystem, StoppedShort, arrivals,
};
use mineworld_sdk::interactions::Section;
use mineworld_sleep::{ASLEEP, SleepSystem, Woke, WokeReason};
use serde::{Deserialize, Serialize};
use support::{Kind, Town, accepted, assemble, facts_of, record};

struct Raft;

impl SystemIdentity for Raft {
    const ID: SystemId = SystemId::from_static("raft");
}

/// Goes to a place by water.
#[derive(Serialize, Deserialize)]
struct Drift {
    to: PlaceId,
}

impl Action for Drift {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("drift");
    const OWNER: SystemId = Raft::ID;
}

#[derive(Serialize, Deserialize)]
struct SoundHorn {}

impl Action for SoundHorn {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("sound-horn");
    const OWNER: SystemId = Raft::ID;
}

impl System for Raft {
    const VERSION: SystemVersion = SystemVersion::new(1);

    fn declaration(&self) -> SystemDeclaration {
        SystemDeclaration::of::<Self>()
            .depending_on([PresenceSystem::ID])
            .providing::<Drift>()
            .providing::<SoundHorn>()
            .emitting::<Arrived>()
            .emitting::<StoppedShort>()
    }

    fn resolve(
        &self,
        world: &mut WorldView<'_, Self>,
        intent: &ActionIntent,
    ) -> Result<Vec<Emission>, KernelError> {
        if *intent.action_type() != Drift::ACTION_TYPE {
            return Ok(Vec::new());
        }
        let payload = intent.payload().payload_for::<Drift>().expect("a drift");
        let drift: Drift = serde_json::from_slice(payload).expect("it decodes");
        let person = PersonId::new(intent.actor(), EntityType::Person).expect("a person");
        Ok(arrivals(&world.read(), person, Location::in_place(drift.to)).expect("admitted"))
    }
}

impl PerceptionProvider for Raft {
    fn offers(&self, _: &WorldRead<'_>, _: EntityId, target: Option<EntityId>) -> Vec<Offer> {
        if target.is_some() {
            return Vec::new();
        }
        vec![
            Offer::new::<Drift>(SpatialRequirement::NONE),
            Offer::new::<SoundHorn>(SpatialRequirement::NONE),
        ]
    }
}

/// flat-and-park with the raft, and with `parameters` of `configure/sleep.yaml`.
fn riverside(parameters: &str) -> Town {
    let section = format!("{{ \"parameters\": [ {parameters} ] }}");
    let mut assembled = assemble(
        Kind::FlatAndPark,
        true,
        Some(support::configured(&section, "[]")),
    );
    assembled.world.install(Raft).expect("installs");
    assembled.providers.push(Box::new(Raft));
    Town::begin(assembled)
}

fn asleep() -> Rejection {
    Rejection::System {
        code: ASLEEP,
        detail: None,
    }
}

/// Why `act` is refused among the sleeper's own offers.
fn in_the_offer(town: &Town, act: &str) -> Option<Rejection> {
    town.observation("ana")
        .affordances()
        .iter()
        .find(|offer| offer.action_type().as_str() == act)
        .expect("listed")
        .unavailable_reason()
        .cloned()
}

fn nap(town: &mut Town) {
    assert!(accepted(&town.sleep("ana", 240).0));
}

#[test]
fn an_act_nobody_told_sleep_about_waits_until_the_sleeper_wakes() {
    let mut town = riverside("");
    let ana = town.person("ana");
    let to_the_park = record(&Drift {
        to: town.place("park"),
    });
    nap(&mut town);
    for (act, request) in [
        ("drift", to_the_park.clone()),
        ("sound-horn", record(&SoundHorn {})),
    ] {
        assert_eq!(in_the_offer(&town, act), Some(asleep()), "{act}");
        let (result, facts) = town.submit(ana, None, request);
        assert_eq!(result, ActionResult::Rejected(asleep()), "{act}");
        assert!(facts.is_empty(), "{act}");
    }
    assert!(town.asleep("ana").is_some());
    assert!(accepted(&town.wake("ana").0));
    assert_eq!(in_the_offer(&town, "drift"), None);
    assert!(accepted(&town.submit(ana, None, to_the_park).0));
    assert_eq!(town.place_of("ana"), Some(town.place("park")));
}

#[test]
fn a_world_says_which_acts_get_its_sleepers_up() {
    let mut town = riverside(r#"{ "gets_up_by": ["drift", "talk"] }"#);
    let ana = town.person("ana");
    nap(&mut town);
    // Written, the list is the whole of it.
    for act in ["walk-to", "move", "sound-horn"] {
        assert_eq!(in_the_offer(&town, act), Some(asleep()), "{act}");
    }
    let on_foot = WalkTo::new(Destination::Place(Location::in_place(town.place("street"))));
    let (result, _) = town.submit(ana, None, record(&on_foot));
    assert_eq!(result, ActionResult::Rejected(asleep()));
    // And its own way of moving wakes whoever takes it, by the fact that they are somewhere else.
    assert_eq!(in_the_offer(&town, "drift"), None);
    let away = record(&Drift {
        to: town.place("park"),
    });
    let (result, facts) = town.submit(ana, None, away);
    assert!(accepted(&result), "{result:?}");
    let woke = facts_of::<Woke>(&facts);
    assert_eq!(woke.len(), 1);
    assert_eq!(woke[0].1.reason(), WokeReason::Acted);
    assert!(town.asleep("ana").is_none());
}

#[test]
fn each_way_of_getting_up_in_the_default_list_gets_a_sleeper_up() {
    for act in ["walk-to", "move", "talk"] {
        let mut town = Town::new(Kind::FlatAndPark);
        let ana = town.person("ana");
        nap(&mut town);
        assert_eq!(in_the_offer(&town, act), None, "{act}");
        let facts = match act {
            "walk-to" => town.walk("ana", "street").1,
            "talk" => town.talk("ana", "ben").1,
            _ => {
                let step = Location::in_place(town.place("flat")).with_local(
                    mineworld_contracts::LocalPosition::on_ground(
                        mineworld_contracts::Millimetres::new(1_000),
                        mineworld_contracts::Millimetres::new(1_500),
                    ),
                );
                town.submit(ana, None, record(&Move::new(step))).1
            }
        };
        let woke = facts_of::<Woke>(&facts);
        assert_eq!(woke.len(), 1, "{act}");
        assert_eq!(woke[0].1.reason(), WokeReason::Acted, "{act}");
        assert!(town.asleep("ana").is_none(), "{act}");
    }
}

#[test]
fn a_kind_named_twice_or_that_no_act_could_be_called_is_refused_by_name() {
    let read = |list: &str| {
        serde_json::from_str::<Section<SleepSystem>>(&format!(
            r#"{{ "parameters": [ {{ "gets_up_by": {list} }} ] }}"#
        ))
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    assert_eq!(read(r#"["drift", "talk"]"#), Ok(()));
    assert_eq!(read("[]"), Ok(()), "nobody gets up but by waking first");
    let twice = read(r#"["talk", "drift", "talk"]"#).expect_err("twice");
    assert!(
        twice.contains("gets_up_by") && twice.contains("at most once"),
        "{twice}"
    );
    let odd = read(r#"["Walk To"]"#).expect_err("no kind of act");
    assert!(odd.contains("Walk To"), "{odd}");
}
