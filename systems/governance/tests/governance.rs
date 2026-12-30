//! A ballot through a world built by the real World Pack loader (`pr-gov-a-provisions.md` §3.1, C3):
//! each outcome with exact tallies, the secret ballot, every refusal writing nothing, a repeal after an
//! enactment, and what is offered and disclosed.

mod support;

use mineworld_contracts::{Action, ActionResult, Rejection, Visibility};
use mineworld_governance::{
    ALREADY_VOTED, BALLOT_OPEN, BallotClosed, BallotId, BallotOpened, Change, Choice,
    GovernanceSystem, Outcome, PROVISION_IN_FORCE, Propose, ProvisionEnacted, ProvisionId,
    ProvisionRepealed, Vote, Voted,
};
use mineworld_kernel::System;
use support::{HOUR, MINUTE, Town, file, of, rejected};

const OPENS: i64 = HOUR;
const CLOSES: i64 = HOUR + 60 * MINUTE;

fn fines() -> ProvisionId {
    ProvisionId::new("fines").expect("an id")
}

/// A vote and a proposal count as the person's voice and as nothing else (`ARC-407`): these two, and no other act.
#[test]
fn a_vote_and_a_proposal_are_the_acts_of_own_will() {
    assert_eq!(
        GovernanceSystem.own_will().acts(),
        [Vote::ACTION_TYPE, Propose::ACTION_TYPE]
    );
}

/// The one closing of ballot 1: its tallies and outcome.
fn closed(town: &Town) -> (u32, u32, Outcome) {
    let closings = of::<BallotClosed>(&town.facts);
    assert_eq!(closings.len(), 1, "one ballot closed");
    let (envelope, closed) = &closings[0];
    assert_eq!(envelope.at().seconds(), CLOSES, "it closed at closes_at");
    assert_eq!(*envelope.visibility(), Visibility::Public);
    (closed.yes(), closed.no(), closed.outcome())
}

/// Runs a ballot with these votes (in order, a minute apart) and returns the town after it closed.
fn ballot(name: &str, quorum: u32, permille: u32, votes: &[(&str, Choice)]) -> Town {
    let mut town = Town::begun(name, &file(quorum, permille, ""));
    for (index, (who, choice)) in votes.iter().enumerate() {
        let at = OPENS + 60 * (i64::try_from(index).expect("small") + 1);
        let result = town.vote(who, *choice, at);
        assert!(
            matches!(result, ActionResult::Accepted { .. }),
            "{who}: {result:?}"
        );
    }
    town.advance(CLOSES + HOUR);
    town
}

#[test]
fn a_ballot_passes_fails_and_fails_on_quorum_with_exact_tallies() {
    let passed = ballot(
        "gov-passes",
        3,
        501,
        &[
            ("ada", Choice::Yes),
            ("bo", Choice::Yes),
            ("cy", Choice::No),
        ],
    );
    assert_eq!(closed(&passed), (2, 1, Outcome::Passed));
    let enacted = of::<ProvisionEnacted>(&passed.facts);
    assert_eq!(enacted.len(), 1);
    let closing = of::<BallotClosed>(&passed.facts)[0].0.id();
    assert_eq!(
        enacted[0].0.caused_by(),
        &mineworld_contracts::Causation::Event(closing),
        "the enactment is caused by the closing"
    );
    assert_eq!(enacted[0].1.0.provision(), &fines());

    let failed = ballot(
        "gov-fails",
        3,
        501,
        &[("ada", Choice::Yes), ("bo", Choice::No), ("cy", Choice::No)],
    );
    assert_eq!(closed(&failed), (1, 2, Outcome::Failed));
    assert!(of::<ProvisionEnacted>(&failed.facts).is_empty());

    let short = ballot(
        "gov-no-quorum",
        3,
        501,
        &[("ada", Choice::Yes), ("bo", Choice::Yes)],
    );
    assert_eq!(closed(&short), (2, 0, Outcome::NoQuorum));
    assert!(of::<ProvisionEnacted>(&short.facts).is_empty());
}

