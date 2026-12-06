//! The two actions this pack provides, both target-less and requiring nothing of space: a Person votes
//! and proposes from anywhere (`pr-gov-a-provisions.md` §3.1).

use mineworld_contracts::{Action, ActionTypeId, RejectionCode, SpatialRequirement, SystemId};
use mineworld_kernel::SystemIdentity;
use serde::{Deserialize, Serialize};

use crate::ids::{BallotId, Change, Choice, ProvisionId};
use crate::system::GovernanceSystem;

/// `vote { ballot, choice }`: one vote on an open ballot, final. Offered complete, twice (yes and no),
/// per open ballot to an eligible Person who has not voted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vote {
    ballot: BallotId,
    choice: Choice,
}

impl Action for Vote {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("vote");
    const OWNER: SystemId = GovernanceSystem::ID;
}

impl Vote {
    /// `choice` on `ballot`.
    pub const fn new(ballot: BallotId, choice: Choice) -> Self {
        Self { ballot, choice }
    }

    /// The ballot.
    pub const fn ballot(&self) -> BallotId {
        self.ballot
    }

    /// The choice.
    pub const fn choice(&self) -> Choice {
        self.choice
    }
}

/// `propose { provision, change }`: open a ballot on a provision now. Offered complete, once per
/// provision with no open ballot, with the change that applies, to a proposer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Propose {
    provision: ProvisionId,
    change: Change,
}

impl Action for Propose {
    const ACTION_TYPE: ActionTypeId = ActionTypeId::from_static("propose");
    const OWNER: SystemId = GovernanceSystem::ID;
}

impl Propose {
    /// A ballot asking `change` of `provision`.
    pub const fn new(provision: ProvisionId, change: Change) -> Self {
        Self { provision, change }
    }

    /// The provision.
    pub const fn provision(&self) -> &ProvisionId {
        &self.provision
    }

    /// What it asks.
    pub const fn change(&self) -> Change {
        self.change
    }
}

/// What a vote and a proposal require of space: nothing.
pub const ANYWHERE: SpatialRequirement = SpatialRequirement::NONE;

/// A second vote by the same Person on one ballot: votes are final (Q-GA-8).
pub const ALREADY_VOTED: RejectionCode = RejectionCode::from_static("already-voted");

/// A proposal on a provision that already has an open ballot.
pub const BALLOT_OPEN: RejectionCode = RejectionCode::from_static("ballot-open");

/// A proposal to enact a provision in force.
pub const PROVISION_IN_FORCE: RejectionCode = RejectionCode::from_static("provision-in-force");

/// A proposal to repeal a provision not in force.
pub const PROVISION_NOT_IN_FORCE: RejectionCode =
    RejectionCode::from_static("provision-not-in-force");
