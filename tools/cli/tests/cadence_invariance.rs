//! Cadence only changes granularity (`DECISIONS.md` `ARC-392`; `pr-research-parity.md` §7.2, INV-RP-6), the CI
//! version: rule-only Market Town, seed 1, one day, consulted every 60 world seconds and every 900, with reply
//! consults on in both. The counts of conversations begun and of walks begun agree within 25 % of the 60 s count (operator ruling 2026-12-13: the stateless residual masking bias, §5.1, is accepted and reported; rule's tolerance is 25 %).
//!
//! The five-seed, three-day comparison is the evidence of PR RP-b1 (`evidence/research-parity/`) and is not
//! repeated here. Mutants this must catch: M-b1 (a chance per consult with no Δt: 15 times the initiatives at 60 s)
//! and M-b3 (no reply consults: at 900 s a conversation cannot outlive one exchange, at 60 s it can).

mod headless;

use headless::{mineworld, stderr, stdout};

const MARKET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");

/// The count a `facts <type> N` line reports, or 0 when the type never occurred.
fn facts(printed: &str, event_type: &str) -> u64 {
    printed
        .lines()
        .filter_map(|line| line.strip_prefix("facts"))
        .map(str::trim_start)
        .find_map(|rest| {
            let (name, count) = rest.split_once(' ')?;
            (name == event_type).then(|| count.trim().parse().ok())?
        })
        .unwrap_or(0)
}

fn run_at(pace: u32) -> String {
    let pace = pace.to_string();
    let output = mineworld(&[
        "run",
        MARKET,
        "--headless",
        "--seed",
        "1",
        "--days",
        "1",
        "--pace",
        &pace,
    ]);
    assert!(
        output.status.success(),
        "run --pace {pace} failed: {}",
        stderr(&output)
    );
    stdout(&output)
}

#[test]
fn conversations_and_walks_per_world_day_do_not_depend_on_the_consult_cadence() {
    let fine = run_at(60);
    let coarse = run_at(900);
    for event_type in ["conversation-started", "walk-started"] {
        let (at_60, at_900) = (facts(&fine, event_type), facts(&coarse, event_type));
        eprintln!("{event_type}: {at_60} at 60 s, {at_900} at 900 s");
        assert!(at_60 > 0, "{event_type} occurs at 60 s");
        let tolerance = at_60.div_ceil(100) * 25;
        assert!(
            at_60.abs_diff(at_900) <= tolerance,
            "{event_type}: {at_60} per day at 60 s and {at_900} at 900 s differ by more than 25 %"
        );
    }
}

/// Red team D-b-12-1: `motivated`'s routine choices (eating, buying) are offered at every consult, gate closed or
/// open, so they are condition-class — need-driven, self-limiting — and their counts per world day do not depend on
/// the cadence. Every seat `motivated`, seed 1, one day: purchases (`sold`) within 15 % and meals
/// (`items-consumed`) within 25 % of the 60 s count (the tolerances fixed before the run; one seed is noisy, and the
/// five-seed comparison is the PR's evidence).
#[test]
fn motivated_purchases_and_meals_per_world_day_do_not_depend_on_the_consult_cadence() {
    let decisions = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../cognition/motivated/examples/social-cafe-all-motivated.yaml"
    );
    let run = |pace: &str| {
        let output = mineworld(&[
            "run",
            MARKET,
            "--headless",
            "--seed",
            "1",
            "--days",
            "1",
            "--pace",
            pace,
            "--decisions",
            decisions,
        ]);
        assert!(
            output.status.success(),
            "run --pace {pace}: {}",
            stderr(&output)
        );
        stdout(&output)
    };
    let (fine, coarse) = (run("60"), run("900"));
    for (event_type, percent) in [("sold", 15), ("items-consumed", 25)] {
        let (at_60, at_900) = (facts(&fine, event_type), facts(&coarse, event_type));
        eprintln!("motivated {event_type}: {at_60} at 60 s, {at_900} at 900 s");
        assert!(at_60 > 0, "{event_type} occurs at 60 s");
        assert!(
            at_60.abs_diff(at_900) * 100 <= at_60 * percent,
            "motivated {event_type}: {at_60} at 60 s and {at_900} at 900 s differ by more than {percent} %"
        );
    }
}
