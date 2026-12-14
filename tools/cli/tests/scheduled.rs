//! Scheduled acts through the real binary (`pr-scheduled-acts.md` §5 "Tests across the stage"; ruling
//! D-SA-1).
//!
//! A scratch copy of `worlds/social-cafe` enables `notices` and declares one topic, `rail`, which hana
//! publishes and bob and carol follow. The world begins at day 0 07:00; hana is seat 7, so her lattice is
//! `25 207 + m·900`.
//!
//! ```text
//! one_post_at_the_first_lattice_consult   test 1   exactly one notice-published, caused by hana's request at
//!                                                  the first lattice consult at or after P; bob and carol
//!                                                  perceive it, dev does not
//! a_resumed_run_posts_once                test 2   a run stopped right after the posting consult and resumed
//!                                                  inside the window: still one post, and the save equals an
//!                                                  uninterrupted run's byte for byte
//! a_refused_act_is_final_across_a_resume  test 4,  an undeclared topic: one journaled unknown-topic, never
//!                                         D-SA-1   retried — in the run, and after a resume inside the window
//! a_pace_longer_than_a_window_is_refused  §4.1     run refuses, by name, a --pace no lattice consult could
//!                                                  fit in the shortest window
//! decisions_prints_each_act_s_instant     §4.1     mineworld decisions prints day D HH:MM and warns of an act
//!                                                  before the world begins
//! the_schedule_report_names_each_outcome  tests    --schedule-report from a real save: fired (with the
//!                                         3, 4     notice-published it caused), refused unknown-topic, not
//!                                                  offered in its window (bob publishes nothing), not yet due
//! ```
//!
//! Test 5 (an empty schedule changes nothing) is the template test, `decision_models.rs`, unchanged.

mod headless;
mod support;

use std::path::{Path, PathBuf};

use headless::{Scratch, Tables, fresh, mineworld, stderr, stdout};

/// The world's one topic: hana publishes `rail`, valid 1 hour to 7 days, at most four a day.
const CONFIGURATION: &str = "\
topics:
  rail:
    body: text
    publishers: [hana]
    valid_for: { min: \"1h\", max: \"7d\" }
    per_day: 4
";

const FOLLOWS: &str = "notices: { subscribe: [rail] }\n";

const TEXT: &str = "The 08:10 to the coast is cancelled.";

/// Hana's lattice: genesis (day 0 07:00) + seat 7 + m·900.
const HANA_FIRST: i64 = 25_207;

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("writable");
    for entry in std::fs::read_dir(from).expect("readable") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a type").is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copied");
        }
    }
}

fn replaced_once(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "exactly one {old:?}");
    text.replacen(old, new, 1)
}

/// The scratch town and its decision list.
struct Town {
    scratch: Scratch,
}

impl Town {
    /// The copy with `notices` enabled, configured, bob and carol following `rail`, and `decisions`.
    fn new(name: &str, decisions: &str) -> Self {
        let scratch = fresh(name);
        let world = scratch.join("social-cafe");
        copy_dir(Path::new(headless::PACK), &world);
        let manifest = world.join("world.yaml");
        let original = std::fs::read_to_string(&manifest).expect("reads");
        let enabled = replaced_once(
            &original,
            "  - appearance\n",
            "  - appearance\n  - notices\n",
        );
        let configured = if enabled.contains("\nconfigure:\n") {
            replaced_once(&enabled, "\nconfigure:\n", "\nconfigure:\n  - notices\n")
        } else {
            format!("{enabled}\nconfigure:\n  - notices\n")
        };
        std::fs::write(&manifest, configured).expect("writes");
        std::fs::create_dir_all(world.join("configure")).expect("writable");
        std::fs::write(world.join("configure/notices.yaml"), CONFIGURATION).expect("writes");
        for person in ["bob", "carol"] {
            let file = world.join(format!("people/{person}.yaml"));
            let original = std::fs::read_to_string(&file).expect("reads");
            std::fs::write(&file, format!("{original}{FOLLOWS}")).expect("writes");
        }
        std::fs::write(scratch.join("decisions.yaml"), decisions).expect("writes");
        Self { scratch }
    }

    fn world(&self) -> String {
        self.path("social-cafe")
    }

    fn decisions(&self) -> String {
        self.path("decisions.yaml")
    }

    fn save(&self, name: &str) -> String {
        self.path(name)
    }

    fn path(&self, name: &str) -> String {
        let path: PathBuf = self.scratch.join(name);
        path.to_str().expect("a UTF-8 path").to_owned()
    }

