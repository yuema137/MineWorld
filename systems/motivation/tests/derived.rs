//! T-7 and T-12 (`pr-mt1-traits-social.md` §4; D-MT1-6, I-MT1-6; M-5, M-6, M-C).
//!
//! ```text
//! T-12  the food and sleep urges equal the declared curves of needs' own disclosed values (hunger;
//!       tiredness under linear; KSS tenths under three-process, on the grid) at 200 seeded instants, in a
//!       unitless + linear world and a food-energy + three-process world
//! T-7   at 500 seeded states and instants: the bands at `next_band_change` differ from those just before
//!       it (one second before for owned and food; the previous grid instant for three-process sleep), and
//!       no band changes in [now, next_band_change) — evaluated every second over the first two hours of
//!       the interval and every grid step after
//! ```

mod support;

use mineworld_contracts::{EntityId, WorldTime};
use mineworld_motivation::interactions::parameters;
use mineworld_motivation::{Motivation, urges};
use serde_json::Value;
use support::{Cafe, HOUR, NeedsSetup, Scratch, Setup, t};

const LINEAR: &str = r#"{ "parameters": [] }"#;
const THREE: &str = r#"{ "parameters": [ { "hunger_model": "food-energy", "energy_kcal_per_day": 2000,
    "tiredness_model": "three-process" } ] }"#;

fn setup(three: bool) -> Setup {
    let (section, hunger) = if three {
        (THREE, r#"{ "food-energy": { "initial_kcal": 1500 } }"#)
    } else {
        (LINEAR, r#"{ "unitless": { "hunger": 300 } }"#)
    };
    Setup {
        needs: Some(NeedsSetup {
            section: section.to_owned(),
            people: ["ivy", "ed", "bo"]
                .into_iter()
                .map(|person| (person, hunger.to_owned(), 200))
                .collect(),
        }),
        ..Setup::pair()
    }
}

/// The declared default curves, written out as the oracle (the section's data, not the pack's code).
fn curve(points: &[(i64, i64)], input: i64) -> u64 {
    let (first, last) = (points[0], points[points.len() - 1]);
    let value = if input <= first.0 {
        first.1
    } else if input >= last.0 {
        last.1
    } else {
        let index = points
            .windows(2)
            .position(|pair| input < pair[1].0)
            .expect("inside");
        let ((x0, y0), (x1, y1)) = (points[index], points[index + 1]);
        y0 + (y1 - y0) * (input - x0) / (x1 - x0)
    };
    u64::try_from(value).expect("non-negative")
}

const FOOD: &[(i64, i64)] = &[(0, 0), (400, 200), (600, 500), (900, 900), (1_000, 1_000)];
const KSS: &[(i64, i64)] = &[(50, 0), (65, 500), (75, 700), (85, 900), (95, 1_000)];
const TIREDNESS: &[(i64, i64)] = &[(0, 0), (600, 500), (900, 900), (1_000, 1_000)];

/// A small deterministic generator.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, below: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i64::try_from((self.0 >> 33) % u64::try_from(below).expect("positive")).expect("small")
    }
}

/// Seeded instants in [0, 20 h), sorted; multiples of 60 s when `grid`.
fn instants(seed: u64, count: usize, grid: bool) -> Vec<i64> {
    let mut lcg = Lcg(seed);
    let mut all: Vec<i64> = (0..count)
        .map(|_| {
            let at = lcg.next(20 * HOUR);
            if grid { at - at % 60 } else { at }
        })
        .collect();
    all.sort_unstable();
    all.dedup();
    all
}

