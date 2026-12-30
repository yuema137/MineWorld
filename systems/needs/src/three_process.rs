//! Sleep pressure and sleepiness as the Three-Process Model of Alertness, in integers
//! (`pr-ps1-sleep-pressure.md` D-PS1-1, D-PS1-2; `person-states.md` §2.2).
//!
//! Written from the primary literature: S. Folkard & T. Åkerstedt (1992), "A three-process model of the
//! regulation of alertness–sleepiness", in Broughton & Ogilvie (eds), *Sleep, Arousal and Performance*,
//! 11–26 (S, C, the sleep recovery with its break point); T. Åkerstedt & S. Folkard (1995), *Sleep*
//! 18(1):1–6 (validation of S and C); T. Åkerstedt & S. Folkard (1997), *Chronobiology International*
//! 14(2):115–123 (U, W); T. Åkerstedt, S. Folkard & C. Portin (2004), *Aviation, Space, and
//! Environmental Medicine* 75(3 Suppl):A75–A83 (the parameter set and the KSS transformation). No code of
//! any implementation is ported; FIPS (AGPL-3) served only as the offline oracle that produced the
//! committed reference curves (`tests/fixtures/tpm-fips/SOURCE.md` in the consumption crate, which
//! holds needs' integration tests).
//!
//! ```text
//! awake:  S(t) = la + (S_wake − la)·e^{d·t}                                   t = hours awake
//! asleep: S(t) = S_sleep + t·g·(bl − ha)            until S reaches bl        (linear recovery)
//!         S(t) = ha − (ha − bl)·e^{g·(t − t_bl)}    after                     (exponential approach)
//! C(τ) = Cm + Ca·cos(2π/24 · (τ − p))          U(τ) = Um + Ua·cos(2π/12 · (τ − p − 3))   τ = hour of day
//! W(t) = Wc·e^{Wd·t}                           awake only
//! KSS  = 10.6 − 0.6·(S + C + U + W)
//! ```
//!
//! In MineWorld units the stored level is the pressure `T = 1 000·(ha − S)/(ha − la)` (0 rested, never
//! 1 000 awake), so every reader of `tiredness` keeps its meaning. Inside this module pressure is kept
//! in millionths of the scale ([`Pressure`]) and S, C, U, W and alertness in millionths of a unit.
//!
//! Integer only, enforced (`#![deny(clippy::float_arithmetic)]`, I-PS1-2): `e^{−x}` is `2^{−x/ln 2}`
//! from a committed table at 1/64 halvings, linearly interpolated; cosine is a committed table at 96
//! points per day, linearly interpolated. The same bits on every platform.

#![deny(clippy::float_arithmetic)]

use core::fmt;

use serde::{Deserialize, Serialize};

/// Pressure in millionths of the 0 … 1 000 tiredness scale: `1 000 000` is the low asymptote.
pub type Pressure = i64;

/// The full scale of [`Pressure`].
pub const FULL: Pressure = 1_000_000;

/// Seconds in an hour; rates are per hour.
const HOUR: i64 = 3_600;

/// Seconds in a day: the hour of day is the instant modulo a day (the calendar's convention).
pub const DAY: i64 = 86_400;

/// `ln 2`, in billionths.
const LN2_NANO: i128 = 693_147_181;

