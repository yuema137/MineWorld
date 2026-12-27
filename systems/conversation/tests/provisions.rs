//! `conversation` answers Provisions (`ARC-384`; `pr-g20-a1-region-while.md` §3, §5): a region's `talk` rule
//! written under `while: cafe-quiet` forbids talk in the café only while the provision is in force.
//!
//! ```text
//! world     presence, conversation, governance; Alice and Bob across a table in the café, Carol and Dave in
//!           the park; the café's region rule `{ action: talk, effect: forbid, while: cafe-quiet }`
//! ballots   enact at 02:00, repeal at 04:00, each open 15 minutes; Alice votes yes on each
//! ```

use mineworld_contracts::{
    Action, ActionId, ActionIntent, ActionRecord, ActionResult, EntityId, EntityKey, EntityType,
    Event, EventEnvelope, LocalPosition, Location, Millimetres, PersonId, PlaceId, Rejection,
    Visibility, WorldTime,
};
use mineworld_conversation::{
    Closing, ConversationEnded, ConversationSystem, EndConversation, ProvisionApplied,
    ProvisionLifted, Spoke, Talk, Utterance, WHILE_UNDECLARED,
};
use mineworld_governance::{
    BallotId, Choice, GovernanceConfiguration, GovernanceConfigured, GovernanceSystem, Vote,
};
use mineworld_kernel::{Emission, KernelError, SystemIdentity, World};
use mineworld_presence::{PerceptionProvider, PresenceSystem, arrival};
use mineworld_sdk::interactions::{self, InteractionSection, Section, SectionConfigured};
use serde::Deserialize;

const HOUR: i64 = 3_600;
const MINUTE: i64 = 60;

/// Talk forbidden in the café while `cafe-quiet` is in force.
const QUIET: &str = r#"{ "regions": { "cafe": { "rules": [
    { "action": "talk", "effect": "forbid", "while": "cafe-quiet" } ] } } }"#;

/// Enacted at 02:00, repealed at 04:00 (each open 15 minutes, quorum 1).
const BALLOTS: &str = r#"{ "provisions": { "cafe-quiet": { "quorum": 1, "pass_permille": 501,
    "voting_minutes": 15 } },
  "ballots": [ { "provision": "cafe-quiet", "change": "enact", "day": 0, "at": "02:00" },
               { "provision": "cafe-quiet", "change": "repeal", "day": 0, "at": "04:00" } ] }"#;

/// In force from genesis, no ballot.
const IN_FORCE: &str = r#"{ "provisions": { "cafe-quiet": { "in_force": true, "quorum": 1,
    "pass_permille": 501, "voting_minutes": 15 } } }"#;

const PROVIDERS: [&dyn PerceptionProvider; 3] =
    [&PresenceSystem, &ConversationSystem, &GovernanceSystem];

struct Town {
    world: World,
    people: [EntityId; 4],
    genesis: Vec<EventEnvelope>,
    next: u64,
}

fn t(seconds: i64) -> WorldTime {
    WorldTime::from_seconds(seconds)
}

fn compose() -> World {
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence");
    world.install(ConversationSystem).expect("conversation");
    world
        .install(GovernanceSystem)
        .expect("governance depends on nothing");
    world
}

fn section_fact(json: &str) -> Emission {
    let section: Section<ConversationSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(json)).expect("decodes");
    let classes = serde_json::from_str("[]").expect("no classes");
    let resolved = interactions::resolve(&section, &classes).expect("resolves");
    Emission::new::<SectionConfigured<ConversationSystem>>(
        <ConversationSystem as InteractionSection>::encode(&resolved),
        Visibility::SystemInternal,
    )
}

fn governance_fact(json: &str) -> Emission {
    let configuration: GovernanceConfiguration = serde_json::from_str(json).expect("decodes");
    Emission::new::<GovernanceConfigured>(
        serde_json::to_vec(&GovernanceConfigured::of(&configuration)).expect("encodes"),
        Visibility::SystemInternal,
    )
}

