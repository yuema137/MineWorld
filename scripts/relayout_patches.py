"""The reviewed source patches of the repo-layout move (RL1), applied by `scripts/relayout.py --move`.

Design: .structured-coding/plans/repo-layout/pr-rl1-top-level-layout.md. Each patch is a pure text
transform (`*_text`) and is idempotent: applied to a patched text it returns the text unchanged.
`preflight` runs before `--move` writes anything, and refuses the whole move if any anchor is missing,
so a tree is never half-applied (red-team L-6).

    K-9   Q-RL-8 A: the framework root is `mineworld-packages`' manifest directory without its last
          FRAMEWORK_DEPTH = 2 components (`crates/packages`), with A-RL-3's test cases at the new depth.
          The design called this a reviewed hand edit; the tool applies the exact reviewed text instead,
          so every branch gets the same edit (recorded as a bounded deviation in §10).
    bin   the launchers' root is `$here/..` once they live in `bin/`.
    P-1   preserve markers around the history-pinned and synthetic-fixture ranges.

Temporary, with `relayout.py` (§6).
"""

from __future__ import annotations

import re
from collections.abc import Callable
from pathlib import Path

PRESERVE_BEGIN = "relayout: preserve-begin"
PRESERVE_END = "relayout: preserve-end"

# P-1 sites: (old file, line that opens the range, line that closes it, comment leader).
P1_SITES = (
    (
        "tests/acceptance/tests/precursor_vocabulary.rs",
        "const ALLOWED: &[Allowed] = &[",
        "];",
        "//",
    ),
    (
        "tests/acceptance/tests/ac1_composability.rs",
        "fn the_allowed_set_is_arc_35_item_2() {",
        "}",
        "//",
    ),
    # a synthetic `cargo metadata` fixture (`/r/persistence/…`) and the messages derived from it
    (
        "tests/acceptance/tests/ac1_composability.rs",
        "fn a_dev_edge_is_no_linked_path_but_is_still_a_dependent() {",
        "}",
        "//",
    ),
)

LAUNCHER_ROOT_OLD = '"$(dirname "${BASH_SOURCE[0]}")" && pwd)"'
LAUNCHER_ROOT_NEW = '"$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"'

DEPTH_DOC_OLD = "/// The framework workspace's root, as this crate's own manifest directory without its last component."
DEPTH_DOC_NEW = (
    "/// The framework workspace's root, as this crate's own manifest directory without its last\n"
    "/// [`FRAMEWORK_DEPTH`] components (`crates/packages`; `ARC-54` point 2, note of the relayout)."
)
COMPILED_OLD = """    let root = packages_dir.as_bytes();
    let mut length = root.len();
    while length > 0 && root[length - 1] != b'/' && root[length - 1] != b'\\\\' {
        length -= 1;
    }
    let pack = pack_dir.as_bytes();
    if length == 0 || pack.len() < length {"""
COMPILED_NEW = """    let root = packages_dir.as_bytes();
    let mut length = root.len();
    let mut stripped = 0;
    while stripped < FRAMEWORK_DEPTH {
        if stripped > 0 {
            length -= 1;
        }
        while length > 0 && root[length - 1] != b'/' && root[length - 1] != b'\\\\' {
            length -= 1;
        }
        if length == 0 {
            return false;
        }
        stripped += 1;
    }
    let pack = pack_dir.as_bytes();
    if pack.len() < length {"""
