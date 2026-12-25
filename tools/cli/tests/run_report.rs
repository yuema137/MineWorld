//! What `mineworld run` reports about where its people come from, and what `attributes check
//! --strict-sources` refuses (`pr-mt2-drive-occasions.md` T-21; red team on #860, N5), through the real binary.
//!
//! `tests/worlds/traits-mbti-only` samples Ivy and Ed from `us-adults-mbti-pooled`, whose one source,
//! `mbti-manual-1998`, is `verify`; a copy with both people's four axes authored samples nobody.

mod headless;

use headless::{fresh, mineworld, stderr, stdout};
use std::path::{Path, PathBuf};
use std::process::Output;

const WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/traits-mbti-only");
const SAMPLED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/attributes-sampled"
);
const ENTITIES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../entities");
const AXES: [&str; 4] = ["ei", "sn", "tf", "jp"];

fn check(world: &str, strict: bool) -> Output {
    let mut arguments = vec!["attributes", "check", world, "--packs", ENTITIES];
    if strict {
        arguments.push("--strict-sources");
    }
    mineworld(&arguments)
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("writable");
    for entry in std::fs::read_dir(from).expect("readable") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copied");
        }
    }
}

/// The same world with both people's axes written in their files.
fn authored(root: &Path) -> PathBuf {
    let world = root.join("traits-mbti-only");
    copy(Path::new(WORLD), &world);
    for (key, name) in [("ivy", "Ivy"), ("ed", "Ed")] {
        let axes: String = AXES
            .iter()
            .map(|axis| format!("  traits-mbti.{axis}: 0.1\n"))
            .collect();
        std::fs::write(
            world.join(format!("people/{key}.yaml")),
            format!("name: {name}\nlocation: {{ place: cafe }}\nattributes:\n{axes}"),
        )
        .expect("written");
    }
    world
}

/// The run report's `sources` lines after a one-day run.
fn reported(world: &str) -> Vec<String> {
    let ran = mineworld(&[
        "run",
        world,
        "--headless",
        "--seed",
        "7",
        "--days",
        "1",
        "--packs",
        ENTITIES,
    ]);
    assert!(ran.status.success(), "{}", stderr(&ran));
    stdout(&ran)
        .lines()
        .filter(|line| line.starts_with("sources "))
        .map(str::to_owned)
        .collect()
}

#[test]
fn strict_sources_refuses_a_world_that_samples_an_unverified_source() {
    let lenient = check(WORLD, false);
    assert!(
        lenient.status.success(),
        "without the flag it is only reported: {}",
        stderr(&lenient)
    );
    let strict = check(WORLD, true);
    assert_eq!(strict.status.code(), Some(1), "{}", stdout(&strict));
    for axis in AXES {
        let named = format!("unverified traits-mbti.{axis}: mbti-manual-1998 (2 people)");
        assert!(stderr(&strict).contains(&named), "{}", stderr(&strict));
    }
}

#[test]
fn strict_sources_accepts_authored_values_and_authored_conventions() {
    let scratch = fresh("strict-sources-authored");
    let world = authored(&scratch);
    for world in [world.to_str().expect("a printable path"), SAMPLED] {
        let strict = check(world, true);
        assert!(strict.status.success(), "{world}: {}", stderr(&strict));
    }
}

/// The same world with a lock, and every axis of both people pinned by `attributes lock` without a value: each
/// pin is the value `resolve` drew.
fn pinned(root: &Path, origin: &str) -> PathBuf {
    let world = root.join("traits-mbti-only");
    copy(Path::new(WORLD), &world);
    let section = world.join("configure/attributes.yaml");
    let text = std::fs::read_to_string(&section).expect("readable");
    std::fs::write(&section, format!("{text}lock: cast\n")).expect("written");
    let path = world.to_str().expect("a printable path");
    for person in ["ivy", "ed"] {
        for axis in AXES {
            let attribute = format!("traits-mbti.{axis}");
            let lock = mineworld(&[
                "attributes",
                "lock",
                path,
                "--person",
                person,
                "--attribute",
                &attribute,
                "--origin",
                origin,
                "--at",
                "2026-12-22",
                "--packs",
                ENTITIES,
            ]);
            assert!(lock.status.success(), "{}", stderr(&lock));
        }
    }
    world
}

/// Red team on #871, B2: pinning a drawn value does not verify the source it was drawn from.
#[test]
fn strict_sources_refuses_a_cast_pinned_from_an_unverified_source() {
    let scratch = fresh("strict-sources-pinned");
    let world = pinned(&scratch, "locked");
    let strict = check(world.to_str().expect("a printable path"), true);
    assert_eq!(strict.status.code(), Some(1), "{}", stdout(&strict));
    for axis in AXES {
        let named = format!("unverified traits-mbti.{axis}: mbti-manual-1998 (0 people, 2 pinned");
        assert!(stderr(&strict).contains(&named), "{}", stderr(&strict));
    }
}

#[test]
fn the_run_report_names_each_unverified_source_and_nothing_when_nobody_is_sampled() {
    let lines = reported(WORLD);
    assert_eq!(
        lines[0],
        "sources    sampled 4 attribute(s): 0 read, 0 authored, 4 unverified"
    );
    assert_eq!(lines.len(), 5, "{lines:?}");
    for axis in AXES {
        let named =
            format!("sources    unverified traits-mbti.{axis}: mbti-manual-1998 (2 people)");
        assert!(
            lines.iter().any(|line| line.starts_with(&named)),
            "{lines:?}"
        );
    }
    let scratch = fresh("run-report-authored");
    let world = authored(&scratch);
    assert_eq!(
        reported(world.to_str().expect("a printable path")),
        Vec::<String>::new()
    );
}
