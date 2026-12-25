//! T-5 (`pr-mt1-traits-social.md` §4, I-MT1-8; M-7): kill and resume at a fact's instant, one second after,
//! and mid-contact: every disclosure and the published `next_band_change` equal the uninterrupted run's.

mod support;

use serde_json::Value;
use support::{Cafe, HOUR, Scratch, Setup, t};

/// The script: alone until 13:00, a conversation 13:00 … 14:00 (lines every four minutes), silence.
fn script(cafe: &mut Cafe, from: i64, until: i64) {
    let talk_from = 6 * HOUR;
    let talk_until = 7 * HOUR;
    let mut at = talk_from;
    let mut speaker = ("ed", "ivy");
    while at <= talk_until {
        if at >= from && at < until {
            cafe.talk(speaker.0, speaker.1, t(at));
        }
        speaker = (speaker.1, speaker.0);
        at += 240;
    }
    cafe.advance(t(until));
}

/// Every disclosure the three people get of themselves and of each other, and each one's band change.
fn snapshot(cafe: &Cafe) -> Vec<(String, Option<Value>, Option<i64>)> {
    let mut all = Vec::new();
    for observer in ["ivy", "ed", "bo"] {
        for subject in ["ivy", "ed", "bo"] {
            all.push((
                format!("{observer}→{subject}"),
                cafe.motives(observer, subject),
                (observer == subject)
                    .then(|| cafe.next_change(subject).map(|at| at.seconds()))
                    .flatten(),
            ));
        }
    }
    all
}

fn uninterrupted(until: i64) -> Vec<(String, Option<Value>, Option<i64>)> {
    let scratch = Scratch::new("motivation-t5-straight");
    let mut cafe = Cafe::begin(&scratch, Setup::pair());
    script(&mut cafe, 0, until);
    snapshot(&cafe)
}

fn resumed(kill: i64, until: i64) -> Vec<(String, Option<Value>, Option<i64>)> {
    let scratch = Scratch::new("motivation-t5-resumed");
    let mut cafe = Cafe::begin(&scratch, Setup::pair());
    script(&mut cafe, 0, kill);
    let mut cafe = cafe.restarted(&scratch);
    // A resumed host brings the clock to the instant it stopped at before anything else (as `run` does).
    cafe.advance(t(kill));
    assert_eq!(snapshot(&cafe), {
        let scratch = Scratch::new("motivation-t5-at-kill");
        let mut straight = Cafe::begin(&scratch, Setup::pair());
        script(&mut straight, 0, kill);
        snapshot(&straight)
    });
    script(&mut cafe, kill, until);
    snapshot(&cafe)
}

#[test]
fn a_restart_at_a_fact_one_second_after_and_mid_contact_changes_nothing() {
    let until = 8 * HOUR + 17 * 60;
    let expected = uninterrupted(until);
    // At the conversation's first line (a fact's instant), one second after it, and mid-contact.
    for kill in [6 * HOUR, 6 * HOUR + 1, 6 * HOUR + 30 * 60 + 7] {
        assert_eq!(resumed(kill, until), expected, "killed at {kill}");
    }
}
