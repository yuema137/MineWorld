//! Scratch (never merged): greetings, invitations and late arrivals, for the comparison ARC-392 asks for.
mod headless;
mod social;
use headless::{Tables, fresh, mineworld, stderr};
use std::collections::BTreeMap;
const GREETINGS: [&str; 6] = ["Good morning.", "Lovely day, isn't it?", "Have you been here long?", "Hello again.", "Busy in here today.", "Nice to see you."];
const MARKET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");
#[test]
fn count() {
    for pace in ["120", "900"] {
        for seed in ["1", "7", "42"] {
            let save = fresh(&format!("sociable-{pace}-{seed}"));
            let out = mineworld(&["run", MARKET, "--headless", "--seed", seed, "--days", "30", "--pace", pace, "--save", save.to_str().unwrap()]);
            assert!(out.status.success(), "{}", stderr(&out));
            let facts = social::facts_of(&Tables::read(&save));
            let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
            let mut greets = 0;
            let (mut shifts, mut present) = (0, 0);
            for fact in &facts {
                let kind = fact.event_type().as_str().to_owned();
                let v: serde_json::Value = serde_json::from_slice(fact.payload().payload()).unwrap_or_default();
                if kind == "spoke" && GREETINGS.iter().any(|g| v.to_string().contains(&serde_json::json!(g).to_string())) { greets += 1; }
                if kind == "shift-started" { shifts += 1; present += usize::from(v["present"] == true); }
                *kinds.entry(kind).or_default() += 1;
            }
            println!("SOC pace {pace} seed {seed}: greetings {greets}; shifts {present}/{shifts}; {kinds:?}");
        }
    }
}
