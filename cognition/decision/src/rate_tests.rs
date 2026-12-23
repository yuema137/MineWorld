//! `PerHour`, `chance_ppm`, `Draw::ppm` and the consult bound (`ARC-392`; `pr-research-parity.md` §5.1, b1).
//!
//! Expected values are worked by hand from the formula `p_ppm = min(10⁶, rate_milli · Δt · 1 000 / 3 600)`,
//! never printed by the code under test.

use mineworld_contracts::{ActionRequest, EntityId, Observation, SimDuration, WorldTime};
use serde_json::Value;

use crate::draw::Draw;
use crate::model::{Configured, Consult, DecisionModel, SeatModel};
use crate::rate::{MILLION, PerHour, chance_ppm, check_period, longest_gap};

fn seconds(value: i64) -> SimDuration {
    SimDuration::from_seconds(value)
}

/// Rule's greeting band: 20 % per 900 s consult is 0.8 per world hour.
const GREET: PerHour = PerHour::per_consult(20, 900);

#[test]
fn a_per_consult_chance_reads_as_its_rate() {
    assert_eq!(GREET.as_milli(), 800);
    assert_eq!(PerHour::per_consult(90, 900).as_milli(), 3_600);
    assert_eq!(PerHour::per_consult(85, 900).as_milli(), 3_400);
    assert_eq!(PerHour::per_consult(100, 3_600).as_milli(), 1_000);
}

#[test]
fn chance_ppm_is_exact_at_one_sixty_and_nine_hundred_seconds() {
    // 800 · 1 · 1000 / 3600 = 222.2 → 222; 800 · 60 · 1000 / 3600 = 13 333.3 → 13 333; at 900: 200 000 exactly.
    assert_eq!(chance_ppm(GREET, seconds(1)), 222);
    assert_eq!(chance_ppm(GREET, seconds(60)), 13_333);
    assert_eq!(chance_ppm(GREET, seconds(900)), 200_000);
    // The 900 s fixed point for every whole percent.
    for percent in 0..=100 {
        let rate = PerHour::per_consult(percent, 900);
        assert_eq!(
            chance_ppm(rate, seconds(900)),
            u64::from(percent) * 10_000,
            "{percent} %"
        );
    }
}

#[test]
fn chance_ppm_saturates_and_no_gap_is_no_chance() {
    let busiest = PerHour::per_consult(90, 900);
    assert_eq!(chance_ppm(busiest, seconds(1_000)), MILLION);
    assert_eq!(chance_ppm(busiest, seconds(86_400)), MILLION);
    assert_eq!(chance_ppm(busiest, seconds(0)), 0);
    assert_eq!(chance_ppm(busiest, seconds(-5)), 0);
    assert_eq!(chance_ppm(PerHour::ZERO, seconds(900)), 0);
}

#[test]
fn chance_ppm_is_monotone_in_the_gap() {
    let rate = PerHour::per_consult(85, 900);
    let mut previous = 0;
    for gap in 0..=1_200 {
        let chance = chance_ppm(rate, seconds(gap));
        assert!(chance >= previous, "Δt {gap}: {chance} < {previous}");
        previous = chance;
    }
}

/// The expected number of initiatives over one 900 s span, in millionths, consulted every `gap` seconds.
fn expected_per_900(rate: PerHour, gap: i64) -> u64 {
    chance_ppm(rate, seconds(gap)) * u64::try_from(900 / gap).expect("positive")
}

/// INV-RP-6 for the linear form: the expected count per world time is the rate at every cadence, up to the
/// floor of one ppm per consult. Mutant M-b2 (`1 − (1 − p₀)^(Δt/900)`) gives 1.78 at Δt 60 for λΔt₉₀₀ = 0.85.
#[test]
fn the_expected_count_is_the_rate_at_every_cadence() {
    for percent in [10, 20, 50, 85, 90] {
        let rate = PerHour::per_consult(percent, 900);
        let at_900 = expected_per_900(rate, 900);
        for gap in [1, 5, 30, 60, 90, 300, 450] {
            let at_gap = expected_per_900(rate, gap);
            let floor_loss = u64::try_from(900 / gap).expect("positive");
            assert!(
                at_900 - at_gap <= floor_loss,
                "{percent} % at Δt {gap}: {at_gap} vs {at_900} per million"
            );
        }
    }
}

