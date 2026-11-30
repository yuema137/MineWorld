//! The sit-point generator (S34-c3 SD-c3-3, SD-c3-4; AC-c3-5, AC-c3-7): a place's benches give one sit point per
//! 600 mm of front, 260 mm out from it, facing as the bench faces, numbered from the seated person's left; a seat
//! off the floor, in a solid, on a doorway or too close to another is dropped and named, never moved.
//!
//! Every place is written here and read through the real loader with bodies installed, so the generator sees
//! exactly the shape and doorways a world holds. Expected positions are this file's own arithmetic on its own
//! layout literals, never posture's code (`ARC-23`). No kind or key below is special: the catalogue is data.

mod support;

use mineworld_contracts::PlaceId;
use mineworld_posture::generate::{DropReason, Generated, Seating, SeatingRow, generate_in};
use support::{Layout, Town};

const MARGIN: i32 = 260;

/// A solid's corners: `(min, max)`.
type Rect = ((i32, i32), (i32, i32));

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

fn bench_row(kind: &str) -> SeatingRow {
    serde_saphyr::from_str(&format!("{{ kind: {kind}, form: bench }}")).expect("a row")
}

fn seating(kinds: &[&str]) -> Seating {
    Seating::new(kinds.iter().map(|kind| bench_row(kind)).collect()).expect("a catalogue")
}

/// One bench: its key, kind, facing and its solid's corners.
#[derive(Clone)]
struct Bench {
    key: String,
    kind: String,
    facing: i32,
    min: (i32, i32),
    max: (i32, i32),
}

impl Bench {
    fn new(key: &str, kind: &str, facing: i32, min: (i32, i32), max: (i32, i32)) -> Self {
        Self {
            key: key.to_owned(),
            kind: kind.to_owned(),
            facing,
            min,
            max,
        }
    }
}

/// A place file: a floor, the benches with their solids, extra solids, and doorways (`passages` into `yard`).
fn place(floor: (i32, i32), benches: &[Bench], extra: &[Rect], doors: &[(i32, i32)]) -> String {
    let mut text = String::from("tags: [hall]\n");
    if !doors.is_empty() {
        text.push_str("passages:\n");
        for (x, y) in doors {
            text.push_str(&format!(
                "  - to: yard\n    here: {{ x: {x}, y: {y} }}\n    there: {{ x: 500, y: 500 }}\n"
            ));
        }
    }
    text.push_str(&format!(
        "body:\n  floor: {{ min: {{ x: 0, y: 0 }}, max: {{ x: {}, y: {} }} }}\n",
        floor.0, floor.1
    ));
    if !benches.is_empty() {
        text.push_str("  furnishings:\n");
        for bench in benches {
            let (cx, cy) = (
                (bench.min.0 + bench.max.0) / 2,
                (bench.min.1 + bench.max.1) / 2,
            );
            text.push_str(&format!(
                "    - {{ key: {}, kind: {}, at: {{ x: {cx}, y: {cy} }}, facing: {} }}\n",
                bench.key, bench.kind, bench.facing
            ));
        }
    }
    text.push_str("  solids:\n");
    for bench in benches {
        text.push_str(&format!(
            "    - {{ min: {{ x: {}, y: {} }}, max: {{ x: {}, y: {} }}, height: 450, furnishing: {} }}\n",
            bench.min.0, bench.min.1, bench.max.0, bench.max.1, bench.key
        ));
    }
    for ((x0, y0), (x1, y1)) in extra {
        text.push_str(&format!(
            "    - {{ min: {{ x: {x0}, y: {y0} }}, max: {{ x: {x1}, y: {y1} }}, height: 1000 }}\n"
        ));
    }
    if benches.is_empty() && extra.is_empty() {
        text.truncate(text.len() - "  solids:\n".len());
    }
    text
}

const YARD: &str =
    "tags: [yard]\nbody:\n  floor: { min: { x: 0, y: 0 }, max: { x: 3000, y: 3000 } }\n";

fn town(text: String, name: &str) -> Town {
    town_beside(text, YARD, name)
}