#[test]
fn food_and_sleep_follow_needs_own_values() {
    for three in [false, true] {
        let scratch = Scratch::new(format!("motivation-t12-{three}"));
        let mut cafe = Cafe::begin(&scratch, setup(three));
        let mut checked = 0;
        for at in instants(12 + u64::from(three), 200, true) {
            cafe.advance(t(at));
            for person in ["ivy", "ed"] {
                let needs = needs_record(&cafe, person);
                let motives = cafe.motives(person, person).expect("a record");
                let hunger = needs["hunger"].as_i64().expect("hunger");
                assert_eq!(
                    support::urge(&motives, "food")["intensity"],
                    curve(FOOD, hunger)
                );
                let sleep = if three {
                    curve(
                        KSS,
                        needs["sleepiness"]["kss_tenths"].as_i64().expect("kss"),
                    )
                } else {
                    curve(TIREDNESS, needs["tiredness"].as_i64().expect("tiredness"))
                };
                assert_eq!(
                    support::urge(&motives, "sleep")["intensity"],
                    sleep,
                    "{person} at {at}"
                );
                assert_eq!(
                    support::urge(&motives, "sleep")["input"],
                    if three {
                        "needs.kss"
                    } else {
                        "needs.tiredness"
                    }
                );
                // Derived urges are never felt: only company and solitude are (D-MT1-3, M-11).
                let felt: Vec<&str> = motives["felt"]
                    .as_array()
                    .expect("felt")
                    .iter()
                    .map(|entry| entry["state"].as_str().expect("a state"))
                    .collect();
                assert_eq!(felt, ["company", "solitude"]);
                checked += 1;
            }
        }
        assert!(checked >= 300, "{checked}");
    }
}

fn needs_record(cafe: &Cafe, person: &str) -> Value {
    cafe.record(person, person, "needs")
        .expect("a needs record")
}

/// Every band of `person` at `now`, as the record would show them.
fn bands(cafe: &Cafe, person: EntityId, now: WorldTime) -> Vec<(&'static str, u8)> {
    let world = cafe.world.world();
    let read = world.read();
    let motivation = read.component::<Motivation>(person).expect("a balance");
    let found = parameters(&read, person).expect("parameters");
    urges(&read, person, motivation, now, &found)
        .into_iter()
        .map(|urge| (urge.id.slug(), urge.band))
        .collect()
}

#[test]
fn the_band_change_instant_is_exact() {
    let mut checked = 0;
    for three in [false, true] {
        let scratch = Scratch::new(format!("motivation-t7-{three}"));
        let mut cafe = Cafe::begin(&scratch, setup(three));
        let talk: Vec<i64> = (0..15).map(|n| 6 * HOUR + 240 * n).collect();
        for at in instants(7 + u64::from(three), 125, false) {
            for line in talk.iter().filter(|line| **line <= at) {
                if cafe.log.iter().all(|event| event.at() != t(*line)) {
                    let (speaker, listener) = if (line / 240) % 2 == 0 {
                        ("ed", "ivy")
                    } else {
                        ("ivy", "ed")
                    };
                    cafe.talk(speaker, listener, t(*line));
                }
            }
            cafe.advance(t(at));
            for person in ["ivy", "ed"] {
                let id = cafe.id(person);
                let now = t(at);
                let Some(change) = cafe.next_change(person) else {
                    continue;
                };
                let first = bands(&cafe, id, now);
                assert_ne!(
                    bands(&cafe, id, change),
                    first,
                    "{person} at {at}: no change at {change:?}"
                );
                let span = change.seconds() - now.seconds();
                let mut s = 0;
                while s < span {
                    assert_eq!(
                        bands(&cafe, id, WorldTime::from_seconds(now.seconds() + s)),
                        first,
                        "{person} at {at}: changed {s} s in, before {change:?}"
                    );
                    s += if s < 2 * HOUR { 1 } else { 60 };
                }
                // The second before (owned, food, linear sleep) or the grid instant before (three-process
                // sleep) still shows the old bands: so the instant is the first, not a later one (M-5).
                let before = if three {
                    change.seconds() - 60
                } else {
                    change.seconds() - 1
                };
                if before >= now.seconds() {
                    let previous = bands(&cafe, id, WorldTime::from_seconds(before));
                    assert_eq!(previous, first, "{person} at {at}");
                }
                checked += 1;
            }
        }
    }
    assert!(checked >= 400, "{checked}");
}

