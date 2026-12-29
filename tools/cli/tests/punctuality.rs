//! Leaving early for work (`pr-le-leave-early.md` §0.8): a person whose part of the day is punctual is at its
//! place when it begins, and an employee is present when the shift starts — in Market Town, in Social Café and
//! in the test-only variant `commute-town`, whose geometry nothing in any crate knows (AC-LE2-7).
//!
//! ```text
//! AC-LE2-1   rule, default policy: every punctual part's place reached at or before `from`; every shift present
//! AC-LE-3    nobody arrives absurdly early: at most an hour before `from` (a literal, fixed here). Only commute
//!            arrivals count (operator ruling F-Nd-7, 2026-10-19): an arrival after which the person received
//!            items (`items-transferred` to them) before `from` was an errand there, not a commute
//! AC-LE2-4   motivated, every seat: on-time share of punctual parts ≥ 900 ‰ (recorded, never retuned)
//! policy     the same world with `commute.mode: at-boundary` sets out at the boundary and so is late
//! ```
//!
//! A punctual part is read from `routine-assigned` (its `punctual` flag) and judged at the `agenda-changed` that
//! begins it: the person's place at that instant — every arrival at or before it applied — must be the part's.
//! Parts that begin at genesis are not judged (nobody could set out for them). The expected counts are derived from
//! the run's `routine-assigned` and `hired` facts (F-Nh-1), and a run with no punctual part fails.
//!
//! The default test is one seven-day seed per world; the 30-day, three-seed acceptance runs and the motivated run
//! are `#[ignore]`d for run time and run at the milestone (SPEED FIRST):
//! `cargo test -p mineworld-cli --test punctuality -- --ignored --nocapture`.

mod headless;
mod social;
mod variants;

use std::collections::{BTreeMap, BTreeSet};

use mineworld_contracts::EventEnvelope;
use mineworld_presence::Arrived;
use mineworld_schedule::{AgendaChanged, RoutineAssigned, TimeOfDay};

use headless::{Tables, fresh, mineworld};
use social::decoded;

const MARKET: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");
const CAFE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/social-cafe");
const COMMUTE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/commute-town");
const ALL_MOTIVATED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../cognition/motivated/examples/social-cafe-all-motivated.yaml"
);
const AT_BOUNDARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/decisions/rule-at-boundary.yaml"
);

/// AC-LE-3's bound, fixed before any run: an arrival more than an hour before `from` is absurdly early.
const EARLIEST: i64 = 3_600;

/// What one run measured.
#[derive(Debug, Default)]
struct Measured {
    /// Punctual parts judged, and those whose place was reached by `from`.
    parts: usize,
    on_time: usize,
    /// Commute arrivals more than [`EARLIEST`] before `from`.
    too_early: usize,
    /// Arrivals more than [`EARLIEST`] before `from` that were errands (F-Nd-7): recorded, not judged.
    errands: usize,
    /// Punctual parts a day, from every `routine-assigned`, and employees, from every `hired`: what the
    /// counts are expected from, so a change to the content changes the expectation with it (F-Nh-1).
    parts_a_day: usize,
    employees: usize,
    /// `shift-started` facts, and those with the employee present.
    shifts: usize,
    present: usize,
    /// Walks to a place that ended `stalled` or `no-route` (`ARC-330`): one line each, for a reader.
    walks_failed: Vec<String>,
    /// One line per late part, for a reader.
    late: Vec<String>,
}

fn id_of(value: &serde_json::Value) -> Option<u64> {
    let entity = value.get("entity").unwrap_or(value);
    entity.as_u64().or_else(|| entity.as_str()?.parse().ok())
}

/// `shift-started` as JSON, so this test needs no employment crate (ARC-35 item 3), as `fx24.rs` reads it.
fn shift_present(fact: &EventEnvelope) -> Option<bool> {
    let value: serde_json::Value = serde_json::from_slice(fact.payload().payload()).ok()?;
    id_of(&value["employee"])?;
    value["present"].as_bool()
}

/// The receiver of `items-transferred`, as JSON, so this test needs no inventory crate (ARC-35 item 3).
fn items_received_by(fact: &EventEnvelope) -> Option<u64> {
    let value: serde_json::Value = serde_json::from_slice(fact.payload().payload()).ok()?;
    id_of(&value["to"])
}

