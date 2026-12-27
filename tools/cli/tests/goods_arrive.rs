//! `ARC-398`, premise P3: every change of what a `drive` Person is offered comes with a fact they perceive or at an
//! instant its owner publishes. Goods that reach a shelf at a shift's end do neither.
//!
//! ```text
//! Ed    works at the café from eight to noon and stands there; at noon his shift's sandwiches are on the shelf
//! Ivy   starving, on `drive`, waits in the café from the start: until noon there is nothing to buy
//! ```
//!
//! `items-produced` is told to the employer alone, `shift-ended` and `wage-due` to Ed and his employer. So Ivy can buy
//! from noon on, and nobody asks her.

mod headless;
mod social;

use std::path::Path;

use headless::{Tables, fresh, mineworld, stderr, stdout};
use mineworld_contracts::EventEnvelope;

const PAIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../cognition/drive/tests/worlds/pair-town"
);
const ENTITIES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../entities");
const NOON: i64 = 12 * 3_600;

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");
    for entry in std::fs::read_dir(from).expect("reads") {
        let entry = entry.expect("an entry");
        if entry.path().is_dir() {
            copy(&entry.path(), &to.join(entry.file_name()));
        } else {
            std::fs::copy(entry.path(), to.join(entry.file_name())).expect("copied");
        }
    }
}

fn edit(file: &Path, changes: &[(&str, &str)]) {
    let mut text = std::fs::read_to_string(file).expect("reads");
    for (old, new) in changes {
        assert_eq!(text.matches(old).count(), 1, "{}: {old}", file.display());
        text = text.replace(old, new);
    }
    std::fs::write(file, text).expect("writes");
}

/// One day of the town, Ivy asked as `lattice` says: its facts.
fn day(name: &str, lattice: &[&str]) -> Vec<EventEnvelope> {
    let scratch = fresh(name);
    let town = scratch.join("pair-town");
    copy(Path::new(PAIR), &town);
    edit(
        &town.join("world.yaml"),
        &[
            ("  - consumption\n", "  - consumption\n  - employment\n"),
            ("seats: [ivy, ed, bo]", "seats: [ivy]"),
        ],
    );
    edit(
        &town.join("organizations/cafe-company.yaml"),
        &[
            ("holdings: { sandwich: 200 }\n", ""),
            ("wallet: 0", "wallet: 100000"),
        ],
    );
    let cafe = "location:\n  place: cafe\n";
    edit(
        &town.join("people/ed.yaml"),
        &[
            ("location:\n  place: home-ed\n", cafe),
            (
                "home: { place: home-ed }\n",
                "home: { place: home-ed }\njob: { employer: cafe-company, workplace: cafe, from: \"08:00\", until: \
                 \"12:00\", wage: 100, produces: { sandwich: 20 } }\n",
            ),
        ],
    );
    edit(
        &town.join("people/ivy.yaml"),
        &[
            ("location:\n  place: home-ivy\n", cafe),
            ("initial_kcal: 1500", "initial_kcal: 0"),
        ],
    );
    // Hunger is all that moves Ivy. The others have no seat, so nobody else moves at all.
    std::fs::write(
        town.join("decisions.yaml"),
        "models:\n  drive: { parameters: { choice: { serves: { company: [], solitude: [], sleep: [] } } } }\ndefault: drive\n",
    )
    .expect("writes");
    let save = scratch.join("save");
    let mut arguments = vec![
        "run",
        town.to_str().expect("a printable path"),
        "--packs",
        ENTITIES,
        "--headless",
        "--seed",
        "1",
        "--days",
        "1",
        "--save",
        save.to_str().expect("a printable path"),
    ];
    arguments.extend(lattice);
    let output = mineworld(&arguments);
    assert!(output.status.success(), "{}", stderr(&output));
    println!("{lattice:?}\n{}", stdout(&output));
    social::facts_of(&Tables::read(&save))
}

fn first(facts: &[EventEnvelope], kind: &str) -> Option<i64> {
    let fact = facts
        .iter()
        .find(|fact| fact.event_type().as_str() == kind)?;
    Some(fact.at().seconds())
}

#[test]
fn somebody_hungry_in_the_shop_buys_when_a_shift_puts_food_on_the_shelf() {
    let asked_each_minute = day("goods-lattice", &["--lattice", "on", "--pace", "60"]);
    assert_eq!(first(&asked_each_minute, "items-produced"), Some(NOON));
    let control = first(&asked_each_minute, "sold");
    assert!(
        control.is_some_and(|at| (NOON..=NOON + 60).contains(&at)),
        "asked every minute, she buys within one: {control:?}"
    );

    let asked_at_changes = day("goods-perceived", &["--lattice", "off"]);
    assert_eq!(first(&asked_at_changes, "items-produced"), Some(NOON));
    let bought = first(&asked_at_changes, "sold");
    assert!(
        bought.is_some_and(|at| (NOON..=NOON + 60).contains(&at)),
        "asked when something changes for her, she first buys at {bought:?}; the food was there from {NOON}"
    );
}
