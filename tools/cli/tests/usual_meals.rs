//! `mineworld run --usual-meals FILE` through the real binary (`ARC-401` item 8), on a changed copy of the
//! test-only `overcome-town`: `needs` by the kcal with felt swells, 1 800 kcal a day. bob has the one seat.
//!
//! ```text
//! given once     the save's genesis holds what the file says, a fact a person; the file is not needed again
//! goes on        the same command on the same save resumes; another file is refused, not ignored
//!                a replay needs no file; a save begun without times is given none later
//! refused        a seat left out, a key nobody has, no --save
//! ```

mod headless;

use std::path::{Path, PathBuf};

use headless::{Tables, fresh, mineworld, stderr};
use mineworld_contracts::{EntityKey, Event, EventEnvelope};
use mineworld_needs::UsualMealsGiven;
use mineworld_persistence::format;
use mineworld_worldpack::WorldPack;

const WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/overcome-town");

const NEEDS: &str = "parameters:
  - hunger_model: food-energy
    energy_kcal_per_day: 1800
    hunger_feeling: meal-swells
    meal_learning_permille: 200
    restore: { hunger: [], tiredness: [sleeping] }
";

const FILE: &str =
    r#"{ "from": "made up", "people": { "bob": [["09:15", 700], ["20:40:30", 320]], "ann": [] } }"#;

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");
    for entry in std::fs::read_dir(from).expect("a directory") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a type").is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copied");
        }
    }
}

/// The world by the kcal, under `root`.
fn world(root: &Path) -> PathBuf {
    let world = root.join("overcome-town");
    copy(Path::new(WORLD), &world);
    std::fs::write(world.join("configure/needs.yaml"), NEEDS).expect("written");
    for person in ["ann", "bob", "carol"] {
        let path = world.join(format!("people/{person}.yaml"));
        let text = std::fs::read_to_string(&path).expect("read");
        let kcal = "needs: { tiredness: 40, food_energy: { initial_kcal: 1500 } }";
        let changed = text.replace("needs: { tiredness: 40 }", kcal);
        assert_ne!(changed, text, "{person} has the needs this test changes");
        std::fs::write(path, changed).expect("written");
    }
    world
}

/// `run` of `days` in `save`, with `json` as the file if there is one.
fn run(root: &Path, days: &str, save: Option<&str>, json: Option<&str>) -> Result<(), String> {
    let text = |path: PathBuf| path.to_str().expect("a printable path").to_owned();
    let file = root.join("habits.json");
    let mut arguments: Vec<String> = ["run", &text(root.join("overcome-town")), "--headless"]
        .iter()
        .chain(&["--seed", "3", "--days", days])
        .map(|word| (*word).to_owned())
        .collect();
    if let Some(save) = save {
        arguments.extend(["--save".to_owned(), text(root.join(save))]);
    }
    if let Some(json) = json {
        std::fs::write(&file, json).expect("written");
        arguments.extend(["--usual-meals".to_owned(), text(file)]);
    }
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let output = mineworld(&arguments);
    if output.status.success() {
        Ok(())
    } else {
        Err(stderr(&output))
    }
}

#[test]
fn people_begin_with_the_times_of_the_file_and_the_save_keeps_them() {
    let scratch = fresh("usual-meals");
    let world = world(&scratch);
    run(&scratch, "1", Some("save"), Some(FILE)).expect("runs");
    let given = || -> Vec<(EntityKey, Vec<(u32, u16)>)> {
        let loaded = WorldPack::read(&world)
            .expect("reads")
            .assemble()
            .expect("assembles");
        let whose = |id| loaded.ids.iter().find(|(_, found)| **found == id);
        Tables::read(&scratch.join("save"))
            .facts
            .iter()
            .map(|(_, bytes)| format::decode::<EventEnvelope>(bytes, "fact").expect("a fact"))
            .filter(|fact| *fact.event_type() == UsualMealsGiven::EVENT_TYPE)
            .map(|fact| {
                let payload = fact
                    .payload()
                    .payload_for::<UsualMealsGiven>()
                    .expect("its owner's");
                let fact: UsualMealsGiven = serde_json::from_slice(payload).expect("decodes");
                let times = fact
                    .times()
                    .iter()
                    .map(|time| (time.second_of_day(), time.strength()));
                let (key, _) = whose(fact.person().entity_id()).expect("a person of the world");
                (key.clone(), times.collect())
            })
            .collect()
    };
    let key = |name: &str| EntityKey::new(name).expect("a key");
    let stated = vec![
        (key("ann"), vec![]),
        (key("bob"), vec![(33_300, 700), (74_430, 320)]),
    ];
    assert_eq!(given(), stated);

    run(&scratch, "2", Some("save"), Some(FILE)).expect("the same command goes on");
    run(&scratch, "3", Some("save"), None).expect("the save needs no file");
    assert_eq!(given(), stated, "given once");
    let other = FILE.replace("700", "701");
    let refused = run(&scratch, "4", Some("save"), Some(&other)).expect_err("another file");
    assert!(
        refused.contains("begun with other usual meal times"),
        "{refused}"
    );

    std::fs::remove_file(scratch.join("habits.json")).expect("the file is gone");
    let text = |path: &Path| path.to_str().expect("a printable path").to_owned();
    let (world, save) = (text(&world), text(&scratch.join("save")));
    let replayed = mineworld(&["replay", &world, "--save", &save]);
    assert!(replayed.status.success(), "{}", stderr(&replayed));
}

#[test]
fn a_save_begun_without_times_is_given_none_later() {
    let scratch = fresh("usual-meals-too-late");
    let _ = world(&scratch);
    run(&scratch, "1", Some("save"), None).expect("runs");
    let refused = run(&scratch, "2", Some("save"), Some(FILE)).expect_err("too late");
    assert!(
        refused.contains("begun without any usual meal times"),
        "{refused}"
    );
}

#[test]
fn a_file_that_does_not_fit_the_world_is_refused_before_a_save_is_made() {
    let scratch = fresh("usual-meals-refused");
    let _ = world(&scratch);
    for (json, why) in [
        (
            r#"{ "people": { "ann": [] } }"#,
            "bob has a seat and is not in the file",
        ),
        (
            r#"{ "people": { "bob": [], "zoe": [] } }"#,
            "nobody named zoe",
        ),
        (
            r#"{ "people": { "bob": [], "park": [] } }"#,
            "park is not a person",
        ),
        (
            r#"{ "people": { "bob": [["9:15", 700]] } }"#,
            "is not a time of day",
        ),
    ] {
        let refused = run(&scratch, "1", Some("save"), Some(json)).expect_err(why);
        assert!(refused.contains(why), "{why}: {refused}");
        assert!(!scratch.join("save").exists(), "{why}: no save");
    }
    let refused = run(&scratch, "1", None, Some(FILE)).expect_err("nowhere to keep them");
    assert!(refused.contains("--save"), "{refused}");
}
