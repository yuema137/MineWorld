//! The two records this pack discloses. They are declared component types so that presence keeps them,
//! but no entity carries either: the state lives in the Processes, and these are how it is shown, on
//! the observer themself (happenings' precedent). Neither says anything a public fact did not, except
//! whether the observer has voted, which is theirs to know, and what a ballot would change, where the author
//! says that voters may know (`show_effects`).

use mineworld_contracts::{Wording, WorldTime};
use mineworld_kernel::owned_component;
use serde::{Deserialize, Serialize};

use crate::ids::{BallotId, Change, ProvisionId};
use crate::system::GovernanceSystem;

/// One provision as the `provisions` record shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShownProvision {
    /// Its id.
    pub provision: ProvisionId,
    /// Its title, if it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Whether it is in force now.
    pub in_force: bool,
}

/// `provisions`: every provision of the world, by id, and whether it is in force. To every Person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Provisions(pub Vec<ShownProvision>);

owned_component! {
    component = Provisions,
    owner = GovernanceSystem,
    component_type = "provisions",
    schema_version = 1,
}

/// One open ballot as the `ballots` record shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShownBallot {
    /// Its number.
    pub ballot: BallotId,
    /// The provision.
    pub provision: ProvisionId,
    /// What it asks.
    pub change: Change,
    /// When it closes.
    pub closes_at: WorldTime,
    /// Whether I have voted on it.
    pub voted: bool,
    /// What it would change, in the words of the packs whose rules change (`ARC-412`), when the provision says
    /// `show_effects`. The same for every voter, computed when read. Left out when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<Wording>,
}

/// `ballots`: the open ballots the observer may vote on, by number. Only to a Person in an electorate
/// of an open ballot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Ballots(pub Vec<ShownBallot>);

owned_component! {
    component = Ballots,
    owner = GovernanceSystem,
    component_type = "ballots",
    schema_version = 1,
}
