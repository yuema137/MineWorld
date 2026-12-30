//! This pack's facts (`pr-gov-a-provisions.md` §3.1). Every one is the pack's own; another pack hears
//! `governance-configured`, `provision-enacted` and `provision-repealed` through these published types
//! and answers in its own facts (`ARC-88`'s pattern, `ARC-380`).
//!
//! ```text
//! governance-configured   genesis, the resolved file                                 SystemInternal
//! ballot-opened           { ballot, provision, change, closes_at, proposer? }        Public
//! ballot-passed-over      { provision, change, entry, reason }: a scheduled ballot    Public
//!                         that opened nothing (already-open | change-not-applicable)
//! voted                   { ballot, voter, choice }                                  the voter only
//! ballot-closed           { ballot, provision, change, yes, no, outcome }            Public
//! provision-enacted       { provision, ballot }, caused by ballot-closed             Public
//! provision-repealed      { provision, ballot }, caused by ballot-closed             Public
//! ```

use mineworld_contracts::{Event, EventSchemaVersion, EventTypeId, PersonId, SystemId, WorldTime};
use mineworld_kernel::SystemIdentity;
use serde::{Deserialize, Serialize};

use crate::configuration::{GovernanceConfiguration, Provision, Scheduled, ScheduledChange};
use crate::ids::{BallotId, Change, Choice, Outcome, ProvisionId};
use crate::system::GovernanceSystem;

macro_rules! governance_event {
    ($Type:ident, $id:literal) => {
        governance_event!($Type, $id, 1);
    };
    ($Type:ident, $id:literal, $version:literal) => {
        impl Event for $Type {
            const EVENT_TYPE: EventTypeId = EventTypeId::from_static($id);
            const OWNER: SystemId = GovernanceSystem::ID;
            const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new($version);
        }
    };
}

/// `governance-configured`: the world's provisions and scheduled ballots, stated once at genesis.
/// Published: an owner answering `while:` reads the declared provision ids from it (`ARC-380`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GovernanceConfigured {
    provisions: Vec<Provision>,
    ballots: Vec<Scheduled>,
    /// The scheduled ballot-free changes (`ARC-385`); absent from the encoding when there are none, so a file
    /// without `scheduled:` states the same bytes as before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    scheduled: Vec<ScheduledChange>,
}

governance_event!(GovernanceConfigured, "governance-configured");

impl GovernanceConfigured {
    /// What `configuration` states.
    pub fn of(configuration: &GovernanceConfiguration) -> Self {
        Self {
            provisions: configuration.provisions().to_vec(),
            ballots: configuration.ballots().to_vec(),
            scheduled: configuration.scheduled().to_vec(),
        }
    }

    /// The scheduled ballot-free changes, by instant then file order.
    pub fn scheduled(&self) -> &[ScheduledChange] {
        &self.scheduled
    }

    /// The provisions, by id.
    pub fn provisions(&self) -> &[Provision] {
        &self.provisions
    }

    /// The provision `id`.
    pub fn provision(&self, id: &ProvisionId) -> Option<&Provision> {
        self.provisions.iter().find(|provision| provision.id == *id)
    }

    /// The scheduled ballots, by opening instant.
    pub fn ballots(&self) -> &[Scheduled] {
        &self.ballots
    }
}

/// `ballot-opened`: a ballot on a provision is open until `closes_at`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BallotOpened {
    ballot: BallotId,
    provision: ProvisionId,
    change: Change,
    closes_at: WorldTime,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    proposer: Option<PersonId>,
}

governance_event!(BallotOpened, "ballot-opened");

impl BallotOpened {
    /// Ballot `ballot` on `provision`, asking `change`, open until `closes_at`, proposed by `proposer`
    /// or scheduled by the author.
    pub const fn new(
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

    /// Who proposed it; none when the author scheduled it.
    pub const fn proposer(&self) -> Option<PersonId> {
        self.proposer
    }
}

/// Why a scheduled ballot opened nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PassOver {
    /// Its provision already had an open ballot (one a Person proposed).
    AlreadyOpen,
    /// Its change no longer applied: an earlier ballot on the provision did not pass.
    ChangeNotApplicable,
}

/// `ballot-passed-over`: a ballot the author scheduled came due and opened nothing, and why. Public, as
/// `ballot-opened` would have been; caused by the provisions Process (D-GA-4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BallotPassedOver {
    provision: ProvisionId,
    change: Change,
    entry: usize,
    reason: PassOver,
}

governance_event!(BallotPassedOver, "ballot-passed-over");

impl BallotPassedOver {
    /// The scheduled ballot `ballots[entry]` on `provision`, asking `change`, passed over for `reason`.
    pub const fn new(
        provision: ProvisionId,
        change: Change,
        entry: usize,
        reason: PassOver,
    ) -> Self {
        Self {
            provision,
            change,
            entry,
            reason,
        }
    }

    /// The provision.
    pub const fn provision(&self) -> &ProvisionId {
        &self.provision
    }

    /// What it would have asked.
    pub const fn change(&self) -> Change {
        self.change
    }

    /// Its index in the file's `ballots:`.
    pub const fn entry(&self) -> usize {
        self.entry
    }