/// `2^(−i ÷ 64) × 10⁹`, rounded, for `i` = 0 … 64 (computed with R 4.6.2, `round(2^(-(0:64)/64)*1e9)`).
const HALVING: [i128; 65] = [
    1_000_000_000,
    989_228_013,
    978_572_062,
    968_030_897,
    957_603_281,
    947_287_991,
    937_083_817,
    926_989_563,
    917_004_043,
    907_126_088,
    897_354_538,
    887_688_246,
    878_126_080,
    868_666_918,
    859_309_649,
    850_053_177,
    840_896_415,
    831_838_290,
    822_877_739,
    814_013_711,
    805_245_166,
    796_571_076,
    787_990_423,
    779_502_200,
    771_105_413,
    762_799_075,
    754_582_214,
    746_453_864,
    738_413_073,
    730_458_897,
    722_590_403,
    714_806_669,
    707_106_781,
    699_489_836,
    691_954_941,
    684_501_211,
    677_127_773,
    669_833_762,
    662_618_322,
    655_480_606,
    648_419_777,
    641_435_008,
    634_525_479,
    627_690_379,
    620_928_906,
    614_240_268,
    607_623_680,
    601_078_366,
    594_603_558,
    588_198_496,
    581_862_429,
    575_594_615,
    569_394_317,
    563_260_809,
    557_193_371,
    551_191_292,
    545_253_866,
    539_380_399,
    533_570_200,
    527_822_589,
    522_136_891,
    516_512_440,
    510_948_574,
    505_444_643,
    500_000_000,
];

/// `cos(2π·k ÷ 96) × 10⁹`, rounded, for `k` = 0 … 96: one point every 15 minutes of a day (computed with
/// R 4.6.2, `round(cos(2*pi*(0:96)/96)*1e9)`).
const COSINE: [i128; 97] = [
    1_000_000_000,
    997_858_923,
    991_444_861,
    980_785_280,
    965_925_826,
    946_930_129,
    923_879_533,
    896_872_742,
    866_025_404,
    831_469_612,
    793_353_340,
    751_839_807,
    707_106_781,
    659_345_815,
    608_761_429,
    555_570_233,
    500_000_000,
    442_288_690,
    382_683_432,
    321_439_465,
    258_819_045,
    195_090_322,
    130_526_192,
    65_403_129,
    0,
    -65_403_129,
    -130_526_192,
    -195_090_322,
    -258_819_045,
    -321_439_465,
    -382_683_432,
    -442_288_690,
    -500_000_000,
    -555_570_233,
    -608_761_429,
    -659_345_815,
    -707_106_781,
    -751_839_807,
    -793_353_340,
    -831_469_612,
    -866_025_404,
    -896_872_742,
    -923_879_533,
    -946_930_129,
    -965_925_826,
    -980_785_280,
    -991_444_861,
    -997_858_923,
    -1_000_000_000,
    -997_858_923,
    -991_444_861,
    -980_785_280,
    -965_925_826,
    -946_930_129,
    -923_879_533,
    -896_872_742,
    -866_025_404,
    -831_469_612,
    -793_353_340,
    -751_839_807,
    -707_106_781,
    -659_345_815,
    -608_761_429,
    -555_570_233,
    -500_000_000,
    -442_288_690,
    -382_683_432,
    -321_439_465,
    -258_819_045,
    -195_090_322,
    -130_526_192,
    -65_403_129,
    0,
    65_403_129,
    130_526_192,
    195_090_322,
    258_819_045,
    321_439_465,
    382_683_432,
    442_288_690,
    500_000_000,
    555_570_233,
    608_761_429,
    659_345_815,
    707_106_781,
    751_839_807,
    793_353_340,
    831_469_612,
    866_025_404,
    896_872_742,
    923_879_533,
    946_930_129,
    965_925_826,
    980_785_280,
    991_444_861,
    997_858_923,
    1_000_000_000,
];

/// Seconds between two points of [`COSINE`].
const COSINE_STEP: i128 = 900;

/// The highest `high_asymptote_milli` a world may state.
pub(crate) const LEVEL_MOST: u32 = 100_000;

