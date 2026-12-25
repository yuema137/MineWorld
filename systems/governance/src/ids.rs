//! The names this pack's facts and actions use: a provision's id, a ballot's number, a change, a choice
//! and an outcome.

use mineworld_sdk::interactions::Condition;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A Provision's id, as `configure/governance.yaml` keys it: the grammar of a condition id
/// (`ARC-380`), because the owner of a section answers its `while:` with exactly these ids.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProvisionId(Condition);

impl ProvisionId {
    /// The id, if `text` is one.
    ///
    /// # Errors
    ///
    /// What is wrong with it, worded for the author.
    pub fn new(text: impl Into<String>) -> Result<Self, String> {
        Condition::new(text).map(Self)
    }

    /// The id as written.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// The condition this provision is, for an owner answering `while:` (`ARC-380`).
    pub fn condition(&self) -> &Condition {
        &self.0
    }
}

impl core::fmt::Display for ProvisionId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ProvisionId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ProvisionId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Condition::deserialize(deserializer).map(Self)
    }
}

impl schemars::JsonSchema for ProvisionId {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("ProvisionId")
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "pattern": "^[a-z0-9]([a-z0-9-]{0,62}[a-z0-9])?$",
            "description": "A provision's id: lowercase letters, digits and inner '-', at most 64 bytes.",
        })
    }
}

/// A ballot's number: 1 for the first ballot a world opens, then one more for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BallotId(u32);

impl BallotId {
    /// The first ballot's number.
    pub const FIRST: Self = Self(1);

    /// The ballot numbered `number`.
    pub const fn new(number: u32) -> Self {
        Self(number)
    }

    /// Its number.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// The number after it.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

impl core::fmt::Display for BallotId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "#{}", self.0)
    }
}

/// What a ballot asks: to put a provision in force, or to take it out.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Change {
    /// Put it in force.
    Enact,
    /// Take it out of force.
    Repeal,
}

impl Change {
    /// The change that applies to a provision in force (`true`) or not.
    pub const fn applying_to(in_force: bool) -> Self {
        if in_force { Self::Repeal } else { Self::Enact }
    }
}

/// A vote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Choice {
    /// For the change.
    Yes,
    /// Against it.
    No,
}

/// How a ballot closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    /// Quorum reached and `yes × 1 000 ≥ pass_permille × (yes + no)`.
    Passed,
    /// Quorum reached and not passed.
    Failed,
    /// Fewer votes cast than the quorum: nothing changes.
    NoQuorum,
}

impl Outcome {
    /// The aggregation rule (Q-GA-6): votes cast count, abstentions do not; below `quorum` cast nothing
    /// passes; otherwise passed exactly when `yes × 1 000 ≥ pass_permille × (yes + no)`. Integers only.
    pub fn of(yes: u32, no: u32, quorum: u32, pass_permille: u32) -> Self {
        let cast = u64::from(yes) + u64::from(no);
        if cast < u64::from(quorum) {
            Self::NoQuorum
        } else if u64::from(yes) * 1_000 >= u64::from(pass_permille) * cast {
            Self::Passed
        } else {
            Self::Failed
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rule on its boundaries: a tie at 500 ‰ passes, one vote short of quorum does not count.
    #[test]
    fn aggregation_on_its_boundaries() {
        assert_eq!(Outcome::of(2, 2, 3, 500), Outcome::Passed);
        assert_eq!(Outcome::of(2, 2, 3, 501), Outcome::Failed);
        assert_eq!(Outcome::of(1, 1, 3, 1), Outcome::NoQuorum);
        assert_eq!(Outcome::of(3, 0, 3, 1_000), Outcome::Passed);
        assert_eq!(Outcome::of(0, 3, 3, 1), Outcome::Failed);
        assert_eq!(Outcome::of(0, 0, 1, 1), Outcome::NoQuorum);
    }
}
