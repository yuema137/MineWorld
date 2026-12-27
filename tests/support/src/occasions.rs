//! Checking an owner's answer to "when does your state next change for this Person with time alone" (the
//! host-only scheduling channel, `ARC-398`): walk the world through time and hold the answer against what
//! the Person is shown.
//!
//! A pack's test gives [`check`] one probe: advance the world to an instant and answer what the Person sees
//! of the pack there, and the provider's answer asked there. Times are world seconds.

use std::fmt::Debug;

/// Between two answered instants the view is sampled every second this long, then every [`SPARSE`]
/// seconds, and always on the last second before the answer.
const SPARSE: i64 = 60;

/// Walks `from … until`, and panics unless, for each answer `p` given at an instant `c`:
///
/// ```text
/// p > c                              strictly after
/// view(s) = view(c) for c < s < p    nothing changed before the answer (`dense` seconds every second, then
///                                    every minute, and p − 1)
/// exact: view(p) ≠ view(c)           something changes at it
/// exact: the answer at every s is p  asking earlier or later does not move it
/// None: the view never changes again within the walk
/// ```
///
/// Without `exact` the answer is a lower bound and only the first two rules hold. Returns the answers in
/// order, so a test can hold them against hand-computed instants.
pub fn check<V: PartialEq + Debug>(
    from: i64,
    until: i64,
    dense: i64,
    exact: bool,
    mut probe: impl FnMut(i64) -> (V, Option<i64>),
) -> Vec<i64> {
    let mut answers = Vec::new();
    let mut at = from;
    let (mut view, mut answer) = probe(at);
    loop {
        let next = answer.unwrap_or(until + 1);
        assert!(
            next > at,
            "asked at {at}, the answer {next} is not after it"
        );
        // The seconds strictly between the two instants (or up to the walk's end), the last always one.
        let last = (next - 1).min(until);
        let mut sample = at;
        while sample < last {
            let step = if sample - at < dense { 1 } else { SPARSE };
            sample = (sample + step).min(last);
            let (seen, again) = probe(sample);
            assert_eq!(
                seen, view,
                "asked at {at}, the answer was {answer:?}, yet the view changed by {sample}"
            );
            if exact {
                assert_eq!(again, answer, "asked at {at} and at {sample}");
            }
        }
        if next > until {
            return answers;
        }
        let (seen, following) = probe(next);
        if exact {
            assert_ne!(seen, view, "asked at {at}, nothing changes at {next}");
        }
        answers.push(next);
        (at, view, answer) = (next, seen, following);
    }
}

#[cfg(test)]
mod tests {
    use super::check;

    /// A view that changes every 1 000 s, and an answer `late` seconds after the true one.
    fn walk(late: i64, exact: bool) -> Vec<i64> {
        check(5, 3_500, 10, exact, |at| {
            (at / 1_000, Some((at / 1_000 + 1) * 1_000 + late))
        })
    }

    #[test]
    fn an_exact_answer_passes_and_is_returned() {
        assert_eq!(walk(0, true), vec![1_000, 2_000, 3_000]);
    }

    /// The negative control: an answer one second late is caught.
    #[test]
    #[should_panic(expected = "yet the view changed by 1000")]
    fn an_answer_one_second_late_is_caught() {
        walk(1, false);
    }

    /// An answer one second early is a lower bound, not exact.
    #[test]
    #[should_panic(expected = "nothing changes at 999")]
    fn an_answer_one_second_early_is_not_exact() {
        walk(-1, true);
    }

    #[test]
    #[should_panic(expected = "yet the view changed")]
    fn never_is_caught_when_something_changes() {
        check(5, 3_500, 10, false, |at| (at / 1_000, None));
    }
}
