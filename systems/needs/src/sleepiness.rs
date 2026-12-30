//! What an awake person feels of their sleepiness: the number, and the word for it (`ARC-395`, `ARC-428`).
//!
//! ```text
//! kss          the felt KSS, sleep inertia included; the number the record shows
//! alone        the same without inertia: what being awake and the time of day alone would say
//! word         the band of `kss`; in a world that states `rested`, `just-woken` when `kss` is over the first
//!              threshold and `alone` is not: only the waking lifts it
//! ```
//!
//! `just-woken` changes no number and is no more severe than `alert`.

use mineworld_contracts::WorldTime;

use crate::component::Needs;
use crate::interactions::NeedsParameters;
use crate::three_process::{SleepinessWord, disclosed_kss};

/// An awake person's sleepiness at one instant, in a `three-process` world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sleepiness {
    /// The felt KSS in tenths, 10 … 90.
    kss_tenths: u16,
    /// The KSS in tenths without sleep inertia, 10 … 90.
    alone_tenths: u16,
    thresholds: [u16; 4],
    /// Whether the world tells just having woken from being short of sleep.
    tells_just_woken: bool,
}

impl Sleepiness {
    /// The sleepiness of a person with `needs`, awake since `awake_since`, at `now`; `None` asleep and in a
    /// `linear` world.
    pub fn of(
        needs: &Needs,
        now: WorldTime,
        parameters: &NeedsParameters,
        awake_since: WorldTime,
    ) -> Option<Self> {
        Some(Self {
            kss_tenths: disclosed_kss(needs.raw_kss_tenths(now, parameters, awake_since)?),
            alone_tenths: disclosed_kss(needs.overcome_kss_tenths(now, parameters)?),
            thresholds: parameters.sleepiness_thresholds.0,
            tells_just_woken: parameters.rested.0.is_some(),
        })
    }

    /// The felt KSS in tenths, 10 … 90.
    pub const fn kss_tenths(&self) -> u16 {
        self.kss_tenths
    }

    /// The word for it.
    pub fn word(&self) -> SleepinessWord {
        let [first, ..] = self.thresholds;
        if self.tells_just_woken && self.kss_tenths >= first && self.alone_tenths < first {
            SleepinessWord::JustWoken
        } else {
            SleepinessWord::of(self.kss_tenths, self.thresholds)
        }
    }

    /// How many tenths one of the two numbers must move before the word can change; at least 1.
    pub fn tenths_to_another_word(&self) -> u16 {
        let [first, ..] = self.thresholds;
        let band = usize::from(SleepinessWord::band(self.kss_tenths, self.thresholds));
        let below = |limit: u16, value: u16| value - limit + 1;
        let out_of_band = {
            let down = band.checked_sub(1).map_or(u16::MAX, |lower| {
                below(self.thresholds[lower], self.kss_tenths)
            });
            let up = self
                .thresholds
                .get(band)
                .map_or(u16::MAX, |upper| upper - self.kss_tenths);
            down.min(up)
        };
        if !self.tells_just_woken || band == 0 {
            return out_of_band;
        }
        if self.alone_tenths < first {
            // Just woken: until the number falls below the first threshold, or the other reaches it.
            below(first, self.kss_tenths).min(first - self.alone_tenths)
        } else {
            out_of_band.min(below(first, self.alone_tenths))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Sleepiness;

    /// Over every pair of numbers: while neither has moved by `tenths_to_another_word`, the word is the same. So a
    /// search may step over that much and miss no change (`occasion.rs`).
    #[test]
    fn no_word_changes_before_a_number_has_moved_that_far() {
        for (thresholds, tells_just_woken) in [
            ([55, 65, 75, 85], true),
            ([40, 52, 70, 71], true),
            ([55, 65, 75, 85], false),
        ] {
            let at = |kss_tenths, alone_tenths| Sleepiness {
                kss_tenths,
                alone_tenths,
                thresholds,
                tells_just_woken,
            };
            for kss in 10..=90_u16 {
                for alone in 10..=kss {
                    let here = at(kss, alone);
                    let still = here.tenths_to_another_word() - 1;
                    let around = |value: u16| {
                        [
                            value.saturating_sub(still).max(10),
                            value,
                            value.saturating_add(still).min(90),
                        ]
                    };
                    for (moved, moved_alone) in around(kss)
                        .into_iter()
                        .flat_map(|k| around(alone).map(|a| (k, a)))
                    {
                        assert_eq!(
                            at(moved, moved_alone).word(),
                            here.word(),
                            "{here:?} to {moved}, {moved_alone}"
                        );
                    }
                }
            }
        }
    }
}