/// A tie at exactly the threshold passes: `yes × 1 000 ≥ pass_permille × cast` (a `>` fails this).
#[test]
fn a_tie_at_the_threshold_passes() {
    let tied = ballot(
        "gov-tie",
        4,
        500,
        &[
            ("ada", Choice::Yes),
            ("bo", Choice::No),
            ("cy", Choice::Yes),
            ("di", Choice::No),
        ],
    );
    assert_eq!(closed(&tied), (2, 2, Outcome::Passed));
    assert_eq!(of::<ProvisionEnacted>(&tied.facts).len(), 1);
}

/// `voted` reaches the voter alone; the opening and the closing are public.
#[test]
fn the_ballot_is_secret() {
    let town = ballot("gov-secret", 1, 501, &[("ada", Choice::No)]);
    let ada = town.id("ada");
    let votes = of::<Voted>(&town.facts);
    assert_eq!(votes.len(), 1);
    assert_eq!(
        *votes[0].0.visibility(),
        Visibility::Entities([ada].into_iter().collect())
    );
    assert_eq!(votes[0].1.choice(), Choice::No);
    let opened = of::<BallotOpened>(&town.facts);
    assert_eq!(opened.len(), 1);
    assert_eq!(*opened[0].0.visibility(), Visibility::Public);
    assert_eq!(opened[0].0.at().seconds(), OPENS);
    assert_eq!(opened[0].1.proposer(), None, "the author scheduled it");
}

/// Every refusal writes no fact: outside the electorate, a second vote, a vote once closed, a proposal
/// while a ballot is open, and a proposal whose change does not apply.
#[test]
fn every_refusal_writes_no_fact() {
    let mut town = Town::begun("gov-refusals", &file(1, 501, ""));
    let refused = |town: &mut Town, result: ActionResult, reason: Rejection, before: usize| {
        assert!(
            rejected(&result, &reason),
            "{result:?}, expected {reason:?}"
        );
        assert_eq!(town.facts.len(), before, "a refusal writes nothing");
    };
    town.advance(OPENS + 30);
    let before = town.facts.len();
    let result = town.vote("ed", Choice::Yes, OPENS + 60);
    refused(&mut town, result, Rejection::PermissionDenied, before);

    assert!(matches!(
        town.vote("ada", Choice::Yes, OPENS + 120),
        ActionResult::Accepted { .. }
    ));
    let before = town.facts.len();
    let result = town.vote("ada", Choice::No, OPENS + 180);
    let again = Rejection::System {
        code: ALREADY_VOTED,
        detail: Some("votes are final".to_owned()),
    };
    refused(&mut town, result, again, before);

    let before = town.facts.len();
    let result = town.propose("bo", &Propose::new(fines(), Change::Enact), OPENS + 240);
    let open = Rejection::System {
        code: BALLOT_OPEN,
        detail: Some(format!("ballot {} is open", BallotId::FIRST)),
    };
    refused(&mut town, result, open, before);

    town.advance(CLOSES + 60);
    assert_eq!(of::<ProvisionEnacted>(&town.facts).len(), 1);
    let before = town.facts.len();
    let result = town.vote("bo", Choice::Yes, CLOSES + 120);
    refused(&mut town, result, Rejection::NoSupportedInteraction, before);

    let before = town.facts.len();
    let result = town.propose("bo", &Propose::new(fines(), Change::Enact), CLOSES + 180);
    let in_force = Rejection::System {
        code: PROVISION_IN_FORCE,
        detail: Some("fines".to_owned()),
    };
    refused(&mut town, result, in_force, before);

    let before = town.facts.len();
    let result = town.propose("ed", &Propose::new(fines(), Change::Repeal), CLOSES + 240);
    refused(&mut town, result, Rejection::PermissionDenied, before);
}

