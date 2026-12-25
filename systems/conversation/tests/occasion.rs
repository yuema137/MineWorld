//! T-15 for conversation (`pr-mt2-drive-occasions.md` §4; `ARC-398`): what a Person sees and is offered
//! about talking changes with time alone exactly at the instants the provider answers.
//!
//! Oracles by hand from the parameters: 193 words a minute, a gap of 300 s, and seconds after genesis.
//!
//! ```text
//! SEVEN said at 0            22 words, 6.8 s                the floor clears at 7
//! parted at s                the gap is longer than 300 s   talk again at s + 301
//! heard at h, kept one day   a line one day old still shows gone at h + 86 401
//! ```

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, EntityId, EntityKey, EntityType,
    Location, PersonId, PlaceId, Visibility, WorldTime,
};
use mineworld_conversation::{ConversationSystem, EndConversation, Talk, Utterance};
use mineworld_kernel::{Emission, World};
use mineworld_movement::{Move, MovementSystem, passage};
use mineworld_presence::{OccasionProvider, PerceptionProvider, PresenceSystem, arrival, observe};
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use mineworld_test_support::occasions::check;
use serde::Deserialize;
use serde_json::Value;

const GENESIS: i64 = 3_600;
const DAY: i64 = 86_400;
/// One word: the 1 s minimum.
const ONE: &str = "thanks";
/// Nine words, 2.8 s: 3 s.
const THREE: &str = "I think we should go to the market today";
/// Twenty-two words, 6.8 s: 7 s.
const SEVEN: &str = "I was going to tell you about the garden and the bees and the long \
                     summer we had when we were young";

const fn t(seconds: i64) -> WorldTime {
    WorldTime::from_seconds(GENESIS + seconds)
}

/// Alice, Bob and Carol in a café that opens onto the street, where Dan is. No positions inside a place,
/// so everybody in one is within a voice's reach.
struct Town {
    world: World,
    street: PlaceId,
    alice: EntityId,
    bob: EntityId,
    carol: EntityId,
    dan: EntityId,
    next: u64,
}

impl Town {
    fn new(section: &str) -> Self {
        let mut world = World::new();
        world.install(PresenceSystem).expect("presence installs");
        world.install(MovementSystem).expect("movement installs");
        world
            .install(ConversationSystem)
            .expect("conversation installs");
        let mut create = |key: &str, kind| {
            world
                .create_entity(EntityKey::new(key).expect("a key"), kind)
                .expect("created")
        };
        let place = |id| PlaceId::new(id, EntityType::Place).expect("a place");
        let cafe = place(create("cafe", EntityType::Place));
        let street = place(create("street", EntityType::Place));
        let [alice, bob, carol, dan] =
            ["alice", "bob", "carol", "dan"].map(|key| create(key, EntityType::Person));
        let mut facts = vec![configured(section), passage(cafe, None, street, None)];
        for (who, place) in [(alice, cafe), (bob, cafe), (carol, cafe), (dan, street)] {
            let who = PersonId::new(who, EntityType::Person).expect("a person");
            facts.push(arrival(&world.read(), who, Location::in_place(place)).expect("admitted"));
        }
        world.genesis(t(0), facts).expect("begins");
        Self {
            world,
            street,
            alice,
            bob,
            carol,
            dan,
            next: 1,
        }
    }

    fn request<A: Action + serde::Serialize>(
        &mut self,
        actor: EntityId,
        target: Option<EntityId>,
        action: &A,
        at: i64,
    ) {
        let _due = self.world.advance_to(t(at)).expect("advances");
        let record = ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes"));
        let mut intent = ActionIntent::new(ActionId::from_raw(self.next), actor, record, t(at));
        if let Some(target) = target {
            intent = intent.with_target(target);
        }
        self.next += 1;
        let dispatched = self.world.dispatch(&intent, t(at)).expect("answers");
        let result = dispatched.result();
        assert!(
            matches!(result, ActionResult::Accepted { .. }),
            "{result:?}"
        );
    }

    fn say(&mut self, from: EntityId, to: EntityId, said: &str, at: i64) {
        let said = Utterance::new(said).expect("an utterance");
        self.request(from, Some(to), &Talk::new(said), at);
    }

    /// `by` takes leave of `to` without words.
    fn leave(&mut self, by: EntityId, to: EntityId, at: i64) {
        self.request(by, Some(to), &EndConversation::new(None), at);
    }

    /// Everything `who`'s Observation holds, but the instant it was made.
    fn view(&self, who: EntityId) -> (Value, Value) {
        let providers: [&dyn PerceptionProvider; 3] =
            [&PresenceSystem, &MovementSystem, &ConversationSystem];
        let seen = observe(&self.world, who, self.world.read().at(), &providers);
        (
            serde_json::to_value(seen.entities()).expect("encodes"),
            serde_json::to_value(seen.affordances()).expect("encodes"),
        )
    }

    /// Walks `from … until`, asking for `who`: every answer exact, and the answers.
    fn walked(&mut self, who: EntityId, from: i64, until: i64) -> Vec<i64> {
        check(GENESIS + from, GENESIS + until, 400, true, |at| {
            let when = WorldTime::from_seconds(at);
            let _due = self.world.advance_to(when).expect("advances");
            let next = ConversationSystem.next_occasion(&self.world.read(), who, when);
            (self.view(who), next.map(WorldTime::seconds))
        })
        .into_iter()
        .map(|at| at - GENESIS)
        .collect()
    }
}

