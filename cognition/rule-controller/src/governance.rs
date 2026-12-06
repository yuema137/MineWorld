//! How a seat votes: a stance as data (`DECISIONS.md` `ARC-380`; `pr-gov-a-provisions.md` §3.4).
//!
//! Where the world opens a ballot, it discloses `ballots` to each Person who may vote (each open ballot,
//! its provision and change, and whether I voted) and offers that Person a **complete** `vote` per
//! choice. This module reads both by their slugs — never through the governance crate, which a
//! controller may not name (`ARC-35` check 2) — and decides by the seat's stance:
//!
//! ```text
//! p        clamp(0, 1 000, base + per_own_lateness × |my disclosed employment.late|
//!                             + attribute.per_level[rank of my disclosed attribute])
//! favour   mix(mix(seed ^ TAG, observer), ballot) mod 1 000 < p          (no Draw is consumed)
//! vote     enact: yes iff favour; repeal: yes iff not favour
//! none     a provision with no stance entry is not voted on (abstain)
//! ```
//!
//! The lateness term reads the `late` list at the consult that votes, so the vote depends on when the
//! seat consults: deterministic headless, wall-dependent hosted, like every consult. In a world that
//! discloses no ballot nothing here applies and nothing is read. `motivated` uses the same function.

use core::fmt;

use mineworld_attributes_model::Disclosed;
use mineworld_attributes_model::id::QualifiedId;
use mineworld_attributes_model::value::{AttributeValue, LevelValue};
use mineworld_contracts::{ActionRequest, Affordance, EntityId, Observation};
use mineworld_decision::mix;
use schemars::JsonSchema;
use serde::de::Error as DeError;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

/// The action type a voter is offered: governance's `vote`, by its slug.
pub const VOTE: &str = "vote";

/// The action type a proposer is offered: governance's `propose`, by its slug. Neither `rule` nor
/// `motivated` proposes in this version (Q-GA-5), so it is never a chance pick either.
pub const PROPOSE: &str = "propose";

/// The record a voter is told about open ballots on: governance's `ballots`, by its slug.
const BALLOTS: &str = "ballots";

/// The record a person's lateness is on: employment's `employment`, by its slug.
const EMPLOYMENT: &str = "employment";

/// The tag mixed into a stance's roll: "ballot" in ASCII, so it is independent of every other mix.
const TAG: u64 = 0x6261_6c6c_6f74;

/// Whether an affordance is governance's — a vote or a proposal — which only this module decides.
pub fn is_governance(affordance: &Affordance<Value>) -> bool {
    matches!(affordance.action_type().as_str(), VOTE | PROPOSE)
}

/// One attribute term: per mille per rank of a level attribute I am disclosed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct AttributeTerm {
    /// A qualified attribute id, `<namespace>.<slug>`, of a `level` attribute.
    pub id: String,
    /// Per mille added at each rank of the level, lowest first; 1 … 16 values, each −1 000 … 1 000. A
    /// rank past the list adds nothing.
    #[schemars(length(min = 1, max = 16))]
    pub per_level: Vec<i32>,
    #[serde(skip)]
    #[schemars(skip)]
    qualified: Option<QualifiedId>,
}

/// One stance: how likely this seat favours one provision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(extend("required" = vec!["provision", "base"]))]
pub struct Stance {
    /// The provision's id.
    pub provision: String,
    /// Per mille, −1 000 … 2 000: the chance of favouring it before any adjustment.
    pub base: i32,
    /// Per mille per lateness in my own disclosed `employment.late`, −1 000 … 1 000; 0 when unsaid.
    pub per_own_lateness: i32,
    /// An adjustment by one of my own disclosed level attributes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute: Option<AttributeTerm>,
}

/// The `governance` block: a stance per provision this seat votes on. With none, it never votes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(extend("required" = Vec::<&str>::new()))]
pub struct GovernancePolicy {
    /// At most 16 stances, provisions distinct.
    #[schemars(length(max = 16))]
    pub stances: Vec<Stance>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTerm {
    id: String,
    per_level: Vec<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStance {
    provision: String,
    base: i32,
    #[serde(default)]
    per_own_lateness: i32,
    #[serde(default)]
    attribute: Option<RawTerm>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPolicy {
    #[serde(default)]
    stances: Vec<RawStance>,
}

fn within(name: &str, value: i32, low: i32, high: i32) -> Result<i32, String> {
    if (low..=high).contains(&value) {
        Ok(value)
    } else {
        Err(format!("'{name}' is {low} … {high}, not {value}"))
    }
}

impl TryFrom<RawStance> for Stance {
    type Error = String;

    fn try_from(raw: RawStance) -> Result<Self, String> {
        let legal = !raw.provision.is_empty()
            && raw.provision.len() <= 64
            && raw
                .provision
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !legal {
            return Err(format!("'{}' is not a provision id", raw.provision));
        }
        let attribute = match raw.attribute {
            None => None,
            Some(term) => {
                let qualified = QualifiedId::new(&term.id).map_err(|error| {
                    format!("'{}' is not a qualified attribute id: {error}", term.id)
                })?;
                if term.per_level.is_empty() || term.per_level.len() > 16 {
                    return Err(format!(
                        "'per_level' lists 1 … 16 values, not {}",
                        term.per_level.len()
                    ));
                }
                for value in &term.per_level {
                    within("per_level", *value, -1_000, 1_000)?;
                }
                Some(AttributeTerm {
                    id: term.id,
                    per_level: term.per_level,
                    qualified: Some(qualified),
                })
            }
        };
        Ok(Self {
            provision: raw.provision,
            base: within("base", raw.base, -1_000, 2_000)?,
            per_own_lateness: within("per_own_lateness", raw.per_own_lateness, -1_000, 1_000)?,
            attribute,
        })
    }
}

impl<'de> Deserialize<'de> for GovernancePolicy {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawPolicy::deserialize(deserializer)?;
        if raw.stances.len() > 16 {
            return Err(D::Error::custom(format!(
                "'stances' lists at most 16, not {}",
                raw.stances.len()
            )));
        }
        let mut stances: Vec<Stance> = Vec::with_capacity(raw.stances.len());
        for raw in raw.stances {
            let stance = Stance::try_from(raw).map_err(D::Error::custom)?;
            if stances
                .iter()
                .any(|seen| seen.provision == stance.provision)
            {
                return Err(D::Error::custom(format!(
                    "'{}' has two stances",
                    stance.provision
                )));
            }
            stances.push(stance);
        }
        Ok(Self { stances })
    }
}

impl GovernancePolicy {
    /// Whether it is the default block (no stance: the seat never votes). Compared with the default as a whole,
    /// so a field added later is never left out of the canonical encoding by this test.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl fmt::Display for Stance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}", self.provision, self.base)
    }
}

/// What a stance reads of me: how many latenesses my record lists, and my level's rank, if disclosed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Own {
    /// Entries of my disclosed `employment.late`.
    pub latenesses: u32,
    /// The rank of the stance's attribute in my disclosure.
    pub rank: Option<u16>,
}