fn measure(facts: &[EventEnvelope]) -> Measured {
    // Each person's punctual times of day and places, from their routine.
    let mut punctual: BTreeMap<u64, BTreeSet<(i64, u64)>> = BTreeMap::new();
    // Every arrival, in order: (instant, person, place).
    let mut arrivals: Vec<(i64, u64, u64)> = Vec::new();
    // Every punctual part begun after genesis: (instant, person, place).
    let mut begun: Vec<(i64, u64, u64)> = Vec::new();
    // Every receipt of items: (instant, receiver) — what makes an early arrival an errand (F-Nd-7).
    let mut receipts: Vec<(i64, u64)> = Vec::new();
    // Every employee, from `hired`.
    let mut hired: BTreeSet<u64> = BTreeSet::new();
    let genesis = facts.first().map_or(0, |fact| fact.at().seconds());
    let mut measured = Measured::default();
    for fact in facts {
        match fact.event_type().as_str() {
            "routine-assigned" => {
                let assigned: RoutineAssigned = decoded(fact).expect("schedule's fact");
                let person = assigned.person().entity_id().raw();
                for part in assigned.segments().segments() {
                    if part.punctual() {
                        punctual
                            .entry(person)
                            .or_default()
                            .insert((part.from().seconds(), part.place().entity_id().raw()));
                    }
                }
            }
            "arrived" => {
                let arrived: Arrived = decoded(fact).expect("presence's fact");
                arrivals.push((
                    fact.at().seconds(),
                    arrived.person().entity_id().raw(),
                    arrived.location().place().entity_id().raw(),
                ));
            }
            "agenda-changed" if fact.at().seconds() > genesis => {
                let changed: AgendaChanged = decoded(fact).expect("schedule's fact");
                let person = changed.person().entity_id().raw();
                let place = changed.place().entity_id().raw();
                let at = fact.at().seconds();
                let of_day = TimeOfDay::of(fact.at());
                if punctual
                    .get(&person)
                    .is_some_and(|parts| parts.contains(&(of_day, place)))
                {
                    begun.push((at, person, place));
                }
            }
            "items-transferred" => {
                if let Some(to) = items_received_by(fact) {
                    receipts.push((fact.at().seconds(), to));
                }
            }
            "walk-ended" => {
                let value: serde_json::Value =
                    serde_json::from_slice(fact.payload().payload()).unwrap_or_default();
                let outcome = value["outcome"].as_str().unwrap_or_default();
                // A walk to a person ends no-route when they leave the place: not a doorway jam.
                let to_a_place = value["destination"].get("person").is_none();
                if to_a_place && matches!(outcome, "stalled" | "no-route") {
                    measured.walks_failed.push(format!(
                        "t{}: person #{} {outcome}",
                        fact.at().seconds(),
                        id_of(&value["person"]).unwrap_or_default()
                    ));
                }
            }
            "hired" => {
                let value: serde_json::Value =
                    serde_json::from_slice(fact.payload().payload()).expect("a JSON payload");
                hired.insert(id_of(&value["employee"]).expect("hired names an employee"));
            }
            "shift-started" => {
                measured.shifts += 1;
                if shift_present(fact).expect("shift-started carries presence") {
                    measured.present += 1;
                }
            }
            _ => {}
        }
    }
    measured.parts_a_day = punctual.values().map(BTreeSet::len).sum();
    measured.employees = hired.len();
    for (from, person, place) in begun {
        measured.parts += 1;
        let mine: Vec<&(i64, u64, u64)> = arrivals
            .iter()
            .filter(|(at, who, _)| *who == person && *at <= from)
            .collect();
        // The arrival that put them there is the first of the trailing run in this place: a later
        // step inside it (a wander to the counter) is no arrival from elsewhere (F-Nd-8).
        let entered = mine
            .iter()
            .rev()
            .take_while(|(_, _, there)| *there == place)
            .last();
        match entered {
            Some((at, _, there)) if *there == place => {
                measured.on_time += 1;
                // The arrival that put them there; an hour's bound on how early (AC-LE-3). Where genesis put
                // them is no departure.
                let errand = receipts
                    .iter()
                    .any(|(when, who)| *who == person && *at <= *when && *when <= from);
                if *at > genesis && from - at > EARLIEST && errand {
                    measured.errands += 1;
                } else if *at > genesis && from - at > EARLIEST {
                    measured.too_early += 1;
                    measured.late.push(format!(
                        "early: person #{person} at #{place} from t{from}: arrived t{at}"
                    ));
                }
            }
            _ => {
                let first = arrivals
                    .iter()
                    .find(|(at, who, there)| *who == person && *there == place && *at > from)
                    .map_or("never".to_owned(), |(at, ..)| {
                        format!("+{} min", (at - from) / 60)
                    });
                measured.late.push(format!(
                    "person #{person} at #{place} from t{from}: arrived {first}"
                ));
            }
        }
    }
    measured
}