fn configured(section: &str) -> Emission {
    let section: Section<ConversationSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(section)).expect("decodes");
    let classes = serde_json::from_str("[]").expect("no classes");
    let resolved = interactions::resolve(&section, &classes).expect("resolves");
    Emission::new::<SectionConfigured<ConversationSystem>>(
        <ConversationSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    )
}

/// Somebody's name, and who that is in a town.
type Named = (&'static str, fn(&Town) -> EntityId);

/// The same walk, in a fresh town each time, for each of the four.
fn each(
    section: &str,
    script: impl Fn(&mut Town),
    from: i64,
    until: i64,
) -> [(&'static str, Vec<i64>); 4] {
    let pick: [Named; 4] = [
        ("alice", |town| town.alice),
        ("bob", |town| town.bob),
        ("carol", |town| town.carol),
        ("dan", |town| town.dan),
    ];
    pick.map(|(name, pick)| {
        let mut town = Town::new(section);
        script(&mut town);
        let who = pick(&town);
        (name, town.walked(who, from, until))
    })
}

/// Two lines at once, Alice's to Bob until 7 and Carol's to Bob until 5: both ends are seen by everybody in
/// the café, whoever is talking to whom, and by nobody in the street. The silence that ends the
/// conversations later is a fact, so nothing else is answered.
#[test]
fn every_line_being_said_in_the_place_ends_at_an_answered_instant() {
    let seen = each(
        "{}",
        |town| {
            town.say(town.alice, town.bob, SEVEN, 0);
            town.say(town.carol, town.bob, THREE, 2);
        },
        2,
        300,
    );
    assert_eq!(
        seen,
        [
            ("alice", vec![5, 7]),
            ("bob", vec![5, 7]),
            ("carol", vec![5, 7]),
            ("dan", vec![]),
        ]
    );
}

/// Bob takes leave at 100: the pair may talk again at 401, which no fact says, and nobody else is
/// answered.
#[test]
fn a_parting_lifts_at_an_answered_instant_for_the_two() {
    let script = |town: &mut Town| {
        town.say(town.alice, town.bob, ONE, 0);
        town.leave(town.bob, town.alice, 100);
    };
    assert_eq!(
        each("{}", script, 100, 1_000),
        [
            ("alice", vec![401]),
            ("bob", vec![401]),
            ("carol", vec![]),
            ("dan", vec![]),
        ]
    );
}

/// Alice takes leave mid-line: the farewell lands at her line's end, 7, and the parting lifts at 308.
#[test]
fn a_pending_farewell_parts_the_pair_from_the_lines_end() {
    let script = |town: &mut Town| {
        town.say(town.alice, town.bob, SEVEN, 0);
        town.leave(town.alice, town.bob, 2);
    };
    let [alice, bob, carol, _] = each("{}", script, 2, 1_000);
    assert_eq!(
        [alice.1, bob.1, carol.1],
        [vec![7, 308], vec![7, 308], vec![7]]
    );
}

/// Bob walks out on Alice's line at 1 in a world with a gap of 1 s: the gap has passed at 3, but the
/// parting lifts only when her line ends, at 7.
#[test]
fn a_parting_outlasts_a_gap_shorter_than_the_line_being_said() {
    let script = |town: &mut Town| {
        town.say(town.alice, town.bob, SEVEN, 0);
        town.leave(town.bob, town.alice, 1);
    };
    let [alice, bob, ..] = each(r#"{ "parameters": [ { "gap": 1 } ] }"#, script, 1, 100);
    assert_eq!([alice.1, bob.1], [vec![7], vec![7]]);
}

/// A parted partner who has left is not in the Person's Observation, so the lifting changes nothing they
/// see. Once the partner is back, which is a fact, the instant is answered again.
#[test]
fn a_parted_partner_elsewhere_is_answered_only_once_back() {
    let mut town = Town::new("{}");
    let (alice, bob) = (town.alice, town.bob);
    town.say(alice, bob, ONE, 0);
    town.leave(bob, alice, 100);
    let cafe = town
        .world
        .read()
        .component::<mineworld_presence::Presence>(bob)
        .expect("located")
        .location()
        .place();
    town.request(bob, None, &Move::new(Location::in_place(town.street)), 110);
    // Asked directly: a walk that stops before 401 would not see a needless answer there.
    for who in [alice, bob] {
        let next = ConversationSystem.next_occasion(&town.world.read(), who, t(110));
        assert_eq!(next, None);
    }
    assert_eq!(town.walked(alice, 110, 250), Vec::<i64>::new());
    town.request(bob, None, &Move::new(Location::in_place(cafe)), 260);
    assert_eq!(town.walked(alice, 260, 1_000), vec![401]);
}

/// Where a line is kept one day, each line Bob heard leaves his history one second past it; Alice, who
/// heard nothing, is answered never.
#[test]
fn a_forgotten_line_leaves_the_history_at_an_answered_instant() {
    let script = |town: &mut Town| {
        town.say(town.alice, town.bob, ONE, 0);
        town.say(town.alice, town.bob, ONE, 50);
    };
    // From 1 000: the conversation has ended by silence, a fact, long before.
    let kept = r#"{ "parameters": [ { "forget_after_days": 1 } ] }"#;
    let [alice, bob, ..] = each(kept, script, 1_000, 2 * DAY);
    assert_eq!([alice.1, bob.1], [vec![], vec![DAY + 1, DAY + 51]]);
    // Kept for ever, the default: never.
    let [_, bob, ..] = each("{}", script, 1_000, 2 * DAY);
    assert_eq!(bob.1, Vec::<i64>::new());
}
