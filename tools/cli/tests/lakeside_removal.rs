//! X-5 / AC-S33-4 under `ARC-52` point 5 (`pr-s33j-release-perf.md` §16.4 item 3, AC-j-2′): Lakeside's
//! depiction is removable. Lakeside ships as data (`ARC-146`'s note of 2026-11-29): its 3D look is the
//! Presentation Pack's `depictions/lakeside.yaml` and `sit_points/lakeside.yaml`, read by the generic
//! builders, so "the bundle without Lakeside's 3D look" is the pack root without those files.
//!
//! The pack root under test is the one the bundle ships and every Lakeside command names
//! (`--packs <root>`, `ARC-54`): `presentation/mineworld-default`, as it is, and a scratch copy of it
//! with every file named `lakeside.*` removed except its far fields. A far field is not removable: every
//! world has one (operator ruling "always a far field", `ARC-102`), the plain drawing of `ARC-52` point 5
//! draws it from the pack, and the 3D client refuses a world without one (`FAR_FIELD_MISSING`) before
//! anything is drawn. The copy is given both to the server (`--packs`) and to the clients
//! (`--presentation=<copy>/2D|3D`), as the bundle's launcher gives its own root to both.
//!
//! | Row | Run | Passes when |
//! | --- | --- | --- |
//! | 1 | `mineworld run worlds/lakeside --headless --seed 7 --days 30`, with and without | the two saves hold the same history, byte for byte, and print the same |
//! | 2 | 2D `lakeside` `--drive`, with and without | the drive's own verdict passes both times |
//! | 3 | 3D `social-cafe` `--slice-link`, without | the link probe passes, drawn from the copy's `social-cafe` depiction |
//! | 4 | 3D `lakeside` `--slice-link`, without | the start line names the plain drawing; no crash, no refusal, no depiction file drawn; the probe passes |
//! | 5 | 3D `lakeside` `--slice-link`, with | the link probe passes, drawn from `depictions/lakeside.yaml` |
//!
//! Every row but the first starts Godot; all are `#[ignore]`d and run nightly on three OSes, one at a
//! time (`scripts/ci_godot.py` `GODOT_TESTS`):
//!
//! ```text
//! cargo test -p mineworld-cli --test lakeside_removal -- --ignored --test-threads=1
//! ```

mod godot2d;
mod godot3d;
mod headless;
mod support;

use std::path::{Path, PathBuf};

use godot2d::{Drive, SLICE_3D_CI, World};
use headless::{Scratch, Tables, count_after, deterministic, lines};
use support::INVITE;

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const WORLD: &str = "lakeside";
/// Lakeside's first seat, which the launcher joins when a world has no `visitor` (`mineworld-slice`).
const SEAT: &str = "alba";
/// The start line of a world drawn plainly from the server's disclosure (`registry.gd`, ARC-52).
const PLAIN: &str = "[slice] world lakeside, drawn by the world's disclosure (no depiction of it in \
                     this pack or client; drawn plainly)";
/// The start line's head when a depiction file draws the world (`slice_main.gd`).
const FROM_FILE: &str = "drawn by SliceDataDepiction from ";

fn repository(relative: &str) -> PathBuf {
    relative
        .split('/')
        .fold(PathBuf::from(REPOSITORY), |path, part| path.join(part))
}

fn text(path: &Path) -> String {
    path.to_str().expect("a UTF-8 path").to_owned()
}

/// The Presentation Pack root a run is given: the repository's, or a scratch copy without Lakeside's
/// depiction (kept alive by the guard).
struct Root {
    dir: PathBuf,
    _copy: Option<Scratch>,
}

impl Root {
    /// The pack root as the bundle ships it.
    fn complete() -> Self {
        Self {
            dir: repository("presentation/mineworld-default"),
            _copy: None,
        }
    }

    /// A copy of the pack root with every `lakeside.*` file outside `far_field/` removed. Fails unless
    /// the removed files include the 3D depiction, so the row can never pass on a copy that still
    /// draws Lakeside.
    fn without_lakeside(name: &str) -> Self {
        let copy = mineworld_test_support::scratch!(empty name);
        let dir = copy.join("mineworld-default");
        godot2d::worlds::copy_dir(&repository("presentation/mineworld-default"), &dir);
        let mut removed = Vec::new();
        remove_world_files(&dir, &dir, &mut removed);
        removed.sort();
        eprintln!("without Lakeside's depiction: removed {removed:?}");
        assert!(
            removed.iter().any(|r| r == "3D/depictions/lakeside.yaml"),
            "the copy must lack Lakeside's 3D depiction; removed only {removed:?}"
        );
        Self {
            dir,
            _copy: Some(copy),
        }
    }