DEPTH_CONST = """/// How many trailing components of `mineworld-packages`' manifest directory are below the framework
/// workspace's root: `crates/packages` (repo-layout PR RL1, Q-RL-8 A).
pub const FRAMEWORK_DEPTH: usize = 2;

"""
UNDER_DOC_OLD = """/// Whether `pack_dir` lies under the workspace root that holds `packages_dir`: the root is
/// `packages_dir` up to and including its last path separator, so `/a/repo2/x` is not under the root of
/// `/a/repo/packages`. A `packages_dir` with no separator has no root, and nothing is under it."""
UNDER_DOC_NEW = """/// Whether `pack_dir` lies under the workspace root that holds `packages_dir`: the root is
/// `packages_dir` without its last [`FRAMEWORK_DEPTH`] components, up to and including the separator
/// before them, so `/a/repo2/x` is not under the root of `/a/repo/crates/packages`. A `packages_dir` with
/// too few separators has no root, and nothing is under it."""
TEST_OLD_START = '    let packages = "/a/repo/packages";'
TEST_OLD_END = "    let third = Package::declared"
TEST_NEW = """    let packages = "/a/repo/crates/packages";
    assert!(compiled_under("/a/repo/systems/presence", packages));
    assert!(compiled_under("/a/repo/cognition/decision", packages));
    assert!(compiled_under("/a/repo/crates/packages", packages));
    for elsewhere in [
        "/a/repo2/systems/x",
        "/a/rep",
        "/home/u/.cargo/git/checkouts/acme-fishing-1234/abcd",
        "/home/u/.cargo/git/checkouts/other/abc/systems/x",
        "",
    ] {
        assert!(!compiled_under(elsewhere, packages), "{elsewhere}");
    }
    assert!(compiled_under(
        r"C:\\w\\repo\\systems\\x",
        r"C:\\w\\repo\\crates\\packages"
    ));
    assert!(!compiled_under(
        r"C:\\w\\repo2\\systems\\x",
        r"C:\\w\\repo\\crates\\packages"
    ));
    assert!(
        !compiled_under("/a/repo/x", "packages"),
        "no separator, no root"
    );
    assert!(
        !compiled_under("/a/repo/x", "crates/packages"),
        "one separator, no root at depth two"
    );
"""


class PatchError(Exception):
    """An anchor a patch needs is missing: the source moved on from the design's audit."""


# --- pure text transforms --------------------------------------------------------------------------------


def declared_text(text: str) -> str:
    """K-9 on `declared.rs`."""
    if "FRAMEWORK_DEPTH" in text:
        return text
    for old, new in (
        (DEPTH_DOC_OLD, DEPTH_DOC_NEW),
        (UNDER_DOC_OLD, UNDER_DOC_NEW),
        (COMPILED_OLD, COMPILED_NEW),
    ):
        if old not in text:
            raise PatchError(f"declared.rs no longer holds the K-9 site {old[:60]!r}")
        text = text.replace(old, new, 1)
    if "const PACKAGES_DIR" not in text:
        raise PatchError("declared.rs no longer declares PACKAGES_DIR")
    return text.replace("const PACKAGES_DIR", DEPTH_CONST + "const PACKAGES_DIR", 1)


def lib_text(text: str) -> str:
    """K-9: re-export FRAMEWORK_DEPTH beside compiled_under."""
    if "FRAMEWORK_DEPTH" in text:
        return text
    patched = re.sub(
        r"(pub use declared::\{[^}]*?)compiled_under",
        r"\1FRAMEWORK_DEPTH, compiled_under",
        text,
        count=1,
    )
    if patched == text:
        raise PatchError("lib.rs no longer re-exports compiled_under from declared")
    return patched


def identity_text(text: str) -> str:
    """K-9: A-RL-3's cases at depth two, every existing case kept."""
    if TEST_OLD_START not in text:
        if "/a/repo/crates/packages" in text:
            return text
        raise PatchError("identity.rs no longer holds the compiled_under cases")
    start = text.index(TEST_OLD_START)
    end = text.index(TEST_OLD_END, start)
    return text[:start] + TEST_NEW + text[end:]


def launcher_text(text: str, reverse: bool) -> str:
    old, new = (
        (LAUNCHER_ROOT_NEW, LAUNCHER_ROOT_OLD)
        if reverse
        else (LAUNCHER_ROOT_OLD, LAUNCHER_ROOT_NEW)
    )
    if new in text:
        return text
    if old not in text:
        raise PatchError("a launcher no longer computes its root from BASH_SOURCE")
    return text.replace(old, new, 1)


