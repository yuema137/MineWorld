//! `mineworld far-field` (ON-c1 C2, `docs/decisions/ARC-376.md`), run as the real binary on the guide's
//! Corner Shop: it writes two minimal Presentation Packs that `mineworld packs validate` accepts as they are,
//! a world that requires the 3D one validates, and every refusal names its cause and exits 2.

mod headless;
mod support;

use std::path::{Path, PathBuf};

use headless::{fresh, mineworld, stderr, stdout};
use serde_json::Value;

const CORNER_SHOP: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/guide/examples/corner-shop"
);

/// A scratch copy of the guide's Corner Shop, in a folder of its own name (its id is its folder's name).
fn corner_shop(root: &Path) -> PathBuf {
    let world = root.join("corner-shop");
    copy(Path::new(CORNER_SHOP), &world);
    world
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a folder");
    for entry in std::fs::read_dir(from).expect("the world reads") {
        let path = entry.expect("an entry").path();
        let target = to.join(path.file_name().expect("a name"));
        if path.is_dir() {
            copy(&path, &target);
        } else {
            std::fs::copy(&path, &target).expect("copied");
        }
    }
}

fn path(path: &Path) -> &str {
    path.to_str().expect("UTF-8")
}

fn far_field(file: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(file).expect("written")).expect("JSON")
}

