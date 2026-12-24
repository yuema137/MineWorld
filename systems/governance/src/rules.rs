//! What a vote and a proposal may do, what the pack offers and discloses, all read from the world —
//! nothing here writes (`pr-gov-a-provisions.md` §3.1). The writes are `system.rs`'s.
//!
//! ```text
//! vote      open ballot (NoSupportedInteraction) → in its electorate (PermissionDenied)
//!           → not voted yet (already-voted)
//! propose   declared provision (NoSupportedInteraction) → a proposer (PermissionDenied)
//!           → no open ballot (ballot-open) → the change applies (provision-in-force | -not-in-force)
//! offers    vote yes and vote no per open ballot I may vote on; propose per provision I may propose
//! records   provisions to every Person; ballots to a Person who may vote on an open ballot
//! ```

use mineworld_contracts::{
    ActionIntent, ComponentRecord, EntityId, EntityType, ProcessId, Rejection,
};
use mineworld_kernel::{KernelError, Process, ProcessKind, SystemIdentity, WorldRead};
use mineworld_presence::Offer;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::action::{
    ALREADY_VOTED, ANYWHERE, BALLOT_OPEN, PROVISION_IN_FORCE, PROVISION_NOT_IN_FORCE, Propose, Vote,
};
use crate::component::{Ballots, Provisions, ShownBallot, ShownProvision};
use crate::configuration::{Provision, Selection};
use crate::ids::{BallotId, Change, Choice};
use crate::process::{BallotProcess, BallotState, ProvisionsProcess, ProvisionsState};
use crate::system::GovernanceSystem;

/// A process's state, read back as `P`'s.
fn state_of<P: ProcessKind, T: DeserializeOwned>(process: &Process) -> Result<T, KernelError> {
    serde_json::from_slice(process.state_for::<P>()?).map_err(|_| KernelError::ProcessNotRunning {
        process: process.id(),
    })
}

/// The world's provisions process and its state, if the world configures governance.
pub(crate) fn provisions(
    world: &WorldRead<'_>,
) -> Result<Option<(ProcessId, ProvisionsState)>, KernelError> {
    world
        .processes()
        .find(|process| {
            *process.owner() == GovernanceSystem::ID
                && *process.process_type() == ProvisionsProcess::PROCESS_TYPE
        })
        .map(|process| Ok((process.id(), state_of::<ProvisionsProcess, _>(process)?)))
        .transpose()
}

/// Every open ballot's process and state, in process order.
pub(crate) fn ballots(world: &WorldRead<'_>) -> Vec<(ProcessId, BallotState)> {
    world
        .processes()
        .filter(|process| {
            *process.owner() == GovernanceSystem::ID
                && *process.process_type() == BallotProcess::PROCESS_TYPE
        })
        .filter_map(|process| {
            state_of::<BallotProcess, BallotState>(process)
                .ok()
                .map(|state| (process.id(), state))
        })
        .collect()
}

/// The open ballot numbered `ballot`, if it is open.
pub(crate) fn ballot(world: &WorldRead<'_>, ballot: BallotId) -> Option<(ProcessId, BallotState)> {
    ballots(world)
        .into_iter()
        .find(|(_, state)| state.ballot() == ballot)
}

/// Whether `person` is a Person `selection` selects.
fn selects(world: &WorldRead<'_>, person: EntityId, selection: &Selection) -> bool {
    world.entity(person).is_some_and(|entity| {
        entity.entity_type() == EntityType::Person
            && selection
                .tag
                .as_ref()
                .is_none_or(|tag| entity.tags().contains(tag))
    })
}

/// Whether `person` may vote on a ballot on `provision`.
fn in_electorate(world: &WorldRead<'_>, person: EntityId, provision: &Provision) -> bool {
    selects(world, person, &provision.electorate)
}

/// Reads a request's payload as `A`; one that is not is a precondition the request failed.
pub(crate) fn read<A: mineworld_contracts::Action + DeserializeOwned>(
    intent: &ActionIntent,
) -> Result<A, Rejection> {
    let payload = intent
        .payload()
        .payload_for::<A>()
        .map_err(|_| Rejection::PreconditionFailed)?;
    serde_json::from_slice(payload).map_err(|_| Rejection::PreconditionFailed)
}

/// Whether `actor` may cast `vote` now: the ballot is open, the actor is in its electorate and has not
/// voted. Returns the ballot's state.
pub(crate) fn admit_vote(
    world: &WorldRead<'_>,
    actor: EntityId,
    vote: &Vote,
) -> Result<BallotState, Rejection> {
    let (_, open) = ballot(world, vote.ballot()).ok_or(Rejection::NoSupportedInteraction)?;
    let (_, state) = provisions(world)
        .ok()
        .flatten()
        .ok_or(Rejection::NoSupportedInteraction)?;
    let provision = state
        .configuration()
        .provision(open.provision())
        .ok_or(Rejection::NoSupportedInteraction)?;
    if !in_electorate(world, actor, provision) {
        return Err(Rejection::PermissionDenied);
    }
    if open.has_voted(actor) {
        return Err(refusal(ALREADY_VOTED, "votes are final"));
    }
    Ok(open)
}

