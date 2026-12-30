//! T-10 (`pr-mt1-traits-social.md` I-MT1-1): the pair world without `motivation` runs the same script and
//! has no `motives` record; its facts are those of the world with motivation minus motivation's configured
//! fact, byte for byte once a fact that names another says which it is and not its number — motivation adds nothing to anyone else's history.

mod support;

use support::{Cafe, HOUR, Scratch, Setup, t};

/// The script: alone, then a conversation 13:00 … 13:40, then silence; the log as (instant, type, bytes).
type Log = Vec<(i64, String, Vec<u8>)>;

/// `payload`, its unanswered line numbered as in a world without motivation's one configured fact, which comes before
/// every line and moves their numbers by one.
fn named(payload: &[u8], configured: u64) -> Vec<u8> {
    let mut value: serde_json::Value = serde_json::from_slice(payload).expect("json");
    let Some(line) = value.pointer_mut("/unanswered/line") else {
        return payload.to_vec();
    };
    let number: u64 = serde_json::from_value::<String>(line.clone())
        .expect("an event")
        .parse()
        .expect("a number");
    *line = (number - configured).to_string().into();
    serde_json::to_vec(&value).expect("encodes")
}

/// The scratch comes first, so that a caller's `let` drops it last: Windows cannot remove a save still open.
fn run(setup: Setup, name: &str) -> (Scratch, Cafe, Log) {
    let with_motivation = setup.section.is_some();
    let scratch = Scratch::new(format!("motivation-t10-{name}"));
    let mut cafe = Cafe::begin(&scratch, setup);
    let mut at = 6 * HOUR;
    while at <= 6 * HOUR + 2_400 {
        cafe.talk("ed", "ivy", t(at));
        at += 240;
    }
    cafe.advance(t(9 * HOUR));
    let configured = u64::from(with_motivation);
    let log = cafe
        .log
        .iter()
        .filter(|event| event.event_type().as_str() != "motivation-interactions-configured")
        .map(|event| {
            (
                event.at().seconds(),
                event.event_type().as_str().to_owned(),
                named(event.payload().payload(), configured),
            )
        })
        .collect();
    (scratch, cafe, log)
}

#[test]
fn without_motivation_the_world_is_what_it_was() {
    let (_a, with, with_log) = run(Setup::pair(), "with");
    let (_b, without, without_log) = run(
        Setup {
            section: None,
            ..Setup::pair()
        },
        "without",
    );
    assert_eq!(with_log, without_log);
    assert!(with.motives("ivy", "ivy").is_some());
    for person in ["ivy", "ed", "bo"] {
        assert_eq!(without.motives(person, person), None, "{person}");
    }
}