    /// Why.
    pub const fn reason(&self) -> PassOver {
        self.reason
    }
}

/// `voted`: one vote, final. Perceived by the voter alone (secret ballot, Q-GA-3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Voted {
    ballot: BallotId,
    voter: PersonId,
    choice: Choice,
}

governance_event!(Voted, "voted");

impl Voted {
    /// `voter` chose `choice` on `ballot`.
    pub const fn new(ballot: BallotId, voter: PersonId, choice: Choice) -> Self {
        Self {
            ballot,
            voter,
            choice,
        }
    }

    /// The ballot.
    pub const fn ballot(&self) -> BallotId {
        self.ballot
    }

    /// Who voted.
    pub const fn voter(&self) -> PersonId {
        self.voter
    }

    /// How.
    pub const fn choice(&self) -> Choice {
        self.choice
    }
}

/// `ballot-closed`: the tallies and the outcome. Public.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BallotClosed {
    ballot: BallotId,
    provision: ProvisionId,
    change: Change,
    yes: u32,
    no: u32,
    outcome: Outcome,
}

governance_event!(BallotClosed, "ballot-closed");

impl BallotClosed {
    /// Ballot `ballot` closed with these tallies and this outcome.
    pub const fn new(
        ballot: BallotId,
        provision: ProvisionId,
        change: Change,
        (yes, no): (u32, u32),
        outcome: Outcome,
    ) -> Self {
        Self {
            ballot,
            provision,
            change,
            yes,
            no,
            outcome,
        }
    }

    /// The ballot.
    pub const fn ballot(&self) -> BallotId {
        self.ballot
    }

    /// The provision.
    pub const fn provision(&self) -> &ProvisionId {
        &self.provision
    }

    /// What it asked.
    pub const fn change(&self) -> Change {
        self.change
    }

    /// Yes votes.
    pub const fn yes(&self) -> u32 {
        self.yes
    }

    /// No votes.
    pub const fn no(&self) -> u32 {
        self.no
    }

    /// How it closed.
    pub const fn outcome(&self) -> Outcome {
        self.outcome
    }
}

/// What changed a provision (`ARC-385`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum By {
    /// A ballot that passed.
    Ballot,
    /// The author's schedule, with no vote.
    Schedule,
}

/// A provision put in force or taken out: `provision-enacted` and `provision-repealed`, schema version 2
/// (`ARC-385`): by a ballot, which it names, or by the author's schedule, with no ballot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvisionChanged {
    provision: ProvisionId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ballot: Option<BallotId>,
    by: By,
}

impl ProvisionChanged {
    /// `provision`, changed by `ballot`.
    pub const fn by_ballot(provision: ProvisionId, ballot: BallotId) -> Self {
        Self {
            provision,
            ballot: Some(ballot),
            by: By::Ballot,
        }
    }

    /// `provision`, changed by the author's schedule.
    pub const fn by_schedule(provision: ProvisionId) -> Self {
        Self {
            provision,
            ballot: None,
            by: By::Schedule,
        }
    }

    /// The provision.
    pub const fn provision(&self) -> &ProvisionId {
        &self.provision
    }

    /// The ballot that changed it; none when the schedule did.
    pub const fn ballot(&self) -> Option<BallotId> {
        self.ballot
    }

    /// What changed it.
    pub const fn by(&self) -> By {
        self.by
    }
}

/// Why a scheduled ballot-free change stated nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NoChange {
    /// An enactment of a provision already in force.
    AlreadyInForce,
    /// A repeal of a provision not in force.
    NotInForce,
}

/// `scheduled-change-passed-over`: a scheduled ballot-free change came due and made no difference, and why.
/// Public; caused by the provisions Process (`ARC-385`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledChangePassedOver {
    provision: ProvisionId,
    change: Change,
    entry: usize,
    reason: NoChange,
}

governance_event!(ScheduledChangePassedOver, "scheduled-change-passed-over");

impl ScheduledChangePassedOver {
    /// `scheduled[entry]`, asking `change` of `provision`, made no difference for `reason`.
    pub const fn new(
        provision: ProvisionId,
        change: Change,
        entry: usize,
        reason: NoChange,
    ) -> Self {
        Self {
            provision,
            change,
            entry,
            reason,
        }
    }

    /// The provision.
    pub const fn provision(&self) -> &ProvisionId {
        &self.provision
    }

    /// Its index in the file's `scheduled:`.
    pub const fn entry(&self) -> usize {
        self.entry
    }

    /// Why.
    pub const fn reason(&self) -> NoChange {
        self.reason
    }
}

/// `provision-enacted`: in force from this instant. Public; caused by the `ballot-closed` that passed, or by
/// the provisions Process for a scheduled change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProvisionEnacted(pub ProvisionChanged);

governance_event!(ProvisionEnacted, "provision-enacted", 2);

/// `provision-repealed`: out of force from this instant. Public; caused by the `ballot-closed` that
/// passed, or by the provisions Process for a scheduled change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProvisionRepealed(pub ProvisionChanged);

governance_event!(ProvisionRepealed, "provision-repealed", 2);
