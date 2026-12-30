//! The joint initiative roll: every initiative band of the paced rule on one draw, over disjoint ranges
//! (`DECISIONS.md` `ARC-392`, operator ruling (A) of 2026-12-13; red-team conditions A-1 … A-3).
//!
//! ```text
//! bands       in today's order: the social roll (leave, or invite and join), the rest band, the offered
//!             band, the walking roll (greet, approach or pass through, a doorway, wander). The agenda was the
//!             first until 2026-12-29: setting out is now certain, before the roll (`ARC-392`)
//! would act   each band's request, built with its own seeded sub-draws before the roll (A-1): a band that
//!             would do nothing if hit (nobody to invite, nothing offered) has no range
//! ranges      band j's range is λⱼ·Δt · Mⱼ wide, where λⱼ is its 900 s chance read as a rate and Mⱼ the share
//!             of a 900 s consult no earlier band would have taken, ∏ (1 − pᵢ) over the earlier groups that act
//! the roll    one ppm draw (JOINT_DRAW); the band whose range holds it is the consult's, its precomputed
//!             request returned; past every range, nothing
//! ```
//!
//! **Why one draw.** Before the ruling each band drew independently in sequence, so an earlier band masked a
//! later one by its own chance at that consult: at 900 s the agenda took 90 % of an away person's consults and
//! the walking roll behind it 10 %, at 60 s 6 % and 94 % (`pr-research-parity.md` §14.2, STOP). Laid out on one
//! draw, each band's chance is linear in Δt with a fixed width per world second, so the expected count of each
//! kind per world hour is the same at every gap up to 900 s, and at 900 s the outcome *distribution* is today's:
//! band j acts with `pⱼ·∏ᵢ<ⱼ (1 − pᵢ)`, exactly as the independent draws made it act. What was today's 900 s
//! saturation — the share an earlier band took — becomes the rate at every cadence.
//!
//! **Groups.** Bands that already shared a draw (the walking roll's four, inviting and joining) keep sharing:
//! they are one group, whose bands are disjoint among themselves and together mask the groups after them by the
//! sum of their chances.

use mineworld_contracts::{ActionRequest, SimDuration};
use mineworld_decision::{Draw, MILLION, PerHour, chance_ppm};

/// The joint roll's draw index: new, so that every band's sub-draws (whom, which, where) keep their indices and
/// salts (A-1). 7 was free.
pub(crate) const JOINT_DRAW: u64 = 7;

/// The pace every band's chance was designed at: the 900 s consult (`ARC-27`).
const DESIGNED: SimDuration = SimDuration::from_seconds(900);

/// One band: its rate, and what it would do if hit — `None` when it would do nothing (no range), `Some(None)`
/// when it would end the consult asking for nothing (my walk already goes there).
pub(crate) struct Band {
    pub(crate) rate: PerHour,
    pub(crate) would: Option<Option<ActionRequest>>,
}

impl Band {
    pub(crate) const fn new(rate: PerHour, would: Option<Option<ActionRequest>>) -> Self {
        Self { rate, would }
    }

    /// A band whose request, if any, is what it does; with none it has no range.
    pub(crate) fn request(rate: PerHour, request: Option<ActionRequest>) -> Self {
        Self::new(rate, request.map(Some))
    }
}

/// The consult's initiative: the band the joint roll hits, `elapsed` after the last consult. `None`: no band.
pub(crate) fn roll(
    groups: Vec<Vec<Band>>,
    draw: &Draw,
    elapsed: SimDuration,
) -> Option<Option<ActionRequest>> {
    let point = draw.ppm(JOINT_DRAW);
    // The share of a 900 s consult no earlier group would have taken, in ppm.
    let mut untaken = MILLION;
    let mut start = 0_u64;
    for group in groups {
        let mut taken = 0_u64;
        for band in group {
            let Some(would) = band.would else {
                continue;
            };
            let width = chance_ppm(band.rate, elapsed) * untaken / MILLION;
            if point < start + width {
                return Some(would);
            }
            start += width;
            taken += chance_ppm(band.rate, DESIGNED);
        }
        untaken = untaken * (MILLION - taken.min(MILLION)) / MILLION;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use mineworld_contracts::{EntityId, Observation, WorldTime};
    use mineworld_group_activity::LeaveGroupActivity;
    use serde_json::Value;

    fn request(n: u64) -> ActionRequest {
        crate::act::request(EntityId::from_raw(n), &LeaveGroupActivity {})
    }

    fn draw(seed: u64) -> Draw {
        Draw::new(
            seed,
            &Observation::<Value>::new(EntityId::from_raw(3), WorldTime::from_seconds(36_000)),
        )
    }

    /// Two groups of 90 % and 85 %: at 900 s the second acts 0.85 · 0.10 of the time, today's masked share; at
    /// 60 s each acts at its effective rate · 60, so per world second nothing depends on the gap.
    #[test]
    fn each_band_acts_at_its_masked_900_s_share_per_world_second() {
        let (first, second) = (PerHour::per_consult(90, 900), PerHour::per_consult(85, 900));
        let share = |gap: i64, which: u64| -> f64 {
            let n = 200_000_u64;
            let hits = (0..n)
                .filter(|seed| {
                    roll(
                        vec![
                            vec![Band::request(first, Some(request(1)))],
                            vec![Band::request(second, Some(request(2)))],
                        ],
                        &draw(*seed),
                        SimDuration::from_seconds(gap),
                    )
                    .flatten()
                    .is_some_and(|hit| hit.actor().raw() == which)
                })
                .count();
            hits as f64 / n as f64
        };
        for (gap, expected) in [(900, 0.085), (60, 0.085 * 60.0 / 900.0)] {
            let seen = share(gap, 2);
            let se = (expected * (1.0 - expected) / 200_000.0_f64).sqrt();
            assert!(
                (seen - expected).abs() <= 4.0 * se,
                "gap {gap}: {seen} against {expected}"
            );
        }
        let seen = share(900, 1);
        assert!(
            (seen - 0.9).abs() < 0.005,
            "the first band at 900 s: {seen}"
        );
    }

    /// A band that would do nothing has no range and masks nobody: the next band acts at its full chance.
    #[test]
    fn a_band_that_would_not_act_takes_no_range() {
        let hits = (0..100_000_u64)
            .filter(|seed| {
                roll(
                    vec![
                        vec![Band::request(PerHour::per_consult(90, 900), None)],
                        vec![Band::request(
                            PerHour::per_consult(50, 900),
                            Some(request(2)),
                        )],
                    ],
                    &draw(*seed),
                    SimDuration::from_seconds(900),
                )
                .is_some()
            })
            .count();
        assert!((48_000..52_000).contains(&hits), "{hits}");
    }
}
