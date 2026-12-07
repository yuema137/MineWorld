//! #686: Market Town with every seat on `motivated` talks and invites, at the hours people socialize, and
//! still works, eats and sleeps (operator rulings of 2026-12-06; `pr-dl-b-motivated.md` F-DLb-5, F-DLb-6).
//!
//! ```text
//! 3 days, seed 7, every seat `motivated`:
//!   talk          ≥ 10 `spoke` a day, and ≥ 10 of them at 17:00–21:59, where ATUS socializing peaks
//!                 (fails with `wakeful` read from raw tiredness: the day's tiredness silences the evening)
//!   invitations   ≥ 5 `invited` a day (fails with the old `invite` base, 120, below `stay`'s band)
//!   unfamiliar    distinct talking pairs ≤ 60 % of the same seed's run with strangers preferred
//!                 (fixtures/decisions/all-motivated-strangers-preferred.yaml): measured 15 / 42 = 36 %. With a
//!                 stranger at a neutral 1 000 again both runs prefer strangers: 36 / 44 = 82 %. The 60 % line
//!                 sits midway, with a margin of more than 20 points each side
//!   works         every hired person starts a shift every day, present; every shift that ended is paid
//!   sleeps        every seated person (with needs, and walking) falls asleep once each night
//!   eats          ≥ 2 nourishing eats per seated person a day (#677's bound), an eat being an item consumed
//!                 or a portion used (FE-d, `ARC-375`)
//! ```
//!
//! Before the fix the same run spoke 0 lines and sent 0 invitations (#686).

mod headless;
mod social;

use std::collections::BTreeSet;

use mineworld_contracts::EventEnvelope;
use serde_json::Value;

use headless::{Tables, fresh, mineworld};

const MARKET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");

/// Every seat decided by `motivated`: the opt-in list kept beside the model (it names no world).
const ALL_MOTIVATED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../cognition/motivated/examples/social-cafe-all-motivated.yaml"
);

/// The counterfactual: every seat `motivated`, with the unknown outscoring the known (F-DLb-6 before).
const STRANGERS_PREFERRED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/decisions/all-motivated-strangers-preferred.yaml"
);

const DAYS: i64 = 3;
const DAY: i64 = 86_400;
const HOUR: i64 = 3_600;

/// The most the default run's distinct talking pairs may be, per cent of the strangers-preferred run's.
const PAIRS_AT_MOST_PERCENT: usize = 60;

fn id_of(value: &Value) -> Option<u64> {
    let entity = value.get("entity").unwrap_or(value);
    entity.as_u64().or_else(|| entity.as_str()?.parse().ok())
}

fn payload(fact: &EventEnvelope) -> Value {
    serde_json::from_slice(fact.payload().payload()).unwrap_or(Value::Null)
}

fn of_type<'a>(
    facts: &'a [EventEnvelope],
    kind: &'a str,
) -> impl Iterator<Item = &'a EventEnvelope> {
    facts
        .iter()
        .filter(move |fact| fact.event_type().as_str() == kind)
}

/// The person (or other entity) each fact of `kind` names under `field`.
fn named(facts: &[EventEnvelope], kind: &str, field: &str) -> Vec<u64> {
    of_type(facts, kind)
        .filter_map(|fact| id_of(&payload(fact)[field]))
        .collect()
}

fn verdict(what: &str, holds: bool, numbers: &str) -> bool {
    println!("{} {what}: {numbers}", if holds { "PASS" } else { "FAIL" });
    holds
}

/// Market Town, seed 7, every seat on the list `decisions`; every fact of the save.
fn run(decisions: &str, name: &str) -> Vec<EventEnvelope> {
    let save = fresh(name);
    let output = mineworld(&[
        "run",
        MARKET,
        "--headless",
        "--seed",
        "7",
        "--days",
        &DAYS.to_string(),
        "--decisions",
        decisions,
        "--save",
        save.to_str().expect("a printable path"),
    ]);
    assert!(output.status.success(), "{}", headless::stderr(&output));
    social::facts_of(&Tables::read(&save))
}

/// Each line spoken: when, by whom, to whom.
fn lines(facts: &[EventEnvelope]) -> Vec<(i64, u64, u64)> {
    of_type(facts, "spoke")
        .filter_map(|fact| {
            let value = payload(fact);
            Some((
                fact.at().seconds(),
                id_of(&value["speaker"])?,
                id_of(&value["listener"])?,
            ))
        })
        .collect()
}

/// The unordered pairs of people who spoke.
fn pairs(lines: &[(i64, u64, u64)]) -> BTreeSet<(u64, u64)> {
    lines
        .iter()
        .map(|(_, speaker, listener)| ((*speaker).min(*listener), (*speaker).max(*listener)))
        .collect()
}