/// The model's constants, each a world parameter (`needs` `three_process`, base only), in integer
/// units. Defaults: Åkerstedt, Folkard & Portin (2004); the same values FIPS's `TPM_make_pvec()` returns.
/// The circadian peak `p` is per person and lives beside it (`circadian_peak_minute`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct ThreeProcess {
    /// `la`, the low asymptote of S, in thousandths: 2 400.
    pub low_asymptote_milli: u32,
    /// `ha`, the high asymptote of S, in thousandths: 14 300.
    pub high_asymptote_milli: u32,
    /// `−d`, how fast S falls awake, millionths per hour: 35 300.
    pub wake_decay_micro_per_hour: u32,
    /// `−g`, how fast S recovers asleep, millionths per hour: 381 356 (`g = ln((14.3 − 14)/(14.3 −
    /// 7.96))/8`).
    pub sleep_recovery_micro_per_hour: u32,
    /// `bl`, the break level where recovery turns from linear to exponential, in thousandths: 12 200.
    pub break_level_milli: u32,
    /// `Cm`, the 24-hour component's mesor, in thousandths: 0.
    pub circadian_mesor_milli: i32,
    /// `Ca`, the 24-hour component's amplitude, in thousandths: 2 500.
    pub circadian_amplitude_milli: u32,
    /// `Um`, the 12-hour component's mesor, in thousandths: −500.
    pub ultradian_mesor_milli: i32,
    /// `Ua`, the 12-hour component's amplitude, in thousandths: 500.
    pub ultradian_amplitude_milli: u32,
    /// `Wc`, sleep inertia at waking, in thousandths: −5 720.
    pub inertia_milli: i32,
    /// `−Wd`, how fast inertia wears off, millionths per hour: 1 510 000.
    pub inertia_decay_micro_per_hour: u32,
    /// The KSS transformation's intercept, in thousandths: 10 600.
    pub kss_intercept_milli: i32,
    /// The KSS transformation's slope per unit of alertness, in thousandths: −600.
    pub kss_slope_milli: i32,
}

impl ThreeProcess {
    /// The published parameter set.
    pub const DEFAULT: Self = Self {
        low_asymptote_milli: 2_400,
        high_asymptote_milli: 14_300,
        wake_decay_micro_per_hour: 35_300,
        sleep_recovery_micro_per_hour: 381_356,
        break_level_milli: 12_200,
        circadian_mesor_milli: 0,
        circadian_amplitude_milli: 2_500,
        ultradian_mesor_milli: -500,
        ultradian_amplitude_milli: 500,
        inertia_milli: -5_720,
        inertia_decay_micro_per_hour: 1_510_000,
        kss_intercept_milli: 10_600,
        kss_slope_milli: -600,
    };

    /// Whether the constants describe a model: `0 < la < bl < ha`, every rate positive, `ha` at most
    /// 100 units, and a negative KSS slope (more alert, less sleepy).
    pub const fn is_valid(&self) -> bool {
        self.low_asymptote_milli < self.break_level_milli
            && self.break_level_milli < self.high_asymptote_milli
            && self.high_asymptote_milli <= LEVEL_MOST
            && self.wake_decay_micro_per_hour > 0
            && self.sleep_recovery_micro_per_hour > 0
            && self.inertia_decay_micro_per_hour > 0
            && self.kss_slope_milli < 0
    }

    fn span_milli(&self) -> i128 {
        i128::from(self.high_asymptote_milli) - i128::from(self.low_asymptote_milli)
    }

    /// The pressure at the break level, `1 000 000·(ha − bl)/(ha − la)`.
    fn break_pressure(&self) -> i128 {
        i128::from(FULL)
            * (i128::from(self.high_asymptote_milli) - i128::from(self.break_level_milli))
            / self.span_milli()
    }

    /// The linear recovery's fall, pressure per hour: `1 000 000·g·(bl − ha)/(ha − la)`, in the scale.
    fn linear_fall_per_hour(&self) -> i128 {
        i128::from(self.sleep_recovery_micro_per_hour)
            * (i128::from(self.high_asymptote_milli) - i128::from(self.break_level_milli))
            / self.span_milli()
    }
}

