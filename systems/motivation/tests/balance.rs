//! T-1 and T-2 (`pr-mt1-traits-social.md` §4): the social balance in the pair world, against a reference
//! table computed independently (`tests/reference/balance.py`, 50-digit decimals; its output committed as
//! `balance.csv`).
//!
//! ```text
//! T-1  alone from 07:00: Ivy's and Ed's (and Bo's) company at 1, 4, 8, 12 h equal the table to ±1
//! T-2  at 13:00 Ed talks to Ivy and they keep talking: both balances fall, Ivy reaches
//!      had-enough-company before Ed, each within two minutes of the predicted instant; silence ends the
//!      conversation and both rise again; Bo, a bystander, is untouched (M-B); a group activity does the
//!      same; an unknown person field is refused at load (UnknownFactPath)
//! ```

mod support;

use mineworld_group_activity::{AcceptInvitation, ActivityKind, Invite, LeaveGroupActivity};
use support::{Cafe, HOUR, PAIR, Scratch, Setup, section_refusal, t};

const REFERENCE: &str = include_str!("reference/balance.csv");

/// T-2's tolerance, in world seconds, and why it is not zero although `next_band_change` is exact (red team
/// on #860, N1). The reference crosses the threshold in **continuous** time (50-digit decimals, a real-valued
/// instant such as 2 822.7 s), while the pack folds an **integer** level at world-second instants under
/// truncation toward the target, and this test samples once a world minute (`keep_talking`): the observed
/// first sample showing the word may trail the real crossing by up to 60 s of sampling plus the integer
/// fold's sub-point lag. Two minutes bounds both. Exactness to the second is T-7's claim, judged against the
/// pack's own integer level, not against the continuous reference.
const CROSSING_TOLERANCE_SECONDS: i64 = 120;

/// The table's company rows: (person, hours, company in millionths).
fn company_rows() -> Vec<(String, i64, i64)> {
    REFERENCE
        .lines()
        .skip(1)
        .take_while(|line| !line.starts_with("person,"))
        .map(|line| {
            let cells: Vec<&str> = line.split(',').collect();
            (
                cells[0].to_owned(),
                cells[1].parse().expect("hours"),
                millionths(cells[3]),
            )
        })
        .collect()
}

/// The contact rows: (person, seconds after 13:00 to had-enough-company).
fn contact_rows() -> Vec<(String, i64)> {
    REFERENCE
        .lines()
        .skip_while(|line| !line.starts_with("person,contact"))
        .skip(1)
        .map(|line| {
            let cells: Vec<&str> = line.split(',').collect();
            let seconds = millionths(cells[3]) / 1_000_000;
            (cells[0].to_owned(), seconds)
        })
        .collect()
}

/// A decimal string as an integer number of millionths.
fn millionths(text: &str) -> i64 {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, "0"));
    let fraction = format!("{fraction:0<6}");
    whole.parse::<i64>().expect("whole") * 1_000_000
        + fraction[..6].parse::<i64>().expect("fraction")
}

/// Within one point of a reference given in millionths.
fn within_one(actual: u64, reference: i64) -> bool {
    (i64::try_from(actual).expect("small") * 1_000_000 - reference).abs() <= 1_000_000
}

#[test]
fn alone_the_company_urges_follow_the_reference() {
    let scratch = Scratch::new("motivation-t1");
    let mut cafe = Cafe::begin(&scratch, Setup::pair());
    let rows = company_rows();
    assert_eq!(rows.len(), 15);
    for hours in [1, 4, 8, 9, 12] {
        cafe.advance(t(hours * HOUR));
        for (person, _, reference) in rows.iter().filter(|(_, h, _)| *h == hours) {
            let actual = cafe.intensity(person, "company");
            assert!(
                within_one(actual, *reference),
                "{person} at {hours} h: {actual} vs {reference}"
            );
            assert_eq!(cafe.intensity(person, "solitude"), 0);
        }
        assert!(
            cafe.intensity("ed", "company") > cafe.intensity("ivy", "company"),
            "the extravert gets lonely faster"
        );
    }
    // Ed is lonely (≥ 600) after 8 h, Ivy is not even at 12 h.
    assert_eq!(cafe.word("ed", "company"), "lonely");
    assert_eq!(cafe.word("ivy", "company"), "wanting-company");
}

/// Ed and Ivy keep talking from `from` to `until` every four minutes (inside the five-minute gap).
fn keep_talking(cafe: &mut Cafe, from: i64, until: i64, mut sample: impl FnMut(&Cafe, i64)) {
    let mut at = from;
    let mut speaker = ("ed", "ivy");
    while at <= until {
        cafe.talk(speaker.0, speaker.1, t(at));
        for minute in 0..4 {
            let now = at + minute * 60;
            if now > until {
                break;
            }
            cafe.advance(t(now));
            sample(cafe, now);
        }
        speaker = (speaker.1, speaker.0);
        at += 240;
    }
}