impl Stance {
    /// The chance, per mille, of favouring the provision: `clamp(0, 1 000, base + adjustments)`.
    pub fn permille(&self, own: Own) -> u64 {
        let lateness = i64::from(self.per_own_lateness) * i64::from(own.latenesses);
        let attribute = self
            .attribute
            .as_ref()
            .zip(own.rank)
            .and_then(|(term, rank)| term.per_level.get(usize::from(rank)).copied())
            .map_or(0, i64::from);
        let sum = i64::from(self.base) + lateness + attribute;
        u64::try_from(sum.clamp(0, 1_000)).unwrap_or(0)
    }

    /// Whether this seat votes yes on ballot `ballot`, asking to enact (`enact`) or to repeal.
    pub fn votes_yes(
        &self,
        own: Own,
        seed: u64,
        observer: EntityId,
        ballot: u64,
        enact: bool,
    ) -> bool {
        let roll = mix(mix(seed ^ TAG, observer.raw()), ballot) % 1_000;
        let favours = roll < self.permille(own);
        favours == enact
    }
}

/// One open ballot as my `ballots` record lists it.
#[derive(Debug, Clone, Deserialize)]
struct Shown {
    ballot: u64,
    provision: String,
    change: String,
    voted: bool,
}

/// The rank of the level attribute `id` in my own disclosure.
fn rank(observation: &Observation<Value>, id: &QualifiedId) -> Option<u16> {
    let me = observation.entity(observation.observer())?;
    Disclosed::of(me)
        .entries()
        .iter()
        .find(|entry| entry.attribute == *id)
        .and_then(|entry| match &entry.value {
            Some(AttributeValue::Level(LevelValue { rank, .. })) => Some(*rank),
            _ => None,
        })
}

/// What my own disclosed records say of me for `stance`.
fn own(observation: &Observation<Value>, stance: &Stance) -> Own {
    let mine = observation.entity(observation.observer());
    let latenesses = mine
        .and_then(|me| {
            me.components()
                .iter()
                .find(|record| record.component_type().as_str() == EMPLOYMENT)
        })
        .and_then(|record| record.payload().get("late").and_then(Value::as_array))
        .map_or(0, |late| u32::try_from(late.len()).unwrap_or(u32::MAX));
    let rank = stance
        .attribute
        .as_ref()
        .and_then(|term| term.qualified.as_ref())
        .and_then(|id| rank(observation, id));
    Own { latenesses, rank }
}

/// The index, among the observation's affordances, of the `vote` this policy casts at this consult: on
/// the lowest-numbered open ballot I have not voted on, have a stance for and am offered a vote on.
/// `None` — reading nothing more — when no ballot is disclosed.
pub fn chosen(
    policy: &GovernancePolicy,
    seed: u64,
    observation: &Observation<Value>,
) -> Option<usize> {
    if policy.stances.is_empty() {
        return None;
    }
    let me = observation.entity(observation.observer())?;
    let record = me
        .components()
        .iter()
        .find(|record| record.component_type().as_str() == BALLOTS)?;
    let mut ballots: Vec<Shown> = serde_json::from_value(record.payload().clone()).ok()?;
    ballots.sort_by_key(|shown| shown.ballot);
    ballots
        .into_iter()
        .filter(|shown| !shown.voted)
        .find_map(|shown| {
            let stance = policy
                .stances
                .iter()
                .find(|s| s.provision == shown.provision)?;
            let yes = stance.votes_yes(
                own(observation, stance),
                seed,
                observation.observer(),
                shown.ballot,
                shown.change == "enact",
            );
            let choice = if yes { "yes" } else { "no" };
            observation.affordances().iter().position(|affordance| {
                affordance.action_type().as_str() == VOTE
                    && affordance.is_available()
                    && affordance.payload().is_some_and(|payload| {
                        payload.get("ballot").and_then(Value::as_u64) == Some(shown.ballot)
                            && payload.get("choice").and_then(Value::as_str) == Some(choice)
                    })
            })
        })
}

/// The request for the vote [`chosen`] picks, if any: the offered affordance's own payload.
pub fn vote(
    policy: &GovernancePolicy,
    seed: u64,
    observation: &Observation<Value>,
) -> Option<ActionRequest> {
    let index = chosen(policy, seed, observation)?;
    observation
        .affordances()
        .get(index)?
        .request(observation.observer(), |payload| {
            serde_json::to_vec(payload).expect("a JSON value is JSON-representable")
        })
}
