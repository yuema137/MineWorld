//! `configure/attributes.yaml` (`DECISIONS.md` `ARC-61`, `ARC-123`; `MODULE_SPEC.md` §4.1 "The world's
//! configuration"; `pr-s30d-sampler.md` §5.4).

use serde::Deserialize;

/// The world's choice of backend, mask, profile, population seed, salt and lock.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(example = serde_json::json!({
    "format": 1, "backend": "mineworld", "mask": "core", "profile": "san-diego-county",
    "seed": "fixture-pop-v1", "salt": 0, "lock": "cast"
}))]
pub struct AttributesConfiguration {
    /// The format version: 1.
    pub format: u32,
    /// The population profile people are sampled from, by its `profile:` id among the world's and its
    /// required packs' `populations/` files, or a list of them covering disjoint attributes, sampled
    /// together with the one seed (`pr-mt1-traits-social.md` D-MT1-2). Absent: no sampling.
    #[serde(default)]
    pub profile: Option<ProfileChoice>,
    /// The population seed: world content, never the run's `--seed`. Required when `profile` is set.
    #[serde(default)]
    pub seed: Option<String>,
    /// Changes sampled values only; the world's own population is the one this salt gives.
    #[serde(default)]
    pub salt: u32,
    /// The lock, by name: `locks/<name>.yaml` of this World Pack.
    #[serde(default)]
    pub lock: Option<String>,
    /// The person-generation backend, by id (`ARC-126`). Absent: the only backend the world's packs
    /// provide, or none.
    #[serde(default)]
    pub backend: Option<String>,
    /// The mask applied to the backend's catalogue, by id. Absent: the backend's default.
    #[serde(default)]
    pub mask: Option<String>,
    /// People who arrive later (`ARC-128`). Absent: no runtime sampling, and every byte as before.
    #[serde(default)]
    pub newcomers: Option<NewcomersConfiguration>,
}

/// `profile:` — one profile id, or a list of ids whose profiles cover disjoint attributes. A `given:` may
/// name an attribute of an earlier listed profile; one id keeps its meaning and bytes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
pub enum ProfileChoice {
    /// One profile.
    One(String),
    /// Profiles in order, each covering attributes no other covers.
    List(Vec<String>),
}

impl ProfileChoice {
    /// The ids, in order.
    pub fn ids(&self) -> Vec<&str> {
        match self {
            Self::One(id) => vec![id.as_str()],
            Self::List(ids) => ids.iter().map(String::as_str).collect(),
        }
    }
}

impl From<String> for ProfileChoice {
    fn from(id: String) -> Self {
        Self::One(id)
    }
}

impl core::fmt::Display for ProfileChoice {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.ids().join(", "))
    }
}

/// `newcomers:` — the declared people whose attributes are resolved when they arrive, not at genesis.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(example = serde_json::json!({ "later": ["nadia", "omar"] }))]
pub struct NewcomersConfiguration {
    /// Person keys the world declares (`population:`), each listed once. A listed person exists from
    /// genesis with no attributes; a System admits them at run time (`newcomer-admitted`) and their
    /// values are drawn then, against the people already there.
    pub later: Vec<String>,
}
