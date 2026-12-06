//! Step 35's acceptance on two towns (`pr-s35-nd-content.md` §5; step-35 §9): Market Town and the
//! test-only `commute-town`, both carrying `sleep` and `needs` as content, run by the same binary with no
//! code change between them (R-LE2-2). Thresholds are the step's, fixed before any run (I-S35-7); every
//! verdict is printed as PASS or FAIL with its numbers before an assertion fires (the `rhythm.rs` pattern).
//!
//! ```text
//! AC-Nd-2   3 days, seed 7: every seated person is asleep at 03:00 of each night after the first day,
//!           eats ≥ 2 nourishing items on each of days 2–3 (since FE-d each portion eaten is an eat,
//!           Q-FEd-8; the eats made hungry are reported, not gated), no `buy` is refused and no
//!           `deduction-unpaid` is stated on days 2–3                                       default
//! AC-S35-5  7 days (default) and 30 days (milestone): `needs` states one `needs-assigned` per person
//!           with needs, its other genesis facts, and nothing after genesis
//! AC-S35-8  rule, 30 days × seeds 1, 7, 42, seated people: asleep at 03:00 ≥ 850 ‰; at 14:00 ≤ 100 ‰;
//!           mean sleep per person per day in [7.0 h, 9.5 h]; TV(food eaten by hour, ATUS Eating and
//!           drinking) ≤ 350 ‰; nobody at hunger ≥ 900 for more than 24 consecutive hours      milestone
//! AC-S35-1  30 days, seed 7: two runs and a SIGKILL-and-resume run have the same history     milestone
//! AC-Nc3-1…3 every seat `motivated`, 30 days × seeds 1, 7, 42: AC-S35-8's sleep bounds; at most two
//!           sleeps in 95 % of person-nights; nobody famished > 24 h (`pr-s35-nc3` §5)         milestone
//! AC-S35-2b Market Town without the packs (fixture/needs.rs) prints what a binary built before step 35
//!           prints for the same copy (MINEWORLD_BASE_BINARY)                                  milestone
//! ```
//!
//! Elsewhere, unchanged and now run on the worlds with both packs: AC-S35-9 is `punctuality.rs`'s
//! 30-day × 3-seed test and `needs_controllers.rs`'s AC-Nc-3; AC-S35-12 is `market_town.rs`'s ASRB-2
//! growth bound (≤ 0.28 MiB per simulated day from day 30 to day 300, Market Town; 0.25 until the
//! operator's 2026-10-26 ruling, `ARC-89`); AC-S35-2 (a) is the milestone's `scripts/baselines.txt` comparison for Social Café, Lakeside and Bodies Yard.
//!
//! Hunger is replayed from the facts in the model each world configures (`ARC-370`): Commute Town is
//! unitless at the step's rates (120 an hour awake, 30 asleep, clamped to 0 … 1 000, lowered at each
//! nourishing `items-consumed` by the kind's `nourishment-assigned` value); Market Town is food-energy
//! since FE-b (a kcal reserve draining its daily use, refilled by each kind's kcal; famished = hunger ≥
//! 900, a reserve at or below a tenth of the daily use — `Model` below).
//! Facts are read as JSON by their slugs, so this test links neither the needs nor a market crate.

mod energy;
mod headless;
mod social;
mod variants;

#[path = "fixture/needs.rs"]
mod needs_fixture;

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

use mineworld_contracts::EventEnvelope;
use mineworld_test_support::process;
use serde_json::Value;

use energy::{DAY, HOUR, Hunger, Model};
use headless::{BINARY, Tables, fresh, mineworld};

const MARKET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");
const COMMUTE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/commute-town");
/// Each world and its seated people (Market Town's Otto has needs and no seat).
const WORLDS: [(&str, usize); 2] = [(MARKET, 11), (COMMUTE, 4)];

/// The ATUS table the oracle reads; the test does not depend on the model crate for it.
const ATUS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../cognition/motivated/data/atus-a3-2025.tsv"
));

fn id_of(value: &Value) -> Option<u64> {
    let entity = value.get("entity").unwrap_or(value);
    entity.as_u64().or_else(|| entity.as_str()?.parse().ok())
}

fn payload(fact: &EventEnvelope) -> Value {
    serde_json::from_slice(fact.payload().payload()).unwrap_or(Value::Null)
}

/// One finished run: its facts, its printed summary, and its span.
struct Run {
    facts: Vec<EventEnvelope>,
    printed: String,
    genesis: i64,
    days: i64,
}

fn run(world: &str, days: i64, seed: u64, name: &str) -> Run {
    run_with(world, days, seed, name, None)
}