/// The town begun at 00:00 with `section` and `governance`; the section's fact first when `section_first`.
fn town(section: &str, governance: &str, section_first: bool) -> Result<Town, KernelError> {
    let mut world = compose();
    let mut create = |key: &str, kind| {
        world
            .create_entity(EntityKey::new(key).expect("a key"), kind)
            .expect("created")
    };
    let people = ["alice", "bob", "carol", "dave"].map(|key| create(key, EntityType::Person));
    // The park first, so the café, whose region carries the rule, is not the first place: conditions are
    // read from every place's component, not from whichever comes first.
    let park = create("park", EntityType::Place);
    let cafe = create("cafe", EntityType::Place);
    let mut facts = Vec::new();
    for (index, person) in people.iter().enumerate() {
        let place =
            PlaceId::new(if index < 2 { cafe } else { park }, EntityType::Place).expect("a place");
        let x = if index % 2 == 0 { 0 } else { 900 };
        let at = Location::in_place(place).with_local(LocalPosition::on_ground(
            Millimetres::new(x),
            Millimetres::ZERO,
        ));
        let person = PersonId::new(*person, EntityType::Person).expect("a person");
        facts.push(arrival(&world.read(), person, at).expect("admitted"));
    }
    let (section, governance) = (section_fact(section), governance_fact(governance));
    if section_first {
        facts.extend([section, governance]);
    } else {
        facts.extend([governance, section]);
    }
    let genesis = world.genesis(t(0), facts)?;
    Ok(Town {
        world,
        people,
        genesis,
        next: 1,
    })
}

impl Town {
    fn act<A: Action + serde::Serialize>(
        &mut self,
        actor: EntityId,
        target: Option<EntityId>,
        action: &A,
        at: i64,
    ) -> (ActionResult, Vec<EventEnvelope>) {
        let mut facts = self
            .world
            .advance_to(t(at))
            .expect("advances")
            .into_events();
        let mut intent = ActionIntent::new(
            ActionId::from_raw(self.next),
            actor,
            ActionRecord::new::<A>(serde_json::to_vec(action).expect("encodes")),
            t(at),
        );
        self.next += 1;
        if let Some(target) = target {
            intent = intent.with_target(target);
        }
        let done = self.world.dispatch(&intent, t(at)).expect("answers");
        facts.extend(done.events().iter().cloned());
        (done.result().clone(), facts)
    }

    /// `speaker` says hello to `listener` at `at`: the answer.
    fn talk(&mut self, speaker: usize, listener: usize, at: i64) -> ActionResult {
        let talk = Talk::new(Utterance::new("hello").expect("words"));
        self.act(self.people[speaker], Some(self.people[listener]), &talk, at)
            .0
    }

    fn vote(&mut self, ballot: u32, at: i64) {
        let vote = Vote::new(BallotId::new(ballot), Choice::Yes);
        let (result, _) = self.act(self.people[0], None, &vote, at);
        assert!(
            matches!(result, ActionResult::Accepted { .. }),
            "{result:?}"
        );
    }

    /// Whether `speaker` is offered `talk` to `listener` as available now.
    fn offered(&self, speaker: usize, listener: usize) -> bool {
        let observation = mineworld_presence::observe(
            &self.world,
            self.people[speaker],
            self.world.now(),
            &PROVIDERS,
        );
        observation.affordances().iter().any(|affordance| {
            *affordance.action_type() == Talk::ACTION_TYPE
                && affordance.target() == Some(self.people[listener])
                && affordance.is_available()
        })
    }
}

fn accepted(result: &ActionResult) -> bool {
    matches!(result, ActionResult::Accepted { .. })
}

fn count<E: Event>(facts: &[EventEnvelope]) -> usize {
    facts
        .iter()
        .filter(|fact| *fact.event_type() == E::EVENT_TYPE)
        .count()
}

