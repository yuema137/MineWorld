//! What somebody who is asleep can do (`docs/decisions/ARC-414.md`; `pr-asleep-acts.md` §6), in `tests/worlds/night-ferry`:
//! its own people, goods, prices and level of exhaustion, and no bundled world's. Every request is made here; nobody else
//! acts.

mod headless;

use std::collections::{BTreeMap, BTreeSet};

use mineworld_contracts::{
    ActionId, ActionIntent, ActionRecord, ActionResult, Affordance, EntityId, EntityType,
    EventEnvelope, LocalPosition, Location, Millimetres, PersonId, PlaceId, Rejection,
    RejectionCode, WorldTime,
};
use mineworld_movement::{Destination, WalkTo, is_walking};
use mineworld_presence::{PerceptionProvider, Presence, observe};
use mineworld_sdk::wording::RefusedRequest;
use mineworld_sleep::{Asleep, How, Sleep};
use mineworld_worldpack::{RunningWorld, WorldPack};
use serde_json::Value;

const WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/night-ferry");
/// The far end of the car deck: more than a minute away, whoever walks.
const STERN: i32 = 88_000;

struct Ferry {
    running: RunningWorld,
    ids: BTreeMap<String, EntityId>,
    asked: u64,
    facts: Vec<EventEnvelope>,
}

impl Ferry {
    fn sails() -> Self {
        let pack = WorldPack::read(WORLD).expect("the world reads");
        let loaded = pack.load(pack.begins()).expect("it loads");
        let ids = loaded
            .ids()
            .iter()
            .map(|(key, id)| (key.as_str().to_owned(), *id))
            .collect();
        Self {
            running: loaded.into_running(),
            ids,
            asked: 0,
            facts: Vec::new(),
        }
    }

    fn now(&self) -> i64 {
        self.running.world.now().seconds()
    }

    fn run_to(&mut self, at: i64) {
        let advanced = self
            .running
            .world
            .advance_to(WorldTime::from_seconds(at))
            .expect("time passes");
        self.facts.extend(advanced.into_events());
    }

    fn ask(&mut self, who: &str, target: Option<EntityId>, act: ActionRecord) -> ActionResult {
        self.asked += 1;
        let now = self.running.world.now();
        let intent = ActionIntent::new(ActionId::from_raw(self.asked), self.ids[who], act, now);
        let intent = match target {
            Some(target) => intent.with_target(target),
            None => intent,
        };
        let done = self.running.world.dispatch(&intent, now).expect("answered");
        self.facts.extend(done.events().iter().cloned());
        done.result().clone()
    }

    fn sleep(&mut self, who: &str) {
        let hour = serde_json::to_vec(&Sleep::new(60)).expect("encodes");
        let result = self.ask(who, None, ActionRecord::new::<Sleep>(hour));
        assert!(
            matches!(result, ActionResult::Accepted { .. }),
            "{result:?}"
        );
    }

    fn walk_to_the_stern(&mut self, who: &str) {
        let deck = PlaceId::new(self.ids["car-deck"], EntityType::Place).expect("a place");
        let there = Location::in_place(deck).with_local(LocalPosition::on_ground(
            Millimetres::new(STERN),
            Millimetres::new(1_000),
        ));
        let walk = serde_json::to_vec(&WalkTo::new(Destination::Place(there))).expect("encodes");
        let result = self.ask(who, None, ActionRecord::new::<WalkTo>(walk));
        assert!(
            matches!(result, ActionResult::Accepted { .. }),
            "{result:?}"
        );
    }

    fn offers(&self, who: &str) -> Vec<Affordance<Value>> {
        let providers: Vec<&dyn PerceptionProvider> =
            self.running.providers.iter().map(AsRef::as_ref).collect();
        let world = &self.running.world;
        observe(world, self.ids[who], world.now(), &providers)
            .affordances()
            .to_vec()
    }

    /// The first offer of `act` that needs nothing more to be asked for.
    fn offered(&self, who: &str, act: &str) -> Affordance<Value> {
        self.offers(who)
            .into_iter()
            .find(|offer| offer.action_type().as_str() == act && offer.payload().is_some())
            .unwrap_or_else(|| panic!("{who} is offered a complete {act}"))
    }

    fn take(&mut self, who: &str, offer: &Affordance<Value>) -> ActionResult {
        let request = offer
            .request(self.ids[who], |payload| {
                serde_json::to_vec(payload).expect("encodes")
            })
            .expect("complete");
        self.ask(who, request.target(), request.payload().clone())
    }

    fn asleep(&self, who: &str) -> Option<How> {
        let read = self.running.world.read();
        read.component::<Asleep>(self.ids[who]).map(Asleep::how)
    }

    fn stands(&self, who: &str) -> Location {
        let read = self.running.world.read();
        read.component::<Presence>(self.ids[who])
            .expect("somewhere")
            .location()
    }

    fn walks(&self, who: &str) -> bool {
        let person = PersonId::new(self.ids[who], EntityType::Person).expect("a person");
        is_walking(&self.running.world.read(), person)
    }
}

/// The second at which Runa is overcome, in a run in which nobody acts.
fn overcome_at() -> i64 {
    let mut quiet = Ferry::sails();
    quiet.run_to(quiet.now() + 3 * 86_400);
    let runa = quiet.ids["runa"];
    quiet
        .facts
        .iter()
        .find(|fact| {
            fact.event_type().as_str() == "overcome-by-sleep" && fact.subjects().contains(&runa)
        })
        .expect("she is overcome")
        .at()
        .seconds()
}

