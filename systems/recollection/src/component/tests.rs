//! The rows' own arithmetic: days, change, forgetting and room.

use mineworld_contracts::EntityId;

use super::*;

const PRICE: SlotId = SlotId::from_static("economy.price-at");
const BOUGHT: SlotId = SlotId::from_static("economy.i-bought");
const VOTE: SlotId = SlotId::from_static("governance.my-vote");

fn at(day: i64, hour: i64) -> WorldTime {
    WorldTime::from_seconds(day * DAY + hour * 3_600)
}

fn lesson(slot: &SlotId, subject: u64, value: u64) -> Lesson {
    Lesson {
        subject: Referent::Entity(EntityId::from_raw(subject)),
        slot: slot.clone(),
        key: None,
        value: LessonValue::of(&value),
        source: LessonSource::Witnessed,
    }
}

fn fact(raw: u64) -> EventId {
    EventId::from_raw(raw)
}

/// The shipped rule's shape: 30 days a day perceived, eight days at most.
fn thirty(row: &Row) -> i64 {
    i64::from(row.days().min(8)) * 30
}

/// T-5: ten looks in one morning are one day of learning. Mutant: `days` counts repeats.
#[test]
fn looking_twice_on_one_day_is_not_learning_twice() {
    let mut held = Recollection::beginning(at(0, 9));
    for look in 0..10 {
        held.learn(lesson(&PRICE, 1, 267), fact(look + 1), at(0, 9));
    }
    assert_eq!(held.rows()[0].days(), 1);
    assert_eq!(held.rows()[0].cites(), [fact(1), fact(10)]);

    held.clear(at(30, 9), thirty);
    assert_eq!(held.rows().len(), 1, "still held on the thirtieth day");
    held.clear(at(31, 9), thirty);
    assert!(held.rows().is_empty(), "and not a day longer");
}

#[test]
fn the_same_value_on_other_days_is_held_longer() {
    let mut held = Recollection::beginning(at(0, 9));
    for day in 0..3 {
        held.learn(lesson(&PRICE, 1, 267), fact(1), at(day, 9));
    }
    assert_eq!(held.rows()[0].days(), 3);
    held.clear(at(2 + 90, 9), thirty);
    assert_eq!(held.rows().len(), 1);
    held.clear(at(2 + 91, 9), thirty);
    assert!(held.rows().is_empty());
}

#[test]
fn another_value_closes_the_old_one_and_starts_the_days_again() {
    let mut held = Recollection::beginning(at(0, 9));
    held.learn(lesson(&PRICE, 1, 267), fact(1), at(0, 9));
    held.learn(lesson(&PRICE, 1, 267), fact(2), at(1, 9));
    held.learn(lesson(&PRICE, 1, 300), fact(3), at(4, 9));
    let row = &held.rows()[0];
    assert_eq!(row.value(), &LessonValue::of(&300_u64));
    assert_eq!((row.days(), row.first_at()), (1, at(4, 9)));
    assert_eq!(row.cites(), [fact(3), fact(3)]);
    let before = row.before().expect("the old value");
    assert_eq!(before.value(), &LessonValue::of(&267_u64));
    assert_eq!(before.last_at(), at(1, 9));
    assert_eq!(held.rows().len(), 1, "a change is not a second row");
}

#[test]
fn rows_are_cleared_once_a_day_and_only_then() {
    let mut held = Recollection::beginning(at(0, 9));
    held.learn(lesson(&PRICE, 1, 267), fact(1), at(0, 9));
    held.clear(at(0, 23), |_| -1);
    assert_eq!(held.rows().len(), 1, "not on the day it began");
    held.clear(at(1, 0), |_| 1);
    held.clear(at(1, 23), |_| -1);
    assert_eq!(held.rows().len(), 1, "once a day");
    assert!(held.is_due(at(2, 0)));
}

/// T-6: prices never push out a vote. Mutant: the oldest row of any slot goes.
#[test]
fn the_crowded_slot_gives_up_its_oldest_and_a_vote_stays() {
    let mut held = Recollection::beginning(at(0, 9));
    held.learn(lesson(&VOTE, 500, 1), fact(1), at(0, 8));
    held.learn(lesson(&BOUGHT, 400, 1), fact(2), at(0, 8));
    for price in 0..200 {
        held.learn(
            lesson(&PRICE, price, 1),
            fact(3 + price),
            at(1 + price as i64, 9),
        );
    }
    let dropped = held.bound(128, |slot| *slot == VOTE);
    assert_eq!((held.rows().len(), dropped.len()), (128, 74));
    assert!(dropped.iter().all(|row| *row.slot() == PRICE));
    assert_eq!(dropped[0].last_at(), at(1, 9), "the oldest first");
    assert!(held.rows().iter().any(|row| *row.slot() == VOTE));
    assert!(held.rows().iter().any(|row| *row.slot() == BOUGHT));
}

#[test]
fn lasting_rows_go_only_when_nothing_else_is_left() {
    let mut held = Recollection::beginning(at(0, 9));
    for ballot in 0..3 {
        held.learn(lesson(&VOTE, ballot, 1), fact(1), at(ballot as i64, 9));
    }
    held.learn(lesson(&PRICE, 9, 1), fact(2), at(9, 9));
    let dropped = held.bound(2, |slot| *slot == VOTE);
    let slots: Vec<&SlotId> = dropped.iter().map(Row::slot).collect();
    assert_eq!(slots, [&PRICE, &VOTE]);
    assert_eq!(dropped[1].last_at(), at(0, 9));
}