/// [`run`] with an optional decision list (`--decisions`), for the all-`motivated` acceptance.
fn run_with(world: &str, days: i64, seed: u64, name: &str, decisions: Option<&str>) -> Run {
    let save = fresh(name);
    let (seed, days_text) = (seed.to_string(), days.to_string());
    let mut arguments = vec![
        "run",
        world,
        "--headless",
        "--seed",
        &seed,
        "--days",
        &days_text,
        "--save",
        save.to_str().expect("a printable path"),
    ];
    if let Some(decisions) = decisions {
        arguments.extend(["--decisions", decisions]);
    }
    let output = mineworld(&arguments);
    assert!(
        output.status.success(),
        "{world}: {}",
        headless::stderr(&output)
    );
    let facts = social::facts_of(&Tables::read(&save));
    let genesis = facts.first().map_or(0, |fact| fact.at().seconds());
    Run {
        facts,
        printed: headless::stdout(&output),
        genesis,
        days,
    }
}

/// What a run measured, per person entity id.
#[derive(Debug, Default)]
struct Measured {
    /// People with needs who walked at least once: the seated ones.
    seated: BTreeSet<u64>,
    with_needs: BTreeSet<u64>,
    /// Sleeps as `[from, to)`, an unfinished one closed at the run's end.
    sleeps: BTreeMap<u64, Vec<(i64, i64)>>,
    /// Nourishing meals as `(at, hunger lowered, hungry)`, one entry per item or portion eaten; `hungry`
    /// when the replayed hunger was at or above the eat band's line just before (Q-FEd-8, reported).
    meals: BTreeMap<u64, Vec<(i64, i64, bool)>>,
    /// The longest stretch at hunger ≥ 900, in seconds, per person.
    famished: BTreeMap<u64, i64>,
    /// Food eaten by hour of day, items.
    by_hour: [u64; 24],
}

impl Measured {
    /// One nourishing eat by `holder` at `at`, lowering hunger by `fed`: counted by hour and as a meal,
    /// marked hungry or not from the replay just before it.
    fn meal(&mut self, holder: u64, at: i64, fed: i64, level: Option<&mut Hunger>) {
        let hour = usize::try_from(at.rem_euclid(DAY) / HOUR).expect("an hour");
        self.by_hour[hour] += 1;
        let hungry = level.is_some_and(|level| {
            let hungry = level.hungry(at);
            level.eat(at, fed);
            hungry
        });
        self.meals
            .entry(holder)
            .or_default()
            .push((at, fed, hungry));
    }
}

fn measure(run: &Run) -> Measured {
    let end = run.genesis + run.days * DAY;
    let mut measured = Measured::default();
    let mut walked = BTreeSet::new();
    let mut nourishment: BTreeMap<u64, i64> = BTreeMap::new();
    let mut hunger: BTreeMap<u64, Hunger> = BTreeMap::new();
    let mut since: BTreeMap<u64, i64> = BTreeMap::new();
    let mut model = Model::Unitless;
    for fact in &run.facts {
        let at = fact.at().seconds();
        let value = payload(fact);
        let person = || id_of(&value["person"]);
        match fact.event_type().as_str() {
            "needs-interactions-configured" => {
                // The base entry's model (`ARC-370`): Market Town is food-energy since FE-b, Commute
                // Town stays unitless.
                let base = &value["base"]["parameters"];
                if base["hunger_model"].as_str() == Some("food-energy") {
                    model = Model::FoodEnergy {
                        daily_kcal: base["energy_kcal_per_day"]
                            .as_i64()
                            .expect("a food-energy world states its daily use"),
                    };
                }
            }
            "needs-assigned" => {
                let person = person().expect("needs-assigned names a person");
                // Schema 2 (`ARC-370`): `{ hunger: { unitless: { hunger } } }` or
                // `{ hunger: { food-energy: { initial_kcal } } }`; schema 1's `levels.hunger` is still read.
                let level = match model {
                    Model::Unitless => value["hunger"]["unitless"]["hunger"]
                        .as_i64()
                        .or_else(|| value["levels"]["hunger"].as_i64())
                        .expect("needs-assigned states a unitless hunger"),
                    Model::FoodEnergy { daily_kcal } => {
                        daily_kcal
                            - value["hunger"]["food-energy"]["initial_kcal"]
                                .as_i64()
                                .expect("needs-assigned states an initial reserve")
                    }
                };
                measured.with_needs.insert(person);
                hunger.insert(person, Hunger::new(model, at, level));
            }
            "nourishment-assigned" => {
                let item = id_of(&value["item"]).expect("an item");
                let amount = value["nourishment"]["unitless"]["hunger"]
                    .as_i64()
                    .or_else(|| value["nourishment"]["food-energy"]["energy_kcal"].as_i64())
                    .or_else(|| value["hunger"].as_i64());
                nourishment.insert(item, amount.unwrap_or(0));
            }
            "walk-started" => {
                walked.extend(person());
            }
            "fell-asleep" => {
                let person = person().expect("fell-asleep names a person");
                since.insert(person, at);
                if let Some(level) = hunger.get_mut(&person) {
                    level.turn(at, true);
                }
            }
            "woke" => {
                let person = person().expect("woke names a person");
                if let Some(from) = since.remove(&person) {
                    measured.sleeps.entry(person).or_default().push((from, at));
                }
                if let Some(level) = hunger.get_mut(&person) {
                    level.turn(at, false);
                }
            }
            "items-consumed" => {
                let holder = id_of(&value["holder"]).expect("a holder");
                let item = id_of(&value["item"]).expect("an item");
                let fed = nourishment.get(&item).copied().unwrap_or(0);
                if fed > 0 {
                    for _ in 0..value["count"].as_i64().unwrap_or(1) {
                        measured.meal(holder, at, fed, hunger.get_mut(&holder));
                    }
                }
            }
            // Q-FEd-8 (`ARC-375`): each nourishing portion eaten is one eat; it lowers hunger (or adds
            // kcal) by portion j = of − left of the kind's amount K, ⌊K·j/of⌋ − ⌊K·(j−1)/of⌋.
            "portion-used" => {
                let holder = id_of(&value["holder"]).expect("a holder");
                let item = id_of(&value["item"]).expect("an item");
                let whole = nourishment.get(&item).copied().unwrap_or(0);
                let of = value["of"].as_i64().expect("portion-used states of");
                let j = of - value["left"].as_i64().expect("portion-used states left");
                let fed = whole * j / of - whole * (j - 1) / of;
                if whole > 0 {
                    measured.meal(holder, at, fed, hunger.get_mut(&holder));
                }
            }
            _ => {}
        }
    }
    for (person, from) in since {
        measured.sleeps.entry(person).or_default().push((from, end));
    }
    for (person, mut level) in hunger {
        level.advance(end);
        level.close(end);
        measured.famished.insert(person, level.longest);
    }
    measured.seated = measured.with_needs.intersection(&walked).copied().collect();
    measured
}