/// The first bug of §1: asleep, somebody could buy, and slept on.
#[test]
fn nobody_shops_in_their_sleep() {
    let mut ferry = Ferry::sails();
    let bun = ferry.offered("ola", "buy");
    ferry.sleep("ola");
    let result = ferry.take("ola", &bun);
    assert!(
        matches!(result, ActionResult::Rejected(_)),
        "{result:?}, and asleep: {:?}",
        ferry.asleep("ola")
    );
}

/// The second: whoever falls asleep while walking walked on, and their own next stride woke them.
#[test]
fn whoever_collapses_while_walking_lies_where_they_were() {
    let at = overcome_at();
    let mut ferry = Ferry::sails();
    ferry.run_to(at - 20);
    ferry.walk_to_the_stern("runa");
    ferry.run_to(at);
    let there = ferry.stands("runa");
    assert_ne!(
        there.local().expect("a position").x(),
        Millimetres::new(1_000),
        "she had set out"
    );
    ferry.run_to(at + 30);
    assert_eq!(ferry.asleep("runa"), Some(How::Overcome), "she sleeps on");
    assert!(!ferry.walks("runa"));
    assert_eq!(ferry.stands("runa"), there);
}

#[test]
fn whoever_lies_down_while_walking_stops() {
    let mut ferry = Ferry::sails();
    // Per walks off through the saloon, where he may sleep.
    ferry.walk_to_the_stern("per");
    ferry.run_to(ferry.now() + 1);
    ferry.sleep("per");
    let there = ferry.stands("per");
    ferry.run_to(ferry.now() + 30);
    assert_eq!(ferry.asleep("per"), Some(How::Chosen), "he sleeps on");
    assert!(!ferry.walks("per"));
    assert_eq!(ferry.stands("per"), there);
}

fn refused(code: RejectionCode) -> Rejection {
    Rejection::System { code, detail: None }
}

/// AC-AA-9, 11, 12, 13: one reason for every act of a sleeper, in the offer and in the answer, in the same words; `wake`
/// alone is theirs, and only if they chose to sleep.
#[test]
fn a_sleeper_is_refused_every_act_for_one_reason() {
    let at = overcome_at();
    for (who, how, code, words) in [
        (
            "ola",
            How::Chosen,
            mineworld_sleep::ASLEEP,
            "I am asleep: I have to wake up first.",
        ),
        (
            "runa",
            How::Overcome,
            mineworld_sleep::OVERCOME,
            "I collapsed from exhaustion and cannot get up yet.",
        ),
    ] {
        let mut ferry = Ferry::sails();
        if how == How::Overcome {
            ferry.run_to(at);
        } else {
            ferry.sleep(who);
        }
        assert_eq!(ferry.asleep(who), Some(how));
        let offers = ferry.offers(who);
        let kinds: BTreeSet<&str> = offers
            .iter()
            .map(|offer| offer.action_type().as_str())
            .collect();
        for expected in ["wake", "sleep", "eat", "walk-to", "move"] {
            assert!(kinds.contains(expected), "{expected} is listed: {kinds:?}");
        }
        for offer in &offers {
            let act = offer.action_type().as_str();
            let up = how == How::Chosen && ["wake", "walk-to", "move", "talk"].contains(&act);
            if up {
                assert_eq!(offer.unavailable_reason(), None, "{who}: {act}");
                continue;
            }
            let reason = refused(code.clone());
            assert_eq!(offer.unavailable_reason(), Some(&reason), "{who}: {act}");
            let world = &ferry.running.world;
            let request = RefusedRequest {
                action_type: offer.action_type(),
                target: offer.target(),
                payload: offer.payload(),
            };
            let wordings = &ferry.running.wordings;
            for said in [
                wordings.offer(world, offer, ferry.ids[who]),
                wordings.refusal(world, &reason, request, ferry.ids[who]),
            ] {
                assert_eq!(said.expect("worded").text(), words, "{who}: {act}");
            }
            if offer.payload().is_some() {
                let result = ferry.take(who, offer);
                assert_eq!(result, ActionResult::Rejected(reason), "{who}: {act}");
            }
        }
        assert_eq!(ferry.asleep(who), Some(how), "and sleeps on");
    }
}

/// AC-AA-13: with every act refused the alarm still ends a collapse, at the second it was set to.
#[test]
fn whoever_collapsed_wakes_at_the_alarm() {
    let mut ferry = Ferry::sails();
    ferry.run_to(overcome_at());
    let read = ferry.running.world.read();
    let alarm = read
        .component::<Asleep>(ferry.ids["runa"])
        .expect("asleep")
        .alarm();
    ferry.run_to(alarm.seconds() - 1);
    assert_eq!(ferry.asleep("runa"), Some(How::Overcome));
    ferry.run_to(alarm.seconds());
    assert_eq!(ferry.asleep("runa"), None);
    let offer = ferry.offered("runa", "eat");
    assert!(matches!(
        ferry.take("runa", &offer),
        ActionResult::Accepted { .. }
    ));
}

/// AC-AA-14: whoever gets up by walking arrives.
#[test]
fn a_sleeper_who_sets_out_is_awake_and_arrives() {
    let mut ferry = Ferry::sails();
    ferry.sleep("per");
    ferry.walk_to_the_stern("per");
    assert_eq!(ferry.asleep("per"), None);
    ferry.run_to(ferry.now() + 180);
    assert!(!ferry.walks("per"));
    let there = ferry.stands("per").local().expect("a position");
    assert!(there.x() > Millimetres::new(STERN - 1_000), "{there:?}");
}
