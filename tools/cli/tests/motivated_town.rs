//! #686: Market Town with every seat on `motivated` talks and invites, at the hours people socialize, and
//! still works, eats and sleeps as before (operator rulings of 2026-12-06; `pr-dl-b-motivated.md`
//! F-DLb-5, F-DLb-6).
//!
//! ```text
//! 3 days, seed 7, every seat `motivated`:
//!   talk          ≥ 10 `spoke` a day, and ≥ 10 of them at 17:00–21:59, where ATUS socializing peaks
//!                 (fails with `wakeful` read from raw tiredness: the day's tiredness silences the evening)
//!   invitations   ≥ 5 `invited` a day (fails with the old `invite` base, 120, below `stay`'s band)
//!   unfamiliar    talk returns to people already spoken to: ≤ 25 distinct talking pairs of the 66 (fails when
//!                 a stranger scores as a neutral 1 000: the unknown then outscore the known, and talk spreads
//!                 over 36–39 pairs at seeds 1, 7 and 42, against 15–17 with the fix)
//!   unchanged     shifts started and wages due as before the fix (9 and 7), everybody asleep every night,
//!                 ≥ 2 items eaten per seated person a day (#677's bound)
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

const DAYS: i64 = 3;
const DAY: i64 = 86_400;
const HOUR: i64 = 3_600;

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

fn verdict(what: &str, holds: bool, numbers: &str) -> bool {
    println!("{} {what}: {numbers}", if holds { "PASS" } else { "FAIL" });
    holds
}

#[test]
fn all_motivated_market_town_talks_and_invites_and_still_works_eats_and_sleeps() {
    let save = fresh("motivated-town-social");
    let output = mineworld(&[
        "run",
        MARKET,
        "--headless",
        "--seed",
        "7",
        "--days",
        &DAYS.to_string(),
        "--decisions",
        ALL_MOTIVATED,
        "--save",
        save.to_str().expect("a printable path"),
    ]);
    assert!(output.status.success(), "{}", headless::stderr(&output));
    let facts = social::facts_of(&Tables::read(&save));

    let lines: Vec<(i64, u64, u64)> = of_type(&facts, "spoke")
        .filter_map(|fact| {
            let value = payload(fact);
            Some((
                fact.at().seconds(),
                id_of(&value["speaker"])?,
                id_of(&value["listener"])?,
            ))
        })
        .collect();
    let evening = lines
        .iter()
        .filter(|(at, ..)| (17..22).contains(&(at.rem_euclid(DAY) / HOUR)))
        .count();
    let pairs: BTreeSet<(u64, u64)> = lines
        .iter()
        .map(|(_, speaker, listener)| ((*speaker).min(*listener), (*speaker).max(*listener)))
        .collect();
    let invited = of_type(&facts, "invited").count();
    let count = |kind| of_type(&facts, kind).count();
    let sleepers: BTreeSet<u64> = of_type(&facts, "fell-asleep")
        .filter_map(|fact| id_of(&payload(fact)["person"]))
        .collect();
    let eaten = count("items-consumed");
    println!(
        "{} lines ({evening} at 17–22, {} pairs), \
         {invited} invited, {} accepted, {} shifts, {} wages, {} fell asleep ({} people), {eaten} eaten",
        lines.len(),
        pairs.len(),
        count("invitation-accepted"),
        count("shift-started"),
        count("wage-due"),
        count("fell-asleep"),
        sleepers.len(),
    );

    let days = usize::try_from(DAYS).expect("fits");
    let mut holds = verdict(
        "#686: residents talk, at least 10 lines a day",
        lines.len() >= 10 * days,
        &format!("{} lines", lines.len()),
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
        "F-DLb-6: a stranger scores as unfamiliar, so talk returns to people already spoken to",
        pairs.len() <= 25,
        &format!("{} distinct pairs", pairs.len()),
    );
    holds &= verdict(
        "unchanged: shifts started and wages due as before the fix",
        count("shift-started") == 9 && count("wage-due") == 7,
        &format!(
            "{} shifts, {} wages",
            count("shift-started"),
            count("wage-due")
        ),
    );
    holds &= verdict(
        "unchanged: every person who sleeps falls asleep once a night",
        count("fell-asleep") == 33 && sleepers.len() == 11,
        &format!("{} sleeps, {} people", count("fell-asleep"), sleepers.len()),
    );
    holds &= verdict(
        "unchanged: at least two items eaten per seated person a day (#677)",
        eaten >= 2 * 11 * days,
        &format!("{eaten} eaten"),
    );
    assert!(holds, "#686: see the FAIL lines above");
}
