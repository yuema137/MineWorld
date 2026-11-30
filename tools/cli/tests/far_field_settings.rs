//! The reviewed settings (`docs/decisions/ARC-375.md`, `MODULE_SPEC.md` §6.1.1 "Settings") stay their
//! sources: each setting's far field may differ from the reviewed world far field it was derived from only
//! in its placeholder scope, a `; setting <name>` note on every citation, and slots turned `unplaced`
//! (ON-c1 AC-OC1-4). Any other difference fails, naming the field, so a correction to the source (RL-e's
//! 3DEP values) must reach the setting in the same reviewed change. Each setting, given a world, is a valid
//! far field in its dimension, and its 2D water lies where its 3D water lies.

use std::path::{Path, PathBuf};

use mineworld_packages::far_field;
use mineworld_packages::{Dimension, PackageError};
use mineworld_test_support::Scratch;
use serde_json::Value;

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Each setting and the world whose reviewed far fields it is derived from (its `SETTING.md` says so).
const SETTINGS: [(&str, &str); 2] = [("coast", "social-cafe"), ("lake-hills", "lakeside")];

/// The keys whose strings are citations.
const CITATIONS: [&str; 3] = ["source", "datum_source", "visibility_source"];

fn repository(relative: &str) -> PathBuf {
    Path::new(REPOSITORY).join(relative)
}

fn json(path: &Path) -> Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{} parses: {error}", path.display()))
}

/// The pair of files for one dimension: the setting's and its source world's.
fn pair(setting: &str, world: &str, dimension: &str) -> (Value, Value) {
    let setting = json(&repository(&format!(
        "presentation/settings/{setting}/{}.yaml",
        dimension.to_lowercase()
    )));
    let source = json(&repository(&format!(
        "presentation/mineworld-default/{dimension}/far_field/{world}.yaml"
    )));
    (setting, source)
}

/// The first difference between a setting and its source that the three allowed ones do not explain, as
/// the field's path and what differs; `None` when the setting is its source.
fn drift(setting: &Value, source: &Value, name: &str) -> Option<String> {
    let note = format!("; setting {name}");
    walk(setting, source, "", &note)
}

fn walk(setting: &Value, source: &Value, path: &str, note: &str) -> Option<String> {
    // the placeholder scope
    if path == "/scope" {
        return (setting != &serde_json::json!({"world": "{world}"})).then(|| {
            format!("{path}: {setting} is not the placeholder scope {{\"world\": \"{{world}}\"}}")
        });
    }
    // every slot unplaced, whatever the source's
    if let Some(slot) = path.strip_prefix("/skyline/slots/")
        && !slot.contains('/')
    {
        return (setting != &serde_json::json!({"state": "unplaced"}))
            .then(|| format!("{path}: {setting} is not unplaced"));
    }
    match (setting, source) {
        (Value::Object(ours), Value::Object(theirs)) => {
            if let Some(key) = theirs.keys().find(|key| !ours.contains_key(*key)) {
                return Some(format!("{path}/{key}: missing from the setting"));
            }
            for (key, value) in ours {
                let here = format!("{path}/{key}");
                let Some(original) = theirs.get(key) else {
                    return Some(format!("{here}: not in the source"));
                };
                if CITATIONS.contains(&key.as_str()) {
                    let expected = original.as_str().map(|text| format!("{text}{note}"));
                    if value.as_str() != expected.as_deref() {
                        return Some(format!(
                            "{here}: {value} is not the source's citation followed by `{note}`"
                        ));
                    }
                    continue;
                }
                if let Some(found) = walk(value, original, &here, note) {
                    return Some(found);
                }
            }
            None
        }
        (Value::Array(ours), Value::Array(theirs)) => {
            if ours.len() != theirs.len() {
                return Some(format!(
                    "{path}: {} entries, the source has {}",
                    ours.len(),
                    theirs.len()
                ));
            }
            ours.iter()
                .zip(theirs)
                .enumerate()
                .find_map(|(i, (a, b))| walk(a, b, &format!("{path}/{i}"), note))
        }
        (Value::Number(a), Value::Number(b)) => {
            (a.as_f64() != b.as_f64()).then(|| format!("{path}: {a}, the source says {b}"))
        }
        (a, b) => (a != b).then(|| format!("{path}: {a}, the source says {b}")),
    }
}

/// The setting given a world: what `mineworld far-field` writes into `far_field/<world>.yaml`.
fn instantiated(setting: &Value, world: &str) -> String {
    let mut field = setting.clone();
    field["scope"] = serde_json::json!({"world": world});
    serde_json::to_string_pretty(&field).expect("serialises")
}

/// Whether a sector holds `bearing` (clockwise from `from` to `to`, wrapping through 0).
fn holds(sector: &Value, bearing: f64) -> bool {
    let from = sector["from_deg"].as_f64().expect("from_deg");
    let to = sector["to_deg"].as_f64().expect("to_deg");
    if from < to {
        (from..to).contains(&bearing)
    } else {
        bearing >= from || bearing < to
    }
}

