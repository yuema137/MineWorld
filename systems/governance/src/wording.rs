//! How this pack words its facts and its offers for one observer (`docs/DECISIONS.md` `ARC-396`; PR FR-1 C4).
//!
//! ```text
//! ballot-opened        Ballot 1 is open until {0}: enact the provision "Fines for lateness".   (I proposed it.)
//! ballot-passed-over   A scheduled ballot to enact "…" did not open: one was already open.
//! voted                I voted yes on ballot 1.  /  {0} voted on ballot 1.
//! ballot-closed        Ballot 1 closed: enact "…" passed, 3 for, 0 against.
//! provision-enacted    The provision "Fines for lateness" is in force from {0}, enacted by ballot 1.  [rule]
//! provision-repealed   The provision "…" is no longer in force from {0}, repealed by ballot 1.       [rule]
//!                      Without a ballot (a scheduled change, `ARC-385`) both sentences end at the instant.
//! scheduled-change-passed-over   The provision "…" was to come into force at {0}, but it already was in force.
//! vote (offer)         vote yes on ballot 1: enact "Fines for lateness"
//! propose (offer)      propose a ballot to enact "Fines for lateness"
//! ```
//!
//! A provision is named by its title, or by its id where the world gives none — the governance record's own words,
//! the same for every observer, so they are written into the text (they are not a name a reader learns). Every
//! sentence states what happened and nothing more (I-FR-8). The tally is the ballot's, stated by `ballot-closed`;
//! `provision-enacted` names the ballot that decided it.

use mineworld_contracts::{
    Affordance, EntityId, EntityRole, EventEnvelope, EventRecord, Wording, WordingRef, WordingRule,
};
use mineworld_kernel::WorldRead;
use mineworld_sdk::wording::words;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::action::{Propose, Vote};
use crate::event::{
    BallotClosed, BallotOpened, BallotPassedOver, NoChange, ProvisionEnacted, ProvisionRepealed,
    ScheduledChangePassedOver, Voted,
};
use crate::ids::{BallotId, Change, Choice, Outcome, ProvisionId};
use crate::rules;

pub(crate) fn decode<E: mineworld_contracts::Event + DeserializeOwned>(
    record: &EventRecord,
) -> Option<E> {
    serde_json::from_slice(record.payload_for::<E>().ok()?).ok()
}

/// The provision as its record names it: `the provision "Fines for lateness"`, or by its id without a title.
pub(crate) fn named(world: &WorldRead<'_>, provision: &ProvisionId) -> String {
    title(world, provision).map_or_else(
        || format!("the provision {provision}"),
        |title| format!("the provision \"{title}\""),
    )
}

/// A provision's title, when the world gives one: what another pack names a provision by when it words a fact the
/// provision caused (employment's deduction, `ARC-396`). `None` without governance configured.
pub fn title(world: &WorldRead<'_>, provision: &ProvisionId) -> Option<String> {
    let (_, state) = rules::provisions(world).ok().flatten()?;
    state
        .configuration()
        .provision(provision)
        .and_then(|declared| declared.title.clone())
}

/// The rule a provision fact concerns, for the reader's parenthesis and for a researcher's join.
fn rule(world: &WorldRead<'_>, provision: &ProvisionId) -> WordingRule {
    WordingRule {
        provision: provision.as_str().to_owned(),
        title: title(world, provision).unwrap_or_else(|| provision.as_str().to_owned()),
    }
}

pub(crate) const fn change(change: Change) -> &'static str {
    match change {
        Change::Enact => "enact",
        Change::Repeal => "repeal",
    }
}

pub(crate) const fn choice(choice: Choice) -> &'static str {
    match choice {
        Choice::Yes => "yes",
        Choice::No => "no",
    }
}

pub(crate) const fn outcome(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Passed => "passed",
        Outcome::Failed => "failed",
        Outcome::NoQuorum => "did not reach its quorum",
    }
}

fn person(id: EntityId) -> WordingRef {
    WordingRef::Entity {
        id,
        role: EntityRole::Person,
    }
}