/// The kcal replay against literal FE-a §3.1 arithmetic (2 000 kcal a day; 83⅓ kcal an hour, asleep
/// too): 1 500 kcal at 07:00 → 750 at 16:00 (9 h × 83⅓) → 1 270 after a 520 kcal sandwich → famished
/// (≤ 200 kcal) 1 070 kcal later, 12 h 50 m 24 s on, and out of it an hour later at a 1 508 kcal
/// loaf; a second loaf fills it to the cap.
#[test]
fn the_kcal_replay_follows_the_frozen_arithmetic() {
    let model = Model::FoodEnergy { daily_kcal: 2_000 };
    let mut reserve = Hunger::new(model, 7 * HOUR, 500);
    assert_eq!(reserve.available_kcal(), 1_500);
    reserve.turn(10 * HOUR, true);
    reserve.turn(12 * HOUR, false);
    reserve.advance(16 * HOUR);
    assert_eq!(reserve.available_kcal(), 750, "the same rate asleep");
    reserve.eat(16 * HOUR, 520);
    assert_eq!(reserve.available_kcal(), 1_270);
    let famished = 16 * HOUR + 46_224;
    reserve.advance(famished - 1);
    assert_eq!(reserve.famished_from, None, "a second before: not famished");
    reserve.advance(famished + 3_600);
    assert_eq!(reserve.famished_from, Some(famished));
    reserve.eat(famished + 3_600, 1_508);
    assert_eq!(reserve.longest, 3_600);
    assert_eq!(reserve.available_kcal(), 1_624, "116⅔ + 1 508, floored");
    reserve.eat(famished + 3_600, 1_508);
    assert_eq!(reserve.available_kcal(), 2_000, "capped at the daily use");
    // The unitless model is unchanged: 120 an hour awake, 30 asleep.
    let mut level = Hunger::new(Model::Unitless, 0, 510);
    level.turn(HOUR, true);
    level.advance(3 * HOUR);
    assert_eq!(level.level, (510 + 120 + 60) * HOUR);
}

fn asleep_at(sleeps: &[(i64, i64)], at: i64) -> bool {
    sleeps.iter().any(|(from, to)| *from <= at && at < *to)
}

/// The ATUS *Eating and drinking* row, normalised to 1 000.
fn atus_eating() -> [i64; 24] {
    let row = ATUS
        .lines()
        .find(|line| line.starts_with("eating-and-drinking\t"))
        .expect("the ATUS table has the eating row");
    let values: Vec<i64> = row
        .split('\t')
        .skip(1)
        .map(|value| value.parse().expect("an integer"))
        .collect();
    assert_eq!(values.len(), 24, "24 hours");
    let total: i64 = values.iter().sum();
    std::array::from_fn(|hour| values[hour] * 1_000 / total)
}

/// The rhythm numbers of AC-S35-8 over the seated people of one run.
#[derive(Debug)]
struct Rhythm {
    asleep_03: i64,
    asleep_14: i64,
    sleep_hours: f64,
    tv: i64,
    longest_famished_h: f64,
    meals_per_day: f64,
}

