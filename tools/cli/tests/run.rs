//! `AC-11` and `AC-12` through the command a person types (step-08 C4, `ARC-27`).
//!
//! ```text
//! mineworld run worlds/social-cafe --headless --seed 7 --days 300 --save A     ┐ in parallel
//! mineworld run worlds/social-cafe --headless --seed 7 --days 300 --save B     │
//! mineworld run worlds/social-cafe --headless --seed 7 --days 300              ┘ in memory
//! ```
//!
//! What would make this pass without proving anything, and how each is excluded (`ARC-23`):
//!
//! ```text
//! two idle histories agreeing      before anything is compared, every seat the pack offers must have
//!                                  an accepted move AND talk in every one of the ten 30-day buckets
//!                                  (step-08 I-9), every one of the town's places must have been
//!                                  entered (step-09 C3), and the fact count is located
//! two worlds with no social life   group activities start, end, are accepted and joined in every
//!   agreeing                       bucket, relationships move both ways, and every relationship fact
//!                                  has a subscribed cause (step-09 C7, I-4 amended by QB-2)
//! a seed that is never read        seed 8 makes a different fact log
//! a fingerprint standing in for    equality is the bytes of facts, journal and snapshots, row by
//!   equality                       row; the printed fingerprint is never compared (§10.1 Q9)
//! the save diverging from memory   the in-memory run prints the same requests, facts, activity and
//!                                  history lines as the saved one
//! ```

mod headless;
mod social;

use headless::{
    PACK, Tables, count_after, deterministic, entries_per_place, every_seat_active_in_every_bucket,
    fresh, lines, mineworld, run, seats, stderr,
};

#[test]
fn three_hundred_days_with_the_real_systems_and_the_same_seed_is_the_same_world() {
    let (first, second) = (fresh("run-300-a"), fresh("run-300-b"));
    let started = std::time::Instant::now();
    let (a, b, memory) = std::thread::scope(|scope| {
        let a = scope.spawn(|| run(7, 300, Some(&first)));
        let b = scope.spawn(|| run(7, 300, Some(&second)));
        let memory = scope.spawn(|| run(7, 300, None));
        (
            a.join().expect("run a"),
            b.join().expect("run b"),
            memory.join().expect("run in memory"),
        )
    });
    eprintln!(
        "three 300-day runs in parallel: {:.1} s wall",
        started.elapsed().as_secs_f64()
    );

    // ── AC-11, located before anything is compared (I-9). ──────────────────────────────────────
    let seats = seats();
    let seats: Vec<&str> = seats.iter().map(String::as_str).collect();
    assert_eq!(
        every_seat_active_in_every_bucket(&a, &seats),
        10,
        "ten 30-day buckets were read"
    );
    assert_eq!(lines(&a, "day ").len(), 300, "a line per simulated day");
    assert_eq!(lines(&a, "faults     0").len(), 1, "no system fault: {a}");
    let entered = lines(&a, "facts      person-entered-place ");
    assert!(
        entered.len() == 1 && count_after(entered[0], "person-entered-place ") > 0,
        "doors are used, so S6's PersonEnteredPlace occurs in a real run: {a}"
    );
    let history = lines(&a, "history ");
    let facts = count_after(history[0], "history ");
    assert!(
        facts > 100_000,
        "a busy world, not five genesis facts: {facts}"
    );

    // ── AC-12: the same seed is the same world, byte for byte. ────────────────────────────────
    let (first_tables, second_tables) = (Tables::read(&first), Tables::read(&second));

    // Social life, located before anything is compared (I-4 as amended by QB-2, step-09 C7): people
    // invite, accept, join and end activities in every one of the ten buckets; they become acquainted
    // and closer in the first; somewhere a relationship goes down; every relationship fact was caused
    // by a fact relationships subscribes to.
    assert_eq!(
        social::precondition(&social::facts_of(&first_tables), 300, true),
        10
    );

    // The town is walked, not only the café (step-09 C3): every place is entered, located per place
    // from presence's facts. Before S8's door choice, everybody on the street went into the
    // lowest-numbered place and never came back.
    let per_place = entries_per_place(&first_tables);
    eprintln!("person-entered-place by place: {per_place:?}");
    // Every place the pack declares is counted (the helper lists them all, entered or not), and every
    // place a routine sends somebody to is entered: those are where a living town is seen walking. A
    // place no routine names — a station's inner room, behind a second doorway — may stay unentered.
    let routine = headless::routine_places(&first_tables);
    assert!(!routine.is_empty(), "routines name places");
    for place in &routine {
        assert!(
            per_place.contains_key(place),
            "{place} is one of the pack's places"
        );
    }
    for (place, count) in per_place
        .iter()
        .filter(|(place, _)| routine.contains(*place))
    {
        assert!(*count > 0, "nobody ever entered {place}: {per_place:?}");
    }
    assert_eq!(
        u64::try_from(first_tables.facts.len()).expect("fits"),
        facts,
        "the save holds every fact the run counted"
    );
    first_tables.assert_same_history(&second_tables, "two runs of seed 7");
    assert_ne!(
        first_tables.manifest.instance, second_tables.manifest.instance,
        "two runs are two worlds: the instance is the one thing excluded from AC-12 (ARC-27)"
    );
    assert_eq!(deterministic(&a), deterministic(&b), "and print the same");

    // Persistence does not change history: memory prints what the saved run printed, revisions apart.
    for prefix in [
        "requests ",
        "facts ",
        "activity ",
        "history ",
        "consults ",
        "faults ",
    ] {
        assert_eq!(lines(&a, prefix), lines(&memory, prefix), "{prefix}lines");
    }

    // And the save is a real one: replay re-executes it from genesis.
    let replayed = mineworld(&["replay", PACK, "--save", first.to_str().expect("path")]);
    assert!(replayed.status.success(), "{}", stderr(&replayed));
}