/// Nourishing eats by the seated: items consumed (by count) and portions used, of a kind the world says
/// nourishes (`nourishment-assigned`, either hunger model).
fn eats(facts: &[EventEnvelope], seated: &BTreeSet<u64>) -> u64 {
    let nourishing: BTreeSet<u64> = of_type(facts, "nourishment-assigned")
        .map(payload)
        .filter(|value| {
            value["nourishment"]["unitless"]["hunger"]
                .as_i64()
                .or_else(|| value["nourishment"]["food-energy"]["energy_kcal"].as_i64())
                .or_else(|| value["hunger"].as_i64())
                .unwrap_or(0)
                > 0
        })
        .filter_map(|value| id_of(&value["item"]))
        .collect();
    facts
        .iter()
        .filter_map(|fact| {
            let kind = fact.event_type().as_str();
            if kind != "items-consumed" && kind != "portion-used" {
                return None;
            }
            let value = payload(fact);
            let holder = id_of(&value["holder"])?;
            let item = id_of(&value["item"])?;
            (seated.contains(&holder) && nourishing.contains(&item))
                .then(|| value["count"].as_u64().unwrap_or(1))
        })
        .sum()
}

#[test]
fn all_motivated_market_town_talks_and_invites_and_still_works_eats_and_sleeps() {
    let facts = run(ALL_MOTIVATED, "motivated-town-social");
    let preferred = run(STRANGERS_PREFERRED, "motivated-town-strangers-preferred");

    let spoken = lines(&facts);
    let evening = spoken
        .iter()
        .filter(|(at, ..)| (17..22).contains(&(at.rem_euclid(DAY) / HOUR)))
        .count();
    let talked = pairs(&spoken).len();
    let talked_preferred = pairs(&lines(&preferred)).len();
    let invited = of_type(&facts, "invited").count();

    let hired: BTreeSet<u64> = named(&facts, "hired", "employee").into_iter().collect();
    let shifts = of_type(&facts, "shift-started").count();
    let absent = of_type(&facts, "shift-started")
        .filter(|fact| payload(fact)["present"].as_bool() != Some(true))
        .count();
    let (ended, wages) = (
        of_type(&facts, "shift-ended").count(),
        of_type(&facts, "wage-due").count(),
    );
    let with_needs: BTreeSet<u64> = named(&facts, "needs-assigned", "person")
        .into_iter()
        .collect();
    let walked: BTreeSet<u64> = named(&facts, "walk-started", "person")
        .into_iter()
        .collect();
    let seated: BTreeSet<u64> = with_needs.intersection(&walked).copied().collect();
    let asleep = named(&facts, "fell-asleep", "person");
    let sleepers: BTreeSet<u64> = asleep.iter().copied().collect();
    let eaten = eats(&facts, &seated);
    println!(
        "{} lines ({evening} at 17–22, {talked} pairs; {talked_preferred} with strangers preferred), \
         {invited} invited; {} hired, {shifts} shifts ({absent} absent), {ended} ended, {wages} wages; \
         {} seated, {} sleeps by {} people; {eaten} eaten",
        spoken.len(),
        hired.len(),
        seated.len(),
        asleep.len(),
        sleepers.len(),
    );

    let days = usize::try_from(DAYS).expect("fits");
    let mut holds = verdict(
        "#686: residents talk, at least 10 lines a day",
        spoken.len() >= 10 * days,
        &format!("{} lines", spoken.len()),
    );
    holds &= verdict(
        "#686: the evening talks, at least 10 lines at 17:00–21:59",
        evening >= 10,
        &format!("{evening} lines"),
    );
    holds &= verdict(
        "#686: residents invite, at least 5 invitations a day",
        invited >= 5 * days,
        &format!("{invited} invited"),
    );
    holds &= verdict(
        "F-DLb-6: strangers score as unfamiliar, so talk spreads over fewer pairs than when they are preferred",
        talked_preferred > 0 && talked * 100 <= PAIRS_AT_MOST_PERCENT * talked_preferred,
        &format!("{talked} pairs, {talked_preferred} with strangers preferred"),
    );
    holds &= verdict(
        "works: every hired person starts a shift each day, present, and every ended shift is paid",
        !hired.is_empty() && shifts == hired.len() * days && absent == 0 && wages == ended,
        &format!(
            "{} hired × {days} days, {shifts} shifts, {absent} absent, {ended} ended, {wages} wages",
            hired.len()
        ),
    );
    holds &= verdict(
        "sleeps: every seated person falls asleep once each night",
        !seated.is_empty() && sleepers == seated && asleep.len() == seated.len() * days,
        &format!(
            "{} seated × {days} nights, {} sleeps by {} people",
            seated.len(),
            asleep.len(),
            sleepers.len()
        ),
    );
    holds &= verdict(
        "eats: at least two nourishing eats per seated person a day (#677)",
        eaten >= 2 * u64::try_from(seated.len() * days).expect("fits"),
        &format!("{eaten} eaten, {} seated × {days} days", seated.len()),
    );
    assert!(holds, "#686: see the FAIL lines above");
}