/// Enacted: talk in the café refused (`PermissionDenied`) and not offered; talk in the park unchanged.
/// Repealed: café talk again. Before any enactment: café talk as in a world without the rule.
#[test]
fn a_provision_forbids_talk_in_the_cafe_only_while_it_is_in_force() {
    let mut town = town(QUIET, BALLOTS, false).expect("begins");
    assert!(accepted(&town.talk(0, 1, HOUR)), "before the enactment");
    town.vote(1, 2 * HOUR + MINUTE);
    let (_, facts) = town.act(
        town.people[2],
        Some(town.people[3]),
        &Talk::new(Utterance::new("hi").expect("w")),
        2 * HOUR + 20 * MINUTE,
    );
    assert_eq!(
        count::<ProvisionApplied>(&facts),
        1,
        "answered once, at the closing"
    );
    assert_eq!(
        town.talk(0, 1, 3 * HOUR),
        ActionResult::Rejected(Rejection::PermissionDenied)
    );
    assert!(
        !town.offered(0, 1),
        "not offered in the café while it holds"
    );
    assert!(
        accepted(&town.talk(2, 3, 3 * HOUR + MINUTE)),
        "the park is unaffected"
    );
    // Once the line has been said (1 s, CC-d), talk is offered again.
    let _ = town
        .world
        .advance_to(t(3 * HOUR + MINUTE + 1))
        .expect("advances");
    assert!(town.offered(2, 3));
    town.vote(2, 4 * HOUR + MINUTE);
    let (_, facts) = town.act(
        town.people[2],
        Some(town.people[3]),
        &Talk::new(Utterance::new("hi").expect("w")),
        4 * HOUR + 20 * MINUTE,
    );
    assert_eq!(count::<ProvisionLifted>(&facts), 1);
    assert!(
        accepted(&town.talk(0, 1, 5 * HOUR)),
        "repealed: café talk again"
    );
    let _ = town.world.advance_to(t(5 * HOUR + 1)).expect("advances");
    assert!(town.offered(0, 1));
}

/// A1-N1: a request at the enactment's instant, sequenced after the applying fact, is refused; one at the
/// repeal's instant, after the lifting fact, is admitted.
#[test]
fn a_request_at_the_changing_instant_is_judged_after_the_change() {
    let mut town = town(QUIET, BALLOTS, true).expect("begins");
    town.vote(1, 2 * HOUR + MINUTE);
    // The ballot closes at 02:15; `act` advances to the instant first, so the request comes after it.
    assert_eq!(
        town.talk(0, 1, 2 * HOUR + 15 * MINUTE),
        ActionResult::Rejected(Rejection::PermissionDenied)
    );
    town.vote(2, 4 * HOUR + MINUTE);
    assert!(accepted(&town.talk(0, 1, 4 * HOUR + 15 * MINUTE)));
}

/// In force at genesis (#769, copied): refused from the first instant, in either genesis order, and still
/// after a restart from a snapshot.
#[test]
fn a_provision_in_force_at_genesis_forbids_from_the_first_instant_and_survives_a_restart() {
    for section_first in [true, false] {
        let mut town = town(QUIET, IN_FORCE, section_first).expect("begins");
        assert_eq!(count::<ProvisionApplied>(&town.genesis), 1);
        assert_eq!(
            town.talk(0, 1, 1),
            ActionResult::Rejected(Rejection::PermissionDenied),
            "section first: {section_first}"
        );
        assert!(accepted(&town.talk(2, 3, 2)));
        let snapshot = town.world.snapshot().expect("a snapshot");
        let mut world = compose();
        world.restore(snapshot).expect("restores");
        town.world = world;
        assert_eq!(
            town.talk(0, 1, HOUR),
            ActionResult::Rejected(Rejection::PermissionDenied),
            "after the restart"
        );
    }
}