/// `run` of `world` for `days` with `seed`, and what it measured; `decisions` names a decision list.
fn run(world: &str, days: u64, seed: u64, decisions: Option<&str>) -> Measured {
    run_as("", world, days, seed, decisions)
}

/// `run`, its scratch also named by `test`, so that two tests may run the same world, days and seed.
fn run_as(test: &str, world: &str, days: u64, seed: u64, decisions: Option<&str>) -> Measured {
    // One save per run, named by the world too: two tests of this binary may run the same days and
    // seed at once, and two worlds run by concurrent tests never share a scratch.
    let tag = std::path::Path::new(world)
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    static RUNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let made = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let save = fresh(&format!("punctuality{test}-{tag}-{days}-{seed}-{made}"));
    let save_text = save.to_str().expect("a printable path").to_owned();
    let (days, seed) = (days.to_string(), seed.to_string());
    let mut arguments = vec![
        "run",
        world,
        "--headless",
        "--seed",
        &seed,
        "--days",
        &days,
        "--save",
        &save_text,
    ];
    if let Some(decisions) = decisions {
        arguments.extend(["--decisions", decisions]);
    }
    let output = mineworld(&arguments);
    assert!(
        output.status.success(),
        "run {world}: {}",
        headless::stderr(&output)
    );
    measure(&social::facts_of(&Tables::read(&save)))
}

/// AC-LE2-1 on one run: every punctual part on time, no arrival absurdly early, and the expected counts.
///
/// The counts are derived from the run's own content facts, never literals (F-Nh-1: a new employee broke
/// the literals once): each punctual part of each routine once a day, each `hired` employee's shift once a
/// day. Every world here begins before its first punctual part of the day, so none is lost to genesis. A
/// run that measures nothing fails: at least one punctual part a day is required.
fn assert_punctual(world: &str, days: u64, seed: u64) {
    let measured = run(world, days, seed, None);
    println!("{world} seed {seed} × {days} days: {measured:?}");
    let days = usize::try_from(days).expect("a day count");
    assert!(
        measured.parts_a_day > 0,
        "{world}: a punctual part to judge"
    );
    assert_eq!(
        (measured.parts, measured.shifts),
        (measured.parts_a_day * days, measured.employees * days),
        "{world}: the expected counts (a run that measures nothing fails)"
    );
    assert_eq!(
        measured.on_time, measured.parts,
        "{world} seed {seed}: late parts {:?}",
        measured.late
    );
    assert_eq!(
        measured.present, measured.shifts,
        "{world} seed {seed}: every shift present"
    );
    assert_eq!(
        measured.too_early, 0,
        "{world} seed {seed}: AC-LE-3 (commute arrivals; {} early errand arrival(s) not judged, F-Nd-7): {:?}",
        measured.errands, measured.late
    );
}

#[test]
fn a_week_of_punctual_parts_in_market_town_and_commute_town_is_on_time() {
    assert_punctual(MARKET, 7, 1);
    assert_punctual(COMMUTE, 7, 1);
}

#[test]
#[ignore = "acceptance at the milestone (SPEED FIRST): 30 days × seeds 1, 7, 42 in three worlds, a few minutes"]
fn thirty_days_three_seeds_three_worlds_every_punctual_part_on_time() {
    for seed in [1, 7, 42] {
        assert_punctual(MARKET, 30, seed);
        assert_punctual(CAFE, 30, seed);
        assert_punctual(COMMUTE, 30, seed);
    }
}

/// AC-Nh-2 on the generated late-shop Commute Town (`variants.rs`): every shop starts empty and restocks
/// only when a shift ends at 13:00, so a hungry early riser would find the morning's shop empty. The shop
/// discloses its stock (R5), nobody walks to it for nothing, and nobody arrives absurdly early for work.
/// Not ignored: the four-person variant runs its 90 days in a few seconds. It failed with three early
/// arrivals on seed 1 until a sold-out errand at one's own workplace no longer held a person there for the
/// whole commute cap (F-Nh-5, `commute::holds`).
#[test]
fn with_the_shops_empty_until_one_nobody_arrives_absurdly_early() {
    let late = variants::late_shop();
    for seed in [1, 7, 42] {
        assert_punctual(late.path(), 30, seed);
    }
}

