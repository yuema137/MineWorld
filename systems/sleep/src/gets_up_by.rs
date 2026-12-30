//! `gets_up_by`: the kinds of act by which a sleeper gets up and does them.

use mineworld_contracts::ActionTypeId;
use mineworld_sdk::interactions::ParameterBound;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

/// The kinds of act that get a sleeper up. A world's list replaces the default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(transparent)]
pub struct GetsUpBy(#[schemars(with = "Vec<String>")] Vec<ActionTypeId>);

impl GetsUpBy {
    /// Whether an act of this kind gets a sleeper up.
    pub fn contains(&self, action: &ActionTypeId) -> bool {
        self.0.contains(action)
    }
}

/// `movement`'s two ways of going somewhere and `conversation`'s of speaking.
impl Default for GetsUpBy {
    fn default() -> Self {
        Self(
            ["walk-to", "move", "talk"]
                .map(ActionTypeId::from_static)
                .to_vec(),
        )
    }
}

impl core::fmt::Display for GetsUpBy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let kinds: Vec<&str> = self.0.iter().map(ActionTypeId::as_str).collect();
        write!(f, "[{}]", kinds.join(", "))
    }
}

impl<'de> Deserialize<'de> for GetsUpBy {
    /// The entry that no kind of act could be called is named, not only what is wrong with it.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::<String>::deserialize(deserializer)?
            .into_iter()
            .map(|entry| {
                ActionTypeId::try_from(entry.as_str()).map_err(|fault| {
                    D::Error::custom(format!("'gets_up_by' lists '{entry}': {fault}"))
                })
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

/// The bound of [`GetsUpBy`]: each kind once. What no kind of act could be called is refused as it decodes.
pub struct EachOnce;

impl ParameterBound<GetsUpBy> for EachOnce {
    fn admits(&self, value: &GetsUpBy) -> bool {
        let mut seen = std::collections::BTreeSet::new();
        value.0.iter().all(|kind| seen.insert(kind))
    }

    fn describe(&self) -> String {
        "a list of kinds of act, each at most once".to_owned()
    }

    fn schema(&self) -> serde_json::Map<String, serde_json::Value> {
        [("uniqueItems".to_owned(), true.into())]
            .into_iter()
            .collect()
    }
}