/// Without a `while:` rule, or with the provision never enacted, the town talks as before; a section
/// naming `while:` requires governance; an undeclared id is refused at genesis by name.
#[test]
fn no_use_means_no_change_and_an_undeclared_id_is_refused() {
    let mut plain = town(r#"{}"#, IN_FORCE, false).expect("begins");
    assert!(
        accepted(&plain.talk(0, 1, HOUR)),
        "no rule names the provision"
    );
    assert_eq!(count::<ProvisionApplied>(&plain.genesis), 0);
    let section: Section<ConversationSystem> =
        Section::deserialize(&mut serde_json::Deserializer::from_str(QUIET)).expect("decodes");
    assert_eq!(
        <ConversationSystem as InteractionSection>::requires(&section),
        [GovernanceSystem::ID]
    );
    let typo = QUIET.replace("cafe-quiet", "cafe-quite");
    match town(&typo, BALLOTS, true) {
        Err(KernelError::InvalidGenesisContent { system, code, .. }) => {
            assert_eq!((system, code), (ConversationSystem::ID, WHILE_UNDECLARED));
        }
        Err(other) => panic!("{other:?}"),
        Ok(_) => panic!("accepted an undeclared id"),
    }
    // A spoke in the café before any enactment is the same as in a world without the entry.
    let mut ruled = town(QUIET, BALLOTS, false).expect("begins");
    let mut unruled = town(r#"{}"#, BALLOTS, false).expect("begins");
    assert_eq!(ruled.talk(0, 1, HOUR), unruled.talk(0, 1, HOUR));
    let _ = Spoke::EVENT_TYPE;
}

/// A parameter under `while:` (review N1): `range` narrowed to 500 mm while `cafe-quiet` holds, so Alice and
/// Bob, 900 mm apart, are too far to talk; restored when it is lifted.
#[test]
fn a_parameter_under_while_applies_only_while_the_provision_holds() {
    let narrow = r#"{ "parameters": [ { "while": "cafe-quiet", "range": 500 } ] }"#;
    let mut town = town(narrow, BALLOTS, false).expect("begins");
    assert!(accepted(&town.talk(0, 1, HOUR)), "the default range first");
    town.vote(1, 2 * HOUR + MINUTE);
    assert_eq!(
        town.talk(0, 1, 3 * HOUR),
        ActionResult::Rejected(Rejection::TooFarAway),
        "500 mm while it holds"
    );
    town.vote(2, 4 * HOUR + MINUTE);
    assert!(
        accepted(&town.talk(0, 1, 5 * HOUR)),
        "lifted: the default again"
    );
}

/// CC-a D-10 (red-team re-check of #815, C1): taking leave is never forbidden, but a farewell's last line is
/// speech. With talk forbidden mid-conversation by a Provision, a farewell with words is refused for talk's own
/// reason and states nothing; a wordless farewell is accepted, ends the conversation and parts the pair.
#[test]
fn a_talk_forbidding_provision_refuses_a_farewells_words_but_never_the_leave_taking() {
    let mut town = town(QUIET, BALLOTS, false).expect("begins");
    town.vote(1, 2 * HOUR + MINUTE);
    assert!(accepted(&town.talk(0, 1, 2 * HOUR + 12 * MINUTE)));
    assert!(accepted(&town.talk(1, 0, 2 * HOUR + 14 * MINUTE)));
    // The ballot closes at 02:15 and `act` advances to it first: the provision holds mid-conversation.
    let words = EndConversation::new(Some(Utterance::new("Bye, Bob").expect("words")));
    let (result, facts) = town.act(
        town.people[0],
        Some(town.people[1]),
        &words,
        2 * HOUR + 15 * MINUTE,
    );
    assert_eq!(
        count::<ProvisionApplied>(&facts),
        1,
        "the provision now holds"
    );
    assert_eq!(result, ActionResult::Rejected(Rejection::PermissionDenied));
    assert_eq!(
        count::<Spoke>(&facts) + count::<ConversationEnded>(&facts),
        0,
        "nothing said, nothing ended"
    );

    let (result, facts) = town.act(
        town.people[0],
        Some(town.people[1]),
        &EndConversation::new(None),
        2 * HOUR + 16 * MINUTE,
    );
    assert!(accepted(&result), "{result:?}");
    assert_eq!(count::<Spoke>(&facts), 0);
    let ended: Vec<ConversationEnded> = facts
        .iter()
        .filter(|fact| *fact.event_type() == ConversationEnded::EVENT_TYPE)
        .map(|fact| serde_json::from_slice(fact.payload().payload()).expect("decodes"))
        .collect();
    assert_eq!(ended.len(), 1);
    assert!(matches!(ended[0].how(), Closing::Farewell { .. }));
    // Parted, and forbidden: the Interaction List's refusal comes first, as before.
    assert_eq!(
        town.talk(1, 0, 2 * HOUR + 17 * MINUTE),
        ActionResult::Rejected(Rejection::PermissionDenied)
    );
}

/// CC-a (red-team re-check of #815, nit): `end-conversation` is not an action of the section, so a rule naming
/// it — under a Provision or not — is refused at load.
#[test]
fn a_rule_naming_end_conversation_is_refused_at_load_with_or_without_a_provision() {
    for rule in [
        r#"{ "regions": { "cafe": { "rules": [
            { "action": "end-conversation", "effect": "forbid", "while": "cafe-quiet" } ] } } }"#,
        r#"{ "rules": [ { "action": "end-conversation", "effect": "forbid" } ] }"#,
    ] {
        let refused = Section::<ConversationSystem>::deserialize(
            &mut serde_json::Deserializer::from_str(rule),
        )
        .map_err(|error| error.to_string())
        .and_then(|section| {
            interactions::resolve(&section, &serde_json::from_str("[]").expect("no classes"))
                .map(|_| ())
                .map_err(|refusal| format!("{refusal:?}"))
        });
        assert!(refused.is_err(), "{rule}");
    }
}

