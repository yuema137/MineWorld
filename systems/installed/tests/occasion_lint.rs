//! T-13 part 1 (`pr-mt2-drive-occasions.md` D-MT2-2; `ARC-398`; I-MT2-2; mutant M-D): the host-only
//! scheduling channel stays host-only. Its functions' names may appear only in their owners' crates
//! (`systems/`) and in the hosts' occasion code; never in a Controller, a client, the SDK, the server's
//! protocol, or the CLI's perception and inspection paths, in Rust or in Python.
//!
//! A grep, and deliberately so: a Controller that named one of these functions would be deciding on an
//! instant no Person can perceive (E-9), whatever it did with it. The behavioural half — no serialised
//! Observation carries a channel instant — is `cognition/drive/tests/cadence.rs`.

use std::fs;
use std::path::{Path, PathBuf};

/// The channel's functions: the trait's method and every owner's published function.
const NAMES: [&str; 9] = [
    "next_occasion",
    "next_band_change",
    "next_felt_change",
    "next_hours_change",
    "next_proposal_lapse",
    "next_reach_change",
    "next_floor_change",
    "next_offer_change",
    "next_part_start",
];

/// Where none of them may appear: directories scanned recursively, and single files.
const FORBIDDEN_TREES: [&str; 3] = ["cognition", "clients", "sdk"];
const FORBIDDEN_FILES: [&str; 3] = [
    "tools/cli/src/perceive.rs",
    "tools/cli/src/perceived.rs",
    "tools/cli/src/inspect.rs",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every source file under `dir` (Rust, Python, TypeScript, GDScript), skipping build output.
fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if !matches!(
                name.as_ref(),
                "target" | "node_modules" | ".venv" | "__pycache__" | ".git" | "dist"
            ) {
                sources(&path, found);
            }
        } else if [".rs", ".py", ".ts", ".gd"]
            .iter()
            .any(|extension| name.ends_with(extension))
        {
            found.push(path);
        }
    }
}

/// The server's protocol sources: `server/src/protocol*`, a file or a directory.
fn protocol(found: &mut Vec<PathBuf>) {
    let server = root().join("server/src");
    let Ok(entries) = fs::read_dir(&server) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with("protocol") {
            let path = entry.path();
            if path.is_dir() {
                sources(&path, found);
            } else {
                found.push(path);
            }
        }
    }
}

/// Each `(file, name)` where a channel function is named outside the hosts and owners.
fn offences(files: &[PathBuf]) -> Vec<String> {
    let mut offences = Vec::new();
    for file in files {
        let Ok(text) = fs::read_to_string(file) else {
            continue;
        };
        for name in NAMES {
            if text.contains(name) {
                offences.push(format!("{} names {name}", file.display()));
            }
        }
    }
    offences
}

#[test]
fn no_controller_client_sdk_or_protocol_names_the_channel() {
    let root = root();
    let mut files = Vec::new();
    for tree in FORBIDDEN_TREES {
        sources(&root.join(tree), &mut files);
    }
    for file in FORBIDDEN_FILES {
        files.push(root.join(file));
    }
    protocol(&mut files);
    assert!(
        files.len() > 100,
        "the scan reaches the trees it guards: {} files",
        files.len()
    );
    let offences = offences(&files);
    assert!(offences.is_empty(), "{offences:#?}");
}

/// The negative control: the scan finds a name where one is written.
#[test]
fn the_scan_finds_a_channel_name_where_one_is_written() {
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join("occasion-lint");
    fs::create_dir_all(&scratch).expect("a scratch directory");
    let planted = scratch.join("model.rs");
    fs::write(
        &planted,
        "fn decide() { let _ = world.next_band_change(); }",
    )
    .expect("written");
    let mut files = Vec::new();
    sources(&scratch, &mut files);
    let offences = offences(&files);
    fs::remove_dir_all(&scratch).ok();
    assert_eq!(offences.len(), 1, "{offences:?}");
}