fn rhythm(run: &Run, measured: &Measured) -> Rhythm {
    // Nights and days are the calendar's, counted from the midnight of genesis (a world may begin at its
    // authored time of day, `ARC-371`): day 0 is the partial day genesis falls in.
    let midnight = run.genesis - run.genesis.rem_euclid(DAY);
    let none = Vec::new();
    let people = &measured.seated;
    let person_days = i64::try_from(people.len()).expect("fits") * run.days;
    let share_at = |hour: i64| -> i64 {
        let asleep: i64 = people
            .iter()
            .map(|person| {
                let sleeps = measured.sleeps.get(person).unwrap_or(&none);
                // Every instant at `hour` inside the run: exactly `days` of them, whatever its start.
                (0..=run.days)
                    .map(|day| midnight + day * DAY + hour * HOUR)
                    .filter(|at| (run.genesis..run.genesis + run.days * DAY).contains(at))
                    .filter(|at| asleep_at(sleeps, *at))
                    .count() as i64
            })
            .sum();
        asleep * 1_000 / person_days.max(1)
    };
    let slept: i64 = people
        .iter()
        .flat_map(|person| measured.sleeps.get(person).unwrap_or(&none))
        .map(|(from, to)| to - from)
        .sum();
    let eaten: u64 = measured.by_hour.iter().sum();
    let atus = atus_eating();
    let tv: i64 = (0..24)
        .map(|hour| {
            let model = i64::try_from(measured.by_hour[hour] * 1_000 / eaten.max(1)).expect("fits");
            (model - atus[hour]).abs()
        })
        .sum::<i64>()
        / 2;
    let longest = people
        .iter()
        .filter_map(|person| measured.famished.get(person))
        .max()
        .copied()
        .unwrap_or(0);
    let meals: usize = people
        .iter()
        .map(|person| measured.meals.get(person).map_or(0, Vec::len))
        .sum();
    Rhythm {
        asleep_03: share_at(3),
        asleep_14: share_at(14),
        sleep_hours: slept as f64 / HOUR as f64 / person_days.max(1) as f64,
        tv,
        longest_famished_h: longest as f64 / HOUR as f64,
        meals_per_day: meals as f64 / person_days.max(1) as f64,
    }
}

/// Prints PASS or FAIL for a verdict and returns whether it held.
fn verdict(what: &str, holds: bool, numbers: &str) -> bool {
    println!("{} {what}: {numbers}", if holds { "PASS" } else { "FAIL" });
    holds
}

// ── AC-Nd-2 ──────────────────────────────────────────────────────────────────────────────────────

fn smoke(world: &str, seats: usize) -> bool {
    let run = run(world, 3, 7, "needs-town-smoke");
    let midnight = run.genesis - run.genesis.rem_euclid(DAY);
    let measured = measure(&run);
    let mut holds = verdict(
        &format!("{world}: seated people with needs"),
        measured.seated.len() == seats,
        &format!("{} of {seats}", measured.seated.len()),
    );
    let none = Vec::new();
    for person in &measured.seated {
        let sleeps = measured.sleeps.get(person).unwrap_or(&none);
        let nights: Vec<bool> = (1..run.days)
            .map(|day| asleep_at(sleeps, midnight + day * DAY + 3 * HOUR))
            .collect();
        // Per day: (eats, of which hungry). Q-FEd-8: a portion eaten is an eat; the split is reported,
        // not gated.
        let meals: Vec<(usize, usize)> = (0..run.days)
            .map(|day| {
                let (from, to) = (midnight + day * DAY, midnight + (day + 1) * DAY);
                measured.meals.get(person).map_or((0, 0), |meals| {
                    let that_day = meals.iter().filter(|(at, ..)| (from..to).contains(at));
                    let hungry = that_day.clone().filter(|(.., hungry)| *hungry).count();
                    (that_day.count(), hungry)
                })
            })
            .collect();
        holds &= verdict(
            &format!("{world}: #{person} asleep at 03:00 of nights 2–3, ≥ 2 meals on days 2–3"),
            nights.iter().all(|asleep| *asleep) && meals[1..].iter().all(|(count, _)| *count >= 2),
            &format!("asleep {nights:?}, meals per day (eats, hungry) {meals:?}"),
        );
    }
    let refused: Vec<&str> = headless::lines(&run.printed, "requests   buy rejected");
    let unpaid = run
        .facts
        .iter()
        .filter(|fact| fact.event_type().as_str() == "deduction-unpaid")
        .filter(|fact| fact.at().seconds() >= midnight + DAY)
        .count();
    holds &= verdict(
        &format!("{world}: no buy refused, no deduction unpaid on days 2–3"),
        refused.is_empty() && unpaid == 0,
        &format!("refused {refused:?}, unpaid {unpaid}"),
    );
    holds
}