    /// `run` to `days`, kept in `save`; its stdout.
    fn run(&self, days: u64, save: &str) -> String {
        let days = days.to_string();
        let world = self.world();
        let decisions = self.decisions();
        let output = mineworld(&[
            "run",
            &world,
            "--headless",
            "--seed",
            "7",
            "--days",
            &days,
            "--save",
            save,
            "--decisions",
            &decisions,
        ]);
        assert!(
            output.status.success(),
            "run failed: {}\n{}",
            stderr(&output),
            stdout(&output)
        );
        stdout(&output)
    }

    /// The `notice-published` facts `mineworld perceived` lists for `person`, as their lines.
    fn perceived_notices(&self, save: &str, person: &str) -> Vec<String> {
        let world = self.world();
        let output = mineworld(&["perceived", &world, "--save", save, "--person", person]);
        assert!(
            output.status.success(),
            "perceived {person}: {}",
            stderr(&output)
        );
        stdout(&output)
            .lines()
            .filter(|line| line.split_whitespace().nth(2) == Some("notice-published"))
            .map(str::to_owned)
            .collect()
    }
}

/// hana's one act on `topic` at `day` `at`, with a 60-minute window.
fn hana_posts(topic: &str, day: u32, at: &str) -> String {
    format!(
        "scheduled:\n  - seat: hana\n    acts:\n      - {{ day: {day}, at: \"{at}\", act: publish-notice, \
         topic: {topic}, text: \"{TEXT}\", valid_for_minutes: 240 }}\n"
    )
}

/// The summary's count for `label` (`requests   publish-notice accepted 1`), or 0.
fn summary(printed: &str, label: &str) -> u64 {
    printed
        .lines()
        .find_map(|line| line.strip_prefix(label))
        .map_or(0, |rest| rest.trim().parse().expect("a count"))
}

/// Test 1: P = day 0 09:00 = 32 400; hana's first lattice consult at or after it is 25 207 + 8·900 = 32 407.
#[test]
fn one_post_at_the_first_lattice_consult() {
    let town = Town::new("scheduled-one-post", &hana_posts("rail", 0, "09:00"));
    let save = town.save("save");
    let printed = town.run(1, &save);
    assert_eq!(
        summary(&printed, "requests   publish-notice accepted"),
        1,
        "{printed}"
    );
    assert_eq!(
        summary(&printed, "facts      notice-published"),
        1,
        "{printed}"
    );
    let posted = HANA_FIRST + 8 * 900;
    for person in ["hana", "bob", "carol"] {
        let lines = town.perceived_notices(&save, person);
        assert_eq!(lines.len(), 1, "{person}: {lines:?}");
        // `<fact> <instant> notice-published place=- caused_by=action:<id>`: posted at hana's consult, by a
        // request (the text is the board's, checked by the run's own judgement and the band vectors).
        let fields: Vec<&str> = lines[0].split_whitespace().collect();
        assert_eq!(
            fields.get(1),
            Some(&posted.to_string().as_str()),
            "{person} perceives the notice posted at {posted}: {}",
            lines[0]
        );
        assert!(
            fields
                .iter()
                .any(|field| field.starts_with("caused_by=action:")),
            "{}",
            lines[0]
        );
    }
    assert!(
        town.perceived_notices(&save, "dev").is_empty(),
        "dev follows nothing"
    );
}

/// Test 2: P = day 1 06:45 = 110 700, its window to 114 300. `--days 1` ends at day 1 07:00 (111 600), right
/// after the posting consult at 110 707; the resumed `--days 2` consults hana at 111 607, 112 507 and 113 407
/// inside the window, sees her own notice on her board, and does not post again.
#[test]
fn a_resumed_run_posts_once() {
    let town = Town::new("scheduled-resume", &hana_posts("rail", 1, "06:45"));
    let whole = town.save("whole");
    let split = town.save("split");
    let printed = town.run(2, &whole);
    assert_eq!(
        summary(&printed, "facts      notice-published"),
        1,
        "{printed}"
    );
    let first = town.run(1, &split);
    assert_eq!(summary(&first, "facts      notice-published"), 1, "{first}");
    let resumed = town.run(2, &split);
    assert!(resumed.contains("resumed"), "{resumed}");
    assert_eq!(
        summary(&resumed, "requests   publish-notice accepted"),
        0,
        "the resumed run posts nothing: {resumed}"
    );
    Tables::read(Path::new(&split))
        .assert_same_history(&Tables::read(Path::new(&whole)), "a resumed scheduled run");
}

