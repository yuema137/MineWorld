//! Scratch (never merged): AC-SD-1 to AC-SD-5 on one Market Town save. After `_scratch/a1/zz_doors.rs`.
//! Place ids follow world.yaml's `places:` order: apartments 1, cafe 2, store 7, street 8.
mod headless;
mod social;
use headless::Tables;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
fn id(v: &Value) -> String {
    match v {
        Value::Object(m) => m.get("entity").map(id).unwrap_or_default(),
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}
const DOORS: [(&str, i64, i64); 4] = [("1", 2_000, 400), ("8", -19_700, 2_800), ("7", 1_040, 400), ("8", 8_390, 2_800)];
const PUNCTUAL: [(i64, &str); 2] = [(19_800, "2"), (28_800, "7")];
fn pct(v: &mut [i64], p: usize) -> i64 {
    v.sort_unstable();
    if v.is_empty() { -1 } else { v[(v.len() - 1) * p / 100] }
}
#[test]
fn doors() {
    let save = std::env::var("DOORS_SAVE").expect("DOORS_SAVE");
    let facts = social::facts_of(&Tables::read(std::path::Path::new(&save)));
    let (mut walking, mut seated) = (BTreeSet::new(), BTreeSet::new());
    let mut place: BTreeMap<String, String> = BTreeMap::new();
    let mut part: BTreeMap<String, (i64, String)> = BTreeMap::new();
    let mut by_kind: BTreeMap<&str, u64> = BTreeMap::new();
    let (mut all, mut zone, mut bands) = (0u64, 0u64, 0u64);
    let mut hours: BTreeMap<i64, u64> = BTreeMap::new();
    let (mut delays, mut late) = (Vec::new(), Vec::new());
    let (mut parts, mut there, mut punctual, mut on_time, mut missed) = (0u64, 0u64, 0u64, 0u64, 0u64);
    let mut starts: BTreeMap<i64, u64> = BTreeMap::new();
    for f in &facts {
        let kind = f.event_type().as_str();
        if !["stopped-short", "walk-started", "walk-ended", "sat-down", "stood-up", "person-entered-place", "agenda-changed", "routine-assigned"].contains(&kind) { continue; }
        let b: Value = serde_json::from_slice(f.payload().payload()).unwrap_or_default();
        let person = b.get("person").map(id).unwrap_or_default();
        let t = f.at().seconds();
        match kind {
            "sat-down" => { seated.insert(person); }
            "stood-up" => { seated.remove(&person); }
            "person-entered-place" => { place.insert(person, b.get("place").or(b.pointer("/location/place")).map(id).unwrap_or_default()); }
            "walk-started" => { walking.insert(person); *starts.entry(t.rem_euclid(86_400) / 60).or_default() += 1; }
            "agenda-changed" => {
                let to = b.get("place").map(id).unwrap_or_default();
                if part.remove(&person).is_some() { missed += 1; }
                let must = PUNCTUAL.contains(&(t.rem_euclid(86_400), to.as_str()));
                if must { punctual += 1; } else { parts += 1; }
                if place.get(&person) == Some(&to) { if must { on_time += 1; } else { there += 1; } }
                else { part.insert(person, (t, to)); }
            }
            "walk-ended" => {
                walking.remove(&person);
                if !b["outcome"].to_string().contains("arrived") { continue; }
                if let Some((from, to)) = part.get(&person).cloned() && place.get(&person) == Some(&to) {
                    part.remove(&person);
                    if PUNCTUAL.contains(&(from.rem_euclid(86_400), to.as_str())) { late.push(t - from); } else { delays.push(t - from); }
                }
            }
            "stopped-short" => {
                all += 1;
                let by = b.get("by").map(id).unwrap_or_default();
                let who = if by.is_empty() { "unnamed" } else if seated.contains(&by) { "seated" } else if walking.contains(&by) { "walker" } else if place.contains_key(&by) { "idle" } else { "solid" };
                *by_kind.entry(who).or_default() += 1;
                if who != "walker" { continue; }
                let r = &b["reached"];
                let at = r.get("place").map(id).unwrap_or_default();
                let g = |k: &str| r.pointer(k).and_then(Value::as_i64).unwrap_or(0);
                let (x, y) = (g("/local/x"), g("/local/y"));
                if !DOORS.iter().any(|(p, dx, dy)| *p == at && (x - dx).pow(2) + (y - dy).pow(2) <= 9_000_000) { continue; }
                zone += 1;
                let h = t.rem_euclid(86_400) / 3_600;
                *hours.entry(h).or_default() += 1;
                if (6..8).contains(&h) || (20..23).contains(&h) { bands += 1; }
            }
            _ => {}
        }
    }
    println!("DOORS stopped-short {all} {by_kind:?}; walker at doors {zone}; in 06-08 and 20-23 h {bands}; by hour {hours:?}");
    println!("DOORS parts {parts}, already there {there}, arrived {} median {} s p95 {} s p99 {} s; parts never reached {missed}", delays.len(), pct(&mut delays, 50), pct(&mut delays, 95), pct(&mut delays, 99));
    println!("DOORS punctual {punctual}, there at the start {on_time}, late {} median {} s max {} s", late.len(), pct(&mut late, 50), pct(&mut late, 100));
    let mut busiest: Vec<_> = starts.into_iter().collect();
    busiest.sort_by(|a, b| b.1.cmp(&a.1));
    println!("DOORS busiest minutes {:?}", busiest.iter().take(8).map(|(m, n)| format!("{:02}:{:02} {n}", m / 60, m % 60)).collect::<Vec<_>>());
}
