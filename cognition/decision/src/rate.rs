//! Initiative as a world-time rate: a chance per consult derived from the time the consult covers
//! (`DECISIONS.md` `ARC-392`; `pr-research-parity.md` §5.1, D-RP-8).
//!
//! ```text
//! PerHour(rate_milli)            events per world hour, in thousandths: an integer, never a float
//! chance_ppm(λ, Δt)              p = min(1, λ·Δt), in parts per million, exact in u64
//! Draw::ppm(n)                   the nth draw in 0..1 000 000, whose percent is Draw::below(100, n)
//! longest_gap(busiest)           Δt_max = 1 / max_draw(Σλ): the longest consult gap a model allows
//! ```
//!
//! **Why linear.** Treat the initiative of kind *i* as a Poisson process of rate λᵢ. A seat consulted after Δt
//! can act at most once, so a Bernoulli trial with `pᵢ = λᵢ·Δt` has an expected count of exactly `λᵢ·Δt`; summed
//! over consults covering *T* seconds that is `λᵢ·T`, whatever the gaps were, provided `Σᵢ λᵢ·Δt ≤ 1` so that the
//! outcomes of one draw fit in it. `1 − e^{−λΔt}` keeps "at least one" instead and under-counts by about `λΔt/2`
//! relative. Research counts events, so the linear form is the one that makes counts cadence-invariant
//! (INV-RP-6). A gap beyond the bound is refused at a host's start ([`longest_gap`]), never silently saturated.
//!
//! **The fixed point at 900 s.** Every rate in RP-b1 is a per-consult chance of `p₀` percent at the 900 s pace it
//! was designed at, read as `λ = p₀ / 900 s` ([`PerHour::per_consult`]). At `Δt = 900` [`chance_ppm`] gives exactly
//! `p₀ · 10 000`, and [`crate::Draw::ppm`] is built so that `ppm(n) < p₀ · 10 000` exactly when
//! `below(100, n) < p₀`: a band at the design cadence chooses what it chose before, draw for draw.

use core::fmt;

use mineworld_contracts::SimDuration;

/// One in a million: the unit of a chance.
pub const MILLION: u64 = 1_000_000;

/// A world hour, in seconds.
const HOUR: u64 = 3_600;

/// A rate of events per world hour, in thousandths (`800` is 0.8 per hour).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct PerHour(u32);

impl PerHour {
    /// No initiative at all.
    pub const ZERO: Self = Self(0);

    /// A rate of `milli` thousandths of an event per world hour.
    pub const fn milli(milli: u32) -> Self {
        Self(milli)
    }

    /// The rate of a chance of `percent` per consult at a cadence of `seconds`: `λ = p₀ / Δt₀`.
    ///
    /// # Panics
    ///
    /// At compile time, when used in a constant, if the rate is not a whole number of thousandths per hour,
    /// so that no constant rounds silently; and when `seconds` is not positive.
    pub const fn per_consult(percent: u32, seconds: u32) -> Self {
        assert!(seconds > 0, "a cadence is at least one second");
        // percent / 100 per `seconds` = percent · 36 000 / seconds thousandths per hour.
        let scaled = percent as u64 * 36_000;
        assert!(
            scaled.is_multiple_of(seconds as u64),
            "the rate is not a whole number of thousandths per hour"
        );
        let milli = scaled / seconds as u64;
        assert!(milli <= u32::MAX as u64, "the rate fits in u32");
        Self(milli as u32)
    }

    /// The rate in thousandths of an event per world hour.
    pub const fn as_milli(self) -> u32 {
        self.0
    }

    /// The sum of two rates that share one draw.
    #[must_use]
    pub const fn plus(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

impl fmt::Display for PerHour {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:03} per world hour", self.0 / 1_000, self.0 % 1_000)
    }
}

/// `p = min(1, λ·Δt)` in parts per million: `min(1 000 000, rate_milli · Δt_s · 1 000 / 3 600)`, rounded down.
/// A gap that is zero or negative is no exposure, so no chance.
pub fn chance_ppm(rate: PerHour, elapsed: SimDuration) -> u64 {
    let Ok(seconds) = u64::try_from(elapsed.seconds()) else {
        return 0;
    };
    let exposure = u64::from(rate.0)
        .saturating_mul(seconds)
        .saturating_mul(1_000)
        / HOUR;
    exposure.min(MILLION)
}

/// The longest consult gap at which `busiest` (the largest sum of rates sharing one draw) still fits in one
/// draw: `Δt_max = 1 / busiest`, the largest whole second with `chance_ppm(busiest, Δt) ≤ 1 000 000` before
/// saturation. `None`: no initiative, so any gap.
pub fn longest_gap(busiest: PerHour) -> Option<SimDuration> {
    if busiest.0 == 0 {
        return None;
    }
    // rate_milli · Δt · 1 000 / 3 600 ≤ 1 000 000  ⇔  Δt ≤ 3 600 000 / rate_milli.
    let seconds = (HOUR * 1_000) / u64::from(busiest.0);
    Some(SimDuration::from_seconds(
        i64::try_from(seconds).unwrap_or(i64::MAX),
    ))
}

/// A host's consult period beyond what a seat's model allows (INV-RP-6): refused at start, by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CadenceTooSlow {
    /// The model's id.
    pub model: String,
    /// The period the host would consult at, in world seconds.
    pub period: SimDuration,
    /// The longest period the model allows.
    pub longest: SimDuration,
    /// The model's busiest draw.
    pub busiest: PerHour,
}

impl fmt::Display for CadenceTooSlow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a consult period of {} world seconds is too slow for the '{}' model: its busiest draw takes \
             {} of initiative, so one consult covers at most {} world seconds (ARC-392, INV-RP-6)",
            self.period.seconds(),
            self.model,
            self.busiest,
            self.longest.seconds(),
        )
    }
}

impl std::error::Error for CadenceTooSlow {}

/// Refuses `period` when it is longer than any of `models` allows ([`longest_gap`]).
///
/// # Errors
///
/// The first model, in the order given, whose bound `period` exceeds.
pub fn check_period<'a>(
    models: impl IntoIterator<Item = &'a dyn crate::SeatModel>,
    period: SimDuration,
) -> Result<(), CadenceTooSlow> {
    for model in models {
        let busiest = model.busiest_draw();
        if let Some(longest) = longest_gap(busiest)
            && period > longest
        {
            return Err(CadenceTooSlow {
                model: model.id().to_string(),
                period,
                longest,
                busiest,
            });
        }
    }
    Ok(())
}
