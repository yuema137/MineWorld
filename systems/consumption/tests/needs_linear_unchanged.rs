//! I-PS1-1 (`pr-ps1-sleep-pressure.md` T-4, M-9): a world that does not choose `three-process` discloses
//! exactly what the build before PS-1 disclosed. A three-day script — meals, a night's sleep, an early
//! waking — runs in flat-and-cafe, night-shift and food-energy, and every hour each person's own `needs`
//! record is compared, byte for byte, with `fixtures/needs-linear-records.txt`, which the build before
//! PS-1 (`origin/main @ d1d535bc0`) wrote with `MINEWORLD_WRITE_NEEDS_GOLDEN=1` (its SOURCE line names
//! that build). Additions later stages make to the record are not in the file and are removed before
//! comparing: only `felt` (PS-1 C2), when it exists.

#[path = "needs_world/mod.rs"]
mod support;

use serde_json::Value;
use support::{Kind, Town, hour};

const GOLDEN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/needs-linear-records.txt"
);

/// The record with the fields PS-1 adds to a linear world removed.
fn as_before(mut record: Value) -> Value {
    if let Some(object) = record.as_object_mut() {
        object.remove("felt");
    }
    record
}

/// Every hour of three days, each needs-holder's record, one line per reading.
fn script(kind: Kind, people: &[&str], food: &str) -> Vec<String> {
    let mut town = Town::new(kind);
    let mut lines = Vec::new();
    for h in 0..72 {
        town.pass_to(hour(h));
        match h % 24 {
            8 | 13 | 19 => {
                let _ = town.eat(people[0], food);
            }
            23 => {
                let _ = town.sleep(people[0], 480);
                let _ = town.sleep(people[1], 600);
            }
            _ => {}
        }
        if h % 24 == 5 {
            // An early waking for the second sleeper.
            let _ = town.wake(people[1]);
        }
        for person in people {
            let record = town.disclosed(person, person).map(as_before);
            lines.push(format!(
                "{kind:?} {h:02} {person} {}",
                record.map_or_else(|| "none".to_owned(), |value| value.to_string())
            ));
        }
    }
    lines
}

fn all() -> String {
    let mut lines = vec!["SOURCE origin/main @ d1d535bc0 (the build before PS-1)".to_owned()];
    lines.extend(script(Kind::FlatAndCafe, &["ana", "ben"], "soup"));
    lines.extend(script(Kind::NightShift, &["dee", "eli"], "stew"));
    lines.extend(script(Kind::FoodEnergy, &["gus", "hal"], "loaf"));
    lines.join("\n") + "\n"
}

#[test]
fn a_linear_world_discloses_what_the_build_before_ps1_disclosed() {
    let now = all();
    if std::env::var_os("MINEWORLD_WRITE_NEEDS_GOLDEN").is_some() {
        std::fs::write(GOLDEN, &now).expect("writable");
        return;
    }
    let before = std::fs::read_to_string(GOLDEN)
        .expect("the golden reads")
        .replace("\r\n", "\n");
    for (line, (ours, theirs)) in now.lines().zip(before.lines()).enumerate() {
        assert_eq!(ours, theirs, "line {}", line + 1);
    }
    assert_eq!(now.lines().count(), before.lines().count());
}
