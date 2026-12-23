//! One consult of the price clerk (`pr-s31d-reporter-policies.md` §5.2): publish at a slot, else survey
//! when offered, else `rule`'s daily life with its default parameters.
//!
//! Bands 1 and 2 take no draw, and band 3 is `rule` itself, so a seat with no book and no publish offer
//! decides exactly as `rule` (AC-d-4). A refused publish is journaled by the world and not retried within
//! its slot: the next slot tries again (SD-S31d-3).

use mineworld_contracts::{Action, ActionRequest, EntityId, EventEnvelope, Observation};
use mineworld_decision::{Consult, DecisionModel, PerHour};
use mineworld_notices::{NoticeBody, PublishNotice, TopicsRecord};
use mineworld_price_survey::{PriceBook, Survey};
use mineworld_rule_controller::price::slots::{DAY, publish_due};
use mineworld_rule_controller::{Rule, RuleParameters, act, read};
use serde_json::Value;

use crate::ReporterParameters;
use crate::suggest::suggest;

/// The price clerk, `price-reporter` in `decisions.yaml`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PriceReporter;

/// Band 1: the bulletin, when a slot is due, the server offers `publish-notice` and the book has lines.
fn publish(parameters: &ReporterParameters, consult: &Consult<'_>) -> Option<ActionRequest> {
    let observation = consult.observation;
    let due = publish_due(
        observation.at().seconds(),
        // Slot windows tile time like answer windows: the time since the last consult (ARC-392).
        consult.elapsed.seconds(),
        parameters.first_minute,
        parameters.last_minute,
        parameters.every_minutes,
    );
    let me = observation.observer();
    let limit = own_limit(observation, me, parameters);
    let t = observation.at().seconds();
    let held = limit
        .as_ref()
        .is_some_and(|limit| limit.held_slot(t, parameters));
    if !(due || held) || !read::available::<PublishNotice>(observation, None) {
        return None;
    }
    // The board allows `per_day` notices in any 24 hours, and tells me my own (S31-d §5.2 amendment,
    // 2026-12-22): a due slot waits while a notice now would be refused, and is published at the first consult
    // with room. A reply consult a second early is the case that made this needed (#859 D-b-17).
    if limit.as_ref().is_some_and(|limit| !limit.room_at(t)) {
        return None;
    }
    let book: PriceBook = read::disclosed(observation.entity(me)?)?;
    let lines = suggest(&book, parameters);
    if lines.is_empty() {
        return None;
    }
    let notice = PublishNotice::new(
        parameters.topic.clone(),
        NoticeBody::Prices(lines),
        parameters.valid_minutes.saturating_mul(60),
    );
    Some(act::request(me, &notice))
}

/// My own notices on the bulletin's topic as the board discloses them: the rolling limit and the issue times
/// it may still count. `None` without the `topics` record or the topic (a world that does not say).
struct OwnLimit {
    per_day: usize,
    issued: Vec<i64>,
}

fn own_limit(
    observation: &Observation<Value>,
    me: EntityId,
    parameters: &ReporterParameters,
) -> Option<OwnLimit> {
    let record: TopicsRecord = read::disclosed(observation.entity(me)?)?;
    let line = record
        .topics
        .into_iter()
        .find(|line| line.topic == parameters.topic && line.may_publish)?;
    Some(OwnLimit {
        per_day: usize::from(line.per_day),
        issued: line.issued.iter().map(|at| at.seconds()).collect(),
    })
}

impl OwnLimit {
    /// How many of my notices count at `t`, as the board counts them: issued after `t − 24 h`, up to `t`.
    fn counted_at(&self, t: i64) -> usize {
        self.issued
            .iter()
            .filter(|at| t - DAY < **at && **at <= t)
            .count()
    }

    /// Whether a notice at `t` would be admitted.
    fn room_at(&self, t: i64) -> bool {
        self.counted_at(t) < self.per_day
    }

    /// Whether the newest slot at or before `t` is still owed because the limit held it: none of my notices
    /// since it, and at its instant the board would have refused one. Every notice the limit counted then is
    /// disclosed, since the board keeps the 24 hours before my newest notice, which is older than the slot.
    fn held_slot(&self, t: i64, parameters: &ReporterParameters) -> bool {
        let Some(slot) = latest_slot(
            t,
            parameters.first_minute,
            parameters.last_minute,
            parameters.every_minutes,
        ) else {
            return false;
        };
        let newest = self.issued.iter().copied().max();
        newest.is_none_or(|newest| newest < slot) && !self.room_at(slot)
    }
}

/// The newest publish slot at or before `t`: minute `first`, `first + every`, … up to `last` of today or
/// yesterday. `None` for a zero `every` or `last < first`.
fn latest_slot(t: i64, first: u32, last: u32, every: u32) -> Option<i64> {
    if every == 0 || last < first {
        return None;
    }
    let today = t.div_euclid(DAY);
    [today, today - 1].into_iter().find_map(|day| {
        (first..=last)
            .step_by(every as usize)
            .map(|minute| day * DAY + i64::from(minute) * 60)
            .filter(|slot| *slot <= t)
            .max()
    })
}

/// Band 2: the `survey` the world offers complete and available, as its own request.
fn survey(observation: &Observation<Value>) -> Option<ActionRequest> {
    observation
        .affordances()
        .iter()
        .find(|affordance| {
            *affordance.action_type() == Survey::ACTION_TYPE
                && affordance.target().is_none()
                && affordance.is_available()
                && affordance.payload().is_some()
        })?
        .request(observation.observer(), encoded)
}

fn encoded(payload: &Value) -> Vec<u8> {
    serde_json::to_vec(payload).expect("a JSON value is JSON-representable")
}

impl DecisionModel for PriceReporter {
    const ID: &'static str = "price-reporter";
    const PACKAGE: mineworld_packages::Package = crate::PACKAGE;
    type Parameters = ReporterParameters;

    fn decide(
        &self,
        parameters: &ReporterParameters,
        consult: &Consult<'_>,
    ) -> Option<ActionRequest> {
        publish(parameters, consult)
            .or_else(|| survey(consult.observation))
            .or_else(|| Rule.decide(&RuleParameters::default(), consult))
    }

    fn step(
        &self,
        _parameters: &ReporterParameters,
        consult: &Consult<'_>,
    ) -> Option<ActionRequest> {
        Rule.step(&RuleParameters::default(), consult)
    }

    /// Band 3 is `rule` with its default parameters, so its bound is `rule`'s; bands 1 and 2 take no draw.
    fn busiest_draw(&self, _parameters: &ReporterParameters) -> PerHour {
        Rule.busiest_draw(&RuleParameters::default())
    }

    /// Band 3 is `rule`, which answers lines and invitations.
    fn addressed(
        &self,
        _parameters: &ReporterParameters,
        observer: EntityId,
        fact: &EventEnvelope,
    ) -> Option<mineworld_contracts::WorldTime> {
        Rule.addressed(&RuleParameters::default(), observer, fact)
    }
}
