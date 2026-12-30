//! The report's `no food` line (`ARC-420`; `pr-drive-remembers-shops.md` §4.5): for how long somebody acted on a want that
//! nothing they knew of could serve. A person who does not walk about looking for food is quiet, and `walks` says nothing of
//! them; this line does.
//!
//! ```text
//! no food    hours a day with nothing that could serve it, as far as they knew: erin 9.5, felix 0.0
//! ```

use std::collections::BTreeMap;

use mineworld_contracts::EntityKey;
use mineworld_decision::Outlook;

use super::DAY;

/// Each seat's outlook on each want, between the consults that told it.
#[derive(Default)]
pub(super) struct Outlooks {
    /// By want, then the seat's roster index.
    wants: BTreeMap<String, BTreeMap<usize, Hours>>,
    /// The wants of people who cannot know, because nobody here remembers what they found.
    unknown: Vec<String>,
}

#[derive(Default)]
struct Hours {
    /// Seconds with nowhere to turn, up to the last consult.
    nowhere: i64,
    /// Since when, if that is how it stands.
    since: Option<i64>,
}

impl Hours {
    fn until(&self, end: i64) -> i64 {
        self.nowhere + self.since.map_or(0, |since| end - since)
    }
}

impl Outlooks {
    /// Seat `k` was asked at `at`, and this is how things stand for it until it is asked again.
    pub(super) fn saw(&mut self, k: usize, at: i64, outlooks: Vec<Outlook>) {
        for Outlook { want, nowhere } in outlooks {
            let Some(nowhere) = nowhere else {
                if !self.unknown.contains(&want) {
                    self.unknown.push(want);
                }
                continue;
            };
            let hours = self.wants.entry(want).or_default().entry(k).or_default();
            hours.nowhere = hours.until(at);
            hours.since = nowhere.then_some(at);
        }
    }

    /// One line for each want, for a run over `ran`; then what a reader of the run must know. `hosted`: somebody here is
    /// driven by the cognition process.
    pub(super) fn lines(&self, seats: &[EntityKey], ran: (i64, i64), hosted: bool) -> Vec<String> {
        let (start, end) = ran;
        let days_of_a_tenth = (end - start).max(1) * 360;
        let mut lines: Vec<String> = self
            .wants
            .iter()
            .map(|(want, by_seat)| {
                let mut each: Vec<(i64, &EntityKey)> = by_seat
                    .iter()
                    .map(|(k, hours)| (hours.until(end) * DAY / days_of_a_tenth, &seats[*k]))
                    .collect();
                each.sort_by_key(|(tenths, seat)| (std::cmp::Reverse(*tenths), *seat));
                let each: Vec<String> = each
                    .iter()
                    .map(|(tenths, seat)| format!("{seat} {}.{}", tenths / 10, tenths % 10))
                    .collect();
                format!(
                    "{:<10} hours a day with nothing that could serve it, as far as they knew: {}",
                    format!("no {want}"),
                    each.join(", ")
                )
            })
            .collect();
        for want in &self.unknown {
            lines.push(format!(
                "{:<10} not known: nobody here remembers what a shop had (economy's `goods_seen` is off), so whoever finds \
                 nothing may walk from shop to shop without end",
                format!("no {want}")
            ));
        }
        if hosted && !self.wants.is_empty() {
            lines.push(
                "note       seats on a language model are not reminded of what they saw in a shop and the others act on it: \
                 do not compare the two"
                    .to_owned(),
            );
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::{DAY, Outlook, Outlooks};
    use mineworld_contracts::EntityKey;

    fn food(nowhere: Option<bool>) -> Vec<Outlook> {
        vec![Outlook {
            want: "food".to_owned(),
            nowhere,
        }]
    }

    /// Two days: Ann has nowhere to turn from hour 10 to 13 and again from hour 46 to the end, 5 of 48 hours; Bo never.
    #[test]
    fn the_hours_are_a_days_share_of_the_time_between_consults() {
        let seats = ["ann", "bo"].map(|key| EntityKey::new(key).expect("a key"));
        let mut outlooks = Outlooks::default();
        for (hour, nowhere) in [(0, false), (10, true), (11, true), (13, false), (46, true)] {
            outlooks.saw(0, hour * 3_600, food(Some(nowhere)));
        }
        outlooks.saw(1, 0, food(Some(false)));
        let lines = outlooks.lines(&seats, (0, 2 * DAY), false);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].starts_with("no food "), "{}", lines[0]);
        assert!(lines[0].ends_with(": ann 2.5, bo 0.0"), "{}", lines[0]);
        assert_eq!(outlooks.lines(&seats, (0, 2 * DAY), true).len(), 2);
    }

    #[test]
    fn whoever_cannot_know_is_said_not_to() {
        let mut outlooks = Outlooks::default();
        outlooks.saw(0, 0, food(None));
        outlooks.saw(0, 60, food(None));
        let lines = outlooks.lines(&[], (0, DAY), true);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("not known"), "{}", lines[0]);
    }
}