/// Enacted by the scheduled ballot, then repealed by a ballot a resident proposes.
#[test]
fn a_provision_is_repealed_after_its_enactment() {
    let mut town = ballot("gov-repeal", 1, 501, &[("ada", Choice::Yes)]);
    assert_eq!(of::<ProvisionEnacted>(&town.facts).len(), 1);
    let at = CLOSES + 2 * HOUR;
    let result = town.propose("bo", &Propose::new(fines(), Change::Repeal), at);
    assert!(
        matches!(result, ActionResult::Accepted { .. }),
        "{result:?}"
    );
    let opened = of::<BallotOpened>(&town.facts);
    assert_eq!(opened.len(), 2);
    let second = opened[1].1.clone();
    assert_eq!(second.ballot(), BallotId::FIRST.next());
    assert_eq!(second.change(), Change::Repeal);
    assert_eq!(second.closes_at().seconds(), at + 60 * MINUTE);
    assert_eq!(
        second.proposer().map(|p| p.entity_id()),
        Some(town.id("bo"))
    );
    let vote = Vote::new(second.ballot(), Choice::Yes);
    assert!(matches!(
        town.act("cy", &vote, at + 60),
        ActionResult::Accepted { .. }
    ));
    town.advance(at + 2 * HOUR);
    let repealed = of::<ProvisionRepealed>(&town.facts);
    assert_eq!(repealed.len(), 1);
    assert_eq!(repealed[0].1.0.ballot(), Some(second.ballot()));
    assert_eq!(
        town.records("ada")["provisions"][0]["in_force"],
        serde_json::Value::Bool(false)
    );
}

/// What a voter is offered and told, before, during and after a ballot; nothing to a non-resident.
#[test]
fn offers_and_records_follow_the_ballot() {
    let mut town = Town::begun("gov-offers", &file(1, 501, ""));
    let types = |offers: Vec<(String, serde_json::Value)>| -> Vec<String> {
        offers.into_iter().map(|(kind, _)| kind).collect()
    };
    assert_eq!(types(town.offers("ada")), ["propose"]);
    assert!(
        town.offers("ed").is_empty(),
        "ed proposes and votes on nothing"
    );
    assert!(!town.records("ada").contains_key("ballots"));
    assert_eq!(
        town.records("ed")["provisions"][0]["provision"],
        serde_json::json!("fines"),
        "every Person is told the provisions"
    );

    town.advance(OPENS + 1);
    let offers = town.offers("ada");
    assert_eq!(
        offers,
        [
            (
                "vote".to_owned(),
                serde_json::json!({ "ballot": 1, "choice": "yes" })
            ),
            (
                "vote".to_owned(),
                serde_json::json!({ "ballot": 1, "choice": "no" })
            ),
        ]
    );
    assert_eq!(
        town.records("ada")["ballots"][0]["voted"],
        serde_json::json!(false)
    );
    assert!(!town.records("ed").contains_key("ballots"));

    assert!(matches!(
        town.vote("ada", Choice::Yes, OPENS + 60),
        ActionResult::Accepted { .. }
    ));
    assert!(
        town.offers("ada").is_empty(),
        "voted: nothing more to offer"
    );
    assert_eq!(
        town.records("ada")["ballots"][0]["voted"],
        serde_json::json!(true)
    );

    town.advance(CLOSES + 1);
    assert_eq!(
        town.offers("ada"),
        [(
            "propose".to_owned(),
            serde_json::json!({ "provision": "fines", "change": "repeal" })
        )]
    );
    assert_eq!(
        town.records("ada")["provisions"][0]["in_force"],
        serde_json::json!(true)
    );
}

