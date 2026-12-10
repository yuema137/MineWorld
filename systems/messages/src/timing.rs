//! When a letter arrives: the configured durations and post hours, and the pure far-delay draw
//! (`pr-messages-pack.md` §3.2).
//!
//! `mix` restates weather's and happenings' `draw.rs` exactly: SplitMix64's output function (Steele, Lea
//! & Flood 2014; the reference `splitmix64.c` by S. Vigna, <https://prng.di.unimi.it/splitmix64.c>)
//! applied to `a ^ b·γ`. A pack never depends on another pack's private code, so this is a fourth copy
//! until follow-up F-WE-a-8 extracts it. The draw is keyed by the letter's id, never by a running count,
//! so no draw depends on how many came before it, and its result is recorded in `message-sent`, so a
//! replay never draws again.

use mineworld_contracts::WorldTime;
use serde::{Deserialize, Serialize};

use crate::MessageId;

/// One day of world time, in seconds.
pub const DAY: i64 = 86_400;

/// The shortest configurable delay: one hour.
pub const DELAY_MIN_SECONDS: u32 = 3_600;

/// The longest configurable delay: sixty days.
pub const DELAY_MAX_SECONDS: u32 = 60 * 86_400;

/// SplitMix64's increment, the golden ratio's 64-bit fraction.
const GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// The draw index of a far letter's delay. A new draw takes a new index, so this one never shifts.
pub(crate) const DRAW_DELAY: u64 = 0;

/// SplitMix64's finalizer over two words: a pure, well-mixed function, the same on every machine.
pub(crate) const fn mix(a: u64, b: u64) -> u64 {
    let mut z = a ^ b.wrapping_mul(GAMMA);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The draw for `letter`: `mix(mix(mix(seed, sender), n), DRAW_DELAY)`.
pub(crate) fn draw(seed: u64, letter: MessageId) -> u64 {
    mix(
        mix(mix(seed, letter.sender().entity_id().raw()), letter.n()),
        DRAW_DELAY,
    )
}

/// A uniform value in `0 ..= span` from a 64-bit word, by multiply-shift: `x / 2^64 × (span + 1)`.
pub(crate) fn scaled(x: u64, span: u64) -> u64 {
    let wide = u128::from(x) * (u128::from(span) + 1);
    u64::try_from(wide >> 64).expect("below span + 1, which fits in u64")
}

/// A configured length of world time, written `"<count><unit>"` with unit `m`, `h` or `d`, such as
/// `"1d"` or `"36h"`, from one hour to sixty days.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String", extend("pattern" = "^[0-9]+[mhd]$"))]
pub struct Delay(u32);

impl Delay {
    /// The length in seconds.
    pub const fn seconds(self) -> u32 {
        self.0
    }
}

impl TryFrom<String> for Delay {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let refused = || {
            format!(
                "a delay is a whole number and a unit m, h or d, from 1h to 60d, such as \"1d\", \
                 not \"{text}\""
            )
        };
        let unit = text.chars().last().ok_or_else(refused)?;
        let digits = &text[..text.len() - unit.len_utf8()];
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(refused());
        }
        let count: u64 = digits.parse().map_err(|_| refused())?;
        let per = match unit {
            'm' => 60,
            'h' => 3_600,
            'd' => 86_400,
            _ => return Err(refused()),
        };
        let seconds = count.checked_mul(per).ok_or_else(refused)?;
        if seconds < u64::from(DELAY_MIN_SECONDS) || seconds > u64::from(DELAY_MAX_SECONDS) {
            return Err(refused());
        }
        Ok(Self(u32::try_from(seconds).map_err(|_| refused())?))
    }
}

impl From<Delay> for String {
    fn from(delay: Delay) -> Self {
        let seconds = delay.0;
        if seconds.is_multiple_of(86_400) {
            format!("{}d", seconds / 86_400)
        } else if seconds.is_multiple_of(3_600) {
            format!("{}h", seconds / 3_600)
        } else {
            format!("{}m", seconds / 60)
        }
    }
}

/// The daily hours within which a letter is put in a mailbox, `"HH:MM..HH:MM"`: from the first instant
/// to before the second, both within one day, the first earlier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String", extend("pattern" = "^[0-2][0-9]:[0-5][0-9]\\.\\.[0-2][0-9]:[0-5][0-9]$"))]
pub struct PostHours {
    open: u32,
    close: u32,
}

impl PostHours {
    /// The hours from `open` to before `close`, in seconds after midnight.
    ///
    /// # Panics
    ///
    /// If `open` is not earlier than `close`, or `close` is past midnight.
    pub fn new(open: u32, close: u32) -> Self {
        assert!(
            open < close && close <= 86_400,
            "post hours open before they close"
        );
        Self { open, close }
    }