#[test]
#[ignore = "acceptance at the milestone (SPEED FIRST): AC-LE2-4, recorded; a miss is a finding, never a retune"]
fn motivated_seats_are_on_time_at_least_nine_hundred_per_mille() {
    for world in [MARKET, COMMUTE] {
        for seed in [1, 7, 42] {
            let measured = run(world, 30, seed, Some(ALL_MOTIVATED));
            let share = measured.on_time * 1_000 / measured.parts.max(1);
            println!("motivated {world} seed {seed}: {share} ‰ on time; {measured:?}");
            assert!(measured.parts > 0, "{world}: punctual parts measured");
            assert!(share >= 900, "{world} seed {seed}: {share} ‰ < 900 ‰");
        }
    }
}

#[test]
#[ignore = "acceptance at the milestone (SPEED FIRST): the policy is data — at-boundary brings back the lateness"]
fn at_the_boundary_the_same_people_are_late() {
    for world in [MARKET, COMMUTE] {
        let measured = run(world, 7, 1, Some(AT_BOUNDARY));
        println!("at-boundary {world}: {measured:?}");
        assert!(
            measured.on_time < measured.parts,
            "{world}: setting out at the boundary is late at least once"
        );
    }
}

// ── ARC-330 (S35 N-f): a crowded one-door variant, generated at test time ─────────────────────────────

/// Commute Town rewritten to crowd its doorways (`pr-s35-nf-doorways.md` §4): `bodies` installed, every
/// resident living in `home-near`, and `home-near` and the bakery each a 4 × 3 m room with its one
/// doorway 0.4 m inside the south wall. Built in a scratch directory from the checked-in copy; never
/// checked in.
fn crowded_commute_town(into: &std::path::Path) {
    fn copy(from: &std::path::Path, to: &std::path::Path) {
        std::fs::create_dir_all(to).expect("a scratch directory");
        for entry in std::fs::read_dir(from).expect("the world's directory") {
            let entry = entry.expect("an entry");
            let target = to.join(entry.file_name());
            if entry.file_type().expect("a type").is_dir() {
                copy(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), &target).expect("a copy");
            }
        }
    }
    fn rewrite(file: &std::path::Path, edits: &[(&str, &str)]) {
        let mut text = std::fs::read_to_string(file).expect("a world file");
        for (from, to) in edits {
            assert!(
                text.contains(from),
                "{}: '{from}' to rewrite",
                file.display()
            );
            text = text.replace(from, to);
        }
        std::fs::write(file, text).expect("rewritten");
    }
    copy(std::path::Path::new(COMMUTE), into);
    rewrite(
        &into.join("world.yaml"),
        &[
            ("  id: commute-town\n", "  id: crowded-commute-town\n"),
            ("  - presence\n", "  - presence\n  - bodies\n"),
        ],
    );
    let room =
        "\nbody:\n  floor: { min: { x: 0, y: 0 }, max: { x: 4000, y: 3000 } }\n  solids: []\n";
    for place in ["bakery", "home-near"] {
        let file = into.join("places").join(format!("{place}.yaml"));
        rewrite(
            &file,
            &[("here: { x: 1000, y: 0 }", "here: { x: 1000, y: 400 }")],
        );
        let mut text = std::fs::read_to_string(&file).expect("a place file");
        text.push_str(room);
        std::fs::write(&file, text).expect("a room");
    }
    for (person, at) in [
        ("ana", "{ x: 1000, y: 2000 }"),
        ("ben", "{ x: 2000, y: 2000 }"),
        ("cy", "{ x: 3000, y: 2000 }"),
        ("dee", "{ x: 2000, y: 1200 }"),
    ] {
        let file = into.join("people").join(format!("{person}.yaml"));
        let text = std::fs::read_to_string(&file)
            .expect("a person file")
            .replace("home-far", "home-near")
            .replace("home-mid", "home-near")
            .replace("position: { x: 1000, y: 2000 }", &format!("position: {at}"));
        std::fs::write(&file, text).expect("rewritten");
    }
}