impl Default for ThreeProcess {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl fmt::Display for ThreeProcess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{{ la {}, ha {}, d −{}, g −{}, bl {}, Cm {}, Ca {}, Um {}, Ua {}, Wc {}, Wd −{}, KSS {} {} }}",
            self.low_asymptote_milli,
            self.high_asymptote_milli,
            self.wake_decay_micro_per_hour,
            self.sleep_recovery_micro_per_hour,
            self.break_level_milli,
            self.circadian_mesor_milli,
            self.circadian_amplitude_milli,
            self.ultradian_mesor_milli,
            self.ultradian_amplitude_milli,
            self.inertia_milli,
            self.inertia_decay_micro_per_hour,
            self.kss_intercept_milli,
            self.kss_slope_milli
        )
    }
}

/// `e^{−rate·t} × 10⁹` for `rate` in millionths per hour and `t` in seconds (`t ≤ 0` is 10⁹).
fn decay_nano(rate_micro_per_hour: u32, seconds: i64) -> i128 {
    if seconds <= 0 {
        return HALVING[0];
    }
    // Halvings × 64 = rate · t · 64 ÷ (3 600 · ln 2), as a fraction n ÷ den.
    let n = i128::from(rate_micro_per_hour) * 1_000 * i128::from(seconds) * 64;
    let den = i128::from(HOUR) * LN2_NANO;
    let steps = n / den;
    let whole = steps / 64;
    if whole >= 64 {
        return 0;
    }
    let index = usize::try_from(steps % 64).expect("0 … 63");
    let within = n % den;
    let fraction = HALVING[index] - (HALVING[index] - HALVING[index + 1]) * within / den;
    fraction >> whole
}

/// `cos(2π·s ÷ day) × 10⁹` for any `s` in seconds.
fn cosine_nano(seconds: i64) -> i128 {
    let s = i128::from(seconds.rem_euclid(DAY));
    let index = usize::try_from(s / COSINE_STEP).expect("0 … 95");
    let within = s % COSINE_STEP;
    COSINE[index] + (COSINE[index + 1] - COSINE[index]) * within / COSINE_STEP
}

/// A level 0 … 1 000 as a pressure.
pub fn pressure_of(level: u16) -> Pressure {
    i64::from(level) * 1_000
}

/// A pressure as the disclosed level 0 … 1 000, rounded to the nearest.
pub fn level_of(pressure: Pressure) -> u16 {
    let rounded = (pressure.clamp(0, FULL) + 500) / 1_000;
    u16::try_from(rounded).expect("0 … 1 000")
}

/// The pressure `seconds` awake after it was `from`: `1 000 000 − (1 000 000 − from)·e^{d·t}`. It rises
/// toward the low asymptote and never reaches it.
pub fn awake(model: &ThreeProcess, from: Pressure, seconds: i64) -> Pressure {
    let gap = i128::from(FULL - from.clamp(0, FULL));
    let left = gap * decay_nano(model.wake_decay_micro_per_hour, seconds) / HALVING[0];
    i64::try_from(i128::from(FULL) - left).expect("within the scale")
}

/// The pressure `seconds` asleep after it was `from`: linear at `g·(bl − ha)` while S is below the break
/// level, then the exponential approach to the high asymptote. A sleep that starts above the break
/// level is exponential from its start (`pr-ps1-sleep-pressure.md` §6 F-PS1-2).
pub fn asleep(model: &ThreeProcess, from: Pressure, seconds: i64) -> Pressure {
    let from = i128::from(from.clamp(0, FULL));
    let seconds = i128::from(seconds.max(0));
    let at_break = model.break_pressure();
    let fall = model.linear_fall_per_hour();
    let (start, exponential_seconds) = if from > at_break {
        // Seconds until the break level: (from − at_break) · 3 600 ÷ fall.
        let to_break = (from - at_break) * i128::from(HOUR) / fall;
        if seconds <= to_break {
            let value = from - fall * seconds / i128::from(HOUR);
            return i64::try_from(value).expect("within the scale");
        }
        (at_break, seconds - to_break)
    } else {
        (from, seconds)
    };
    let exponential_seconds = i64::try_from(exponential_seconds).unwrap_or(i64::MAX);
    let value =
        start * decay_nano(model.sleep_recovery_micro_per_hour, exponential_seconds) / HALVING[0];
    i64::try_from(value).expect("within the scale")
}