#[test]
fn people_sleep_each_night_and_eat_twice_a_day_in_two_towns() {
    let mut holds = true;
    for (world, seats) in WORLDS {
        holds &= smoke(world, seats);
    }
    assert!(holds, "AC-Nd-2: see the FAIL lines above");
}

// ── AC-S35-5 ─────────────────────────────────────────────────────────────────────────────────────

/// `needs` states only genesis facts: one `needs-assigned` per person with needs, a
/// `nourishment-assigned` per nourished kind and its configuration — and nothing at any later instant,
/// so no decay Process and no threshold fact exist (a Process that stated nothing would cost no fact
/// either; N-b's own tests hold that none is scheduled, I-S35-3).
fn needs_states_only_genesis(world: &str, days: i64) {
    let run = run(world, days, 7, "needs-town-lazy");
    let mut assigned = BTreeMap::<u64, usize>::new();
    let mut later = Vec::new();
    for fact in &run.facts {
        if fact.provenance().emitted_by().as_str() != "needs" {
            continue;
        }
        if fact.at().seconds() != run.genesis {
            later.push(fact.event_type().as_str().to_owned());
        }
        if fact.event_type().as_str() == "needs-assigned" {
            let person = id_of(&payload(fact)["person"]).expect("a person");
            *assigned.entry(person).or_default() += 1;
        }
    }
    let once = !assigned.is_empty() && assigned.values().all(|count| *count == 1);
    let holds = verdict(
        &format!("{world} ({days} days): needs states only its genesis facts"),
        once && later.is_empty(),
        &format!("needs-assigned per person {assigned:?}; after genesis {later:?}"),
    );
    assert!(holds, "AC-S35-5 on {world}");
}

#[test]
fn needs_writes_nothing_while_hunger_rises_for_a_week() {
    for (world, _) in WORLDS {
        needs_states_only_genesis(world, 7);
    }
}

#[test]
#[ignore = "acceptance at the milestone (SPEED FIRST): AC-S35-5 over 30 days in two towns"]
fn needs_writes_nothing_while_hunger_rises_for_a_month() {
    for (world, _) in WORLDS {
        needs_states_only_genesis(world, 30);
    }
}

// ── AC-S35-8 ─────────────────────────────────────────────────────────────────────────────────────

#[test]
#[ignore = "acceptance at the milestone (SPEED FIRST): AC-S35-8, 30 days × seeds 1, 7, 42 in two towns"]
fn the_towns_sleep_at_night_and_eat_at_meal_times() {
    let mut holds = true;
    for (world, seats) in WORLDS {
        for seed in [1, 7, 42] {
            let run = run(world, 30, seed, "needs-town-rhythm");
            let measured = measure(&run);
            let numbers = rhythm(&run, &measured);
            let what = format!("{world} seed {seed}");
            println!("{what}: {numbers:?}");
            for person in &measured.seated {
                println!(
                    "  #{person}: {} meals, {} sleeps, longest famished {:.1} h",
                    measured.meals.get(person).map_or(0, Vec::len),
                    measured.sleeps.get(person).map_or(0, Vec::len),
                    measured.famished.get(person).copied().unwrap_or(0) as f64 / HOUR as f64
                );
            }
            holds &= verdict(
                &format!("{what}: seated"),
                measured.seated.len() == seats,
                &measured.seated.len().to_string(),
            );
            holds &= verdict(
                &format!("{what}: asleep at 03:00 ≥ 850 ‰"),
                numbers.asleep_03 >= 850,
                &format!("{} ‰", numbers.asleep_03),
            );
            holds &= verdict(
                &format!("{what}: asleep at 14:00 ≤ 100 ‰"),
                numbers.asleep_14 <= 100,
                &format!("{} ‰", numbers.asleep_14),
            );
            holds &= verdict(
                &format!("{what}: sleep per person per day in [7.0 h, 9.5 h]"),
                (7.0..=9.5).contains(&numbers.sleep_hours),
                &format!("{:.2} h", numbers.sleep_hours),
            );
            holds &= verdict(
                &format!("{what}: TV(food by hour, ATUS eating) ≤ 350 ‰"),
                numbers.tv <= 350,
                &format!("{} ‰", numbers.tv),
            );
            holds &= verdict(
                &format!("{what}: nobody famished (≥ 900) for more than 24 h"),
                numbers.longest_famished_h <= 24.0,
                &format!(
                    "longest {:.1} h; {:.2} meals per person per day",
                    numbers.longest_famished_h, numbers.meals_per_day
                ),
            );
        }
    }
    assert!(holds, "AC-S35-8: see the FAIL lines above");
}

// ── AC-Nh-1 (S35 N-h) ────────────────────────────────────────────────────────────────────────────