fn observation(observer: u64, at: i64) -> Observation<Value> {
    Observation::new(EntityId::from_raw(observer), WorldTime::from_seconds(at))
}

/// `ppm(n)` is percent-major: below `p · 10 000` exactly when `below(100, n)` is below `p`.
#[test]
fn a_ppm_draw_agrees_with_the_percent_draw_at_whole_percents() {
    for (seed, observer, at) in [(0, 1, 0), (7, 3, 901), (u64::MAX, 12, 2_592_017)] {
        for n in 0..32 {
            let draw = Draw::new(seed, &observation(observer, at));
            let percent = draw.below(100, n);
            let ppm = draw.ppm(n);
            assert!(ppm < MILLION);
            assert_eq!(ppm / 10_000, percent, "seed {seed}, n {n}");
        }
    }
}

/// Over 10⁵ seeded draws the frequency of `ppm < p` is `p` within 3 standard errors, at a chance that is not a
/// whole percent (Δt 60 for 20 % per 900 s: 13 333 ppm).
#[test]
fn a_ppm_draw_is_uniform_enough_for_a_fractional_chance() {
    let chance = chance_ppm(GREET, seconds(60));
    let trials = 100_000_u64;
    let hits = (0..trials)
        .filter(|i| {
            Draw::new(7, &observation(3, i64::try_from(*i).expect("small"))).ppm(0) < chance
        })
        .count() as f64;
    let p = chance as f64 / MILLION as f64;
    let expected = p * trials as f64;
    let se = (trials as f64 * p * (1.0 - p)).sqrt();
    assert!(
        (hits - expected).abs() <= 3.0 * se,
        "{hits} hits against {expected} ± {se}"
    );
}

#[test]
fn the_longest_gap_is_one_over_the_busiest_draw() {
    assert_eq!(
        longest_gap(PerHour::per_consult(90, 900)),
        Some(seconds(1_000))
    );
    assert_eq!(
        longest_gap(PerHour::per_consult(85, 900)),
        Some(seconds(1_058))
    );
    assert_eq!(longest_gap(PerHour::ZERO), None);
    let busiest = PerHour::per_consult(90, 900);
    let longest = longest_gap(busiest).expect("bounded");
    assert_eq!(chance_ppm(busiest, longest), MILLION);
}

/// A model whose busiest draw is 90 % per 900 s.
#[derive(Debug, Default)]
struct Busy;

impl DecisionModel for Busy {
    const ID: &'static str = "busy";
    const PACKAGE: mineworld_sdk::Package = mineworld_sdk::package!();
    type Parameters = ();

    fn decide(&self, (): &(), _: &Consult<'_>) -> Option<ActionRequest> {
        None
    }

    fn step(&self, (): &(), _: &Consult<'_>) -> Option<ActionRequest> {
        None
    }

    fn busiest_draw(&self, (): &()) -> PerHour {
        PerHour::per_consult(90, 900)
    }

    fn addressed(
        &self,
        (): &(),
        _: EntityId,
        _: &mineworld_contracts::EventEnvelope,
    ) -> Option<mineworld_contracts::WorldTime> {
        None
    }
}

#[test]
fn a_period_beyond_a_model_s_bound_is_refused_by_name() {
    let busy = Configured::<Busy>::default();
    let models: [&dyn SeatModel; 1] = [&busy];
    assert_eq!(check_period(models, seconds(900)), Ok(()));
    assert_eq!(check_period(models, seconds(1_000)), Ok(()));
    let refused = check_period(models, seconds(1_001)).expect_err("too slow");
    assert_eq!(refused.model, "busy");
    assert_eq!(refused.longest, seconds(1_000));
    let said = refused.to_string();
    assert!(
        said.contains("'busy'") && said.contains("1001") && said.contains("1000"),
        "{said}"
    );
}