/// What a person's sleepiness depends on at one instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    /// Sleep pressure now.
    pub pressure: Pressure,
    /// The instant, in world seconds: its hour of day is `seconds mod 86 400`.
    pub instant: i64,
    /// Seconds since the person last woke (sleep inertia).
    pub awake_seconds: i64,
    /// The person's circadian peak, in minutes after midnight (`p`).
    pub peak_minute: u16,
}

/// Alertness `S + C + U + W`, in millionths of a unit, for an awake person: what they feel, grogginess
/// after waking included.
pub fn alertness_micro(model: &ThreeProcess, moment: &Moment) -> i128 {
    homeostatic_and_circadian_micro(model, moment) + inertia_micro(model, moment)
}

/// Sleep inertia `W = Wc·e^{Wd·t_awake}`, in millionths of a unit.
fn inertia_micro(model: &ThreeProcess, moment: &Moment) -> i128 {
    i128::from(model.inertia_milli)
        * 1_000
        * decay_nano(model.inertia_decay_micro_per_hour, moment.awake_seconds)
        / HALVING[0]
}

/// `S + C + U`, in millionths of a unit: alertness without sleep inertia — FIPS's own default
/// `alertness ~ s + c + u` — which the overcome limit reads (operator ruling on F-PS1-4, 2026-12-13).
pub fn homeostatic_and_circadian_micro(model: &ThreeProcess, moment: &Moment) -> i128 {
    let span = model.span_milli();
    // S = ha − T·(ha − la) / 1 000, with T = pressure / 1 000: in millionths.
    let s =
        i128::from(model.high_asymptote_milli) * 1_000 - i128::from(moment.pressure) * span / 1_000;
    let peak = i64::from(moment.peak_minute) * 60;
    let since_peak = moment.instant - peak;
    let c = i128::from(model.circadian_mesor_milli) * 1_000
        + i128::from(model.circadian_amplitude_milli) * cosine_nano(since_peak) / 1_000_000;
    // The 12-hour component turns twice a day, phase p + 3 h.
    let since_dip = (since_peak - 3 * HOUR).rem_euclid(DAY) * 2;
    let u = i128::from(model.ultradian_mesor_milli) * 1_000
        + i128::from(model.ultradian_amplitude_milli) * cosine_nano(since_dip) / 1_000_000;
    s + c + u
}

/// The Karolinska Sleepiness Scale value in tenths of `alertness` (millionths), rounded half up and
/// **not** clamped: above 90 is beyond the standard scale's top.
fn kss_of(model: &ThreeProcess, alertness: i128) -> i32 {
    // KSS × 10⁶ = intercept·1 000 + slope·alertness ÷ 1 000 (alertness in millionths, slope in milli).
    let micro = i128::from(model.kss_intercept_milli) * 1_000
        + i128::from(model.kss_slope_milli) * alertness / 1_000;
    let tenths = (micro + 50_000).div_euclid(100_000);
    i32::try_from(tenths).unwrap_or(if tenths > 0 { i32::MAX } else { i32::MIN })
}

/// The felt KSS in tenths, sleep inertia included (D-PS1-2): what the person's sleepiness word says.
pub fn kss_tenths(model: &ThreeProcess, moment: &Moment) -> i32 {
    kss_of(model, alertness_micro(model, moment))
}

/// The KSS in tenths from `S + C + U` alone, inertia left out: what the overcome limit reads, so a
/// person groggy just after waking is not overcome for the grogginess (operator ruling on F-PS1-4).
/// `moment.awake_seconds` is not read.
pub fn overcome_kss_tenths(model: &ThreeProcess, moment: &Moment) -> i32 {
    kss_of(model, homeostatic_and_circadian_micro(model, moment))
}