/// AC-Nh-1 on the generated full-hands Commute Town (`variants.rs`): every resident starts holding six
/// goods and no food or drink, so the only way to eat is to free a hand — put one down (R4) — and buy.
/// Nobody is famished for more than 24 h and every seated person eats. Market Town and Commute Town run
/// the same clause in AC-S35-8 above.
#[test]
#[ignore = "acceptance at the milestone (SPEED FIRST): AC-Nh-1, full-hands variant, 30 days × seeds 1, 7, 42"]
fn with_full_hands_people_put_something_down_and_still_eat() {
    let full = variants::full_hands();
    let mut holds = true;
    for seed in [1, 7, 42] {
        let run = run(full.path(), 30, seed, "needs-town-full-hands");
        let measured = measure(&run);
        let numbers = rhythm(&run, &measured);
        let what = format!("full-hands seed {seed}");
        let fed = measured.seated.iter().all(|person| {
            measured
                .meals
                .get(person)
                .is_some_and(|meals| !meals.is_empty())
        });
        holds &= verdict(
            &format!("{what}: every seated person eats"),
            !measured.seated.is_empty() && fed,
            &format!("{:.2} meals per person per day", numbers.meals_per_day),
        );
        holds &= verdict(
            &format!("{what}: nobody famished (≥ 900) for more than 24 h"),
            numbers.longest_famished_h <= 24.0,
            &format!("longest {:.1} h", numbers.longest_famished_h),
        );
    }
    assert!(holds, "AC-Nh-1: see the FAIL lines above");
}

// ── AC-S35-1 ─────────────────────────────────────────────────────────────────────────────────────

