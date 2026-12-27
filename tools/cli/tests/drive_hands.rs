//! #962: a hungry person on `drive` whom the first shop does not serve, through the real binary.
//!
//! ```text
//! Erin   her hands are full of things that do not feed her: she puts one down, buys and eats
//! Grace  she has one dollar: too little for the café's food, enough for the store's apple, which she finds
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

/// Two days of Market Town with Erin's hands full and one dollar in Grace's purse, both on `drive` with the list
/// `decisions`: the facts, once Erin has not walked without end. Nothing is asked of Grace's walks: with her dollar spent
/// every shop is too dear, and she goes from one to the next until people remember what they found (G-MT2-5).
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
            ("economy:", "economy: { wallet: 100 }"),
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
    assert!(a_day("erin") < WALKS_A_DAY, "{}", walks[0]);
    // The rates are walks a day, whatever the run's length: over two days, twice their sum is what was asked for.
    let rates = walks[0].split(": ").nth(1).expect("the rates").split(", ");
    let sum: f64 = rates
        .map(|each| each.split(' ').nth(1).expect("a rate"))
        .map(|rate| rate.parse::<f64>().expect("a number"))
        .sum();
    let made: f64 = headless::lines(&printed, "requests")
        .iter()
        .filter_map(|line| line.strip_prefix("requests   walk-to accepted "))
        .map(|count| count.parse::<f64>().expect("a count"))
        .sum();
    assert!(
        made > 0.0 && (sum * 2.0 - made).abs() < 0.01,
        "{}: {made} walks",
        walks[0]
    );

    social::facts_of(&Tables::read(&save))
}

/// How many facts of `kind` name the person called `name` in `role`.
fn count(facts: &[EventEnvelope], kind: &str, name: &str, role: &str) -> usize {
    let of = |kind: &str| -> Vec<Value> {
        let kind = facts
            .iter()
            .filter(|fact| fact.event_type().as_str() == kind);
        kind.map(payload).collect()
    };
    let who = of("named")
        .into_iter()
        .find(|named| {
            named["name"]
                .as_str()
                .is_some_and(|it| it.starts_with(name))
        })
        .map(|named| named["person"]["entity"].clone())
        .expect("named at genesis");
    of(kind)
        .iter()
        .filter(|fact| fact[role] == who || fact[role]["entity"] == who)
        .count()
}

/// A list without `make-room` leaves Erin hungry, but not coming and going at the shops' doors. Grace, hungry in this
/// run, finds the one thing she can pay for, whichever shop she tried first.
#[test]
fn hands_that_stay_full_walk_to_no_shop_and_a_small_purse_finds_the_cheap_one() {
    let list = DECISIONS.replace("make-room, ", "");
    assert_ne!(list, DECISIONS);
    let facts = town("drive-hands-full", &list);
    let bought = ["Erin", "Grace"].map(|who| count(&facts, "sold", who, "buyer"));
    println!("Erin and Grace bought {bought:?}");
    assert_eq!(bought[0], 0, "she can carry nothing more");
    assert!(bought[1] > 0, "a dollar is enough at the store");
}

#[test]
fn full_hands_are_emptied_to_buy_and_eat() {
    let facts = town("drive-hands", DECISIONS);
    let bought = count(&facts, "sold", "Erin", "buyer");
    let ate = count(&facts, "meal-ended", "Erin", "person");
    println!("Erin bought {bought} and ate {ate}");
    assert!(bought > 0 && ate > 0, "she bought {bought} and ate {ate}");
}