#[test]
fn every_person_in_a_needs_world_has_food_and_sleep() {
    let scratch = Scratch::new("motivation-t12-shape");
    let mut cafe = Cafe::begin(&scratch, setup(false));
    cafe.advance(t(HOUR));
    let record = cafe.motives("bo", "bo").expect("a record");
    let ids: Vec<&str> = record["motives"]
        .as_array()
        .expect("motives")
        .iter()
        .map(|entry| entry["id"].as_str().expect("an id"))
        .collect();
    assert_eq!(ids, ["company", "solitude", "food", "sleep"]);
    // T-19 (N4): the record labels each entry's form, and a derived one's input; `felt` stays owned-only.
    let forms: Vec<(&str, Option<&str>)> = record["motives"]
        .as_array()
        .expect("motives")
        .iter()
        .map(|entry| {
            (
                entry["form"].as_str().expect("a form"),
                entry.get("input").and_then(Value::as_str),
            )
        })
        .collect();
    assert_eq!(
        forms,
        [
            ("owned", None),
            ("owned", None),
            ("derived", Some("needs.hunger")),
            ("derived", Some("needs.tiredness")),
        ]
    );
    let felt: Vec<&str> = record["felt"]
        .as_array()
        .expect("felt")
        .iter()
        .map(|entry| entry["state"].as_str().expect("a state"))
        .collect();
    assert_eq!(felt, ["company", "solitude"]);
}

/// F-MT2-2 (M-13): a Person with needs and no `motives` component (Una never arrives anywhere) still has
/// the derived motives' band changes; the instant is exact (the bands differ there and not a second, or a
/// grid instant, before).
#[test]
fn a_person_without_a_balance_still_has_food_and_sleep_changes() {
    use mineworld_motivation::derived::{food, sleep};
    for three in [false, true] {
        let scratch = Scratch::new(format!("motivation-t7-unplaced-{three}"));
        let mut base = setup(three);
        if let Some(needs) = base.needs.as_mut() {
            let hunger = needs.people[0].1.clone();
            needs.people.push(("una", hunger, 200));
        }
        let mut cafe = Cafe::begin(&scratch, base);
        cafe.advance(t(HOUR));
        let world = cafe.world.world();
        let read = world.read();
        let una = cafe.id("una");
        assert!(
            read.component::<Motivation>(una).is_none(),
            "Una has no balance"
        );
        let found = parameters(&read, una).expect("parameters");
        let derived = |now: WorldTime| {
            (
                food(&read, una, now, &found).map(|urge| urge.band),
                sleep(&read, una, now, &found).map(|urge| urge.band),
            )
        };
        let now = read.at();
        let change = mineworld_motivation::next_band_change(&read, una, now)
            .expect("hunger rises within 48 h");
        assert_ne!(
            derived(change),
            derived(now),
            "{three}: no change at {change:?}"
        );
        let before = change.seconds() - if three { 60 } else { 1 };
        if before >= now.seconds() {
            assert_eq!(derived(WorldTime::from_seconds(before)), derived(now));
        }
        assert_eq!(
            mineworld_motivation::next_change::next_occasion(&read, una, now),
            Some(change)
        );
    }
}

/// F-MT2-3 (M-12): in a world whose only motive is social, Bo, alone for 50 h, is in his top company band
/// and only nears the target, so `next_band_change` finds nothing within 48 h — and the occasion channel
/// answers the horizon, a lower bound to ask again, never "never".
#[test]
fn nothing_within_the_horizon_answers_the_horizon() {
    let scratch = Scratch::new("motivation-t7-horizon");
    let section = r#"{ "parameters": [ { "motives": ["social"], "start": 1000 } ] }"#;
    let mut cafe = Cafe::begin(
        &scratch,
        Setup {
            section: Some(section.to_owned()),
            ..Setup::pair()
        },
    );
    cafe.advance(t(50 * HOUR));
    let world = cafe.world.world();
    let read = world.read();
    let bo = cafe.id("bo");
    let now = read.at();
    assert_eq!(mineworld_motivation::next_band_change(&read, bo, now), None);
    assert_eq!(
        mineworld_motivation::next_change::next_occasion(&read, bo, now),
        Some(WorldTime::from_seconds(
            now.seconds() + mineworld_motivation::HORIZON_SECONDS
        ))
    );
}
