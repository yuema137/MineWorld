//! `rule`: the paced rule controller as a decision model, the first and the default
//! (`pr-dl-a-decision-list.md` SD-DLa-2; `docs/MODULE_SPEC.md` §5.1).
//!
//! Zero-sized. Each consult builds `PacedRuleController::new(seed, pace)` from the host's [`Consult`],
//! with this seat's commute policy and the host's stride cadence, and asks it — the controller is
//! a few words and one short tag list (the needs policy's `shop_tags`), so building it costs little. Its parameters are six blocks, `commute`
//! (`ARC-282`, `pr-le-leave-early.md` §0.4), `boss` (`ARC-287`), `needs` (`ARC-286`), `pricing` (`ARC-117`),
//! `governance` (`ARC-380`) and `conversation` (`ARC-423`), every field
//! defaulted: with no decision list every seat is this model with the default policies, and in a world
//! with no punctual part, no manager and no `needs`/`sleep` they are inert, so every byte of such a
//! world is what it was before.

use core::fmt;

use mineworld_contracts::{ActionRequest, EntityId, EventEnvelope, SimDuration};
use mineworld_decision::{Consult, DecisionModel, ModelParameters, PerHour, Takes};
use schemars::JsonSchema;
use serde::de::{Error as DeError, MapAccess, Visitor};
use serde::{Deserializer, Serialize};

use crate::PacedRuleController;
use crate::boss::Boss;
use crate::commute::Commute;
use crate::governance::GovernancePolicy;
use crate::needs::NeedsPolicy;
use crate::price::Pricing;
use crate::words::RuleConversation;

/// The paced rule controller, `rule` in `decisions.yaml`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Rule;

/// `rule`'s parameters, as `decisions.yaml` writes them under `models: { rule: … }`.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(extend("required" = Vec::<&str>::new()))]
pub struct RuleParameters {
    /// When to set out for a punctual part of the day.
    pub commute: Commute,
    /// When a manager penalizes lateness, and how hard (`ARC-287`).
    pub boss: Boss,
    /// When to eat, go to bed and wake for work, in a world with `needs` and `sleep` (`ARC-286`).
    pub needs: NeedsPolicy,
    /// How a seat prices what it sells and chooses what it buys; default `hold` / `any` (`ARC-117`).
    pub pricing: Pricing,
    /// How the seat votes, a stance per provision; with none it never votes (`ARC-380`).
    // Left out of the canonical encoding when it has no stance, so a decision list that names no
    // governance digests (`run`'s header) and prints as before.
    #[serde(skip_serializing_if = "GovernancePolicy::is_empty")]
    pub governance: GovernancePolicy,
    /// What the seat says and how often it answers (`ARC-423`).
    // Left out when it is the default, as `governance` is.
    #[serde(skip_serializing_if = "RuleConversation::is_default")]
    pub conversation: RuleConversation,
}

/// The keys of the block.
const KEYS: &[&str] = &[
    "commute",
    "boss",
    "needs",
    "pricing",
    "governance",
    "conversation",
];

impl ModelParameters for RuleParameters {
    fn decode<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(Fields)
    }
}

struct Fields;

impl<'de> Visitor<'de> for Fields {
    type Value = RuleParameters;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "a mapping of rule parameters ({})",
            KEYS.join(", ")
        )
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RuleParameters, A::Error> {
        let mut parameters = RuleParameters::default();
        let mut seen: Vec<String> = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            if seen.contains(&key) {
                return Err(A::Error::custom(format!("'{key}' is written twice")));
            }
            match key.as_str() {
                "commute" => parameters.commute = map.next_value()?,
                "boss" => parameters.boss = map.next_value()?,
                "needs" => parameters.needs = map.next_value()?,
                "pricing" => parameters.pricing = map.next_value()?,
                "governance" => parameters.governance = map.next_value()?,
                "conversation" => parameters.conversation = map.next_value()?,
                _ => return Err(A::Error::unknown_field(&key, KEYS)),
            }
            seen.push(key);
        }
        Ok(parameters)
    }
}

impl Rule {
    fn controller(parameters: &RuleParameters, consult: &Consult<'_>) -> PacedRuleController {
        PacedRuleController::new(consult.seed.raw(), consult.period)
            .since(consult.elapsed)
            .commuting(parameters.commute)
            .bossing(parameters.boss)
            .needing(parameters.needs.clone())
            .pricing(parameters.pricing.clone())
            .voting(parameters.governance.clone())
            .saying(parameters.conversation.clone())
    }
}

impl DecisionModel for Rule {
    const ID: &'static str = "rule";
    const PACKAGE: mineworld_packages::Package = crate::PACKAGE;
    type Parameters = RuleParameters;

    fn decide(&self, parameters: &RuleParameters, consult: &Consult<'_>) -> Option<ActionRequest> {
        Self::controller(parameters, consult).decide(consult.observation)
    }

    fn busiest_draw(&self, _parameters: &RuleParameters) -> PerHour {
        crate::paced::BUSIEST_DRAW
    }

    fn addressed(
        &self,
        _parameters: &RuleParameters,
        observer: EntityId,
        fact: &EventEnvelope,
    ) -> Option<mineworld_contracts::WorldTime> {
        crate::read::addresses(observer, fact)
    }

    fn in_a_world(
        &self,
        parameters: &RuleParameters,
        gap: SimDuration,
        takes: &Takes<'_>,
    ) -> Option<RuleParameters> {
        let conversation = parameters.conversation.clone().in_a_world(gap, takes);
        Some(RuleParameters {
            conversation,
            ..parameters.clone()
        })
    }

    fn lines_counted(&self, parameters: &RuleParameters) -> usize {
        parameters.conversation.words().lines_counted()
    }
}
