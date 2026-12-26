//! #962: a hungry person on `drive` whom a shop refuses for a reason of their own, through the real binary.
//!
//! ```text
//! Erin   her hands are full of things that do not feed her: she puts one down, buys and eats
//! Grace  she has one cent: no shop's food is within her means, and she does not walk from one to the next
//! ```
//!
//! Before the repair Erin walked between two open shops 2,782 times in two days and bought nothing.

mod headless;
mod market;
mod social;

use std::path::Path;

use mineworld_contracts::EventEnvelope;
use serde_json::Value;

use headless::{Tables, fresh, mineworld};
use market::MarketCopy;

/// Walks a person makes in a day of Market Town: everybody on `drive` makes 3 to 14 in two days, on `rule` up to 35 in
/// one. Between two shops it was over a thousand.
const WALKS_A_DAY: f64 = 40.0;

const DECISIONS: &str = "models:
  drive:
    parameters:
      choice:
        serves:
          food: [eat, drink, { buy: { nourishes: true } }, make-room, { walk-to: { shop: open, tags: [cafe, grocery, store] } }]
default: rule
assign:
  - { seat: erin, model: drive }
  - { seat: grace, model: drive }
";

fn payload(fact: &EventEnvelope) -> Value {
    serde_json::from_slice(fact.payload().payload()).unwrap_or(Value::Null)
}

/// Replaces the line of `person`'s file that begins with `key`.
fn rewrite(pack: &str, person: &str, lines: &[(&str, &str)]) {
    let file = Path::new(pack)
        .join("people")
        .join(format!("{person}.yaml"));
    let mut text = std::fs::read_to_string(&file).expect("readable");
    for (key, line) in lines {
        let old = text
            .lines()
            .find(|line| line.starts_with(key))
            .unwrap_or_else(|| panic!("{person} has no {key}"))
            .to_owned();
        text = text.replace(&old, line);
    }
    std::fs::write(&file, text).expect("writable");
}

/// Two days of Market Town with Erin's hands full and Grace poor, both on `drive` with the list `decisions`: the facts,
/// once neither of the two has walked without end.
fn town(name: &str, decisions: &str) -> Vec<EventEnvelope> {
    let pack = MarketCopy::with_motivation(&format!("{name}-pack"));
    rewrite(
        pack.path(),
        "erin",
        &[(
            "holdings:",
            "holdings: { flowers: 2, candle: 1, scarf: 1, pen: 1, umbrella: 1 }",
        )],
    );
    rewrite(
        pack.path(),
        "grace",
        &[
            ("holdings:", "holdings: { notebook: 1 }"),
            ("economy:", "economy: { wallet: 1 }"),
        ],
    );
    let list = Path::new(pack.path()).with_file_name("drive-hands.yaml");
    std::fs::write(&list, decisions).expect("writable");
    let save = fresh(name);
    let output = mineworld(&[
        "run",
        pack.path(),
        "--headless",
        "--seed",
        "7",
        "--days",
        "2",
        "--save",
        save.to_str().expect("a printable path"),
        "--decisions",
        list.to_str().expect("a printable path"),
    ]);
    assert!(output.status.success(), "{}", headless::stderr(&output));
    let printed = headless::stdout(&output);
    let walks = headless::lines(&printed, "walks");
    let a_day = |person: &str| -> f64 {
        let from = walks[0].find(&format!("{person} ")).expect("named") + person.len() + 1;
        let rate = walks[0][from..].split(',').next().expect("a rate");
        rate.trim().parse().expect("a number")
    };
    println!("{}", walks[0]);
    for person in ["erin", "grace"] {
        assert!(a_day(person) < WALKS_A_DAY, "{person}: {}", walks[0]);
    }

    social::facts_of(&Tables::read(&save))
}

/// A list without `make-room` leaves Erin hungry, but at the shop, not coming and going at its door.
#[test]
fn hands_that_stay_full_do_not_send_me_in_and_out_of_the_shop() {
    let list = DECISIONS.replace("make-room, ", "");
    assert_ne!(list, DECISIONS);
    let _ = town("drive-hands-full", &list);
}

#[test]
fn a_refusal_i_carry_with_me_does_not_send_me_from_shop_to_shop() {
    let facts = town("drive-hands", DECISIONS);
    let person = |name: &str| {
        facts
            .iter()
            .filter(|fact| fact.event_type().as_str() == "named")
            .map(payload)
            .find(|named| {
                named["name"]
                    .as_str()
                    .is_some_and(|it| it.starts_with(name))
            })
            .map(|named| named["person"]["entity"].clone())
            .expect("named at genesis")
    };
    let of = |kind: &str, who: &Value, role: &str| {
        let kind = facts
            .iter()
            .filter(|fact| fact.event_type().as_str() == kind);
        kind.map(payload)
            .filter(|fact| fact[role] == *who || fact[role]["entity"] == *who)
            .count()
    };
    let (erin, grace) = (person("Erin"), person("Grace"));
    let bought = of("sold", &erin, "buyer");
    let ate = of("meal-ended", &erin, "person");
    println!(
        "Erin bought {bought} and ate {ate}; Grace bought {}",
        of("sold", &grace, "buyer")
    );
    assert!(bought > 0 && ate > 0, "she bought {bought} and ate {ate}");
    assert_eq!(of("sold", &grace, "buyer"), 0, "one cent buys nothing");
}