/// Test 4 and D-SA-1: an undeclared topic is the world's to refuse — one journaled `unknown-topic` — and the
/// refusal is final: never retried inside the window, by the run that made it or by a run resumed inside it.
#[test]
fn a_refused_act_is_final_across_a_resume() {
    let town = Town::new("scheduled-refused", &hana_posts("nowhere", 1, "06:45"));
    let whole = town.save("whole");
    let split = town.save("split");
    let refused =
        "requests   publish-notice rejected System { code: RejectionCode(\"unknown-topic\")";
    let printed = town.run(2, &whole);
    let rejected: Vec<&str> = printed
        .lines()
        .filter(|line| line.starts_with(refused))
        .collect();
    assert_eq!(rejected.len(), 1, "{printed}");
    assert!(rejected[0].ends_with(" 1"), "one refusal: {}", rejected[0]);
    let first = town.run(1, &split);
    assert!(
        first.lines().any(|line| line.starts_with(refused)),
        "{first}"
    );
    let resumed = town.run(2, &split);
    assert!(
        !resumed.contains("publish-notice"),
        "the resumed run never retries the refused act: {resumed}"
    );
    Tables::read(Path::new(&split))
        .assert_same_history(&Tables::read(Path::new(&whole)), "a resumed refused act");
}

#[test]
fn a_pace_longer_than_a_window_is_refused() {
    let decisions = "scheduled:\n  - seat: hana\n    acts:\n      - { day: 0, at: \"09:00\", act: publish-notice, \
                     topic: rail, text: hi, valid_for_minutes: 240, window_minutes: 15 }\n";
    let town = Town::new("scheduled-pace", decisions);
    let world = town.world();
    let file = town.decisions();
    let refused = |pace: &str| {
        mineworld(&[
            "run",
            &world,
            "--headless",
            "--seed",
            "7",
            "--days",
            "1",
            "--pace",
            pace,
            "--decisions",
            &file,
        ])
    };
    // A 15-minute window, so that the pace equal to it is one every seat model allows (rule: at most 1 000 s,
    // ARC-392); the window rule is checked first, so a longer pace is refused for the window.
    let output = refused("1800");
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains(
            "--pace 1800: longer than the 15-minute window of hana's scheduled act at day 0 09:00"
        ),
        "{}",
        stderr(&output)
    );
    let output = refused("900");
    assert!(
        output.status.success(),
        "a pace equal to the window: {}",
        stderr(&output)
    );
}

#[test]
fn decisions_prints_each_act_s_instant() {
    let decisions = "scheduled:\n  - seat: hana\n    acts:\n      - { day: 0, at: \"06:00\", act: publish-notice, \
                     topic: rail, text: early, valid_for_minutes: 240 }\n      - { day: 0, at: \"09:00\", \
                     act: publish-notice, topic: rail, text: on time, valid_for_minutes: 240 }\n";
    let town = Town::new("scheduled-decisions", decisions);
    let output = mineworld(&["decisions", &town.world(), "--decisions", &town.decisions()]);
    assert!(output.status.success(), "{}", stderr(&output));
    let printed = stdout(&output);
    let acts: Vec<&str> = printed
        .lines()
        .filter(|line| line.contains("scheduled day"))
        .collect();
    assert_eq!(acts.len(), 2, "{printed}");
    assert!(
        acts[0].contains("scheduled day 0 06:00 +60 min: publish-notice on rail")
            && acts[0].ends_with("(before the world begins)"),
        "{}",
        acts[0]
    );
    assert!(
        acts[1].contains("scheduled day 0 09:00") && !acts[1].contains("before the world begins"),
        "{}",
        acts[1]
    );
}