/// The names of the 2D water bodies whose sector shares no bearing with the 3D body of the same name.
fn water_apart(two_d: &Value, three_d: &Value) -> Vec<String> {
    let bodies = |field: &Value| field["water"].as_array().cloned().unwrap_or_default();
    bodies(two_d)
        .iter()
        .filter(|body| {
            let name = &body["name"];
            let twin = bodies(three_d)
                .into_iter()
                .find(|other| &other["name"] == name);
            !twin.is_some_and(|twin| {
                (0..3600).any(|tenth| {
                    let bearing = f64::from(tenth) / 10.0;
                    holds(&body["sector"], bearing) && holds(&twin["sector"], bearing)
                })
            })
        })
        .map(|body| body["name"].to_string())
        .collect()
}

#[test]
fn each_setting_is_its_reviewed_source_but_for_scope_note_and_slots() {
    for (setting, world) in SETTINGS {
        for dimension in ["2D", "3D"] {
            let (ours, theirs) = pair(setting, world, dimension);
            assert_eq!(
                drift(&ours, &theirs, setting),
                None,
                "presentation/settings/{setting}/{} drifted from {world}'s {dimension} far field; \
                 regenerate it with scripts/far_field_variant.py --setting={setting}",
                dimension.to_lowercase()
            );
        }
    }
}

/// A change planted in a setting, and the field the check must name for it.
type Mutation = (&'static str, fn(&mut Value));

#[test]
fn the_drift_check_names_every_other_difference() {
    let (ours, theirs) = pair("coast", "social-cafe", "3D");
    assert_eq!(drift(&ours, &theirs, "coast"), None);
    let cases: [Mutation; 6] = [
        ("/datum_m", |field| field["datum_m"] = serde_json::json!(19)),
        ("/terrain_silhouettes/1/profile/1/height_m", |field| {
            field["terrain_silhouettes"][1]["profile"][1]["height_m"] = serde_json::json!(252);
        }),
        ("/skyline/slots/station", |field| {
            field["skyline"]["slots"]["station"] = serde_json::json!({
                "state": "filled", "place": "station", "bearing_deg": 270, "distance_m": 68,
                "footprint_m": 60, "source": "a filled slot"
            });
        }),
        ("/scope", |field| {
            field["scope"] = serde_json::json!({"world": "social-cafe"})
        }),
        ("/water/0/source", |field| {
            field["water"][0]["source"] = serde_json::json!("San Diego Bay; setting coast");
        }),
        ("/skyline/seed", |field| {
            field["skyline"]["seed"] = serde_json::json!(8)
        }),
    ];
    for (field, mutate) in cases {
        let mut changed = ours.clone();
        mutate(&mut changed);
        let found = drift(&changed, &theirs, "coast")
            .unwrap_or_else(|| panic!("a change to {field} is not noticed"));
        assert!(found.starts_with(field), "{field}: the check named {found}");
    }
    // the source drifting is noticed the same way
    let mut moved = theirs.clone();
    moved["sky"]["visibility_m"] = serde_json::json!(60000);
    let found = drift(&ours, &moved, "coast").expect("a drifted source is noticed");
    assert!(found.starts_with("/sky/visibility_m"), "{found}");
}

#[test]
fn each_setting_given_a_world_is_a_valid_far_field_with_its_water_in_both_dimensions() {
    for (setting, world) in SETTINGS {
        let (two_d, _) = pair(setting, world, "2D");
        let (three_d, _) = pair(setting, world, "3D");
        assert_eq!(
            water_apart(&two_d, &three_d),
            Vec::<String>::new(),
            "{setting}: a 2D water body lies where no 3D water of its name does"
        );
        for (field, dimension) in [(&two_d, Dimension::TwoD), (&three_d, Dimension::ThreeD)] {
            let pack: Scratch = mineworld_test_support::scratch!("setting-pack");
            let dir = pack.join(far_field::FAR_FIELD_DIR);
            std::fs::create_dir_all(&dir).expect("a scratch pack");
            std::fs::write(
                dir.join("some-world.yaml"),
                instantiated(field, "some-world"),
            )
            .expect("written");
            let checked = far_field::check_pack(&pack, &[dimension]);
            assert!(
                matches!(&checked, Ok(keys) if keys == &["some-world".to_owned()]),
                "{setting} {dimension:?}: {checked:?}"
            );
        }
    }
}

#[test]
fn a_setting_whose_scope_was_left_a_placeholder_is_refused_by_the_validator() {
    let (field, _) = pair("coast", "social-cafe", "2D");
    let pack: Scratch = mineworld_test_support::scratch!("setting-placeholder");
    let dir = pack.join(far_field::FAR_FIELD_DIR);
    std::fs::create_dir_all(&dir).expect("a scratch pack");
    std::fs::write(
        dir.join("some-world.yaml"),
        serde_json::to_string(&field).expect("serialises"),
    )
    .expect("written");
    let refused = far_field::check_pack(&pack, &[Dimension::TwoD]);
    assert!(
        matches!(refused, Err(PackageError::FarField { .. })),
        "a setting is not a world's far field until a world is chosen: {refused:?}"
    );
}