/// This pack's wording of `fact` for `observer`, or `None` for a kind it does not word.
pub(crate) fn fact(
    fact: &EventEnvelope,
    observer: EntityId,
    world: &WorldRead<'_>,
) -> Option<Wording> {
    let record = fact.payload();
    match fact.event_type().as_str() {
        "ballot-opened" => {
            let opened: BallotOpened = decode(record)?;
            let mut text = format!(
                "Ballot {} is open until {{0}}: {} {}.",
                opened.ballot().get(),
                change(opened.change()),
                named(world, opened.provision())
            );
            let mut refs = vec![WordingRef::Instant(opened.closes_at())];
            match opened.proposer() {
                Some(proposer) if proposer.entity_id() == observer => {
                    text.push_str(" I proposed it.")
                }
                Some(proposer) => {
                    text.push_str(" {1} proposed it.");
                    refs.push(person(proposer.entity_id()));
                }
                None => {}
            }
            words(text, refs)
        }
        "ballot-passed-over" => {
            let passed: BallotPassedOver = decode(record)?;
            let why = match passed.reason() {
                crate::event::PassOver::AlreadyOpen => "a ballot on it was already open",
                crate::event::PassOver::ChangeNotApplicable => "that change no longer applied",
            };
            words(
                format!(
                    "A scheduled ballot to {} {} did not open: {why}.",
                    change(passed.change()),
                    named(world, passed.provision())
                ),
                vec![],
            )
        }
        "voted" => {
            let voted: Voted = decode(record)?;
            if voted.voter().entity_id() == observer {
                words(
                    format!(
                        "I voted {} on ballot {}.",
                        choice(voted.choice()),
                        voted.ballot().get()
                    ),
                    vec![],
                )
            } else {
                words(
                    format!("{{0}} voted on ballot {}.", voted.ballot().get()),
                    vec![person(voted.voter().entity_id())],
                )
            }
        }
        "ballot-closed" => {
            let closed: BallotClosed = decode(record)?;
            words(
                format!(
                    "Ballot {} closed: {} {} {}, {} for, {} against.",
                    closed.ballot().get(),
                    change(closed.change()),
                    named(world, closed.provision()),
                    outcome(closed.outcome()),
                    closed.yes(),
                    closed.no()
                ),
                vec![],
            )
        }
        "provision-enacted" => {
            let enacted: ProvisionEnacted = decode(record)?;
            let changed = &enacted.0;
            let provision = changed.provision();
            let text = format!(
                "{} is in force from {{0}}{}.",
                capitalised(&named(world, provision)),
                by_ballot("enacted", changed.ballot())
            );
            words(text, vec![WordingRef::Instant(fact.at())])?
                .with_rule(rule(world, provision))
                .ok()
        }
        "provision-repealed" => {
            let repealed: ProvisionRepealed = decode(record)?;
            let changed = &repealed.0;
            let provision = changed.provision();
            let text = format!(
                "{} is no longer in force from {{0}}{}.",
                capitalised(&named(world, provision)),
                by_ballot("repealed", changed.ballot())
            );
            words(text, vec![WordingRef::Instant(fact.at())])?
                .with_rule(rule(world, provision))
                .ok()
        }
        "scheduled-change-passed-over" => {
            let passed: ScheduledChangePassedOver = decode(record)?;
            let what = match passed.reason() {
                NoChange::AlreadyInForce => {
                    "was to come into force at {0}, but it already was in force"
                }
                NoChange::NotInForce => "was to end at {0}, but it was not in force",
            };
            words(
                format!("{} {what}.", capitalised(&named(world, passed.provision()))),
                vec![WordingRef::Instant(fact.at())],
            )
        }
        _ => None,
    }
}

/// `, enacted by ballot 1`, or nothing for a change that no ballot made: the reader learns that the provision holds,
/// and no vote is claimed.
pub(crate) fn by_ballot(verb: &str, ballot: Option<BallotId>) -> String {
    ballot.map_or_else(String::new, |ballot| {
        format!(", {verb} by ballot {}", ballot.get())
    })
}