/// An upper bound on how fast the felt KSS of an awake person can change, in tenths per hour.
///
/// `|slope|` times the sum of each term's steepest rate: S falls toward the low asymptote at most
/// `d·(ha − la)` per hour; the 24-hour component turns at most `Ca·2π/24`, the 12-hour one `Ua·2π/12`;
/// inertia wears off at most `Wd·|Wc|`. The tables are interpolated linearly, so no chord is steeper than
/// the curve; the bound is then doubled and given two tenths for integer rounding. A host's scan of this
/// non-monotone value may skip ahead by it (`ARC-398`); it is a bound, never a value anyone perceives.
pub fn kss_tenths_per_hour_bound(model: &ThreeProcess) -> i64 {
    // 2π, rounded up: 6.284.
    const TWO_PI_MILLI: i128 = 6_284;
    let span = model.span_milli();
    let homeostatic = i128::from(model.wake_decay_micro_per_hour) * span / 1_000 + 1;
    let circadian = i128::from(model.circadian_amplitude_milli) * TWO_PI_MILLI / 24 + 1;
    let ultradian = i128::from(model.ultradian_amplitude_milli) * TWO_PI_MILLI / 12 + 1;
    let inertia = i128::from(model.inertia_decay_micro_per_hour)
        * i128::from(model.inertia_milli.unsigned_abs())
        / 1_000
        + 1;
    // Units per hour, in millionths; KSS tenths = |slope| (milli) × rate (micro) ÷ 10⁸, rounded up.
    let rate_micro = homeostatic + circadian + ultradian + inertia;
    let slope = i128::from(model.kss_slope_milli.unsigned_abs());
    let tenths = (slope * rate_micro + 99_999_999) / 100_000_000;
    i64::try_from(tenths * 2 + 2).unwrap_or(i64::MAX)
}

/// The disclosed value: the standard scale, 1.0 … 9.0, in tenths.
pub fn disclosed_kss(raw: i32) -> u16 {
    u16::try_from(raw.clamp(10, 90)).expect("10 … 90")
}

/// How sleepy, in MineWorld's own short words for the Karolinska Sleepiness Scale's anchors' meaning
/// (Åkerstedt & Gillberg 1990, *Int J Neurosci* 52:29–37; the instrument's text is not reproduced,
/// D-PS1-2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SleepinessWord {
    /// Below the first threshold (KSS 1 … 5).
    Alert,
    /// Over the first threshold for sleep inertia alone: just woken, not short of sleep. Only in a world that
    /// states `rested` (`ARC-428`); as mild as [`Alert`](Self::Alert).
    JustWoken,
    /// From the first (KSS 6).
    Drowsy,
    /// From the second (KSS 7).
    Sleepy,
    /// From the third (KSS 8).
    StrugglingToStayAwake,
    /// From the fourth (KSS 9).
    FightingSleep,
}

impl SleepinessWord {
    /// How many bands: the `bands` of a `felt` entry.
    pub const BANDS: u8 = 5;

    /// The band of `kss_tenths` under `thresholds`: 0 … 4.
    pub fn band(kss_tenths: u16, thresholds: [u16; 4]) -> u8 {
        let crossed = thresholds
            .iter()
            .filter(|limit| kss_tenths >= **limit)
            .count();
        u8::try_from(crossed).expect("0 … 4")
    }