#[test]
fn in_contact_both_fall_ivy_first_and_rise_again_after_silence() {
    let scratch = Scratch::new("motivation-t2");
    let mut cafe = Cafe::begin(&scratch, Setup::pair());
    let contact = 6 * HOUR;
    cafe.advance(t(contact));
    let bo_before = cafe.intensity("bo", "company");
    let mut first: std::collections::BTreeMap<&str, i64> = std::collections::BTreeMap::new();
    let mut previous = (
        cafe.intensity("ivy", "company"),
        cafe.intensity("ed", "company"),
    );
    let mut bo_at_nine = None;
    keep_talking(&mut cafe, contact, contact + 4 * HOUR, |cafe, now| {
        if now == 9 * HOUR {
            bo_at_nine = Some(cafe.intensity("bo", "company"));
            assert_eq!(
                cafe.motives("bo", "bo").expect("a record")["in_contact"],
                false
            );
        }
        for person in ["ivy", "ed"] {
            if cafe.word(person, "solitude") == "had-enough-company" {
                first.entry(person).or_insert(now - contact);
            }
            assert_eq!(
                cafe.motives(person, person).expect("a record")["in_contact"],
                true
            );
        }
        // M-12: never past the contact target.
        assert!(cafe.intensity("ivy", "solitude") <= 1_000);
        let now_company = (
            cafe.intensity("ivy", "company"),
            cafe.intensity("ed", "company"),
        );
        assert!(
            now_company.0 <= previous.0 && now_company.1 <= previous.1,
            "falling"
        );
        previous = now_company;
    });
    for (person, predicted) in contact_rows() {
        let seen = first[person.as_str()];
        assert!(
            (seen - predicted).abs() <= CROSSING_TOLERANCE_SECONDS,
            "{person}: seen {seen} s, predicted {predicted} s"
        );
    }
    assert!(
        first["ivy"] < first["ed"],
        "the introvert has had enough first: {first:?}"
    );
    // Bo, alone across the room, follows his own alone curve: none of Ivy and Ed's facts touched him (M-B).
    let bo = company_rows()
        .into_iter()
        .find(|(person, hours, _)| person == "bo" && *hours == 9)
        .expect("bo at 9 h");
    let bo_at_nine = bo_at_nine.expect("sampled at 16:00");
    assert!(within_one(bo_at_nine, bo.2), "bo {bo_at_nine} vs {}", bo.2);
    assert!(bo_at_nine > bo_before);
    // Silence: the conversation ends five minutes after the last line and both rise again.
    let silent = contact + 4 * HOUR + 10 * 60;
    cafe.advance(t(silent));
    let ended = cafe
        .log
        .iter()
        .filter(|event| event.event_type().as_str() == "conversation-ended")
        .count();
    assert_eq!(ended, 1);
    let solitude = (
        cafe.intensity("ivy", "solitude"),
        cafe.intensity("ed", "solitude"),
    );
    cafe.advance(t(silent + HOUR));
    assert_eq!(
        cafe.motives("ivy", "ivy").expect("a record")["in_contact"],
        false
    );
    assert!(cafe.intensity("ivy", "solitude") < solitude.0);
    assert!(cafe.intensity("ed", "solitude") < solitude.1);
}

#[test]
fn a_group_activity_is_contact_too() {
    let scratch = Scratch::new("motivation-t2-group");
    let mut cafe = Cafe::begin(&scratch, Setup::pair());
    cafe.advance(t(6 * HOUR));
    let before = cafe.intensity("ivy", "company");
    let kind = ActivityKind::new("walk").expect("a kind");
    let invited = cafe.request("ed", Some("ivy"), &Invite::new(kind), t(6 * HOUR));
    assert!(
        matches!(invited, mineworld_contracts::ActionResult::Accepted { .. }),
        "{invited:?}"
    );
    let accepted = cafe.request("ivy", Some("ed"), &AcceptInvitation {}, t(6 * HOUR + 30));
    assert!(
        matches!(accepted, mineworld_contracts::ActionResult::Accepted { .. }),
        "{accepted:?}"
    );
    cafe.advance(t(6 * HOUR + 1_800));
    assert_eq!(
        cafe.motives("ivy", "ivy").expect("a record")["in_contact"],
        true
    );
    assert!(cafe.intensity("ivy", "company") < before);
    assert_eq!(
        cafe.motives("bo", "bo").expect("a record")["in_contact"],
        false
    );
    let left = cafe.request("ivy", None, &LeaveGroupActivity {}, t(6 * HOUR + 1_900));
    assert!(
        matches!(left, mineworld_contracts::ActionResult::Accepted { .. }),
        "{left:?}"
    );
    cafe.advance(t(6 * HOUR + 2_000));
    assert_eq!(
        cafe.motives("ivy", "ivy").expect("a record")["in_contact"],
        false
    );
    assert_eq!(
        cafe.motives("ed", "ed").expect("a record")["in_contact"],
        false
    );
}

#[test]
fn an_unknown_person_field_is_refused_at_load() {
    let wrong = r#"{ "parameters": [ { "contact_from": {
        "open":  [ { "fact": "conversation-started", "persons": ["talker"], "episode": "pair" } ],
        "close": [ { "fact": "conversation-ended", "persons": ["speaker", "listener"], "episode": "pair" } ] } } ] }"#;
    let refusal = section_refusal(wrong);
    assert!(
        refusal.contains("UnknownFactPath") && refusal.contains("talker"),
        "{refusal}"
    );
    let unknown = wrong
        .replace("conversation-started", "hugged")
        .replace("talker", "speaker");
    assert!(section_refusal(&unknown).contains("UnknownFactPath"));
    let _ = PAIR;
}