    /// `--packs entities --packs <root>`: the roots every Lakeside command names (ARC-54), as the
    /// bundle's launcher passes them to every server it starts.
    fn packs(&self) -> Vec<String> {
        vec![
            "--packs".to_owned(),
            text(&repository("entities")),
            "--packs".to_owned(),
            text(&self.dir),
        ]
    }

    /// `--presentation=<root>/<dimension>`: the same root, given to a client.
    fn presentation(&self, dimension: &str) -> String {
        format!("--presentation={}", text(&self.dir.join(dimension)))
    }
}

fn remove_world_files(root: &Path, dir: &Path, removed: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).expect("a directory reads") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "far_field") {
                remove_world_files(root, &path, removed);
            }
        } else if path.file_stem().is_some_and(|s| s == WORLD) {
            std::fs::remove_file(&path).expect("a file is removed");
            let relative = path.strip_prefix(root).expect("under the root");
            removed.push(
                relative
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/"),
            );
        }
    }
}

/// `mineworld run worlds/lakeside --headless --seed 7 --days 30 --save <save> <roots>`: its stdout.
fn run(root: &Root, save: &Path) -> String {
    let world = text(&repository("worlds/lakeside"));
    let save = text(save);
    let mut arguments = vec![
        "run".to_owned(),
        world,
        "--headless".to_owned(),
        "--seed".to_owned(),
        "7".to_owned(),
        "--days".to_owned(),
        "30".to_owned(),
        "--save".to_owned(),
        save,
    ];
    arguments.extend(root.packs());
    let output = std::process::Command::new(headless::BINARY)
        .args(&arguments)
        .env_remove("MINEWORLD_PACKS")
        .output()
        .expect("the mineworld binary runs");
    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success(),
        "run failed: {}\n{printed}",
        String::from_utf8_lossy(&output.stderr)
    );
    printed
}

/// `mineworld server worlds/<world> <roots>` (with `--agent alice` where the world has her, as the
/// slice's launcher hosts it), on a port the system picks.
async fn host(world: &str, root: &Root) -> World {
    let mut arguments = vec![
        "server".to_owned(),
        text(&repository(&format!("worlds/{world}"))),
    ];
    if repository(&format!("worlds/{world}/people/alice.yaml")).is_file() {
        arguments.extend(["--agent".to_owned(), "alice".to_owned()]);
    }
    arguments.extend(root.packs());
    let borrowed: Vec<&str> = arguments.iter().map(String::as_str).collect();
    World::start(&borrowed, None).await
}

/// The 3D slice's link probe (`--slice-link`, `slice_probe_world.gd`) as `seat` on `world`, drawn with
/// `root`'s 3D pack, with the harness's low-cost flags (ARC-291).
async fn link(world: &str, seat: &str, root: &Root) -> Vec<String> {
    let server = host(world, root).await;
    let mut arguments = vec![
        "--slice-link".to_owned(),
        format!("--server={}", server.address),
        format!("--seat={seat}"),
        format!("--world-key={world}"),
        format!("--invite={INVITE}"),
        "--nickname=lakeside-removal".to_owned(),
        "--settings=none".to_owned(),
        root.presentation("3D"),
    ];
    arguments.extend(SLICE_3D_CI.iter().map(|a| (*a).to_owned()));
    let (status, printed) = godot3d::slice(&arguments);
    drop(server);
    let all = printed.join("\n");
    assert!(
        printed
            .iter()
            .any(|l| l == "all link checks pass" || l.ends_with("LINK CHECKS FAILED")),
        "INCONCLUSIVE: {world}: the link probe printed no summary line:\n{all}"
    );
    assert!(
        status.success() && !printed.iter().any(|l| l.contains("SCRIPT ERROR")),
        "{world}: the 3D client crashed or exited {status}:\n{all}"
    );
    assert!(
        printed.iter().any(|l| l == "all link checks pass")
            && !printed.iter().any(|l| l.trim_start().starts_with("FAIL")),
        "{world}: the link probe did not pass:\n{all}"
    );
    printed
}

/// The start line naming what draws the world.
fn drawn_by(printed: &[String], world: &str) -> String {
    let head = format!("[slice] world {world}, drawn by ");
    printed
        .iter()
        .find(|l| l.starts_with(&head))
        .cloned()
        .unwrap_or_else(|| {
            panic!(
                "{world}: no start line naming its drawing:\n{}",
                printed.join("\n")
            )
        })
}

