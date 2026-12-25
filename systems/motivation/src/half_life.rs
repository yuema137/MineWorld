//! Integer powers of two: the one table both the trait binding and the closed-form relaxation read
//! (`pr-mt1-traits-social.md` D-MT1-4, D-MT1-6).
//!
//! ```text
//! TABLE[i]   2^(i / 1 024) in parts per 2^30, i = 0 … 1 024, computed at compile time from integer
//!            square roots (never typed in); checked by this module's tests against independently known
//!            values and the reflection identity T[i] · T[1 024 − i] = 2^61
//! exp2       2^(num / den) for 0 ≤ num < den, Q30, the table with linear interpolation (relative error
//!            below 10^-7, far under one point of a 0 … 1 000 scale)
//! scaled     value × 2^(e / 1 000), e in per-mille: a binding's exponent
//! relax      x* + (x₀ − x*) · 2^(−Δ / h): whole halvings as shifts, the remainder from the table;
//!            the magnitude is truncated, so the level rounds toward its target and never overshoots it
//! ```
//!
//! The method is `systems/sleep/src/recovery.rs`'s (a half-life table plus shifts); the code is not
//! shared until a third user (G-MT-6).

/// One in Q30.
const ONE: u64 = 1 << 30;

/// The table's resolution: entries per doubling.
const STEPS: u64 = 1_024;

/// `⌊√n⌋` by Newton's method on integers.
const fn isqrt(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    let mut x = n;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// `2^(1/1 024)` in Q62: ten square roots of 2.
const fn root() -> u128 {
    let mut r: u128 = 2 << 62;
    let mut i = 0;
    while i < 10 {
        r = isqrt(r << 62);
        i += 1;
    }
    r
}

/// `TABLE[i] = round(2^(i/1 024) · 2^30)`: built from [`root`] by repeated Q62 multiplication.
const fn build() -> [u64; 1_025] {
    let r = root();
    let mut table = [0u64; 1_025];
    let mut acc: u128 = 1 << 62;
    let mut i = 0;
    while i < 1_025 {
        table[i] = ((acc + (1 << 31)) >> 32) as u64;
        acc = (acc * r) >> 62;
        i += 1;
    }
    table
}

/// `2^(i/1 024)` in Q30.
pub const TABLE: [u64; 1_025] = build();

/// `2^(num/den)` in Q30, for `0 ≤ num < den`: in `[2^30, 2^31)`.
pub fn exp2(num: u64, den: u64) -> u64 {
    debug_assert!(num < den && den > 0);
    let scaled = u128::from(num) * u128::from(STEPS);
    let den128 = u128::from(den);
    let index = usize::try_from(scaled / den128).expect("below 1 024");
    let rest = scaled % den128;
    let low = TABLE[index];
    let high = TABLE[index + 1];
    let step = u128::from(high - low) * rest / den128;
    low + u64::try_from(step).expect("below one table step")
}

/// `value × 2^(e/1 000)`, rounded to the nearest integer; `e` in per-mille.
pub fn scaled(value: u64, e: i32) -> u64 {
    let whole = e.div_euclid(1_000);
    let part = u64::try_from(e.rem_euclid(1_000)).expect("0 … 999");
    let factor = u128::from(exp2(part, 1_000));
    let product = u128::from(value) * factor;
    let shifted = if whole >= 0 {
        product << whole.unsigned_abs()
    } else {
        product >> whole.unsigned_abs()
    };
    u64::try_from((shifted + u128::from(ONE / 2)) >> 30).unwrap_or(u64::MAX)
}

/// `x* + (x₀ − x*) · 2^(−elapsed / half_life)`, the deviation truncated toward zero (so toward the
/// target). `elapsed` below zero is treated as zero; `half_life` at least one second.
pub fn relax(start: i32, target: i32, elapsed: i64, half_life: u64) -> i32 {
    let half_life = half_life.max(1);
    let elapsed = u64::try_from(elapsed).unwrap_or(0);
    let deviation = start - target;
    if deviation == 0 {
        return target;
    }
    let halvings = elapsed / half_life;
    if halvings >= 32 {
        return target;
    }
    let rest = elapsed % half_life;
    let magnitude = u128::from(deviation.unsigned_abs()) << 30;
    let reduced = (magnitude / u128::from(exp2(rest, half_life))) >> halvings;
    let reduced = i32::try_from(reduced).expect("no larger than the deviation");
    target + deviation.signum() * reduced
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table is exact at its endpoints, strictly increasing, satisfies the reflection identity
    /// `T[i] · T[1 024 − i] = 2^61` within rounding, and matches independently known values.
    #[test]
    fn the_table_is_correctly_rounded() {
        assert_eq!(TABLE[0], ONE);
        assert_eq!(TABLE[1_024], 2 * ONE);
        assert!(TABLE.windows(2).all(|pair| pair[0] < pair[1]));
        for i in 0..=1_024usize {
            let product = u128::from(TABLE[i]) * u128::from(TABLE[1_024 - i]);
            let exact = 1u128 << 61;
            let slack = u128::from(TABLE[i].max(TABLE[1_024 - i]));
            assert!(product.abs_diff(exact) <= slack, "{i}");
        }
        // √2 · 2^30 = 1 518 500 249.988… → 1 518 500 250.
        assert_eq!(TABLE[512], 1_518_500_250);
        // 2^(1/4) · 2^30 = 1 276 901 416.8… → 1 276 901 417.
        assert_eq!(TABLE[256], 1_276_901_417);
        // 2^(3/4) · 2^30 = 1 805 811 301.42… → 1 805 811 301 (bc -l).
        assert_eq!(TABLE[768], 1_805_811_301);
    }

    /// The binding's factor at the poles and the midpoint (D-MT1-4's example: e = −800 → × 0.574).
    #[test]
    fn scaled_matches_the_powers_of_two() {
        assert_eq!(scaled(22_680, 0), 22_680);
        assert_eq!(scaled(22_680, 1_000), 45_360);
        assert_eq!(scaled(22_680, -1_000), 11_340);
        // 22 680 · 2^-0.8 = 13 026.24… (bc -l)
        assert_eq!(scaled(22_680, -800), 13_026);
        assert_eq!(scaled(100, 4_000), 1_600);
        assert_eq!(scaled(1_600, -4_000), 100);
    }

    /// The relaxation halves per half-life, never overshoots, and rounds toward the target.
    #[test]
    fn relax_halves_and_never_overshoots() {
        assert_eq!(relax(0, 1_000, 0, 100), 0);
        assert_eq!(relax(0, 1_000, 100, 100), 500);
        assert_eq!(relax(0, 1_000, 200, 100), 750);
        assert_eq!(relax(600, -1_000, 100, 100), -200);
        assert_eq!(relax(600, -1_000, 10_000, 100), -1_000);
        // 1 000 · (1 − 2^-0.5) = 292.89… → toward the target: 293 (deviation 707.1 truncated to 707).
        assert_eq!(relax(0, 1_000, 50, 100), 293);
        for elapsed in 0..2_000 {
            let up = relax(-1_000, 1_000, elapsed, 377);
            let down = relax(1_000, -1_000, elapsed, 377);
            assert!((-1_000..=1_000).contains(&up) && (-1_000..=1_000).contains(&down));
            assert!(up <= relax(-1_000, 1_000, elapsed + 1, 377));
            assert!(down >= relax(1_000, -1_000, elapsed + 1, 377));
        }
    }
}
