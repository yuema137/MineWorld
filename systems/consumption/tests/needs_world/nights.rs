//! Nights in the Ferry House: what the tests of `rested` and of falling asleep share.
#![allow(dead_code)]

use mineworld_contracts::WorldTime;
use mineworld_sleep::{Woke, WokeReason};
use serde_json::{Value, json};

use crate::support::{HOUR, Kind, Town, accepted, facts_of};

pub const MINUTE: i64 = 60;

/// The clock time `hours:minutes` on `day`, counted from the midnight before genesis.
pub fn clock(day: i64, hours: i64, minutes: i64) -> WorldTime {
    WorldTime::from_seconds((day * 24 + hours) * HOUR + minutes * MINUTE)
}

/// Every world here begins at 07:00 on day 0.
pub fn genesis() -> WorldTime {
    clock(0, 7, 0)
}

/// `configure/needs.yaml` with this `rested` block.
pub fn section(rested: &Value) -> String {
    json!({ "parameters": [ { "tiredness_model": "three-process", "rested": rested } ] })
        .to_string()
}

pub fn house(rested: &Value) -> Town {
    Town::begun_with(Kind::FerryHouse, &section(rested), genesis())
}

/// `who`'s wakings: when, why, and how many minutes they slept.
pub fn wakings(town: &Town, who: &str) -> Vec<(WorldTime, WokeReason, i64)> {
    let who = town.id(who);
    facts_of::<Woke>(&town.log)
        .into_iter()
        .filter(|(_, woke)| woke.person().entity_id() == who)
        .map(|(at, woke)| {
            let slept = i64::try_from(woke.slept()).expect("a sleep");
            (at, woke.reason(), slept / MINUTE)
        })
        .collect()
}

/// `who` goes to bed at `bed` for up to `minutes` and is left alone until the alarm would have rung; the last waking.
pub fn night(
    town: &mut Town,
    who: &str,
    bed: WorldTime,
    minutes: u16,
) -> (WorldTime, WokeReason, i64) {
    town.pass_to(bed);
    assert!(accepted(&town.sleep(who, minutes)), "to bed at {bed:?}");
    town.pass_to(WorldTime::from_seconds(
        bed.seconds() + i64::from(minutes) * MINUTE + 1,
    ));
    *wakings(town, who).last().expect("they woke")
}

/// Within a minute: both sides are whole minutes, each rounded its own way. The design allows two.
pub fn near(found: WorldTime, expected: WorldTime) -> bool {
    (found.seconds() - expected.seconds()).abs() <= MINUTE
}