/// Row 1: the server never reads Lakeside's depiction, so its history does not depend on it.
#[test]
#[ignore = "X-5, nightly: cargo test -p mineworld-cli --test lakeside_removal -- --ignored --test-threads=1"]
fn headless_lakeside_history_is_the_same_without_its_depiction() {
    let (with, without) = (Root::complete(), Root::without_lakeside("x5-headless-root"));
    let (save_with, save_without) = (headless::fresh("x5-with"), headless::fresh("x5-without"));
    let printed_with = run(&with, &save_with);
    let printed_without = run(&without, &save_without);
    // An idle history would agree trivially: the run lived 30 days and its people acted.
    assert_eq!(
        lines(&printed_with, "day ").len(),
        30,
        "a line per day:\n{printed_with}"
    );
    // Its people walked, talked and fished (the third-party pack's action, ARC-66).
    for action in ["walk-to", "talk", "fish"] {
        let accepted = lines(&printed_with, &format!("requests   {action} accepted "));
        assert!(
            accepted.len() == 1 && count_after(accepted[0], " accepted ") > 0,
            "nobody did `{action}` in 30 days:\n{printed_with}"
        );
    }
    let (a, b) = (Tables::read(&save_with), Tables::read(&save_without));
    a.assert_same_history(&b, "Lakeside with and without its depiction");
    assert_eq!(
        deterministic(&printed_with),
        deterministic(&printed_without),
        "and prints the same"
    );
}

/// Row 2: the 2D client draws Lakeside with and without the 3D depiction.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test lakeside_removal -- --ignored --test-threads=1"]
async fn two_d_lakeside_drives_with_and_without_its_depiction() {
    for (case, root) in [
        ("with", Root::complete()),
        ("without", Root::without_lakeside("x5-2d-root")),
    ] {
        let server = host(WORLD, &root).await;
        let key = format!("--world-key={WORLD}");
        let presentation = root.presentation("2D");
        let (status, printed) =
            Drive::start(server.address, SEAT, &["--drive", &key, &presentation])
                .finish()
                .await;
        drop(server);
        assert!(
            status.success() && godot2d::passed(&printed),
            "2D lakeside {case} its depiction: the drive did not pass:\n{}",
            printed.join("\n")
        );
    }
}

/// Row 3: another world's 3D client is untouched by Lakeside's absence.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test lakeside_removal -- --ignored --test-threads=1"]
async fn three_d_social_cafe_links_without_lakesides_depiction() {
    let root = Root::without_lakeside("x5-cafe-root");
    let printed = link("social-cafe", "visitor", &root).await;
    let start = drawn_by(&printed, "social-cafe");
    let expected = text(
        &root
            .dir
            .join("3D")
            .join("depictions")
            .join("social-cafe.yaml"),
    );
    assert!(
        start.contains(FROM_FILE) && start.ends_with(&expected),
        "social-cafe is drawn from the copy's own depiction file: {start}"
    );
}

/// Row 4: without its depiction, 3D Lakeside is drawn plainly from the server's disclosure (ARC-52
/// point 5): no refusal, no crash, and never another world's depiction.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test lakeside_removal -- --ignored --test-threads=1"]
async fn three_d_lakeside_without_its_depiction_is_drawn_plainly() {
    let root = Root::without_lakeside("x5-plain-root");
    let printed = link(WORLD, SEAT, &root).await;
    assert_eq!(
        drawn_by(&printed, WORLD),
        PLAIN,
        "the start line names the plain drawing"
    );
    assert!(
        !printed
            .iter()
            .any(|l| l.contains(FROM_FILE) || l.contains("PRESENTATION_WORLD_MISSING")),
        "no depiction file is drawn for Lakeside and nothing is refused:\n{}",
        printed.join("\n")
    );
}

/// Row 5: with its depiction, 3D Lakeside is drawn from it and the link probe passes.
#[tokio::test]
#[ignore = "needs Godot 4.7: cargo test -p mineworld-cli --test lakeside_removal -- --ignored --test-threads=1"]
async fn three_d_lakeside_with_its_depiction_links() {
    let root = Root::complete();
    let printed = link(WORLD, SEAT, &root).await;
    let start = drawn_by(&printed, WORLD);
    assert!(
        start.contains(FROM_FILE) && start.ends_with("lakeside.yaml"),
        "Lakeside is drawn from its depiction file: {start}"
    );
}