/// Every citation string in a far field.
fn citations(node: &Value, out: &mut Vec<String>) {
    match node {
        Value::Object(map) => {
            for (key, value) in map {
                match value {
                    Value::String(text)
                        if ["source", "datum_source", "visibility_source"]
                            .contains(&key.as_str()) =>
                    {
                        out.push(text.clone());
                    }
                    other => citations(other, out),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| citations(item, out)),
        _ => {}
    }
}

#[test]
fn corner_shop_chooses_the_coast_and_both_packs_validate_as_they_are() {
    let root = fresh("far-field-coast");
    let world = corner_shop(&root);
    let into = root.join("corner-shop-look");
    let output = mineworld(&[
        "far-field",
        path(&world),
        "--setting",
        "coast",
        "--into",
        path(&into),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let printed = stdout(&output);
    let two_d = std::path::absolute(into.join("2D")).expect("absolute");
    let three_d = std::path::absolute(into.join("3D")).expect("absolute");
    let shown = |p: &Path| p.display().to_string().replace('\\', "/");
    assert!(
        printed.contains(&format!(
            "wrote {} and {}: the coast setting (San Diego Bay) around world key corner-shop; open the \
             clients with --world-key=corner-shop --far-field={} (2D) or {} (3D)",
            shown(&two_d),
            shown(&three_d),
            shown(&two_d),
            shown(&three_d)
        )),
        "the line names both absolute paths:\n{printed}"
    );
    assert!(
        printed.contains("reach      2D 60 m, 3D 100 m")
            && printed.contains("not checked against the world"),
        "the reach is printed and said to be unchecked (N1):\n{printed}"
    );

    for (folder, dimension) in [("2D", "2d"), ("3D", "3d")] {
        let pack = into.join(folder);
        let pack_file = std::fs::read_to_string(pack.join("pack.yaml")).expect("pack.yaml");
        assert!(
            pack_file.contains(&format!("id: corner-shop-far-field-{dimension}"))
                && pack_file.contains("type: presentation-pack")
                && pack_file.contains("authors: [MineWorld contributors]"),
            "{pack_file}"
        );
        let manifest = std::fs::read_to_string(pack.join("manifest.yaml")).expect("manifest");
        assert!(
            manifest.contains(&format!("dimension: [{dimension}]")),
            "{manifest}"
        );
        assert!(
            std::fs::read_to_string(pack.join("SETTING.md"))
                .expect("SETTING.md")
                .starts_with("coast: San Diego Bay"),
            "the pack records its setting for review"
        );
        let field = far_field(&pack.join("far_field/corner-shop.yaml"));
        assert_eq!(field["scope"], serde_json::json!({"world": "corner-shop"}));
        let mut cited = Vec::new();
        citations(&field, &mut cited);
        assert!(!cited.is_empty());
        for text in &cited {
            assert!(
                text.ends_with("; setting coast, chosen for corner-shop"),
                "{folder}: a citation without the choice: {text}"
            );
        }
        if dimension == "3d" {
            for slot in ["station", "landmark"] {
                assert_eq!(
                    field["skyline"]["slots"][slot],
                    serde_json::json!({"state": "unplaced"}),
                    "{slot}"
                );
            }
        }
        // F1: the existing validator accepts the pack as it is
        let validated = mineworld(&["packs", "validate", path(&pack)]);
        assert!(
            validated.status.success(),
            "packs validate {folder}: {}",
            stderr(&validated)
        );
        assert!(
            stdout(&validated).contains("is a valid presentation-pack"),
            "{}",
            stdout(&validated)
        );
    }

    // F2: a world that requires the generated 3D pack, found in a pack root, validates; a world that is not
    // a town meets its unplaced slots without FAR_FIELD_SLOT. Only the scratch copy is edited (N4).
    let manifest = world.join("world.yaml");
    let text = std::fs::read_to_string(&manifest).expect("world.yaml");
    std::fs::write(
        &manifest,
        format!("{text}\nrequires:\n  corner-shop-far-field-3d: \"^0.1\"\n"),
    )
    .expect("edited");
    let validated = mineworld(&["validate", path(&world), "--packs", path(&into)]);
    assert!(
        validated.status.success(),
        "a world requiring the generated pack validates: {}",
        stderr(&validated)
    );
    assert!(
        stdout(&validated).contains("corner-shop-far-field-3d"),
        "{}",
        stdout(&validated)
    );
}

/// F4: each client launcher reads a relative `--far-field` from the folder it was started in and hands Godot
/// the absolute path; a missing directory is refused, exit 2, before Godot runs at all. A stand-in for Godot
/// prints its arguments, so no engine is needed (the bash launchers run on macOS and Linux).
#[cfg(unix)]
#[test]
fn the_launchers_resolve_a_relative_far_field_and_refuse_a_missing_one() {
    use std::os::unix::fs::PermissionsExt;
    let root = fresh("far-field-launchers");
    std::fs::create_dir_all(root.join("look/2D")).expect("a pack folder");
    let godot = root.join("godot-stand-in");
    std::fs::write(&godot, "#!/bin/sh\nprintf 'ARG %s\\n' \"$@\"\n").expect("written");
    std::fs::set_permissions(&godot, std::fs::Permissions::from_mode(0o755)).expect("executable");
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // mineworld-slice is the 3D client's launcher, removed with it (ARC-347): its half runs only where the
    // client is (16e D-e-3), and says so where it is not.
    let mut launchers = vec!["mineworld-2d"];
    if support::client_3d_present(
        &repository,
        "mineworld-slice's --far-field resolution and refusal (F4)",
    ) {
        launchers.push("mineworld-slice");
    }
    for launcher in launchers {
        let run = |far_field: &str| {
            std::process::Command::new("bash")
                .arg(repository.join(launcher))
                .args([
                    "--server=127.0.0.1:9",
                    "--invite=x",
                    "--world-key=corner-shop",
                ])
                .arg(format!("--far-field={far_field}"))
                .current_dir(&root)
                .env("GODOT", &godot)
                .output()
                .expect("the launcher runs")
        };
        let missing = run("nowhere/2D");
        assert_eq!(
            missing.status.code(),
            Some(2),
            "{launcher}: {}",
            stderr(&missing)
        );
        assert!(
            stderr(&missing).contains(&format!("{launcher}: --far-field: no directory /"))
                && stderr(&missing).contains("/nowhere/2D"),
            "{launcher} names the missing folder: {}",
            stderr(&missing)
        );
        assert!(
            !stdout(&missing).contains("ARG "),
            "{launcher} ran Godot before refusing:\n{}",
            stdout(&missing)
        );
        // mineworld-slice would stamp the 3D project's import as fresh after the stand-in's "import"
        // (`clients/3d-spike/.godot/mineworld-import.stamp`), so only the 2D launcher, which writes
        // nothing, is followed to its Godot; both resolve with the same `resolve_dir`.
        if launcher != "mineworld-2d" {
            continue;
        }
        let given = run("look/2D");
        let printed = stdout(&given);
        // a join that hosts nothing exits with the client's own status (D-11: its EXIT trap returned 1)
        assert!(
            given.status.success(),
            "{launcher} exits 0 after a client that exited 0: {}",
            stderr(&given)
        );
        let passed: Vec<&str> = printed
            .lines()
            .filter_map(|line| line.strip_prefix("ARG --far-field="))
            .collect();
        assert_eq!(
            passed.len(),
            1,
            "{launcher} passes one --far-field:\n{printed}"
        );
        assert!(
            passed[0].starts_with('/') && passed[0].ends_with("/look/2D"),
            "{launcher} passes the absolute path of look/2D: {}",
            passed[0]
        );
        assert!(
            Path::new(passed[0]).is_dir(),
            "{launcher}: {} is the folder",
            passed[0]
        );
    }
}

/// Q-OC-9 as ruled 2026-11-30: a place whose own known points span more than twice the setting's reach is
/// warned about by name, and the command still succeeds (exit 0); the guide's Corner Shop draws no warning.
#[test]
fn a_place_wider_than_the_reach_is_warned_about_and_never_refused() {
    let root = fresh("far-field-reach-warning");
    let world = corner_shop(&root);
    let quiet = mineworld(&[
        "far-field",
        path(&world),
        "--setting",
        "coast",
        "--into",
        path(&root.join("quiet")),
    ]);
    assert!(quiet.status.success(), "{}", stderr(&quiet));
    // (the scratch folder's own name holds the word, so the line's prefix is what is looked for)
    assert!(
        !stdout(&quiet).contains("  warning    "),
        "{}",
        stdout(&quiet)
    );

    // Cai now starts 300 m across the home: the home spans about 296 m, more than twice coast's 60 m
    let cai = world.join("people/cai.yaml");
    let text = std::fs::read_to_string(&cai).expect("cai.yaml");
    assert!(text.contains("x: 7000"), "{text}");
    std::fs::write(&cai, text.replace("x: 7000", "x: 300000")).expect("edited");
    let warned = mineworld(&[
        "far-field",
        path(&world),
        "--setting",
        "coast",
        "--into",
        path(&root.join("warned")),
    ]);
    assert_eq!(warned.status.code(), Some(0), "{}", stderr(&warned));
    let printed = stdout(&warned);
    assert!(
        printed.contains("  warning    the place home spans at least 296 m")
            && printed.contains("the coast setting's reach of 60 m"),
        "{printed}"
    );
    assert!(!printed.contains("place shop"), "the shop fits: {printed}");
    assert!(root.join("warned/2D/far_field/corner-shop.yaml").is_file());
}

#[test]
fn list_prints_every_setting_with_its_reach() {
    let output = mineworld(&["far-field", "--list"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let printed = stdout(&output);
    for (name, reach) in [
        ("coast", "reach 2D 60 m, 3D 100 m"),
        ("lake-hills", "reach 2D 80 m, 3D 80 m"),
    ] {
        assert!(
            printed
                .lines()
                .any(|line| line.starts_with(&format!("{name}: ")) && line.contains(reach)),
            "{name}:\n{printed}"
        );
    }
}

#[test]
fn every_refusal_names_its_cause_and_exits_2() {
    let root = fresh("far-field-refusals");
    let world = corner_shop(&root);
    let into = root.join("look");
    let refused = |arguments: &[&str], cause: &str| {
        let output = mineworld(arguments);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{arguments:?}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains(cause),
            "{arguments:?} names {cause}: {}",
            stderr(&output)
        );
    };

    // an unknown setting, listing the known ones
    refused(
        &[
            "far-field",
            path(&world),
            "--setting",
            "desert",
            "--into",
            path(&into),
        ],
        "no setting 'desert'; the settings are: coast, lake-hills",
    );
    // a world that does not exist
    let missing = root.join("nowhere");
    refused(
        &[
            "far-field",
            path(&missing),
            "--setting",
            "coast",
            "--into",
            path(&into),
        ],
        "nowhere",
    );
    // nothing was written by a refusal
    assert!(!into.exists(), "a refused command writes nothing");

    // an existing file without --force; with it, replaced
    let first = mineworld(&[
        "far-field",
        path(&world),
        "--setting",
        "coast",
        "--into",
        path(&into),
    ]);
    assert!(first.status.success(), "{}", stderr(&first));
    refused(
        &[
            "far-field",
            path(&world),
            "--setting",
            "lake-hills",
            "--into",
            path(&into),
        ],
        "already exists; pass --force to replace it",
    );
    assert!(
        std::fs::read_to_string(into.join("2D/SETTING.md"))
            .expect("kept")
            .starts_with("coast:"),
        "the refused run replaced nothing"
    );
    let forced = mineworld(&[
        "far-field",
        path(&world),
        "--setting",
        "lake-hills",
        "--into",
        path(&into),
        "--force",
    ]);
    assert!(forced.status.success(), "{}", stderr(&forced));
    assert!(
        std::fs::read_to_string(into.join("2D/SETTING.md"))
            .expect("replaced")
            .starts_with("lake-hills:")
    );

    // a world whose id is not its folder's name: the loader refuses it, naming both (F9)
    let renamed = root.join("other-name");
    copy(&world, &renamed);
    refused(
        &[
            "far-field",
            path(&renamed),
            "--setting",
            "coast",
            "--into",
            path(&into),
        ],
        "other-name",
    );

    // a town declares its slots: no setting can fill them
    let town = root.join("market-town");
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../worlds/market-town"),
        &town,
    );
    refused(
        &[
            "far-field",
            path(&town),
            "--setting",
            "coast",
            "--into",
            path(&root.join("t")),
        ],
        "market-town declares far-field slots; a setting cannot fill them",
    );
}