/// Starts a 30-day run of `world` with `--save save` and SIGKILLs it once it has printed `day <day>`.
fn killed_at(world: &str, save: &Path, day: u64) {
    let mut child = Command::new(BINARY)
        .args([
            "run",
            world,
            "--headless",
            "--seed",
            "7",
            "--days",
            "30",
            "--save",
            save.to_str().expect("path"),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the binary starts");
    let reader = BufReader::new(child.stdout.take().expect("piped"));
    let wanted = format!("day {day} ");
    for line in reader.lines() {
        if line.expect("utf-8").starts_with(&wanted) {
            break;
        }
    }
    let killed = process::kill(&mut child);
    assert!(
        killed.killed(),
        "killed by SIGKILL, not finished: {killed:?}"
    );
}

fn saved_run(world: &str, save: &Path) {
    let output = mineworld(&[
        "run",
        world,
        "--headless",
        "--seed",
        "7",
        "--days",
        "30",
        "--save",
        save.to_str().expect("path"),
    ]);
    assert!(
        output.status.success(),
        "{world}: {}",
        headless::stderr(&output)
    );
}

#[test]
#[ignore = "acceptance at the milestone (SPEED FIRST): AC-S35-1, 30 days, two runs and a kill-and-resume run"]
fn the_same_seed_is_the_same_town_after_a_kill() {
    for (world, _) in WORLDS {
        let (control, twin, killed) = (
            fresh("needs-town-control"),
            fresh("needs-town-twin"),
            fresh("needs-town-killed"),
        );
        saved_run(world, &control);
        saved_run(world, &twin);
        killed_at(world, &killed, 15);
        let head_at_kill = Tables::read(&killed).journal.len();
        saved_run(world, &killed);
        let control = Tables::read(&control);
        assert!(
            head_at_kill < control.journal.len(),
            "{world}: killed short of the end ({head_at_kill} of {})",
            control.journal.len()
        );
        Tables::read(&twin).assert_same_history(&control, &format!("{world}: a second run"));
        Tables::read(&killed)
            .assert_same_history(&control, &format!("{world}: killed and resumed"));
        println!("PASS {world}: AC-S35-1, head {}", control.journal.len());
    }
}

// ── AC-S35-2 (b) ─────────────────────────────────────────────────────────────────────────────────

#[test]
#[ignore = "acceptance at the milestone (SPEED FIRST): AC-S35-2 (b) against a binary built before step 35, \
            named by MINEWORLD_BASE_BINARY"]
fn market_town_without_the_packs_is_the_base_town() {
    let base = std::env::var("MINEWORLD_BASE_BINARY")
        .expect("MINEWORLD_BASE_BINARY names a mineworld binary built before step 35");
    let copy = needs_fixture::without_needs("needs-town-removed", Path::new(MARKET));
    let world = copy.to_str().expect("a printable path");
    let printed = |binary: &str| -> Vec<String> {
        let output = Command::new(binary)
            .args(["run", world, "--headless", "--seed", "7", "--days", "30"])
            .output()
            .expect("the binary runs");
        assert!(output.status.success(), "{}", headless::stderr(&output));
        headless::deterministic(&headless::stdout(&output))
            .into_iter()
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(printed(BINARY), printed(&base), "AC-S35-2 (b)");
}

// ── AC-Nc3-1 … -3: every seat `motivated` (`pr-s35-nc3-motivated-sleep.md` §5) ─────────────────────────

/// Every seat decided by `motivated`: the opt-in list kept beside the model (it names no world).
const ALL_MOTIVATED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../cognition/motivated/examples/social-cafe-all-motivated.yaml"
);

/// AC-Nc3-2: of every seated person's nights (18:00 – 12:00 the next day, the run's last day excepted),
/// how many hold at most two sleeps begun, and how many there are.
fn consolidated_nights(run: &Run, measured: &Measured) -> (usize, usize) {
    let none = Vec::new();
    let mut counted = (0, 0);
    for person in &measured.seated {
        let sleeps = measured.sleeps.get(person).unwrap_or(&none);
        for night in 0..run.days - 1 {
            let from = run.genesis + night * DAY + 18 * HOUR;
            let to = run.genesis + (night + 1) * DAY + 12 * HOUR;
            let begun = sleeps
                .iter()
                .filter(|(at, _)| (from..to).contains(at))
                .count();
            counted.0 += usize::from(begun <= 2);
            counted.1 += 1;
        }
    }
    counted
}

#[test]
#[ignore = "acceptance at the milestone (SPEED FIRST): AC-Nc3-1 … -3 and AC-Ni-1, all motivated, 30 days × seeds 1, 7, 42 in two towns"]
fn motivated_towns_sleep_by_the_two_process_model_and_go_for_food() {
    let mut holds = true;
    for (world, seats) in WORLDS {
        for seed in [1, 7, 42] {
            let run = run_with(world, 30, seed, "needs-town-motivated", Some(ALL_MOTIVATED));
            let measured = measure(&run);
            let numbers = rhythm(&run, &measured);
            let (whole, nights) = consolidated_nights(&run, &measured);
            let what = format!("{world} seed {seed} (motivated)");
            println!("{what}: {numbers:?}");
            for person in &measured.seated {
                let sleeps = measured.sleeps.get(person).map_or(&[][..], Vec::as_slice);
                let last: Vec<String> = sleeps
                    .iter()
                    .rev()
                    .take(3)
                    .map(|(from, to)| {
                        let clock = |at: i64| {
                            let of_day = at.rem_euclid(DAY);
                            format!("{:02}:{:02}", of_day / HOUR, of_day % HOUR / 60)
                        };
                        format!("{}–{}", clock(*from), clock(*to))
                    })
                    .collect();
                println!(
                    "  #{person}: {} meals, {} sleeps (last {last:?}), longest famished {:.1} h",
                    measured.meals.get(person).map_or(0, Vec::len),
                    sleeps.len(),
                    measured.famished.get(person).copied().unwrap_or(0) as f64 / HOUR as f64
                );
            }
            holds &= verdict(
                &format!("{what}: seated"),
                measured.seated.len() == seats,
                &measured.seated.len().to_string(),
            );
            holds &= verdict(
                &format!("{what}: AC-Nc3-1 asleep at 03:00 ≥ 850 ‰"),
                numbers.asleep_03 >= 850,
                &format!("{} ‰", numbers.asleep_03),
            );
            holds &= verdict(
                &format!("{what}: AC-Nc3-1 asleep at 14:00 ≤ 100 ‰"),
                numbers.asleep_14 <= 100,
                &format!("{} ‰", numbers.asleep_14),
            );
            holds &= verdict(
                &format!("{what}: AC-Nc3-1 sleep per person per day in [7.0 h, 9.5 h]"),
                (7.0..=9.5).contains(&numbers.sleep_hours),
                &format!("{:.2} h", numbers.sleep_hours),
            );
            holds &= verdict(
                &format!("{what}: AC-Nc3-2 at most two sleeps in ≥ 95 % of person-nights"),
                whole * 100 >= nights * 95,
                &format!("{whole} of {nights}"),
            );
            holds &= verdict(
                &format!("{what}: AC-Nc3-3 nobody famished (≥ 900) for more than 24 h"),
                numbers.longest_famished_h <= 24.0,
                &format!(
                    "longest {:.1} h; {:.2} meals per person per day",
                    numbers.longest_famished_h, numbers.meals_per_day
                ),
            );
            // AC-Ni-1 (S35 N-i, F-600-1): in Market Town a resident whose day never passes a shop with food
            // walks to the nearest one, so every seated person eats on at least 25 of the 30 days. Commute
            // Town's numbers are printed, not gated (AC-Ni-3: its AC-Nc3 verdicts above must not regress).
            let fed_days = days_eaten(&run, &measured);
            if world == MARKET {
                holds &= verdict(
                    &format!("{what}: AC-Ni-1 every seated person eats on ≥ 25 of 30 days"),
                    fed_days.values().all(|days| *days >= 25),
                    &format!("days eaten per person {fed_days:?}"),
                );
            } else {
                println!("  days eaten per person {fed_days:?}");
            }
        }
    }
    assert!(holds, "AC-Nc3-1 … -3, AC-Ni-1: see the FAIL lines above");
}

/// Per seated person, on how many of the run's whole days since genesis they ate something nourishing.
fn days_eaten(run: &Run, measured: &Measured) -> BTreeMap<u64, i64> {
    measured
        .seated
        .iter()
        .map(|person| {
            let meals = measured.meals.get(person).map_or(&[][..], Vec::as_slice);
            let days = (0..run.days)
                .filter(|day| {
                    let from = run.genesis + day * DAY;
                    meals.iter().any(|(at, ..)| (from..from + DAY).contains(at))
                })
                .count();
            (*person, i64::try_from(days).expect("fits"))
        })
        .collect()
}

// ── #600, F-Nc3-1: hungry `motivated` residents buy food at mealtimes ────────────────────────────────

/// The hours whose share of ATUS's eating and drinking is below this, per mille of the day's total, are
/// no mealtime: 22:00 to 06:59 (each under 20 ‰; 06:00 is 18 ‰).
const NO_MEALTIME: i64 = 20;

/// #600 (F-Nc3-1; operator ruling 2026-12-05): with every seat `motivated`, Market Town's residents buy
/// food and eat it, at mealtimes. Before the fix a food offer scored at most 200 against `stay`'s 300 and
/// nobody bought or ate (0 purchases, 0 meals). Three days, seed 7; the 30-day acceptance with its
/// famished bound is AC-Nc3-3 above.
#[test]
fn hungry_motivated_residents_buy_and_eat_at_mealtimes() {
    let days = 3;
    let run = run_with(
        MARKET,
        days,
        7,
        "needs-town-motivated-meals",
        Some(ALL_MOTIVATED),
    );
    let measured = measure(&run);
    let seated = &measured.seated;
    let person_days = i64::try_from(seated.len()).expect("fits") * days;
    let bought = run
        .facts
        .iter()
        .filter(|fact| fact.event_type().as_str() == "sold")
        .filter(|fact| id_of(&payload(fact)["buyer"]).is_some_and(|buyer| seated.contains(&buyer)))
        .count();
    // The kinds the world says nourish (`nourishment-assigned`, either hunger model), read as `measure` does.
    let nourishing: BTreeSet<u64> = run
        .facts
        .iter()
        .filter(|fact| fact.event_type().as_str() == "nourishment-assigned")
        .map(payload)
        .filter(|value| {
            value["nourishment"]["unitless"]["hunger"]
                .as_i64()
                .or_else(|| value["nourishment"]["food-energy"]["energy_kcal"].as_i64())
                .or_else(|| value["hunger"].as_i64())
                .unwrap_or(0)
                > 0
        })
        .filter_map(|value| id_of(&value["item"]))
        .collect();
    let not_food: Vec<u64> = run
        .facts
        .iter()
        .filter(|fact| fact.event_type().as_str() == "sold")
        .map(payload)
        .filter(|value| id_of(&value["buyer"]).is_some_and(|buyer| seated.contains(&buyer)))
        .filter_map(|value| id_of(&value["item"]))
        .filter(|item| !nourishing.contains(item))
        .collect();
    let meals: Vec<(i64, i64, bool)> = seated
        .iter()
        .flat_map(|person| measured.meals.get(person).cloned().unwrap_or_default())
        .collect();
    let atus = atus_eating();
    let off_hours: Vec<i64> = meals
        .iter()
        .map(|(at, ..)| at.rem_euclid(DAY) / HOUR)
        .filter(|hour| atus[usize::try_from(*hour).expect("an hour")] < NO_MEALTIME)
        .collect();
    let hungry = meals.iter().filter(|(.., hungry)| *hungry).count();
    let numbers = rhythm(&run, &measured);
    println!(
        "{} seated, {bought} bought, {} nourishing meals ({hungry} made hungry, Q-FEd-8), by hour {:?}, \
         TV {} ‰",
        seated.len(),
        meals.len(),
        measured.by_hour,
        numbers.tv
    );
    let mut holds = verdict(
        "#600: residents buy food, at least one purchase per seated person per day",
        i64::try_from(bought).expect("fits") >= person_days,
        &format!("{bought} purchases, {person_days} person-days"),
    );
    holds &= verdict(
        "#600: residents eat, at least two nourishing meals per seated person per day",
        i64::try_from(meals.len()).expect("fits") >= 2 * person_days,
        &format!("{} meals, {person_days} person-days", meals.len()),
    );
    // #677 review: a food offer is `eat` only for a kind that nourishes the buyer; a candle, a newspaper
    // or a zero-kcal kind keeps `offered`'s score, which never reaches `stay`'s band.
    holds &= verdict(
        "#600: no seat buys a kind that does not nourish",
        not_food.is_empty(),
        &format!("non-nourishing kinds bought {not_food:?}"),
    );
    holds &= verdict(
        "#600: nobody eats outside mealtimes (22:00 – 06:59)",
        off_hours.is_empty(),
        &format!("off-hour meals at {off_hours:?}"),
    );
    assert!(holds, "#600: see the FAIL lines above");
}