/// C3: the report read from a real save names each outcome (§4.2 "The skip is named"; tests 3 and 4). hana posts
/// on `rail` at 09:00 and on the undeclared `nowhere` at 12:00; bob, who publishes nothing and so is never
/// offered `publish-notice`, is scheduled at 09:00; hana's day-3 act is past a one-day run's head.
#[test]
fn the_schedule_report_names_each_outcome() {
    let decisions = format!(
        "scheduled:\n  - seat: hana\n    acts:\n\
         \x20     - {{ day: 0, at: \"09:00\", act: publish-notice, topic: rail, text: \"{TEXT}\", valid_for_minutes: 240 }}\n\
         \x20     - {{ day: 0, at: \"12:00\", act: publish-notice, topic: nowhere, text: \"{TEXT}\", valid_for_minutes: 240 }}\n\
         \x20     - {{ day: 3, at: \"09:00\", act: publish-notice, topic: rail, text: later, valid_for_minutes: 240 }}\n\
         \x20 - seat: bob\n    acts:\n\
         \x20     - {{ day: 0, at: \"09:00\", act: publish-notice, topic: rail, text: \"{TEXT}\", valid_for_minutes: 240 }}\n"
    );
    let town = Town::new("scheduled-report", &decisions);
    let save = town.save("save");
    town.run(1, &save);
    let world = town.world();
    let file = town.decisions();
    let output = mineworld(&[
        "decisions",
        &world,
        "--decisions",
        &file,
        "--schedule-report",
        &save,
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let printed = stdout(&output);
    let line = |fragment: &str| -> String {
        printed
            .lines()
            .find(|line| line.contains(fragment))
            .unwrap_or_else(|| panic!("no line with {fragment:?} in:\n{printed}"))
            .to_owned()
    };
    let fired = line("hana       day 0 09:00 +60 min publish-notice on rail (");
    assert!(
        fired.contains(&format!(
            "fired at {} (notice-published ",
            HANA_FIRST + 8 * 900
        )),
        "{fired}"
    );
    let noon = HANA_FIRST + 20 * 900;
    assert!(
        line("publish-notice on nowhere").ends_with(&format!("refused unknown-topic at {noon}")),
        "{printed}"
    );
    let bob = printed
        .lines()
        .find(|line| line.trim_start().starts_with("bob"))
        .expect("bob's act");
    assert!(bob.ends_with("not offered in its window"), "{bob}");
    assert!(
        line("day 3 09:00").ends_with("not yet due at the save's head"),
        "{printed}"
    );

    let output = mineworld(&[
        "decisions",
        &world,
        "--decisions",
        &file,
        "--schedule-report",
        &save,
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let document: serde_json::Value =
        serde_json::from_str(&stdout(&output)).expect("one JSON document");
    let outcomes: Vec<(&str, &str)> = document["acts"]
        .as_array()
        .expect("acts")
        .iter()
        .map(|act| {
            (
                act["seat"].as_str().expect("a seat"),
                act["outcome"].as_str().expect("an outcome"),
            )
        })
        .collect();
    assert_eq!(
        outcomes,
        [
            ("bob", "not-offered"),
            ("hana", "fired"),
            ("hana", "refused"),
            ("hana", "not-yet-due"),
        ],
        "roster order, then list order"
    );
    assert_eq!(
        document["acts"][2]["attempts"][0]["answer"],
        "unknown-topic"
    );
}

/// Red team 807 N2: the in-server seat's `answered` branch (`server --town`). hana posts on the undeclared
/// `nowhere` at day 0 07:05; at time scale 60 and cadence 1 her lattice consults come once a wall second, so the
/// window holds dozens of them. The world refuses the act (`HostedAnswer::Answered` with a rejection); marking it
/// submitted on that answer is what keeps it from being tried again, so after several more consults the save
/// still holds exactly one attempt.
#[tokio::test]
async fn the_in_server_seat_submits_a_refused_act_once() {
    let decisions = format!(
        "scheduled:\n  - seat: hana\n    acts:\n      - {{ day: 0, at: \"07:05\", act: publish-notice, \
         topic: nowhere, text: \"{TEXT}\", valid_for_minutes: 240 }}\n"
    );
    let town = Town::new("scheduled-hosted", &decisions);
    let (world, file, save) = (town.world(), town.decisions(), town.save("save"));
    let mut server = support::Server::start(&[
        "server",
        &world,
        "--town",
        "--solo",
        "--time-scale",
        "60",
        "--cadence",
        "1",
        "--save",
        &save,
        "--decisions",
        &file,
    ])
    .await;
    let attempts = || -> usize {
        let output = mineworld(&[
            "decisions",
            &world,
            "--decisions",
            &file,
            "--schedule-report",
            &save,
            "--json",
        ]);
        if !output.status.success() {
            return 0;
        }
        let document: serde_json::Value =
            serde_json::from_str(&stdout(&output)).unwrap_or(serde_json::Value::Null);
        document["acts"][0]["attempts"]
            .as_array()
            .map_or(0, Vec::len)
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(90);
    while attempts() == 0 {
        assert!(
            std::time::Instant::now() < deadline,
            "hana never submitted her act"
        );
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }
    // Eight more wall seconds: eight more lattice consults of hana's inside the window.
    tokio::time::sleep(std::time::Duration::from_secs(8)).await;
    let died = server.kill();
    assert!(died.killed(), "{died:?}");
    drop(server);
    let output = mineworld(&[
        "decisions",
        &world,
        "--decisions",
        &file,
        "--schedule-report",
        &save,
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let printed = stdout(&output);
    let line = printed
        .lines()
        .find(|line| line.contains("publish-notice on nowhere"))
        .unwrap_or_else(|| panic!("{printed}"));
    assert_eq!(
        line.matches("refused unknown-topic").count(),
        1,
        "one attempt only: {line}"
    );
}