/// A scheduled ballot that comes due and opens nothing says so, with its reason (D-GA-4): its provision
/// already has a proposed ballot open, or an earlier ballot failed so its change no longer applies.
#[test]
fn a_scheduled_ballot_that_opens_nothing_is_a_fact_with_its_reason() {
    use mineworld_governance::{BallotPassedOver, PassOver};

    let mut open = Town::begun("gov-passed-open", &file(1, 501, ""));
    let result = open.propose("ada", &Propose::new(fines(), Change::Enact), 30 * MINUTE);
    assert!(
        matches!(result, ActionResult::Accepted { .. }),
        "{result:?}"
    );
    open.advance(OPENS + 1);
    let passed = of::<BallotPassedOver>(&open.facts);
    assert_eq!(passed.len(), 1);
    assert_eq!(passed[0].0.at().seconds(), OPENS);
    assert_eq!(*passed[0].0.visibility(), Visibility::Public);
    assert_eq!(
        (
            passed[0].1.provision(),
            passed[0].1.entry(),
            passed[0].1.reason()
        ),
        (&fines(), 0, PassOver::AlreadyOpen)
    );
    assert_eq!(
        of::<BallotOpened>(&open.facts).len(),
        1,
        "only the proposed one"
    );

    let text = file(1, 501, "").replace(
        "ballots:\n",
        "ballots:\n  - { provision: fines, change: repeal, day: 0, at: \"03:00\" }\n",
    );
    let mut failed = Town::begun("gov-passed-failed", &text);
    failed.advance(4 * HOUR);
    assert_eq!(
        closed(&failed).2,
        Outcome::NoQuorum,
        "nobody voted on the enactment"
    );
    let passed = of::<BallotPassedOver>(&failed.facts);
    assert_eq!(passed.len(), 1);
    assert_eq!(passed[0].0.at().seconds(), 3 * HOUR);
    assert_eq!(
        (
            passed[0].1.change(),
            passed[0].1.entry(),
            passed[0].1.reason()
        ),
        (Change::Repeal, 0, PassOver::ChangeNotApplicable)
    );
}

/// `show_effects` (`ARC-412`): a voter is told that no rule is tied to the provision — this world has governance alone —
/// somebody outside the electorate gets no record, and nobody is told anything after the close.
#[test]
fn effects_are_shown_to_voters_while_the_ballot_is_open() {
    let shown = file(1, 501, "").replace("    quorum", "    show_effects: true\n    quorum");
    let mut town = Town::begun("gov-effects", &shown);
    town.advance(OPENS + 1);
    let told = serde_json::json!([{ "text": "No rule in this world is tied to it.", "refs": [] }]);
    assert_eq!(town.records("ada")["ballots"][0]["effects"], told);
    assert_eq!(town.records("bo")["ballots"][0]["effects"], told);
    assert!(!town.records("ed").contains_key("ballots"));
    town.advance(CLOSES + 1);
    assert!(!town.records("ada").contains_key("ballots"));
}

/// Unsaid, the key is nowhere: not in the configuration fact, so the world's digests stay, and not in the record.
#[test]
fn unsaid_effects_leave_no_trace() {
    use mineworld_governance::GovernanceConfigured;

    let configured = |text: &str| {
        let town = Town::begun("gov-no-effects", text);
        let (fact, _) = of::<GovernanceConfigured>(&town.facts)
            .into_iter()
            .next()
            .expect("configured");
        String::from_utf8(fact.payload().payload().to_vec()).expect("JSON")
    };
    let plain = file(1, 501, "");
    // The bytes this pack wrote before the key existed, so a save from then is read as it was and compares equal.
    assert_eq!(
        configured(&plain),
        r#"{"provisions":[{"id":"fines","title":"Fines for lateness","in_force":false,"electorate":{"tag":"resident"},"proposers":{"tag":"resident"},"quorum":1,"pass_permille":501,"voting_minutes":60}],"ballots":[{"provision":"fines","change":"enact","opens_at":3600,"entry":0}]}"#
    );
    assert!(
        configured(&plain.replace("    quorum", "    show_effects: true\n    quorum"))
            .contains("\"show_effects\":true")
    );
    let mut town = Town::begun("gov-no-effects-record", &plain);
    town.advance(OPENS + 1);
    assert!(town.records("ada")["ballots"][0].get("effects").is_none());
}