/// G20-B (`ARC-385`): a provision the author's schedule enacts at 02:00 and repeals at 04:00, with no ballot,
/// is answered as a ballot's: café talk refused between, allowed after.
#[test]
fn a_scheduled_change_is_answered_as_a_ballots() {
    let scheduled = r#"{ "provisions": { "cafe-quiet": { "quorum": 1, "pass_permille": 501,
        "voting_minutes": 15 } },
      "scheduled": [ { "provision": "cafe-quiet", "change": "enact", "day": 0, "at": "02:00" },
                     { "provision": "cafe-quiet", "change": "repeal", "day": 0, "at": "04:00" } ] }"#;
    let mut town = town(QUIET, scheduled, false).expect("begins");
    assert!(accepted(&town.talk(0, 1, HOUR)));
    assert_eq!(
        town.talk(0, 1, 2 * HOUR),
        ActionResult::Rejected(Rejection::PermissionDenied),
        "at the scheduled instant, after the change"
    );
    assert!(accepted(&town.talk(0, 1, 4 * HOUR)), "repealed at 04:00");
}

/// PR BT-a (`ARC-412`): a provision only `conversation` is tied to. It has no words for the change yet, so a voter is told
/// that there is one, not that no rule is tied to it, and not "also".
#[test]
fn a_ballot_only_conversation_answers_says_that_something_is_not_described() {
    mineworld_governance::register_effects(vec![Box::new(ConversationSystem)]);
    let shown = BALLOTS.replace("\"quorum\": 1", "\"quorum\": 1, \"show_effects\": true");
    let mut town = town(QUIET, &shown, false).expect("begins");
    let _ = town
        .world
        .advance_to(t(2 * HOUR + MINUTE))
        .expect("advances");
    let alice = town.people[0];
    let ballots = GovernanceSystem
        .discloses(&town.world.read(), alice, alice)
        .into_iter()
        .find(|record| record.component_type().as_str() == "ballots")
        .expect("an open ballot");
    assert_eq!(
        ballots.payload()[0]["effects"],
        serde_json::json!([{ "text": "It changes rules that are not described here.", "refs": [] }])
    );
}