def preserved_text(text: str, opener: str, closer: str, leader: str) -> str:
    """P-1: wrap one range in preserve markers, above any attributes on its opening line."""
    lines = text.split("\n")
    try:
        start = next(
            i for i, line in enumerate(lines) if line.lstrip().startswith(opener)
        )
    except StopIteration:
        raise PatchError(f"no line opens {opener!r}") from None
    indent = lines[start][: len(lines[start]) - len(lines[start].lstrip())]
    head = start
    while head > 0 and lines[head - 1].strip().startswith("#["):
        head -= 1
    if head > 0 and PRESERVE_BEGIN in lines[head - 1]:
        return text
    try:
        end = next(
            i for i in range(start + 1, len(lines)) if lines[i] == indent + closer
        )
    except StopIteration:
        raise PatchError(f"no line closes {opener!r} with {closer!r}") from None
    lines.insert(end + 1, f"{indent}{leader} {PRESERVE_END}")
    lines.insert(
        head,
        f"{indent}{leader} {PRESERVE_BEGIN} — historical or synthetic paths (repo-layout P-1)",
    )
    return "\n".join(lines)


# --- applying them to a tree -----------------------------------------------------------------------------


def _plan(
    root: Path, reverse: bool, forward: Callable[[str], str]
) -> list[tuple[Path, Callable[[str], str], str]]:
    """Every (file, transform, label) the move applies, at the paths the files will have after it."""
    plan: list[tuple[Path, Callable[[str], str], str]] = []
    for name in ("mineworld-2d", "mineworld-slice", "mineworld-3d"):
        plan.append(
            (
                root / forward(name),
                lambda t, r=reverse: launcher_text(t, r),
                f"{forward(name)} root",
            )
        )
    if reverse:
        return plan
    plan += [
        (
            root / "crates/packages/src/declared.rs",
            declared_text,
            "declared.rs FRAMEWORK_DEPTH = 2",
        ),
        (
            root / "crates/packages/src/lib.rs",
            lib_text,
            "lib.rs re-exports FRAMEWORK_DEPTH",
        ),
        (
            root / "crates/packages/tests/identity.rs",
            identity_text,
            "identity.rs A-RL-3 cases",
        ),
    ]
    for old_file, opener, closer, leader in P1_SITES:
        plan.append(
            (
                root / forward(old_file),
                lambda t, o=opener, c=closer, lead=leader: preserved_text(
                    t, o, c, lead
                ),
                f"P-1 {old_file}: {opener}",
            )
        )
    return plan


def preflight(
    root: Path,
    reverse: bool,
    forward: Callable[[str], str],
    backward: Callable[[str], str],
) -> None:
    """Run every patch on the current text, in memory, before the move writes anything."""
    for path, transform, label in _plan(root, reverse, forward):
        source = root / backward(str(path.relative_to(root)))
        current = path if path.exists() else source
        if not current.exists():
            raise PatchError(f"{label}: {current.relative_to(root)} does not exist")
        transform(read(current))


def apply(root: Path, reverse: bool, forward: Callable[[str], str]) -> list[str]:
    done = []
    for path, transform, label in _plan(root, reverse, forward):
        text = read(path)
        patched = transform(text)
        if patched != text:
            write(path, patched)
            done.append(label)
    return done


def read(path: Path) -> str:
    """UTF-8, byte-exact line endings, undecodable bytes kept (red-team L-2)."""
    with open(path, encoding="utf-8", errors="surrogateescape", newline="") as handle:
        return handle.read()


def write(path: Path, text: str) -> None:
    with open(
        path, "w", encoding="utf-8", errors="surrogateescape", newline=""
    ) as handle:
        handle.write(text)