/// The hall, and a yard whose file is `yard` (which may hold a passage into the hall).
fn town_beside(text: String, yard: &'static str, name: &str) -> Town {
    let layout = Layout {
        systems: vec!["presence", "movement", "bodies", "posture"],
        places: vec![("hall", leak(text)), ("yard", yard)],
        people: &[("watcher", "yard", 1_500, 1_500)],
        posture: None,
    };
    Town::begin(&layout, name)
}

fn generated(town: &Town, seating: &Seating) -> Generated {
    let hall: PlaceId = town.place("hall");
    generate_in(&town.world.read(), hall, seating)
        .expect("the hall has a shape")
        .expect("the points build")
}

fn points(generated: &Generated) -> Vec<(String, i32, i32, i32)> {
    generated
        .points
        .iter()
        .map(|point| {
            (
                point.key().as_str().to_owned(),
                point.at().x().value(),
                point.at().y().value(),
                point.facing().value(),
            )
        })
        .collect()
}

#[test]
fn a_bench_gives_one_seat_per_600_mm_out_from_its_front_left_to_right_for_every_facing() {
    // Four 1 900 mm benches, one facing each way: three seats each (floor(1900 / 600)), 600 mm apart, centred,
    // 260 mm out from the front, numbered from the seated person's left.
    let benches = [
        Bench::new("n", "seat-kind", 0, (2_000, 2_000), (3_900, 2_450)),
        Bench::new("e", "seat-kind", 90_000, (8_000, 2_000), (8_450, 3_900)),
        Bench::new("s", "seat-kind", 180_000, (2_000, 8_000), (3_900, 8_450)),
        Bench::new("w", "seat-kind", 270_000, (8_000, 8_000), (8_450, 9_900)),
    ];
    let town = town(
        place((12_000, 12_000), &benches, &[], &[]),
        "generate-facings",
    );
    let found = points(&generated(&town, &seating(&["seat-kind"])));
    let expected = vec![
        ("e.1".to_owned(), 8_450 + MARGIN, 2_950 + 600, 90_000),
        ("e.2".to_owned(), 8_450 + MARGIN, 2_950, 90_000),
        ("e.3".to_owned(), 8_450 + MARGIN, 2_950 - 600, 90_000),
        ("n.1".to_owned(), 2_950 - 600, 2_450 + MARGIN, 0),
        ("n.2".to_owned(), 2_950, 2_450 + MARGIN, 0),
        ("n.3".to_owned(), 2_950 + 600, 2_450 + MARGIN, 0),
        ("s.1".to_owned(), 2_950 + 600, 8_000 - MARGIN, 180_000),
        ("s.2".to_owned(), 2_950, 8_000 - MARGIN, 180_000),
        ("s.3".to_owned(), 2_950 - 600, 8_000 - MARGIN, 180_000),
        ("w.1".to_owned(), 8_000 - MARGIN, 8_950 - 600, 270_000),
        ("w.2".to_owned(), 8_000 - MARGIN, 8_950, 270_000),
        ("w.3".to_owned(), 8_000 - MARGIN, 8_950 + 600, 270_000),
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_station_bench_of_six_metres_gives_ten_seats_300_mm_in_from_each_end() {
    // The hall's bench shape (S34-c3 §5.6): 6 000 × 600 mm facing north gives 10 seats, x 1 500 … 6 900.
    let benches = [Bench::new(
        "row",
        "seat-kind",
        0,
        (1_200, 6_000),
        (7_200, 6_600),
    )];
    let town = town(
        place((16_800, 12_000), &benches, &[], &[]),
        "generate-hall-bench",
    );
    let found = points(&generated(&town, &seating(&["seat-kind"])));
    // In key order `row.10` follows `row.1`, so the positions are compared as a set along the bench.
    let mut xs: Vec<i32> = found.iter().map(|(_, x, ..)| *x).collect();
    xs.sort_unstable();
    assert_eq!(xs, (0..10).map(|i| 1_500 + 600 * i).collect::<Vec<_>>());
    assert!(
        found
            .iter()
            .all(|(_, _, y, facing)| *y == 6_860 && *facing == 0)
    );
}

#[test]
fn a_seat_that_cannot_stand_is_dropped_and_named_never_moved() {
    let benches = [
        // in front of seat 1: a pillar; in front of seat 3: a doorway
        Bench::new("blocked", "seat-kind", 0, (2_000, 2_000), (3_900, 2_450)),
        // its front is against the floor's north edge: every seat is off the floor
        Bench::new("edge", "seat-kind", 0, (6_000, 11_200), (7_900, 11_650)),
        // not a multiple of 90 000
        Bench::new(
            "turned",
            "seat-kind",
            45_000,
            (6_000, 2_000),
            (7_900, 2_450),
        ),
        // a kind the catalogue does not name
        Bench::new("table", "table-kind", 0, (2_000, 6_000), (3_900, 6_450)),
    ];
    let pillar = ((2_300, 2_700), (2_400, 2_800));
    let door = (3_550, 2_710);
    let town = town(
        place((12_000, 12_000), &benches, &[pillar], &[door]),
        "generate-drops",
    );
    let found = generated(&town, &seating(&["seat-kind"]));
    assert_eq!(
        points(&found)
            .iter()
            .map(|(key, ..)| key.clone())
            .collect::<Vec<_>>(),
        vec!["blocked.2".to_owned()]
    );
    let dropped: Vec<(String, usize, String)> = found
        .dropped
        .iter()
        .map(|d| {
            (
                d.furnishing.as_str().to_owned(),
                d.seat,
                d.reason.to_string(),
            )
        })
        .collect();
    let has = |furnishing: &str, seat: usize, reason: &dyn Fn(&str) -> bool| {
        dropped
            .iter()
            .any(|(f, s, r)| f == furnishing && *s == seat && reason(r))
    };
    assert!(
        has("blocked", 1, &|r| r.starts_with("in-solid")),
        "{dropped:?}"
    );
    assert!(
        has("blocked", 3, &|r| r == "on-doorway to yard"),
        "{dropped:?}"
    );
    assert!(
        (1..=3).all(|seat| has("edge", seat, &|r| r == "off-floor")),
        "{dropped:?}"
    );
    assert!(
        has("turned", 0, &|r| r == "not axis-aligned"),
        "{dropped:?}"
    );
    assert_eq!(
        found
            .not_seats
            .iter()
            .map(|kind| kind.as_str())
            .collect::<Vec<_>>(),
        vec!["table-kind"]
    );
    assert!(matches!(found.dropped[0].reason, DropReason::InSolid(_)));
}

#[test]
fn a_doorway_written_only_in_the_neighbours_file_still_drops_the_seat_on_it() {
    // Review #603 item 4: the hall's file names no passage; the yard's passage into the hall puts its far end
    // (`there`) in front of seat 3. Movement opens the passage on both sides, so the hall's doorway is known.
    let benches = [Bench::new(
        "row",
        "seat-kind",
        0,
        (2_000, 2_000),
        (3_900, 2_450),
    )];
    let yard = leak(format!(
        "{YARD}passages:\n  - to: hall\n    here: {{ x: 500, y: 500 }}\n    there: {{ x: 3550, y: 2710 }}\n"
    ));
    let town = town_beside(
        place((12_000, 12_000), &benches, &[], &[]),
        yard,
        "generate-inbound-door",
    );
    let found = generated(&town, &seating(&["seat-kind"]));
    let kept: Vec<String> = points(&found).into_iter().map(|(key, ..)| key).collect();
    assert_eq!(kept, vec!["row.1".to_owned(), "row.2".to_owned()]);
    let dropped: Vec<(String, usize, String)> = found
        .dropped
        .iter()
        .map(|d| {
            (
                d.furnishing.as_str().to_owned(),
                d.seat,
                d.reason.to_string(),
            )
        })
        .collect();
    assert_eq!(
        dropped,
        vec![("row".to_owned(), 3, "on-doorway to yard".to_owned())]
    );
}

/// A deterministic generator of bench lengths and facings, for the seeded property below.
fn lcg(seed: u64) -> impl Iterator<Item = u64> {
    std::iter::successors(
        Some(seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1)),
        |s| {
            Some(
                s.wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407),
            )
        },
    )
    .map(|s| s >> 33)
}

