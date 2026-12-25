//! A town written as a scratch World Pack and read by the real loader, with this pack in the installed
//! set: five people — `ada`, `bo`, `cy` and `di` carry the tag `resident`, `ed` does not — and a
//! `configure/governance.yaml` each test writes. The world begins at instant 0 (day 0, 00:00).

#![allow(dead_code)]

use std::collections::BTreeMap;

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, EntityId, EntityKey, Event,
    EventEnvelope, Rejection, WorldTime,
};
use mineworld_governance::{BallotId, Choice, GovernanceSystem, Propose, Vote};
use mineworld_kernel::World;
use mineworld_presence::PerceptionProvider;
use mineworld_test_support::Scratch;
use mineworld_worldpack::WorldPack;
use serde::de::DeserializeOwned;

pub const MINUTE: i64 = 60;
pub const HOUR: i64 = 3_600;
pub const DAY: i64 = 86_400;

pub const PEOPLE: [&str; 5] = ["ada", "bo", "cy", "di", "ed"];

/// A provision `fines` (quorum and threshold as given, 60 minutes to vote) with one ballot to enact it
/// on day 0 at 01:00, and whatever `extra` adds to the file.
pub fn file(quorum: u32, pass_permille: u32, extra: &str) -> String {
    format!(
        "provisions:\n  fines:\n    title: Fines for lateness\n    electorate: {{ tag: resident }}\n    \
         quorum: {quorum}\n    pass_permille: {pass_permille}\n    voting_minutes: 60\n{extra}ballots:\n  \
         - {{ provision: fines, change: enact, day: 0, at: \"01:00\" }}\n"
    )
}

/// The scratch pack, with `governance` as its configuration.
pub fn pack(name: &str, governance: &str) -> Scratch {
    let scratch = mineworld_test_support::scratch!(empty name);
    let root = scratch.path();
    for directory in ["people", "configure"] {
        std::fs::create_dir_all(root.join(directory)).expect("writable");
    }
    let write = |file: &str, text: &str| std::fs::write(root.join(file), text).expect("writable");
    let population: String = PEOPLE
        .iter()
        .map(|person| format!("  - {person}\n"))
        .collect();
    write(
        "world.yaml",
        &format!(
            "world:\n  id: {name}\n  name: A Town That Votes\nsystems:\n  - governance\nconfigure:\n  \
             - governance\npopulation:\n{population}"
        ),
    );
    for person in PEOPLE {
        let tags = if person == "ed" {
            "[visitor]"
        } else {
            "[resident]"
        };
        write(&format!("people/{person}.yaml"), &format!("tags: {tags}\n"));
    }
    write("configure/governance.yaml", governance);
    scratch
}

/// The refusal reading and assembling the pack meets.
pub fn refusal(scratch: &Scratch) -> String {
    WorldPack::read(scratch.path())
        .and_then(|pack| pack.load(WorldTime::EPOCH).map(|_| ()))
        .expect_err("refused")
        .to_string()
}

/// A world begun from a scratch pack, its keys and its genesis facts, driven by the test.
pub struct Town {
    pub scratch: Scratch,
    pub world: World,
    pub ids: BTreeMap<EntityKey, EntityId>,
    pub facts: Vec<EventEnvelope>,
    next_action: u64,
}

impl Town {
    /// The town with `governance` as its configuration, begun at instant 0.
    pub fn begun(name: &str, governance: &str) -> Self {
        let scratch = pack(name, governance);
        let loaded = WorldPack::read(scratch.path())
            .expect("reads")
            .load(WorldTime::EPOCH)
            .expect("loads");
        let ids = loaded.ids().clone();
        let facts = loaded.genesis().to_vec();
        let world = loaded.into_running().world;
        Self {
            scratch,
            world,
            ids,
            facts,
            next_action: 1,
        }
    }

    pub fn id(&self, name: &str) -> EntityId {
        self.ids[&EntityKey::new(name).expect("a key")]
    }

    /// Advances to `at`, keeping every fact.
    pub fn advance(&mut self, at: i64) {
        let facts = self
            .world
            .advance_to(WorldTime::from_seconds(at))
            .expect("advances")
            .into_events();
        self.facts.extend(facts);
    }

    /// `who` attempts `action` at `at`; the answer, and the facts it recorded kept.
    pub fn act<A: Action + serde::Serialize>(
        &mut self,
        who: &str,
        action: &A,
        at: i64,
    ) -> ActionResult {
        self.advance(at);
        let intent = ActionIntent::new(
            ActionId::from_raw(self.next_action),
            self.id(who),
            ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes")),
            WorldTime::from_seconds(at),
        );
        self.next_action += 1;
        let done = self
            .world
            .dispatch(&intent, WorldTime::from_seconds(at))
            .expect("dispatch answers");
        self.facts.extend(done.events().iter().cloned());
        done.result().clone()
    }

    /// `who` votes `choice` on ballot 1 at `at`.
    pub fn vote(&mut self, who: &str, choice: Choice, at: i64) -> ActionResult {
        self.act(who, &Vote::new(BallotId::FIRST, choice), at)
    }

    /// `who` proposes `proposal` at `at`.
    pub fn propose(&mut self, who: &str, proposal: &Propose, at: i64) -> ActionResult {
        self.act(who, proposal, at)
    }

    /// The offers `who` is made, as action type and payload.
    pub fn offers(&self, who: &str) -> Vec<(String, serde_json::Value)> {
        GovernanceSystem
            .offers(&self.world.read(), self.id(who), None)
            .into_iter()
            .map(|offer| {
                (
                    offer.action_type().as_str().to_owned(),
                    offer.payload().cloned().unwrap_or_default(),
                )
            })
            .collect()
    }

    /// The records disclosed to `who` about themself, by component type.
    pub fn records(&self, who: &str) -> BTreeMap<String, serde_json::Value> {
        let me = self.id(who);
        GovernanceSystem
            .discloses(&self.world.read(), me, me)
            .into_iter()
            .map(|record| {
                (
                    record.component_type().as_str().to_owned(),
                    record.payload().clone(),
                )
            })
            .collect()
    }
}

/// Whether `result` is a rejection with `reason`.
pub fn rejected(result: &ActionResult, reason: &Rejection) -> bool {
    matches!(result, ActionResult::Rejected(found) if found == reason)
}

/// The facts of type `E`, decoded, with their envelopes.
pub fn of<E: Event + DeserializeOwned>(facts: &[EventEnvelope]) -> Vec<(&EventEnvelope, E)> {
    facts
        .iter()
        .filter(|fact| *fact.event_type() == E::EVENT_TYPE)
        .map(|fact| {
            let bytes = fact.payload().payload_for::<E>().expect("its type");
            (fact, serde_json::from_slice(bytes).expect("decodes"))
        })
        .collect()
}