    /// The word's slug, as the `felt` list and the record write it.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Alert => "alert",
            Self::JustWoken => "just-woken",
            Self::Drowsy => "drowsy",
            Self::Sleepy => "sleepy",
            Self::StrugglingToStayAwake => "struggling-to-stay-awake",
            Self::FightingSleep => "fighting-sleep",
        }
    }

    /// The word for `kss_tenths` under `thresholds`.
    pub fn of(kss_tenths: u16, thresholds: [u16; 4]) -> Self {
        match Self::band(kss_tenths, thresholds) {
            0 => Self::Alert,
            1 => Self::Drowsy,
            2 => Self::Sleepy,
            3 => Self::StrugglingToStayAwake,
            _ => Self::FightingSleep,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEL: ThreeProcess = ThreeProcess::DEFAULT;

    /// The exponential table: `e^{−ln 2 · 1 h}` per hour at the rate `ln 2` is one halving.
    #[test]
    fn decay_halves_at_one_half_life() {
        let ln2_micro = 693_147;
        assert!((decay_nano(ln2_micro, HOUR) - 500_000_000).abs() < 1_000);
        assert_eq!(decay_nano(ln2_micro, 0), 1_000_000_000);
        assert_eq!(decay_nano(1_510_000, 1_000 * HOUR), 0);
    }

    /// The cosine table at its quarter points and between them.
    #[test]
    fn cosine_at_quarters_and_between() {
        assert_eq!(cosine_nano(0), 1_000_000_000);
        assert_eq!(cosine_nano(DAY / 4), 0);
        assert_eq!(cosine_nano(DAY / 2), -1_000_000_000);
        assert_eq!(cosine_nano(-DAY / 2), -1_000_000_000);
        // cos(2π · 1 h / 24 h) = 0.965 925 826, interpolated between 00:45 and 01:15's neighbours.
        assert!((cosine_nano(HOUR) - 965_925_826).abs() < 10);
        // Halfway between two points, the chord's error is below 5.4 × 10⁻⁴.
        assert!((cosine_nano(450) - 999_464_587).abs() < 600_000);
    }

    /// The linear fall's slope and the break pressure are the design's 67.3 per hour and 176.
    #[test]
    fn recovery_constants() {
        assert_eq!(MODEL.break_pressure(), 176_470);
        assert_eq!(MODEL.linear_fall_per_hour(), 67_298);
    }

    /// One row of a FIPS reference curve (`tests/fixtures/tpm-fips/SOURCE.md`): the minute since the
    /// series began at 07:00, awake or not, minutes in that state, FIPS's T and KSS.
    struct Row {
        minute: i64,
        awake: bool,
        status_minutes: i64,
        tiredness: i64,
        kss_tenths: i64,
    }

    /// A decimal of the fixture in thousandths (`"532.773"` → 532 773), integer only.
    fn milli(text: &str) -> i64 {
        let (sign, digits) = text.strip_prefix('-').map_or((1, text), |rest| (-1, rest));
        let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
        let mut fraction = fraction.to_owned();
        fraction.truncate(3);
        while fraction.len() < 3 {
            fraction.push('0');
        }
        sign * (whole.parse::<i64>().expect("digits") * 1_000
            + fraction.parse::<i64>().expect("digits"))
    }

    fn rows(csv: &str) -> Vec<Row> {
        csv.lines()
            .skip(1)
            .filter(|line| !line.is_empty())
            .map(|line| {
                let cells: Vec<&str> = line.split(',').collect();
                let kss = milli(cells[8]);
                Row {
                    minute: cells[0].parse().expect("a minute"),
                    awake: cells[1] == "1",
                    status_minutes: cells[2].parse().expect("minutes"),
                    tiredness: milli(cells[7]),
                    // 10·KSS rounded half up, from thousandths of KSS.
                    kss_tenths: (kss + 50).div_euclid(100),
                }
            })
            .collect()
    }

    /// The series' first S, FIPS's `S0` 7.96, as the stored level: T = 1 000·(14.3 − 7.96)/11.9 = 532.77.
    const STARTING_LEVEL: u16 = 533;

    /// The series begins at 07:00 on day 0 (the instant 25 200).
    const SERIES_START: i64 = 7 * HOUR;

    /// T-1: our integer model, folded at every change of state exactly as `needs` folds (a level 0 …
    /// 1 000 stored at `fell-asleep` and `woke`), matches FIPS at every 15-minute sample of both curves:
    /// |ΔT| ≤ 2 and, awake, |ΔKSS| ≤ 1 tenth.
    #[test]
    fn matches_fips_reference() {
        for (name, csv) in [
            (
                "continuous-wake-72h",
                include_str!("../tests/fixtures/tpm-fips/continuous-wake-72h.csv"),
            ),
            (
                "nights-then-wake",
                include_str!("../tests/fixtures/tpm-fips/nights-then-wake.csv"),
            ),
        ] {
            let rows = rows(csv);
            assert!(rows.len() > 280, "{name}: {}", rows.len());
            // The stored level and since when, as needs keeps it.
            let mut stored = STARTING_LEVEL;
            let mut since = 0_i64;
            let mut awake_now = true;
            let mut worst = (0_i64, 0_i64);
            for row in &rows {
                if row.awake != awake_now {
                    // A change of state at this row's minute: fold to it, as needs does.
                    let elapsed = (row.minute - since) * 60;
                    let from = pressure_of(stored);
                    let folded = if awake_now {
                        awake(&MODEL, from, elapsed)
                    } else {
                        asleep(&MODEL, from, elapsed)
                    };
                    stored = level_of(folded);
                    since = row.minute;
                    awake_now = row.awake;
                }
                assert_eq!(
                    row.minute - since,
                    row.status_minutes,
                    "{name} {}",
                    row.minute
                );
                let elapsed = (row.minute - since) * 60;
                let pressure = if awake_now {
                    awake(&MODEL, pressure_of(stored), elapsed)
                } else {
                    asleep(&MODEL, pressure_of(stored), elapsed)
                };
                // Both in thousandths of a level: the gap in whole levels, truncated.
                let tiredness_gap = (pressure - row.tiredness).abs() / 1_000;
                assert!(
                    tiredness_gap <= 2,
                    "{name} minute {}: T {} vs FIPS {}",
                    row.minute,
                    pressure,
                    row.tiredness
                );
                worst.0 = worst.0.max(tiredness_gap);
                if awake_now {
                    let kss = kss_tenths(
                        &MODEL,
                        &Moment {
                            pressure,
                            instant: SERIES_START + row.minute * 60,
                            awake_seconds: elapsed,
                            peak_minute: 1_008,
                        },
                    );
                    let gap = (i64::from(kss) - row.kss_tenths).abs();
                    assert!(
                        gap <= 1,
                        "{name} minute {}: KSS {kss} vs FIPS {}",
                        row.minute,
                        row.kss_tenths
                    );
                    worst.1 = worst.1.max(gap);
                }
            }
            println!(
                "{name}: worst |ΔT| {} , worst |ΔKSS| {} tenths",
                worst.0, worst.1
            );
        }
    }

    /// T-2: asleep, the fall is linear at 67.3 per hour above the break level and exponential below it;
    /// from 804 it reaches 150 at FIPS's minute (586, `recovery-804-to-150.csv`) ± 3.
    #[test]
    fn recovery_breakpoint() {
        let from = pressure_of(804);
        // Linear: equal falls in equal hours above the break.
        let one = from - asleep(&MODEL, from, HOUR);
        let two = asleep(&MODEL, from, HOUR) - asleep(&MODEL, from, 2 * HOUR);
        assert_eq!(one, 67_298);
        assert!((one - two).abs() <= 1, "{one} {two}");
        // Exponential below: the fall per hour shrinks with the level.
        // Well past the break (≈ 9.3 h from 804): the fall per hour is a fraction of the linear one.
        let deep = 14 * HOUR;
        let late = asleep(&MODEL, from, deep) - asleep(&MODEL, from, deep + HOUR);
        assert!(late < one / 2, "{late}");
        let fixture = include_str!("../tests/fixtures/tpm-fips/recovery-804-to-150.csv");
        let cells: Vec<&str> = fixture.lines().nth(1).expect("a row").split(',').collect();
        let fips_minute: i64 = cells[2].parse().expect("a minute");
        let ours = (0..24 * 60)
            .find(|minute| level_of(asleep(&MODEL, from, minute * 60)) <= 150)
            .expect("reached");
        assert!(
            (ours - fips_minute).abs() <= 3,
            "ours {ours}, FIPS {fips_minute}"
        );
    }
}
