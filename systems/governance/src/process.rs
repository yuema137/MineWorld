//! This pack's state, kept in Processes and changed only by its own reductions and wakes
//! (`pr-gov-a-provisions.md` §3.1).
//!
//! ```text
//! provisions   one, from governance-configured: the configuration, what is in force, the open ballots,
//!              the next ballot number and the next scheduled ballot; due at that ballot's opening
//! ballot       one per open ballot, from ballot-opened: tallies and who voted; due at closes_at
//! ```

use std::collections::{BTreeMap, BTreeSet};

use mineworld_contracts::{EntityId, PersonId, ProcessTypeId, WorldTime};
use mineworld_kernel::ProcessKind;
use serde::{Deserialize, Serialize};

use crate::event::GovernanceConfigured;
use crate::ids::{BallotId, Change, Choice, ProvisionId};
use crate::system::GovernanceSystem;

/// The kind of process the world's provisions are, owned — as a type — by [`GovernanceSystem`].
pub struct ProvisionsProcess;

impl ProcessKind for ProvisionsProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("provisions");
    type Owner = GovernanceSystem;
}

/// The kind of process an open ballot is.
pub struct BallotProcess;

impl ProcessKind for BallotProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("ballot");
    type Owner = GovernanceSystem;
}

/// The provisions process's state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvisionsState {
    configured: GovernanceConfigured,
    in_force: BTreeSet<ProvisionId>,
    open: BTreeMap<ProvisionId, BallotId>,
    next_ballot: BallotId,
    next_scheduled: usize,
    /// The index of the next scheduled ballot-free change not yet due (`ARC-385`).
    #[serde(default)]
    next_change: usize,
}

impl ProvisionsState {
    /// The state at genesis: the provisions the file puts in force, nothing open.
    pub fn configured(configured: GovernanceConfigured) -> Self {
        let in_force = configured
            .provisions()
            .iter()
            .filter(|provision| provision.in_force)
            .map(|provision| provision.id.clone())
            .collect();
        Self {
            configured,
            in_force,
            open: BTreeMap::new(),
            next_ballot: BallotId::FIRST,
            next_scheduled: 0,
            next_change: 0,
        }
    }

    /// The configuration.
    pub const fn configuration(&self) -> &GovernanceConfigured {
        &self.configured
    }

    /// Whether `provision` is in force.
    pub fn in_force(&self, provision: &ProvisionId) -> bool {
        self.in_force.contains(provision)
    }

    /// The open ballot on `provision`, if any.
    pub fn open(&self, provision: &ProvisionId) -> Option<BallotId> {
        self.open.get(provision).copied()
    }

    /// The number the next ballot opened takes.
    pub const fn next_ballot(&self) -> BallotId {
        self.next_ballot
    }

    /// The index of the next scheduled ballot not yet due.
    pub const fn next_scheduled(&self) -> usize {
        self.next_scheduled
    }

    /// When the next scheduled ballot not yet due opens, if any.
    pub fn next_opening(&self) -> Option<WorldTime> {
        self.configured
            .ballots()
            .get(self.next_scheduled)
            .map(|ballot| ballot.opens_at)
    }

    /// The index of the next scheduled ballot-free change not yet due.
    pub const fn next_change(&self) -> usize {
        self.next_change
    }

    /// When the process is next due: the earlier of the next scheduled ballot's opening and the next
    /// scheduled change, if any.
    pub fn next_wake(&self) -> Option<WorldTime> {
        let change = self
            .configured
            .scheduled()
            .get(self.next_change)
            .map(|change| change.at);
        match (self.next_opening(), change) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// The state with the scheduled changes before `index` applied.
    #[must_use]
    pub fn changed_through(mut self, index: usize) -> Self {
        self.next_change = index;
        self
    }

    /// The state with the scheduled ballots before `index` passed.
    #[must_use]
    pub fn scheduled_through(mut self, index: usize) -> Self {
        self.next_scheduled = index;
        self
    }

    /// The state with `ballot` open on `provision`.
    #[must_use]
    pub fn opened(mut self, provision: ProvisionId, ballot: BallotId) -> Self {
        self.next_ballot = self.next_ballot.max(ballot.next());
        self.open.insert(provision, ballot);
        self
    }

    /// The state with the ballot on `provision` closed.
    #[must_use]
    pub fn closed(mut self, provision: &ProvisionId) -> Self {
        self.open.remove(provision);
        self
    }

    /// The state with `provision` put in force (`true`) or taken out.
    #[must_use]
    pub fn changed(mut self, provision: &ProvisionId, in_force: bool) -> Self {
        if in_force {
            self.in_force.insert(provision.clone());
        } else {
            self.in_force.remove(provision);
        }
        self
    }
}

/// An open ballot's state: what it asks, when it closes, and the votes so far.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BallotState {
    ballot: BallotId,
    provision: ProvisionId,
    change: Change,
    closes_at: WorldTime,
    proposer: Option<PersonId>,
    yes: u32,
    no: u32,
    voters: BTreeSet<EntityId>,
}

impl BallotState {
    /// Ballot `ballot` just opened, with no vote.
    pub const fn opened(
        ballot: BallotId,
        provision: ProvisionId,
        change: Change,
        closes_at: WorldTime,
        proposer: Option<PersonId>,
    ) -> Self {
        Self {
            ballot,
            provision,
            change,
            closes_at,
            proposer,
            yes: 0,
            no: 0,
            voters: BTreeSet::new(),
        }
    }

    /// Its number.
    pub const fn ballot(&self) -> BallotId {
        self.ballot
    }

    /// The provision.
    pub const fn provision(&self) -> &ProvisionId {
        &self.provision
    }

    /// What it asks.
    pub const fn change(&self) -> Change {
        self.change
    }

    /// When it closes.
    pub const fn closes_at(&self) -> WorldTime {
        self.closes_at
    }

    /// The tallies: yes, no.
    pub const fn tallies(&self) -> (u32, u32) {
        (self.yes, self.no)
    }

    /// Whether `person` has voted.
    pub fn has_voted(&self, person: EntityId) -> bool {
        self.voters.contains(&person)
    }

    /// The state with `voter`'s `choice` counted.
    #[must_use]
    pub fn with_vote(mut self, voter: EntityId, choice: Choice) -> Self {
        if self.voters.insert(voter) {
            match choice {
                Choice::Yes => self.yes = self.yes.saturating_add(1),
                Choice::No => self.no = self.no.saturating_add(1),
            }
        }
        self
    }
}