pub(crate) fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// This pack's wording of a `vote` or `propose` offer: what the act chooses, from its payload.
pub(crate) fn offer(offer: &Affordance<Value>, world: &WorldRead<'_>) -> Option<Wording> {
    let payload = offer.payload()?.clone();
    match offer.action_type().as_str() {
        "vote" => {
            let vote: Vote = serde_json::from_value(payload).ok()?;
            let (_, ballot) = rules::ballot(world, vote.ballot())?;
            words(
                format!(
                    "vote {} on ballot {}: {} {}",
                    choice(vote.choice()),
                    vote.ballot().get(),
                    change(ballot.change()),
                    named(world, ballot.provision())
                ),
                vec![],
            )
        }
        "propose" => {
            let propose: Propose = serde_json::from_value(payload).ok()?;
            words(
                format!(
                    "propose a ballot to {} {}",
                    change(propose.change()),
                    named(world, propose.provision())
                ),
                vec![],
            )
        }
        _ => None,
    }
}

/// One sample per worded kind, for the installed set's wording gate (I-FR-6): a world with this pack and two
/// people, Ada (the actor) and Ben (another perceiver). No governance is configured, so a provision is named by
/// its id.
pub(crate) fn samples() -> Vec<mineworld_sdk::wording::WordingSample> {
    use crate::event::{PassOver, ProvisionChanged};

    let fines = || ProvisionId::new("lateness-fines").expect("a provision id");
    let ballot = BallotId::FIRST;
    let at = mineworld_contracts::WorldTime::from_seconds(9 * 3_600 + 1_800);
    vec![
        sample(
            |ada| BallotOpened::new(ballot, fines(), Change::Enact, at, Some(ada)),
            true,
            true,
        ),
        sample(
            |_| BallotPassedOver::new(fines(), Change::Enact, 0, PassOver::AlreadyOpen),
            false,
            false,
        ),
        sample(|ada| Voted::new(ballot, ada, Choice::Yes), true, true),
        sample(
            |_| BallotClosed::new(ballot, fines(), Change::Enact, (3, 0), Outcome::Passed),
            false,
            false,
        ),
        sample(
            |_| ProvisionEnacted(ProvisionChanged::by_ballot(fines(), ballot)),
            false,
            false,
        ),
        sample(
            |_| ProvisionRepealed(ProvisionChanged::by_ballot(fines(), ballot)),
            false,
            false,
        ),
        sample(
            |_| ProvisionEnacted(ProvisionChanged::by_schedule(fines())),
            false,
            false,
        ),
        sample(
            |_| ProvisionRepealed(ProvisionChanged::by_schedule(fines())),
            false,
            false,
        ),
        sample(
            |_| ScheduledChangePassedOver::new(fines(), Change::Enact, 0, NoChange::AlreadyInForce),
            false,
            false,
        ),
        sample(
            |_| ScheduledChangePassedOver::new(fines(), Change::Repeal, 0, NoChange::NotInForce),
            false,
            false,
        ),
    ]
}

/// A world with this pack, Ada and Ben; the fact `make(ada)`, public, about Ada when `about_ada`.
fn sample<E: mineworld_contracts::Event + serde::Serialize>(
    make: impl FnOnce(mineworld_contracts::PersonId) -> E,
    about_ada: bool,
    perspectives_differ: bool,
) -> mineworld_sdk::wording::WordingSample {
    use mineworld_contracts::{EntityKey, EntityType, PersonId, Visibility, WorldTime};

    let mut world = mineworld_kernel::World::new();
    world
        .install(crate::system::GovernanceSystem)
        .expect("governance installs");
    let mut person = |key: &str| {
        world
            .create_entity(EntityKey::new(key).expect("a key"), EntityType::Person)
            .expect("a person")
    };
    let (ada, ben) = (person("ada"), person("ben"));
    let event = make(PersonId::new(ada, EntityType::Person).expect("a person id"));
    let about = if about_ada { vec![ada] } else { Vec::new() };
    let fact = mineworld_sdk::wording::sample_fact::<E>(
        crate::system::encode(&event),
        WorldTime::from_seconds(9 * 3_600 + 1_800),
        Visibility::Public,
        about.clone(),
        about,
    );
    mineworld_sdk::wording::WordingSample {
        world,
        fact,
        actor: ada,
        other: ben,
        perspectives_differ,
    }
}
