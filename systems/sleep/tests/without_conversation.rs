//! CC-d C2, M-16 (`pr-cc-d-speaking-time.md` §4.3): nobody falls asleep mid-sentence, and sleep needs
//! no system dependency on conversation to know it.
//!
//! ```text
//! sleep without conversation        the world assembles; a sleep is accepted, as before CC-d
//! sleep with conversation, mid-line refused Busy; accepted at exactly the line's end
//! a sleep mid-line where it is not  PermissionDenied, not Busy: the place before the floor
//!   allowed                         (LT-s pr-lt-s-sleep-home.md §7.1's order), offer and dispatch alike
//! ```

mod support;

use mineworld_contracts::{ActionResult, Rejection, WorldTime};
use mineworld_conversation::{Spoke, Talk, Utterance};
use mineworld_sleep::Sleep;
use support::{Kind, Town, accepted, facts_of, record};

/// Twenty-two words: 22 × 60 ÷ 193 = 6.8 s, so the line lasts 7 s.
const LONG: &str = "I was going to tell you about the garden and the bees and the long \
                    summer we had when we were young";

fn long_line(town: &mut Town, from: &str, to: &str) -> WorldTime {
    let (from, to) = (town.person(from), town.person(to));
    let said = Utterance::new(LONG).expect("an utterance");
    let (result, facts) = town.submit(from, Some(to), record(&Talk::new(said)));
    assert!(accepted(&result), "{result:?}");
    let spoke = facts_of::<Spoke>(&facts);
    assert_eq!(spoke.len(), 1);
    let (at, line) = &spoke[0];
    assert_eq!(line.until().seconds() - at.seconds(), 7);
    line.until()
}

fn sleep_offer_refusal(town: &Town, who: &str) -> Option<Rejection> {
    town.observation(who)
        .affordances()
        .iter()
        .find(|offer| *offer.action_type() == <Sleep as mineworld_contracts::Action>::ACTION_TYPE)
        .and_then(|offer| offer.unavailable_reason().cloned())
}

#[test]
fn a_world_with_sleep_and_without_conversation_assembles_and_sleeps() {
    let mut town = Town::without_conversation(Kind::FlatAndPark);
    let (result, _) = town.sleep("ana", 480);
    assert!(accepted(&result), "{result:?}");
}

#[test]
fn sleep_is_refused_busy_mid_line_and_accepted_at_its_end() {
    let mut town = Town::new(Kind::FlatAndPark);
    let until = long_line(&mut town, "ana", "ben");
    // One second into the line (submit is a second after the last request).
    assert_eq!(sleep_offer_refusal(&town, "ana"), Some(Rejection::Busy));
    let (result, _) = town.sleep("ana", 480);
    assert_eq!(result, ActionResult::Rejected(Rejection::Busy));
    // The listener is not speaking, and may sleep.
    let (result, _) = town.sleep("ben", 480);
    assert!(accepted(&result), "{result:?}");
    // At exactly the line's end the floor has cleared (the wake runs before the request).
    town.pass_to(WorldTime::from_seconds(until.seconds() - 1));
    let (result, _) = town.sleep("ana", 480);
    assert!(accepted(&result), "at until: {result:?}");
}

#[test]
fn the_place_is_refused_before_the_floor() {
    let mut town = Town::new(Kind::FlatAndPark);
    town.walk("ana", "street");
    town.walk("ben", "street");
    long_line(&mut town, "ana", "ben");
    assert_eq!(
        sleep_offer_refusal(&town, "ana"),
        Some(Rejection::PermissionDenied)
    );
    let (result, _) = town.sleep("ana", 480);
    assert_eq!(result, ActionResult::Rejected(Rejection::PermissionDenied));
}
