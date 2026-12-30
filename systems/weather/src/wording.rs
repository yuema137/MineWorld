//! How this pack words the weather, for anybody (`docs/DECISIONS.md` `ARC-396`).
//!
//! ```text
//! weather-changed   It was foggy.  /  It was drizzling.  /  It was raining.  /  It was raining hard.
//!                   There was a thunderstorm.
//!                   a dry, open sky (clear, partly cloudy, overcast): nothing to tell
//! ```
//!
//! The fact says what the weather is now, not what it was, and it is also stated for a day's first hour. So the
//! sentence says how it was and never that it began or turned.

use mineworld_contracts::{EventEnvelope, Wording};
use mineworld_sdk::wording::{WordingSample, words};

use crate::day::Condition;
use crate::event::WeatherChanged;

/// This pack's wording of `fact`, or [`None`] for weather nobody has a tale of.
pub(crate) fn fact(fact: &EventEnvelope) -> Option<Wording> {
    let payload = fact.payload().payload_for::<WeatherChanged>().ok()?;
    let changed: WeatherChanged = serde_json::from_slice(payload).ok()?;
    let text = match changed.condition() {
        Condition::Clear | Condition::PartlyCloudy | Condition::Overcast => return None,
        Condition::Fog => "It was foggy.",
        Condition::Drizzle => "It was drizzling.",
        Condition::Rain => "It was raining.",
        Condition::HeavyRain => "It was raining hard.",
        Condition::Thunderstorm => "There was a thunderstorm.",
    };
    words(text, Vec::new())
}

fn turned(condition: Condition) -> EventEnvelope {
    use mineworld_contracts::{Visibility, WorldTime};

    let payload = serde_json::json!({
        "hour": 15, "condition": condition, "cloud_oktas": 8, "precipitation_tenth_mm": 0,
    });
    mineworld_sdk::wording::sample_fact::<WeatherChanged>(
        serde_json::to_vec(&payload).expect("JSON"),
        WorldTime::from_seconds(15 * 3_600),
        Visibility::Public,
        Vec::new(),
        Vec::new(),
    )
}

/// One sample per sentence, for the installed set's wording gate (I-FR-6).
pub(crate) fn samples() -> Vec<WordingSample> {
    use mineworld_contracts::EntityId;

    [
        Condition::Fog,
        Condition::Drizzle,
        Condition::Rain,
        Condition::HeavyRain,
        Condition::Thunderstorm,
    ]
    .into_iter()
    .map(|condition| WordingSample {
        world: mineworld_kernel::World::new(),
        fact: turned(condition),
        actor: EntityId::from_raw(1),
        other: EntityId::from_raw(2),
        perspectives_differ: false,
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_open_sky_is_nothing_to_tell() {
        for condition in [
            Condition::Clear,
            Condition::PartlyCloudy,
            Condition::Overcast,
        ] {
            assert_eq!(fact(&turned(condition)), None);
        }
        let rain = fact(&turned(Condition::Rain)).expect("rain is told");
        assert_eq!(rain.text(), "It was raining.");
    }
}
