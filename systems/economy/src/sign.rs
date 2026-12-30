//! What a shop's sign says (`ARC-424`; `pr-drive-remembers-shops.md` §4.3): when it is open, and when new goods arrive.
//!
//! ```yaml
//! goods_at: ["14:00"]    # new goods every day at 14:00
//! goods_at: []           # no new goods are expected
//! ```
//!
//! Only where `goods_seen` is on: a person who found nothing in a shop then knows when it is worth looking again. The sign
//! never says what is on the shelf. Whoever builds a world keeps it true; `mineworld validate` compares it with the shifts
//! that make the goods, which this pack does not know.

use mineworld_contracts::{Wording, WorldTime};
use mineworld_schedule::{DAY, TimeOfDay};
use mineworld_sdk::wording::words;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use crate::hours::{Hours, Opening};

/// The most times of a day at which one shop's sign announces goods: one an hour.
pub const MAX_GOODS_TIMES: usize = 24;

/// The times of day at which new goods arrive at a shop, each once, earliest first; none when no goods are expected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct GoodsTimes(Vec<TimeOfDay>);

impl GoodsTimes {
    /// `times`, in the order of the day.
    ///
    /// # Errors
    ///
    /// What is wrong, worded: more than [`MAX_GOODS_TIMES`], or a time written twice.
    pub fn new(mut times: Vec<TimeOfDay>) -> Result<Self, String> {
        if times.len() > MAX_GOODS_TIMES {
            return Err(format!(
                "goods_at has at most {MAX_GOODS_TIMES} times, but this has {}",
                times.len()
            ));
        }
        times.sort_unstable();
        if let Some(pair) = times.windows(2).find(|pair| pair[0] == pair[1]) {
            return Err(format!("goods_at names {} twice", pair[0]));
        }
        Ok(Self(times))
    }

    /// The times, earliest first.
    pub fn times(&self) -> &[TimeOfDay] {
        &self.0
    }

    /// The first instant strictly after `after` at which goods are due; [`None`] when none are expected.
    pub fn next(&self, after: WorldTime) -> Option<WorldTime> {
        let now = TimeOfDay::of(after);
        let midnight = after.seconds() - now;
        let today = self.0.iter().find(|time| time.seconds() > now);
        let instant = match today {
            Some(time) => midnight + time.seconds(),
            None => midnight + DAY + self.0.first()?.seconds(),
        };
        Some(WorldTime::from_seconds(instant))
    }
}

impl<'de> Deserialize<'de> for GoodsTimes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(Vec::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

impl schemars::JsonSchema for GoodsTimes {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("GoodsTimes")
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let time = generator.subschema_for::<TimeOfDay>();
        schemars::json_schema!({
            "type": "array",
            "items": time,
            "maxItems": MAX_GOODS_TIMES,
            "uniqueItems": true,
            "description": "The times of day at which new goods arrive, \"HH:MM\", each once. [] says that no new goods are \
                            expected.",
            "examples": [["14:00"], []],
        })
    }
}

/// A shop's sign as everybody can read it: its hours and its goods times as it was written, and the sentence it says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sign {
    /// When it sells; absent when it never closes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hours: Option<Hours>,
    /// When new goods arrive; absent when the sign does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    goods_at: Option<GoodsTimes>,
    /// The same in words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wording: Option<Wording>,
}

impl Sign {
    pub(crate) fn new(hours: Option<&Hours>, goods_at: Option<&GoodsTimes>) -> Self {
        Self {
            hours: hours.cloned(),
            goods_at: goods_at.cloned(),
            wording: words(said(hours, goods_at), Vec::new()),
        }
    }

    /// Its hours; [`None`]: it never closes.
    pub const fn hours(&self) -> Option<&Hours> {
        self.hours.as_ref()
    }

    /// When new goods arrive; [`None`]: the sign does not say.
    pub const fn goods_at(&self) -> Option<&GoodsTimes> {
        self.goods_at.as_ref()
    }
}

/// `Open 05:30 to 22:00. New goods at 14:00.`
fn said(hours: Option<&Hours>, goods_at: Option<&GoodsTimes>) -> String {
    let open = match hours.map(Hours::openings) {
        None => "Always open.".to_owned(),
        Some([]) => "Closed.".to_owned(),
        Some(openings) => format!("Open {}.", listed(openings.iter().map(interval))),
    };
    match goods_at.map(GoodsTimes::times) {
        None => open,
        Some([]) => format!("{open} No new goods are expected."),
        Some(times) => format!(
            "{open} New goods at {}.",
            listed(times.iter().map(ToString::to_string))
        ),
    }
}

fn interval(opening: &Opening) -> String {
    format!("{} to {}", opening.from(), opening.until())
}

/// `a`, `a and b`, `a, b and c`.
fn listed(parts: impl Iterator<Item = String>) -> String {
    let mut parts: Vec<String> = parts.collect();
    let Some(last) = parts.pop() else {
        return String::new();
    };
    if parts.is_empty() {
        return last;
    }
    format!("{} and {last}", parts.join(", "))
}

#[cfg(test)]
mod tests {
    use super::{GoodsTimes, said};
    use mineworld_contracts::WorldTime;
    use mineworld_schedule::TimeOfDay;

    use crate::hours::{Hours, Opening};

    fn time(text: &str) -> TimeOfDay {
        TimeOfDay::try_from(text.to_owned()).expect("a time")
    }

    fn times(texts: &[&str]) -> GoodsTimes {
        GoodsTimes::new(texts.iter().map(|text| time(text)).collect()).expect("valid")
    }

    /// Worked by hand: 03:20 is second 12 000, 17:40 is 63 600; the day after begins at 86 400.
    #[test]
    fn the_next_goods_time_is_strictly_later_and_goes_past_midnight() {
        let next = |after| {
            times(&["17:40", "03:20"])
                .next(WorldTime::from_seconds(after))
                .map(WorldTime::seconds)
        };
        assert_eq!(next(0), Some(12_000));
        assert_eq!(next(12_000), Some(63_600));
        assert_eq!(next(63_600), Some(86_400 + 12_000));
        assert_eq!(times(&[]).next(WorldTime::from_seconds(5)), None);
        assert!(GoodsTimes::new(vec![time("03:20"), time("03:20")]).is_err());
    }

    #[test]
    fn the_sign_says_what_was_written() {
        let hours = Hours::new(vec![
            Opening::new(time("06:10"), time("11:00")),
            Opening::new(time("16:00"), time("01:30")),
        ])
        .expect("valid");
        assert_eq!(
            said(Some(&hours), Some(&times(&["09:05", "17:40", "20:00"]))),
            "Open 06:10 to 11:00 and 16:00 to 01:30. New goods at 09:05, 17:40 and 20:00."
        );
        assert_eq!(
            said(None, Some(&times(&[]))),
            "Always open. No new goods are expected."
        );
        assert_eq!(
            said(Some(&hours), None),
            "Open 06:10 to 11:00 and 16:00 to 01:30."
        );
    }
}