#[test]
fn seeded_benches_keep_floor_of_length_over_pitch_seats_in_the_band_and_load() {
    // AC-c3-5 (its clear-front half): benches of random length 600 … 8 000 mm and random facing, each alone in a
    // 10 m cell, keep floor(L / 600) seats; each lies inside the floor by 260 mm and 260 mm from every solid; the
    // section the generator writes loads; the same seed gives the same points.
    for seed in 0..200 {
        let mut draws = lcg(seed);
        let mut benches = Vec::new();
        for cell in 0..4 {
            let length = 600 + i32::try_from(draws.next().unwrap() % 7_401).unwrap();
            let facing = 90_000 * i32::try_from(draws.next().unwrap() % 4).unwrap();
            let (ox, oy) = (1_000 + (cell % 2) * 10_000, 1_000 + (cell / 2) * 10_000);
            let (cx, cy) = (ox + 4_500, oy + 4_500);
            let (half_long, half_short) = (length / 2, 225);
            let (min, max) = if facing % 180_000 == 0 {
                (
                    (cx - half_long, cy - half_short),
                    (cx - half_long + length, cy + half_short),
                )
            } else {
                (
                    (cx - half_short, cy - half_long),
                    (cx + half_short, cy - half_long + length),
                )
            };
            benches.push((
                Bench::new(&format!("b{cell}"), "seat-kind", facing, min, max),
                length,
            ));
        }
        let only: Vec<Bench> = benches.iter().map(|(bench, _)| bench.clone()).collect();
        let text = place((21_000, 21_000), &only, &[], &[]);
        let first = town(text.clone(), &format!("generate-seed-{seed}"));
        let catalogue = seating(&["seat-kind"]);
        let found = generated(&first, &catalogue);
        assert!(found.dropped.is_empty(), "seed {seed}: {:?}", found.dropped);
        for (bench, length) in &benches {
            let count = points(&found)
                .iter()
                .filter(|(key, ..)| key.starts_with(&format!("{}.", bench.key)))
                .count();
            assert_eq!(
                count,
                usize::try_from(length / 600).unwrap(),
                "seed {seed} bench {}",
                bench.key
            );
        }
        for (key, x, y, _) in points(&found) {
            assert!(
                (MARGIN..=21_000 - MARGIN).contains(&x) && (MARGIN..=21_000 - MARGIN).contains(&y),
                "{key}"
            );
            for (bench, _) in &benches {
                let dx = i64::from((bench.min.0 - x).max(0).max(x - bench.max.0));
                let dy = i64::from((bench.min.1 - y).max(0).max(y - bench.max.1));
                assert!(
                    dx * dx + dy * dy >= i64::from(MARGIN) * i64::from(MARGIN),
                    "seed {seed} {key}"
                );
            }
        }
        // The written section loads (S34-b's fixed-point check and posture's own), and a second run is equal.
        let mut with_points = text;
        with_points.push_str("sit-points:\n");
        for (key, x, y, facing) in points(&found) {
            with_points.push_str(&format!(
                "  - {{ key: {key}, at: {{ x: {x}, y: {y} }}, facing: {facing} }}\n"
            ));
        }
        let loaded = town(with_points, &format!("generate-seed-{seed}-loaded"));
        assert_eq!(points(&generated(&loaded, &catalogue)), points(&found));
    }
}

#[test]
fn renaming_keys_and_kinds_changes_only_keys_and_groups() {
    // AC-c3-7: the generator reads kinds from the catalogue, never from code.
    let made = |key: &str, kind: &str, name: &str| {
        let benches = [Bench::new(key, kind, 0, (1_200, 6_000), (7_200, 6_600))];
        let town = town(place((16_800, 12_000), &benches, &[], &[]), name);
        points(&generated(&town, &seating(&[kind])))
    };
    let one = made("row-a", "oak-bench", "generate-rename-a");
    let two = made("zz.other", "plank.seat", "generate-rename-b");
    let strip = |found: &[(String, i32, i32, i32)]| {
        found
            .iter()
            .map(|(_, x, y, f)| (*x, *y, *f))
            .collect::<Vec<_>>()
    };
    assert_eq!(strip(&one), strip(&two));
    assert_ne!(one[0].0, two[0].0);
}
