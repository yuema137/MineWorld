//! Only a full place refuses an entry (`DECISIONS.md` `ARC-394`; #1073).
//!
//! `walk-ended { turned-away }` says that the walker was not admitted, not why. A reader of the fact
//! says it in words: a language-model person remembers "I was turned away at a full place"
//! (`cognition/lm-controller`, `memory/render/movement.py`, `ENDINGS`). That is true only as long as
//! occupancy is the one reason there is. A pack with a second reason, a locked door for example, would
//! make the sentence false, and nothing else would fail.
//!
//! So this test fails then. The repair is not to add the pack below: it is to let the fact carry its
//! reason and to word it.
//!
//! It reads the sources, because a resolver that keeps the trait's default answer cannot be told from
//! one that overrides it at run time. A pack from outside this repository is not seen.

use std::fs;
use std::path::{Path, PathBuf};

/// Where the one reason is decided, below `systems/`.
const OCCUPANCY: &str = "bodies/src/occupancy.rs";
/// The one resolver that answers the question, and does it by asking [`OCCUPANCY`].
const RESOLVER: &str = "bodies/src/resolve.rs";
/// The trait itself, with its default.
const TRAIT: &str = "presence/src/resolve.rs";

fn systems() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Every Rust file below a `src` folder of `dir`, as its path below `root` and its text.
fn sources(root: &Path, dir: &Path, found: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).expect("a folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            if entry.file_name() != "tests" && entry.file_name() != "target" {
                sources(root, &path, found);
            }
        } else if path.extension().is_some_and(|it| it == "rs") {
            let below = path.strip_prefix(root).expect("below the root");
            let name = below.to_string_lossy().replace('\\', "/");
            found.push((name, fs::read_to_string(&path).expect("a source file")));
        }
    }
}

/// The files that answer whether somebody may enter.
fn answering(files: &[(String, String)]) -> Vec<&str> {
    files
        .iter()
        .filter(|(name, _)| name != TRAIT)
        .filter(|(_, text)| {
            text.match_indices("fn admits(").any(|(at, _)| {
                let signature = text[at..].split('{').next().unwrap_or_default();
                signature.contains("Arriving")
            })
        })
        .map(|(name, _)| name.as_str())
        .collect()
}

/// The codes a file refuses with, as it writes them: one for each `Rejection::` it builds, and one for each
/// further code it names. A code handed on in a variable (`{ code, detail }`) reads as `code`.
fn reasons(text: &str) -> Vec<&str> {
    let built = text.split("Rejection::").skip(1).map(|rest| {
        let fields = rest.split_once('{').map_or(rest, |(_, fields)| fields);
        let first = fields.split([',', '}']).next().unwrap_or_default().trim();
        first.strip_prefix("code: ").unwrap_or(first)
    });
    let named = text.split("RejectionCode::from_static(").skip(2);
    built.chain(named).collect()
}

#[test]
fn only_a_full_place_refuses_an_entry() {
    let root = systems();
    let mut files = Vec::new();
    sources(&root, &root, &mut files);
    assert_eq!(
        answering(&files)
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>(),
        [OCCUPANCY, RESOLVER].into(),
        "a second pack may refuse an entry: `turned-away` must say why, and its readers must word it"
    );

    let text = |wanted: &str| {
        &files
            .iter()
            .find(|(name, _)| name == wanted)
            .expect("there")
            .1
    };
    assert_eq!(
        reasons(text(OCCUPANCY)),
        ["PLACE_FULL"],
        "occupancy refuses for one reason"
    );
    let whole = text(RESOLVER)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        whole.contains("-> Result<(), Rejection> { crate::occupancy::admits(world, arriving) }"),
        "the resolver answers with occupancy's answer and adds none of its own"
    );
}

/// The negative control: another pack's answer is seen, and other things named `admits` are not.
#[test]
fn another_packs_answer_is_seen() {
    let file = |name: &str, text: &str| (name.to_owned(), text.to_owned());
    let files = [
        file(
            "doors/src/lib.rs",
            "fn admits(\n    &self, w: &W, who: &Arriving,\n) -> R { locked() }",
        ),
        file(
            "needs/src/lib.rs",
            "fn admits(&self, value: &Curve) -> bool { true } // Arriving",
        ),
    ];
    assert_eq!(answering(&files), ["doors/src/lib.rs"]);
}

/// The negative control: a second reason is seen in either way of writing it.
#[test]
fn a_second_reason_of_occupancys_own_is_seen() {
    let one = "Rejection::System { code: PLACE_FULL, detail: None }";
    assert_eq!(reasons(one), ["PLACE_FULL"]);
    let two = format!("{one} Rejection::System {{ code, detail }}");
    assert_eq!(reasons(&two), ["PLACE_FULL", "code"]);
    let codes = format!("{0}\"a\") {0}\"b\") {one}", "RejectionCode::from_static(");
    assert_eq!(reasons(&codes).len(), 2);
}