#[test]
fn a_different_seed_makes_a_different_world() {
    let (seven, eight) = (fresh("run-seed-7"), fresh("run-seed-8"));
    let printed_seven = run(7, 30, Some(&seven));
    let printed_eight = run(8, 30, Some(&eight));
    let seats = seats();
    let seats: Vec<&str> = seats.iter().map(String::as_str).collect();
    every_seat_active_in_every_bucket(&printed_seven, &seats);
    every_seat_active_in_every_bucket(&printed_eight, &seats);

    let (seven, eight) = (Tables::read(&seven), Tables::read(&eight));
    social::precondition(&social::facts_of(&seven), 30, true);
    social::precondition(&social::facts_of(&eight), 30, true);
    // Genesis is the pack's and is the same; what the controllers did is not.
    assert_eq!(seven.facts.first(), eight.facts.first());
    assert_ne!(
        seven.facts, eight.facts,
        "seed 8's history differs from seed 7's"
    );
}

#[test]
fn run_refuses_what_it_cannot_run_by_name_and_never_panics() {
    for (arguments, names) in [
        (
            vec!["run", PACK, "--seed", "1", "--days", "1"],
            "--headless",
        ),
        (vec!["run", PACK, "--headless", "--days", "1"], "--seed"),
        (vec!["run", PACK, "--headless", "--seed", "1"], "--days"),
        (
            vec!["run", PACK, "--headless", "--seed", "1", "--days", "0"],
            "--days",
        ),
        (
            vec!["run", PACK, "--headless", "--seed", "one", "--days", "1"],
            "--seed",
        ),
        (
            vec![
                "run",
                PACK,
                "--headless",
                "--seed",
                "1",
                "--days",
                "1",
                "--fast",
            ],
            "--fast",
        ),
        (
            vec![
                "run",
                "worlds/no-such-world",
                "--headless",
                "--seed",
                "1",
                "--days",
                "1",
            ],
            "worlds/no-such-world",
        ),
    ] {
        let output = mineworld(&arguments);
        let complaint = stderr(&output);
        assert!(!output.status.success(), "{arguments:?} must fail");
        assert!(complaint.contains(names), "{arguments:?}: {complaint}");
        assert!(
            !complaint.contains("panicked"),
            "{arguments:?}: {complaint}"
        );
    }
}

/// NW-10 at `ARC-391`'s caps (`ARC-341` note of 2026-12-13): an in-process seat is consulted on its lattice
/// only, `genesis + k + m·pace`, so a run takes `pace − 1` seats. At `--pace 30` (with `--step 30`) a pack with 30
/// seats is refused naming the pace, and 29 run; at the default pace of 900 the 30 seats run — the old
/// stride cap of 29 is gone. `--stride` no longer exists. The pack is `mineworld create`'s, with its
/// population and seats widened.
#[test]
fn a_pack_with_pace_seats_is_refused_naming_the_pace_and_one_fewer_run() {
    for (count, pace, refused) in [
        (30, Some("30"), true),
        (29, Some("30"), false),
        (30, None, false),
    ] {
        let root = fresh(&format!("run-crowd-{count}-{}", pace.unwrap_or("default")));
        std::fs::create_dir_all(&*root).expect("the scratch directory");
        let pack = root.join("crowd");
        let pack_text = pack.to_str().expect("a printable path").to_owned();
        let created = mineworld(&["create", &pack_text]);
        assert!(created.status.success(), "create: {}", stderr(&created));
        let people: Vec<String> = (0..count).map(|n| format!("p{n:02}")).collect();
        for (n, person) in people.iter().enumerate() {
            let x = 1_000 + 600 * i32::try_from(n).expect("small");
            std::fs::write(
                pack.join("people").join(format!("{person}.yaml")),
                format!("location:\n  place: home\n  position:\n    x: {x}\n    y: 1000\n"),
            )
            .expect("a person file");
        }
        let listed: String = people
            .iter()
            .map(|person| format!("  - {person}\n"))
            .collect();
        std::fs::write(
            pack.join("world.yaml"),
            format!(
                "world:\n  id: crowd\n  name: crowd\n  version: 0.1.0\n  license: MIT\n\
                 mineworld: \"^0.1\"\nsystems:\n  - presence\n  - movement\nplaces:\n  - home\n\
                 population:\n{listed}seats:\n{listed}"
            ),
        )
        .expect("the world file");
        for old in ["first", "second"] {
            std::fs::remove_file(pack.join("people").join(format!("{old}.yaml")))
                .expect("create's people removed");
        }
        let mut arguments = vec![
            "run",
            &pack_text,
            "--headless",
            "--seed",
            "1",
            "--days",
            "1",
        ];
        if let Some(pace) = pace {
            arguments.extend(["--pace", pace, "--step", pace]);
        }
        let output = mineworld(&arguments);
        let complaint = stderr(&output);
        if refused {
            assert!(!output.status.success(), "30 seats must be refused");
            assert!(
                complaint.contains("offers 30 seats") && complaint.contains("--pace"),
                "the refusal names the count and the flag: {complaint}"
            );
        } else {
            assert!(
                output.status.success(),
                "{count} seats run (pace {pace:?}): {complaint}"
            );
        }
    }
    // The flag that set the walking cadence is gone (`ARC-391`): clap refuses it by name.
    let gone = mineworld(&["run", PACK, "--headless", "--stride", "30"]);
    assert!(!gone.status.success(), "--stride is refused");
    let complaint = stderr(&gone);
    assert!(
        complaint.contains("--stride") && complaint.contains("unexpected argument"),
        "clap names the unknown flag: {complaint}"
    );
}