/// Whether `actor` may make `proposal` now. Returns the provision's voting time, in seconds, and the
/// ballot number it takes.
pub(crate) fn admit_proposal(
    world: &WorldRead<'_>,
    actor: EntityId,
    proposal: &Propose,
) -> Result<(i64, BallotId), Rejection> {
    let (_, state) = provisions(world)
        .ok()
        .flatten()
        .ok_or(Rejection::NoSupportedInteraction)?;
    let provision = state
        .configuration()
        .provision(proposal.provision())
        .ok_or(Rejection::NoSupportedInteraction)?;
    if !selects(world, actor, &provision.proposers) {
        return Err(Rejection::PermissionDenied);
    }
    if let Some(open) = state.open(proposal.provision()) {
        return Err(refusal(BALLOT_OPEN, &format!("ballot {open} is open")));
    }
    let in_force = state.in_force(proposal.provision());
    if proposal.change() != Change::applying_to(in_force) {
        let code = if in_force {
            PROVISION_IN_FORCE
        } else {
            PROVISION_NOT_IN_FORCE
        };
        return Err(refusal(code, proposal.provision().as_str()));
    }
    Ok((provision.voting_seconds(), state.next_ballot()))
}

fn refusal(code: mineworld_contracts::RejectionCode, detail: &str) -> Rejection {
    Rejection::System {
        code,
        detail: Some(detail.to_owned()),
    }
}

/// The complete offers to `observer`: per open ballot they may vote on and have not, `vote yes` and
/// `vote no`, by ballot number; then per provision with no open ballot they may propose on, `propose`
/// with the change that applies, by id. Nothing to anybody else, and nothing targeted.
pub(crate) fn offers(world: &WorldRead<'_>, observer: EntityId) -> Vec<Offer> {
    let Ok(Some((_, state))) = provisions(world) else {
        return Vec::new();
    };
    let mut open = ballots(world);
    open.sort_by_key(|(_, ballot)| ballot.ballot());
    let mut offers = Vec::new();
    for (_, ballot) in &open {
        let eligible = state
            .configuration()
            .provision(ballot.provision())
            .is_some_and(|provision| in_electorate(world, observer, provision));
        if eligible && !ballot.has_voted(observer) {
            for choice in [Choice::Yes, Choice::No] {
                offers.push(
                    Offer::complete(&Vote::new(ballot.ballot(), choice), ANYWHERE)
                        .expect("a vote encodes"),
                );
            }
        }
    }
    for provision in state.configuration().provisions() {
        if state.open(&provision.id).is_none() && selects(world, observer, &provision.proposers) {
            let change = Change::applying_to(state.in_force(&provision.id));
            offers.push(
                Offer::complete(&Propose::new(provision.id.clone(), change), ANYWHERE)
                    .expect("a proposal encodes"),
            );
        }
    }
    offers
}

/// The records disclosed to `observer` about themself: `provisions` to every Person, `ballots` to a
/// Person who may vote on an open ballot. Nothing when the world configures no governance.
pub(crate) fn records(world: &WorldRead<'_>, observer: EntityId) -> Vec<ComponentRecord<Value>> {
    let Ok(Some((_, state))) = provisions(world) else {
        return Vec::new();
    };
    if world
        .entity(observer)
        .is_none_or(|entity| entity.entity_type() != EntityType::Person)
    {
        return Vec::new();
    }
    let shown: Vec<ShownProvision> = state
        .configuration()
        .provisions()
        .iter()
        .map(|provision| ShownProvision {
            provision: provision.id.clone(),
            title: provision.title.clone(),
            in_force: state.in_force(&provision.id),
        })
        .collect();
    let mut records = vec![ComponentRecord::new::<Provisions>(
        observer,
        to_value(&Provisions(shown)),
    )];
    let mut open: Vec<ShownBallot> = ballots(world)
        .into_iter()
        .filter(|(_, ballot)| {
            state
                .configuration()
                .provision(ballot.provision())
                .is_some_and(|provision| in_electorate(world, observer, provision))
        })
        .map(|(_, ballot)| ShownBallot {
            ballot: ballot.ballot(),
            provision: ballot.provision().clone(),
            change: ballot.change(),
            closes_at: ballot.closes_at(),
            voted: ballot.has_voted(observer),
            effects: if state
                .configuration()
                .provision(ballot.provision())
                .is_some_and(|provision| provision.show_effects)
            {
                crate::effects::lines(world, ballot.provision(), ballot.change())
            } else {
                Vec::new()
            },
        })
        .collect();
    open.sort_by_key(|ballot| ballot.ballot);
    if !open.is_empty() {
        records.push(ComponentRecord::new::<Ballots>(
            observer,
            to_value(&Ballots(open)),
        ));
    }
    records
}

/// A disclosed record as the self-describing value an observation carries.
fn to_value<T: serde::Serialize>(record: &T) -> Value {
    serde_json::to_value(record)
        .expect("this pack's records are JSON-representable by construction")
}
