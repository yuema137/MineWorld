//! Owns "the restated mixer drifted", "the scaling leaves its span", and the post-hours arithmetic the
//! integration tests can only observe at a handful of instants.

use mineworld_contracts::WorldTime;

use super::{DAY, Delay, PostHours, mix, scaled};

/// The first three outputs of the reference `splitmix64.c` from seed 0, the vector weather's and
/// happenings' mixers are pinned to.
#[test]
fn mix_is_splitmix64() {
    assert_eq!(mix(0, 1), 0xE220_A839_7B1D_CDAF);
    assert_eq!(mix(0, 2), 0x6E78_9E6A_A1B9_65F4);
    assert_eq!(mix(0, 3), 0x06C4_5D18_8009_454F);
}

#[test]
fn scaling_spans_zero_to_span_inclusive() {
    assert_eq!(scaled(0, 100), 0);
    assert_eq!(scaled(u64::MAX, 100), 100);
    assert_eq!(scaled(1 << 63, 99), 50);
    assert_eq!(scaled(u64::MAX, 0), 0);
}

fn at(day: i64, hour: i64, minute: i64) -> WorldTime {
    WorldTime::from_seconds(day * DAY + hour * 3_600 + minute * 60)
}

#[test]
fn post_hours_move_forward_to_the_next_opening_and_back_to_the_last_instant() {
    let hours = PostHours::try_from("10:00..16:00".to_owned()).expect("decodes");
    // Before opening, inside, at closing (exclusive), after closing.
    assert_eq!(hours.next_at_or_after(at(3, 7, 0)), at(3, 10, 0));
    assert_eq!(hours.next_at_or_after(at(3, 12, 30)), at(3, 12, 30));
    assert_eq!(hours.next_at_or_after(at(3, 16, 0)), at(4, 10, 0));
    assert_eq!(hours.next_at_or_after(at(3, 23, 59)), at(4, 10, 0));
    assert_eq!(
        hours.last_at_or_before(at(3, 7, 0)),
        WorldTime::from_seconds(at(2, 16, 0).seconds() - 1)
    );
    assert_eq!(hours.last_at_or_before(at(3, 12, 30)), at(3, 12, 30));
    assert_eq!(
        hours.last_at_or_before(at(3, 20, 0)),
        WorldTime::from_seconds(at(3, 16, 0).seconds() - 1)
    );
    assert!(hours.contains(at(3, 10, 0)));
    assert!(!hours.contains(at(3, 16, 0)));
}

#[test]
fn malformed_hours_and_delays_are_refused_by_name() {
    for bad in [
        "16:00..10:00",
        "10:00",
        "10:00..10:00",
        "9:00..16:00",
        "10:00..25:00",
    ] {
        let refused = PostHours::try_from(bad.to_owned()).expect_err(bad);
        assert!(refused.contains("post_hours"), "{bad}: {refused}");
    }
    for bad in ["0d", "30m", "61d", "1w", "d", "-1d"] {
        let refused = Delay::try_from(bad.to_owned()).expect_err(bad);
        assert!(refused.contains("a delay"), "{bad}: {refused}");
    }
    assert_eq!(
        Delay::try_from("36h".to_owned()).map(Delay::seconds),
        Ok(129_600)
    );
}