    /// Seconds after midnight the hours open.
    pub const fn open(self) -> u32 {
        self.open
    }

    /// Seconds after midnight the hours close (exclusive).
    pub const fn close(self) -> u32 {
        self.close
    }

    /// Whether `at` is within the hours.
    pub fn contains(self, at: WorldTime) -> bool {
        let of_day = at.seconds().rem_euclid(DAY);
        of_day >= i64::from(self.open) && of_day < i64::from(self.close)
    }

    /// The first instant at or after `at` within the hours.
    pub fn next_at_or_after(self, at: WorldTime) -> WorldTime {
        let seconds = at.seconds();
        let midnight = seconds - seconds.rem_euclid(DAY);
        let of_day = seconds - midnight;
        let (open, close) = (i64::from(self.open), i64::from(self.close));
        WorldTime::from_seconds(if of_day < open {
            midnight + open
        } else if of_day < close {
            seconds
        } else {
            midnight + DAY + open
        })
    }

    /// The last instant at or before `at` within the hours.
    pub fn last_at_or_before(self, at: WorldTime) -> WorldTime {
        let seconds = at.seconds();
        let midnight = seconds - seconds.rem_euclid(DAY);
        let of_day = seconds - midnight;
        let (open, close) = (i64::from(self.open), i64::from(self.close));
        WorldTime::from_seconds(if of_day >= close {
            midnight + close - 1
        } else if of_day >= open {
            seconds
        } else {
            midnight - DAY + close - 1
        })
    }
}

impl TryFrom<String> for PostHours {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let refused = || {
            format!(
                "post_hours is \"HH:MM..HH:MM\" within one day, opening before closing, such as \
                 \"10:00..16:00\", not \"{text}\""
            )
        };
        let clock = |part: &str| -> Option<u32> {
            let (hours, minutes) = part.split_once(':')?;
            if hours.len() != 2 || minutes.len() != 2 {
                return None;
            }
            let hours: u32 = hours.parse().ok()?;
            let minutes: u32 = minutes.parse().ok()?;
            (minutes < 60 && (hours < 24 || (hours == 24 && minutes == 0)))
                .then_some(hours * 3_600 + minutes * 60)
        };
        let (open, close) = text.split_once("..").ok_or_else(refused)?;
        let (open, close) = (
            clock(open).ok_or_else(refused)?,
            clock(close).ok_or_else(refused)?,
        );
        if open >= close {
            return Err(refused());
        }
        Ok(Self { open, close })
    }
}

impl From<PostHours> for String {
    fn from(hours: PostHours) -> Self {
        let clock = |seconds: u32| format!("{:02}:{:02}", seconds / 3_600, seconds % 3_600 / 60);
        format!("{}..{}", clock(hours.open), clock(hours.close))
    }
}

/// When a local letter sent at `sent_at` is put in the mailbox: the first post-hours instant at or
/// after `sent_at + local` (§3.2).
pub(crate) fn local_arrival(hours: PostHours, local: Delay, sent_at: WorldTime) -> WorldTime {
    hours.next_at_or_after(after(sent_at, local.seconds()))
}

/// When a far letter `letter` sent at `sent_at` is put in the mailbox (§3.2): a delay drawn uniformly
/// in `[min, max]` from `seed` and the letter id, moved to the next post-hours instant; when that would
/// pass `sent_at + max`, the last post-hours instant at or before it, so the arrival stays within
/// `[min, max]` and within the hours (§12) whenever that window holds a post-hours instant at all.
pub(crate) fn far_arrival(
    hours: PostHours,
    (min, max): (Delay, Delay),
    seed: u64,
    letter: MessageId,
    sent_at: WorldTime,
) -> WorldTime {
    let span = u64::from(max.seconds() - min.seconds());
    let delay = u64::from(min.seconds()) + scaled(draw(seed, letter), span);
    let candidate = WorldTime::from_seconds(
        sent_at.seconds() + i64::try_from(delay).expect("at most sixty days"),
    );
    let latest = after(sent_at, max.seconds());
    let earliest = after(sent_at, min.seconds());
    let next = hours.next_at_or_after(candidate);
    if next <= latest {
        return next;
    }
    let back = hours.last_at_or_before(latest);
    if back >= earliest { back } else { next }
}

/// `at` plus `seconds`.
fn after(at: WorldTime, seconds: u32) -> WorldTime {
    WorldTime::from_seconds(at.seconds() + i64::from(seconds))
}

#[cfg(test)]
mod tests;