/// AC-Nf-4's crowded row: 7 days × seeds 1 and 7 in the crowded variant — every punctual part on time,
/// every shift present, and no walk ends `stalled` or `no-route`.
#[test]
fn a_crowded_one_door_commute_town_keeps_its_doorways_passable() {
    let world = mineworld_test_support::scratch!(empty "crowded-commute-town");
    crowded_commute_town(&world);
    let world = world.to_str().expect("a printable path");
    for seed in [1, 7] {
        let measured = run(world, 7, seed, None);
        println!("crowded seed {seed}: {measured:?}");
        assert_eq!(
            measured.walks_failed,
            Vec::<String>::new(),
            "seed {seed}: walks that ended stalled or no-route"
        );
        assert_eq!(
            (measured.parts, measured.shifts),
            (35, 28),
            "seed {seed}: the expected counts"
        );
        assert_eq!(
            measured.on_time, measured.parts,
            "seed {seed}: {:?}",
            measured.late
        );
        assert_eq!(
            measured.present, measured.shifts,
            "seed {seed}: every shift present"
        );
    }
}

// ── ARC-333 (S35 N-g): walkers do not jam each other ─────────────────────────────────────────────────

/// The crowded Commute Town further rewritten so that every resident's working part begins at 07:30
/// (`pr-s35-ng-walkers.md` §5, AC-Ng-5): the three bakers' and Dee's at the mill, so that all four
/// leave the one-door `home-near` within the same few steps. Generated at test time; never checked in.
fn same_minute_commute_town(into: &std::path::Path) {
    fn rewrite(file: &std::path::Path, edits: &[(&str, &str)]) {
        let mut text = std::fs::read_to_string(file).expect("a world file");
        for (from, to) in edits {
            assert!(
                text.contains(from),
                "{}: '{from}' to rewrite",
                file.display()
            );
            text = text.replace(from, to);
        }
        std::fs::write(file, text).expect("rewritten");
    }
    crowded_commute_town(into);
    rewrite(
        &into.join("world.yaml"),
        &[(
            "  id: crowded-commute-town\n",
            "  id: same-minute-commute-town\n",
        )],
    );
    for (person, part, place) in [
        ("ana", "06:00", "bakery"),
        ("ben", "07:30", "bakery"),
        ("cy", "09:00", "bakery"),
        ("dee", "13:00", "mill"),
    ] {
        if part == "07:30" {
            continue;
        }
        rewrite(
            &into.join("people").join(format!("{person}.yaml")),
            &[
                (
                    &format!("{{ from: \"{part}\", place: {place}"),
                    &format!("{{ from: \"07:30\", place: {place}"),
                ),
                (&format!("  from: \"{part}\"\n"), "  from: \"07:30\"\n"),
            ],
        );
    }
}

/// AC-Ng-5: 7 days × seeds 1 and 7 in the same-minute variant — no walk ends `stalled` or `no-route`,
/// every punctual part on time, every shift present.
#[test]
fn a_same_minute_commute_town_leaves_home_without_jamming() {
    let world = mineworld_test_support::scratch!(empty "same-minute-commute-town");
    same_minute_commute_town(&world);
    let world = world.to_str().expect("a printable path");
    for seed in [1, 7] {
        let measured = run(world, 7, seed, None);
        println!("same-minute seed {seed}: {measured:?}");
        assert_eq!(
            measured.walks_failed,
            Vec::<String>::new(),
            "seed {seed}: walks that ended stalled or no-route"
        );
        assert_eq!(
            (measured.parts, measured.shifts),
            (35, 28),
            "seed {seed}: the expected counts"
        );
        assert_eq!(
            measured.on_time, measured.parts,
            "seed {seed}: {:?}",
            measured.late
        );
        assert_eq!(
            measured.present, measured.shifts,
            "seed {seed}: every shift present"
        );
    }
}

/// AC-Ng-4: Market Town, seeds 1, 7 and 42 × 30 days — at most 8 walks to a place end `stalled` per
/// seed (N-f: 124–162). Milestone run (`--ignored`). Every seed runs, and one line names each that stalls more
/// (`scripts/ci_ignored.py` reads it).
#[test]
#[ignore = "30 days × three seeds: the milestone batch"]
fn market_town_walks_seldom_stall() {
    let mut over = Vec::new();
    for seed in [1, 7, 42] {
        let measured = run_as("-stalls", MARKET, 30, seed, None);
        let stalled: Vec<&String> = measured
            .walks_failed
            .iter()
            .filter(|line| line.ends_with("stalled"))
            .collect();
        println!(
            "market town seed {seed}: {} stalled {stalled:?}; early {} (errands {})",
            stalled.len(),
            measured.too_early,
            measured.errands
        );
        if stalled.len() > 8 {
            over.push(format!("seed {seed}: {}", stalled.len()));
        }
    }
    assert!(
        over.is_empty(),
        "stalled more than 8 times: {}",
        over.join(", ")
    );
}
