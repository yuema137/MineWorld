#!/usr/bin/env python3
"""Repository relayout tool (repo-layout PR RL1, Option 1; DESIGN FROZEN 2026-11-27).

Design: .structured-coding/plans/repo-layout/pr-rl1-top-level-layout.md (§§1.4, 2.2, 2.5, 4, 6, 7).

    python3 scripts/relayout.py --move        git mv per the path map, then rewrite (idempotent)
    python3 scripts/relayout.py               rewrite references only (after a merge of the moved main)
    python3 scripts/relayout.py --check       exit 1 if a rewrite remains (V-2)
    python3 scripts/relayout.py --list        every site the rewrite would touch, by kind
    python3 scripts/relayout.py --exists      path literals valid before the move that resolve nowhere now (V-10)
    python3 scripts/relayout.py --links       relative Markdown links broken now (V-5; compare with base)
    python3 scripts/relayout.py --normalise-metadata FILE   cargo metadata, paths mapped back (V-1)
    python3 scripts/relayout.py --reverse [--move]          the inverse map (rollback)
    python3 scripts/relayout.py --self-test   positive and negative cases per K and P class
    --stage spike                             C2's map (renderer spike keep-set) instead of C1's

Rules (§2.2): K-1 repo-relative strings; K-2/K-4/K-5 relative literals re-resolved from the base they
are relative to (a crate's manifest directory beside CARGO_MANIFEST_DIR, a Godot project, the file);
K-3 Python segmented joins after a root expression; K-6 launcher prefix lists in named files; K-7 TOML
paths; K-8 `./launcher` mentions; K-9 the framework-root depth (Q-RL-8) as one reviewed patch.
Preserve (§2.5): P-1 marked ranges (`relayout: preserve-begin` … `preserve-end`, inserted by --move at
the known history-pinned sites); P-2 launcher names outside path contexts; P-3 docs/decisions/** and
CHANGELOG.md; P-4 words, not paths (a token is rewritten only when it named an existing path).
Plans (.structured-coding/plans/**) get Markdown link targets rewritten only (Q-RL-7 A).

Temporary: removed by a follow-up PR once no branch predates the move (§6).
"""

from __future__ import annotations

import argparse
import json
import os
import posixpath
import re
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

CRATES = ("contracts", "kernel", "persistence", "packages", "worldpack", "server", "authoring")
LAUNCHERS = ("mineworld-2d", "mineworld-slice", "mineworld-3d")

# Old → new, directories end in '/'. Order matters only for display.
C1_MAP: dict[str, str] = {
    **{f"{name}/": f"crates/{name}/" for name in CRATES},
    **{name: f"bin/{name}" for name in LAUNCHERS},
    "packaging/": "scripts/bundle/",
}
SPIKE_KEEP = ("FINDINGS.md", "README.md", "evidence/", "unreal/", "client-3d/main.gd")
C2_MAP: dict[str, str] = {f"spike/{p}": f"docs/history/renderer-spike/{p}" for p in SPIKE_KEEP}
SPIKE_DELETE = ("spike/server/", "spike/client-2d/", "spike/client-3d/project.godot",
                "spike/client-3d/main.tscn", "spike/client-3d/.gitignore", "spike/run.sh")

SKIP_FILES = ("CHANGELOG.md", "Cargo.lock", "uv.lock", "scripts/relayout.py")  # P-3, lock files, itself
SKIP_PREFIXES = ("docs/decisions/",)  # P-3
LINKS_ONLY_PREFIXES = (".structured-coding/plans/",)  # Q-RL-7 A
LAUNCHER_LIST_FILES = ("scripts/ci_changes.py", "scripts/check_client_rules.py",
                       "scripts/ci_removability.py", ".dockerignore")
TEXT_SUFFIXES = {".rs", ".py", ".gd", ".sh", ".md", ".toml", ".yml", ".yaml", ".json", ".txt", ".po",
                 ".stderr", ".in", ".hbs", ".cfg", ".ini", ".tscn", ".godot", ".html", ".js", ".ts",
                 ".cjs", ".mjs", ".css", ".ps1", ".bat", ".cmd", ".gitignore", ".dockerignore", ""}
PRESERVE_BEGIN = "relayout: preserve-begin"
PRESERVE_END = "relayout: preserve-end"
# P-1 sites: (file, line that opens the range, line that closes it, comment leader).
P1_SITES = (
    ("tests/acceptance/tests/precursor_vocabulary.rs", "const ALLOWED: &[Allowed] = &[", "];", "//"),
    ("tests/acceptance/tests/ac1_composability.rs", "fn the_allowed_set_is_arc_35_item_2() {", "}", "//"),
    # a synthetic `cargo metadata` fixture (`/r/persistence/…`) and the messages derived from it
    ("tests/acceptance/tests/ac1_composability.rs", "fn a_dev_edge_is_no_linked_path_but_is_still_a_dependent() {", "}", "//"),
)

PATHCHARS = r"[^\s\"'`)\]<>,;|(]"


@dataclass
class Layout:
    """A path map and the two views of the tree it relates."""

    mapping: dict[str, str]
    current: set[str] = field(default_factory=set)  # tracked files and their directories, now
    old: set[str] = field(default_factory=set)  # the same, read through the inverse map

    def forward(self, path: str) -> str:
        return _apply(path, self.mapping)

    def backward(self, path: str) -> str:
        return _apply(path, {new: old for old, new in self.mapping.items()})

    def moved(self, path: str) -> bool:
        """Whether `path` (a current path) lies at a destination of the map."""
        return self.backward(path) != path

    @classmethod
    def of(cls, files: list[str], mapping: dict[str, str]) -> Layout:
        layout = cls(mapping)
        layout.current = _with_dirs(files)
        layout.old = _with_dirs([layout.backward(f) for f in files])
        return layout


def _apply(path: str, mapping: dict[str, str]) -> str:
    for source, target in mapping.items():
        if source.endswith("/"):
            if path == source[:-1]:
                return target[:-1]
            if path.startswith(source):
                return target + path[len(source):]
        elif path == source:
            return target
    return path


def _with_dirs(files: list[str]) -> set[str]:
    out = {""}
    for f in files:
        out.add(f)
        parts = f.split("/")
        for i in range(1, len(parts)):
            out.add("/".join(parts[:i]))
    return out


def _clean(token: str) -> str:
    """A path token without trailing punctuation, glob tails, anchors or placeholders."""
    token = token.split("#")[0].split("?")[0]
    token = re.split(r"[*<{$]", token)[0]
    return token.rstrip(".:/").rstrip("/") if token not in ("", "/") else token


def _norm(path: str) -> str | None:
    joined = posixpath.normpath(path)
    if joined.startswith("..") or joined.startswith("/"):
        return None
    return "" if joined == "." else joined


@dataclass
class Edit:
    kind: str
    line: int
    before: str
    after: str


def _nearest(view: set[str], directory: str, marker: str) -> str | None:
    parts = directory.split("/") if directory else []
    for i in range(len(parts), -1, -1):
        candidate = "/".join(parts[:i])
        if posixpath.join(candidate, marker) in view:
            return candidate
    return None


def _bases(layout: Layout, old_file: str, text_window: str) -> list[str]:
    """The directories a relative literal in `old_file` may be relative to, most specific first."""
    directory = posixpath.dirname(old_file)
    if "CARGO_MANIFEST_DIR" in text_window:
        crate = _nearest(layout.old, directory, "Cargo.toml")
        return [crate] if crate is not None else []
    if old_file == ".cargo/config.toml":
        return [""]
    bases = []
    if old_file.endswith(".gd"):
        project = _nearest(layout.old, directory, "project.godot")
        if project is not None:
            bases.append(project)
    bases.append(directory)
    return bases


REL = re.compile(r"(?<![\w.])(?P<lead>(?<=[\"'])/)?(?P<dots>\.\.(?:/\.\.)*)(?P<rest>/" + PATHCHARS + r"*)?")


def _relative(layout: Layout, cur_file: str, line: str, window: str) -> list[tuple[str, str, str]]:
    """K-2/K-4/K-5: relative literals re-resolved from their base. (kind, before, after) per site."""
    out = []
    old_file = layout.backward(cur_file)
    file_moved = old_file != cur_file
    for match in REL.finditer(line):
        token = match.group(0)
        rel = token[1:] if match.group("lead") else token
        rest_clean = _clean(match.group("rest") or "")
        for base in _bases(layout, old_file, window):
            old_target = _norm(posixpath.join(base, match.group("dots") + rest_clean))
            if old_target is None or old_target not in layout.old:
                continue
            new_target = layout.forward(old_target)
            new_base = layout.forward(base)
            now = _norm(posixpath.join(new_base, match.group("dots") + rest_clean))
            if not file_moved and now is not None and now in layout.current and now == new_target:
                break  # still right
            if file_moved or now is None or now not in layout.current or now != new_target:
                new_rel = posixpath.relpath(new_target or ".", new_base or ".")
                tail = (match.group("rest") or "")[len(rest_clean):]
                replaced = ("/" if match.group("lead") else "") + new_rel + tail
                if replaced != token:
                    out.append(("K-2/4/5 relative", token, replaced))
            break
    return out


def _prefix_pattern(layout: Layout) -> re.Pattern[str]:
    names = sorted((s[:-1] for s in layout.mapping if s.endswith("/")), key=len, reverse=True)
    alternation = "|".join(re.escape(n) for n in names)
    return re.compile(r"(?:(?<![\w./\-$@:])|(?<=\$WORKSPACE/))(?P<dot>\./)?(?P<name>" + alternation
                      + r")/(?P<rest>" + PATHCHARS + r"*)")


def _prefix(layout: Layout, line: str, pattern: re.Pattern[str]) -> list[tuple[str, str, str]]:
    """K-1: a repo-relative path naming a moved directory, rewritten only if it named an existing path."""
    out = []
    for match in pattern.finditer(line):
        name, rest = match.group("name"), match.group("rest")
        cleaned = _clean(rest)
        old = f"{name}/{cleaned}".rstrip("/") if cleaned else name
        if old not in layout.old:
            continue
        new = layout.forward(f"{name}/")
        out.append(("K-1 repo-relative", match.group(0), (match.group("dot") or "") + new + rest))
    return out


def _segmented(layout: Layout, text: str) -> list[tuple[str, str, str]]:
    """K-3: `ROOT / "server"` (any root expression) → `ROOT / "crates" / "server"`."""
    out = []
    targets = {s.rstrip("/"): t.rstrip("/") for s, t in layout.mapping.items() if "/" not in s.rstrip("/")}
    if not targets:
        return out
    alternation = "|".join(re.escape(n) for n in targets)
    pattern = re.compile(r"(?P<root>\bROOT|\bREPOSITORY|parents\[\d\]|repository\(\))(?P<gap>\)?\s*/\s*)\"(?P<name>"
                         + alternation + r")\"")
    for match in pattern.finditer(text):
        name = match.group("name")
        new_parts = targets[name].split("/")
        if new_parts == [name]:
            continue
        gap = match.group("gap")
        separator = gap[gap.index("/"):] if "\n" in gap else " / "
        joined = separator.join(f'"{p}"' for p in new_parts)
        out.append(("K-3 segmented", match.group(0), match.group("root") + gap + joined))
    return out


def _launchers(layout: Layout, cur_file: str, line: str) -> list[tuple[str, str, str]]:
    """K-6 (named list files) and K-8 (`./launcher`); P-2 elsewhere."""
    out = []
    for source, target in layout.mapping.items():
        if source.endswith("/"):
            continue
        for match in re.finditer(r"(?<![\w/.-])\./" + re.escape(source) + r"(?![\w-])", line):
            out.append(("K-8 ./launcher", match.group(0), "./" + target))
        if layout.backward(cur_file) in LAUNCHER_LIST_FILES:
            if cur_file == ".dockerignore" or layout.backward(cur_file) == ".dockerignore":
                if line.strip() == source:
                    out.append(("K-6 dockerignore", line.strip(), target))
            else:
                for match in re.finditer(r"\"" + re.escape(source) + r"\"", line):
                    out.append(("K-6 launcher list", match.group(0), f'"{target}"'))
    return out


def _toml(layout: Layout, cur_file: str, line: str) -> list[tuple[str, str, str]]:
    """K-7: a TOML string that is exactly a moved directory (workspace members, path dependencies)."""
    out = []
    if not (cur_file.endswith("Cargo.toml") or cur_file == ".cargo/config.toml" or cur_file == "pyproject.toml"):
        return out
    directory = "" if cur_file == ".cargo/config.toml" else posixpath.dirname(layout.backward(cur_file))
    for match in re.finditer(r"\"(?P<value>[\w.\-/]+)\"", line):
        value = match.group("value")
        if value.startswith(".."):
            continue  # relative: handled by K-2
        old = _norm(posixpath.join(directory, value))
        if old is None or old not in layout.old or layout.forward(old) == old:
            continue
        if old in layout.current and not layout.moved(cur_file):
            continue
        new = posixpath.relpath(layout.forward(old), layout.forward(directory) or ".")
        if new != value:
            out.append(("K-7 toml", match.group(0), f'"{new}"'))
    return out


def _preserved_lines(lines: list[str]) -> set[int]:
    keep, inside = set(), False
    for index, line in enumerate(lines):
        if PRESERVE_BEGIN in line:
            inside = True
        if inside:
            keep.add(index)
        if PRESERVE_END in line:
            inside = False
    return keep


LINK = re.compile(r"\]\((?P<target>[^)\s]+)\)")


def rewrite_text(layout: Layout, cur_file: str, text: str) -> tuple[str, list[Edit]]:
    """Every rewrite of one file's text, and the edits made."""
    old_file = layout.backward(cur_file)
    if old_file in SKIP_FILES or old_file.startswith(SKIP_PREFIXES):
        return text, []
    links_only = old_file.startswith(LINKS_ONLY_PREFIXES)
    prefix = _prefix_pattern(layout)
    edits: list[Edit] = []
    if not links_only and cur_file.endswith(".py"):
        for kind, before, after in _segmented(layout, text):
            if before in text:
                text = text.replace(before, after, 1)
                edits.append(Edit(kind, text[: text.index(after)].count("\n") + 1, before, after))
    lines = text.split("\n")
    keep = _preserved_lines(lines)
    for index, line in enumerate(lines):
        if index in keep:
            continue
        window = "\n".join(lines[max(0, index - 3): index + 1])
        if links_only:
            sites = []
            for match in LINK.finditer(line):
                target = match.group("target")
                for kind, before, after in _relative(layout, cur_file, target, window):
                    sites.append((kind, f"]({target})", f"]({target.replace(before, after, 1)})"))
        else:
            sites = (_relative(layout, cur_file, line, window) + _launchers(layout, cur_file, line)
                     + _toml(layout, cur_file, line))
            if not (cur_file.endswith(".md") and posixpath.dirname(old_file)):
                sites += _prefix(layout, line, prefix)
            else:  # a Markdown file below the root: prose paths are repo-relative, link targets are not
                links = {m.span("target") for m in LINK.finditer(line)}
                for site in _prefix(layout, line, prefix):
                    position = line.find(site[1])
                    if not any(start <= position < end for start, end in links):
                        sites.append(site)
        new_line, seen = line, set()
        for kind, before, after in sites:
            if before == after or (before, after) in seen:
                continue
            seen.add((before, after))
            if kind == "K-6 dockerignore":
                new_line = after if new_line.strip() == before else new_line
            else:
                new_line = _replace_token(new_line, before, after)
            edits.append(Edit(kind, index + 1, before, after))
        lines[index] = new_line
    return "\n".join(lines), edits


def _replace_token(line: str, before: str, after: str) -> str:
    """Replace every whole-token occurrence of `before` in one pass (a replacement is never rescanned)."""
    if before[0] in "\"'/]":
        pattern = re.compile(re.escape(before))
    else:
        pattern = re.compile(r"(?:(?<![\w./-])|(?<=\$WORKSPACE/))" + re.escape(before))
    return pattern.sub(lambda _m: after, line)


# --- K-9 (Q-RL-8 A) and the launchers' root, as reviewed patches --------------------------------------

DEPTH_DOC_OLD = "/// The framework workspace's root, as this crate's own manifest directory without its last component."
DEPTH_DOC_NEW = ("/// The framework workspace's root, as this crate's own manifest directory without its last\n"
                 "/// [`FRAMEWORK_DEPTH`] components (`crates/packages`; `ARC-54` point 2, note of the relayout).")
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
TEST_OLD_START = "    let packages = \"/a/repo/packages\";"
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
    );"""


def patch_depth(root: Path) -> list[str]:
    """Q-RL-8 A (K-9): the framework root is two components up. Idempotent."""
    done = []
    declared = root / "crates/packages/src/declared.rs"
    if declared.exists():
        text = declared.read_text()
        if "FRAMEWORK_DEPTH" not in text:
            for old, new in ((DEPTH_DOC_OLD, DEPTH_DOC_NEW), (UNDER_DOC_OLD, UNDER_DOC_NEW),
                             (COMPILED_OLD, COMPILED_NEW)):
                if old not in text:
                    raise SystemExit(f"relayout: declared.rs no longer matches the design's K-9 site: {old[:60]!r}")
                text = text.replace(old, new)
            text = text.replace("const PACKAGES_DIR", DEPTH_CONST + "const PACKAGES_DIR", 1)
            declared.write_text(text)
            done.append("crates/packages/src/declared.rs (FRAMEWORK_DEPTH = 2)")
    lib = root / "crates/packages/src/lib.rs"
    if lib.exists():
        text = lib.read_text()
        if "compiled_under" in text and "FRAMEWORK_DEPTH" not in text:
            text = re.sub(r"(pub use declared::\{[^}]*?)compiled_under", r"\1FRAMEWORK_DEPTH, compiled_under", text, count=1)
            if "FRAMEWORK_DEPTH" in text:
                lib.write_text(text)
                done.append("crates/packages/src/lib.rs (re-export FRAMEWORK_DEPTH)")
    identity = root / "crates/packages/tests/identity.rs"
    if identity.exists():
        text = identity.read_text()
        if TEST_OLD_START in text:
            start = text.index(TEST_OLD_START)
            end = text.index("    let third = Package::declared", start)
            text = text[:start] + TEST_NEW + "\n" + text[end:]
            identity.write_text(text)
            done.append("crates/packages/tests/identity.rs (A-RL-3 cases at depth two)")
    return done


def patch_launchers(root: Path, reverse: bool) -> list[str]:
    done = []
    for name in LAUNCHERS:
        path = root / ("bin" if not reverse else "") / name
        if not path.exists():
            continue
        text = path.read_text()
        old, new = '"$(dirname "${BASH_SOURCE[0]}")" && pwd)"', '"$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"'
        if reverse:
            old, new = new, old
        if old in text:
            path.write_text(text.replace(old, new, 1))
            done.append(f"{path.relative_to(root)} (root is $here/..)")
    return done


def mark_preserved(root: Path, layout: Layout) -> list[str]:
    """P-1: wrap the history-pinned ranges in preserve markers. Idempotent."""
    done = []
    for old_file, opener, closer, leader in P1_SITES:
        path = root / layout.forward(old_file)
        if not path.exists():
            continue
        lines = path.read_text().split("\n")
        try:
            start = next(i for i, line in enumerate(lines) if line.strip() == opener.strip()
                         or line.lstrip().startswith(opener))
        except StopIteration:
            raise SystemExit(f"relayout: P-1 site moved: {old_file}: {opener!r}") from None
        if start > 0 and PRESERVE_BEGIN in lines[start - 1]:
            continue
        indent = lines[start][: len(lines[start]) - len(lines[start].lstrip())]
        end = next(i for i in range(start + 1, len(lines))
                   if lines[i] == indent + closer)
        lines.insert(end + 1, f"{indent}{leader} {PRESERVE_END}")
        lines.insert(start, f"{indent}{leader} {PRESERVE_BEGIN} — historical diff paths (repo-layout P-1)")
        path.write_text("\n".join(lines))
        done.append(str(path.relative_to(root)))
    return done


# --- the tree -------------------------------------------------------------------------------------------

def git(*args: str, root: Path = ROOT) -> str:
    return subprocess.run(["git", *args], cwd=root, check=True, capture_output=True, text=True).stdout


def tracked(root: Path) -> list[str]:
    return [p for p in git("ls-files", "-z", root=root).split("\0") if p]


def is_text(root: Path, path: str) -> bool:
    name = posixpath.basename(path)
    suffix = posixpath.splitext(name)[1]
    if suffix not in TEXT_SUFFIXES and not name.startswith("."):
        return False
    full = root / path
    try:
        return b"\0" not in full.read_bytes()[:8192]
    except (FileNotFoundError, IsADirectoryError):
        return False


def do_move(root: Path, mapping: dict[str, str], deletions: tuple[str, ...]) -> list[str]:
    done = []
    files = set(tracked(root))
    for source, target in mapping.items():
        bare_source, bare_target = source.rstrip("/"), target.rstrip("/")
        exists = any(f == bare_source or f.startswith(bare_source + "/") for f in files)
        if not exists:
            continue
        (root / bare_target).parent.mkdir(parents=True, exist_ok=True)
        git("mv", bare_source, bare_target, root=root)
        done.append(f"{bare_source} → {bare_target}")
    for path in deletions:
        if any(f == path.rstrip("/") or f.startswith(path) for f in files):
            git("rm", "-r", "-q", path.rstrip("/"), root=root)
            done.append(f"{path} deleted")
    return done


def run(root: Path, mapping: dict[str, str], write: bool) -> list[tuple[str, Edit]]:
    files = tracked(root)
    layout = Layout.of(files, mapping)
    found = []
    for path in files:
        if not is_text(root, path):
            continue
        full = root / path
        text = full.read_text(errors="surrogateescape")
        new, edits = rewrite_text(layout, path, text)
        found += [(path, e) for e in edits]
        if write and new != text:
            full.write_text(new, errors="surrogateescape")
    return found


def exists_check(root: Path, mapping: dict[str, str]) -> list[str]:
    """V-10: quoted repo-relative literals that named a path before the move and name nothing now."""
    files = tracked(root)
    layout = Layout.of(files, mapping)
    missing = []
    quoted = re.compile(r"[\"'](?P<p>[\w.\-]+(?:/[\w.\-]+)+)/?[\"']")
    for path in files:
        if not path.endswith((".rs", ".py", ".gd", ".sh", ".yml", ".yaml", ".toml")) and posixpath.basename(path) not in LAUNCHERS:
            continue
        old_path = layout.backward(path)
        if (not is_text(root, path) or old_path in SKIP_FILES
                or old_path.startswith(SKIP_PREFIXES + LINKS_ONLY_PREFIXES)):
            continue
        lines = (root / path).read_text(errors="surrogateescape").split("\n")
        keep = _preserved_lines(lines)
        for number, line in enumerate(lines, 1):
            if number - 1 in keep:
                continue
            for match in quoted.finditer(line):
                literal = match.group("p")
                if literal in layout.current or literal not in layout.old:
                    continue
                if layout.forward(literal) != literal:
                    missing.append(f"{path}:{number}: {literal} (now {layout.forward(literal)})")
    return missing


def broken_links(root: Path) -> list[str]:
    files = tracked(root)
    view = _with_dirs(files)
    out = []
    for path in files:
        if not path.endswith(".md"):
            continue
        text = (root / path).read_text(errors="surrogateescape")
        for match in LINK.finditer(text):
            target = match.group("target").split("#")[0]
            if not target or re.match(r"^[a-z]+:", target) or target.startswith("/"):
                continue
            resolved = _norm(posixpath.join(posixpath.dirname(path), target))
            if resolved is None or resolved.rstrip("/") not in view:
                out.append(f"{path}: {match.group('target')}")
    return out


def normalise_metadata(path: Path, mapping: dict[str, str]) -> str:
    """V-1: cargo metadata with every absolute path made repo-relative and mapped back to the old tree."""
    data = json.loads(path.read_text())
    root = data["workspace_root"].rstrip("/") + "/"
    inverse = {new: old for old, new in mapping.items()}

    def fix(value):
        if isinstance(value, str) and value.startswith(root):
            return "<root>/" + _apply(value[len(root):], inverse)
        if isinstance(value, str) and value.startswith("path+file://" + root):
            rest = value[len("path+file://" + root):]
            head, _, tail = rest.partition("#")
            return "path+file://<root>/" + _apply(head, inverse) + ("#" + tail if tail else "")
        if isinstance(value, str) and "(path+file://" + root in value:
            start = value.index("(path+file://" + root) + len("(path+file://" + root)
            end = value.index(")", start)
            return value[: start - len(root)] + "<root>/" + _apply(value[start:end], inverse) + value[end:]
        if isinstance(value, list):
            return [fix(v) for v in value]
        if isinstance(value, dict):
            return {k: fix(v) for k, v in value.items()}
        return value

    data = fix(data)
    data.pop("target_directory", None)
    data.pop("build_directory", None)
    if isinstance(data.get("packages"), list):
        data["packages"].sort(key=lambda p: p["id"])
    for key in ("workspace_members", "workspace_default_members"):
        if isinstance(data.get(key), list):
            data[key].sort()
    if data.get("resolve"):
        data["resolve"]["nodes"].sort(key=lambda n: n["id"])
    return json.dumps(data, indent=1, sort_keys=True)


# --- self-tests (§4: a positive and a negative case per K and P class, from the real sites) ------------

def self_test() -> int:
    files = [
        "crates/server/PROTOCOL.md", "crates/server/tests/frames/x.json", "crates/server/tests/traces/t.json",
        "crates/worldpack/Cargo.toml", "crates/worldpack/tests/social_cafe.rs", "worlds/social-cafe/world.yaml",
        "crates/packages/Cargo.toml", "crates/packages/tests/depiction.rs", "presentation/p/a.yaml",
        "crates/packages/tests/fixtures/depiction/a.json", "tools/cli/Cargo.toml", "tools/cli/tests/r.rs",
        "crates/authoring/attributes/Cargo.toml", "crates/authoring/attributes/tests/structure.rs",
        "crates/authoring/src/section.rs", "crates/kernel/src/lib.rs", "crates/kernel/Cargo.toml",
        "crates/contracts/Cargo.toml", "scripts/bundle/PLAY.txt", "scripts/package.py", "scripts/ci_changes.py",
        "bin/mineworld-slice", "bin/mineworld-2d", "README.md", "docs/guide/06.md", "Cargo.toml",
        ".cargo/config.toml", "clients/3d-spike/project.godot", "clients/3d-spike/scripts/checks/d.gd",
        "sdk/python/tests/scripted.py", "docs/decisions/ARC-1.md", ".structured-coding/plans/p.md",
        "systems/installed/src/lib.rs", "tests/acceptance/tests/precursor_vocabulary.rs", ".dockerignore",
        "docs/X.md", "crates/server/README.md",
    ]
    layout = Layout.of(files, C1_MAP)
    cases = [
        # (file, before, after) — after == before is a negative case
        ("README.md", "see server/PROTOCOL.md", "see crates/server/PROTOCOL.md"),  # K-1
        ("README.md", "the server/client split", "the server/client split"),  # P-4: not a path
        ("README.md", "systems/installed/src/lib.rs", "systems/installed/src/lib.rs"),  # P-4
        ("docs/X.md", "a [link](../server/PROTOCOL.md)", "a [link](../crates/server/PROTOCOL.md)"),  # K-1 link
        ("docs/X.md", "prose server/PROTOCOL.md", "prose crates/server/PROTOCOL.md"),
        ("crates/server/README.md", "[x](../docs/X.md)", "[x](../../docs/X.md)"),  # moved file's link
        ("crates/server/README.md", "[`../docs/X.md`](../docs/X.md)",
         "[`../../docs/X.md`](../../docs/X.md)"),  # one token twice on a line
        ("crates/worldpack/tests/social_cafe.rs",
         'const PACK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../worlds/social-cafe");',
         'const PACK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/social-cafe");'),  # K-2
        ("crates/packages/tests/depiction.rs", 'let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");',
         'let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");'),  # K-2 depth-only
        ("crates/packages/tests/depiction.rs",
         'Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/depiction")',
         'Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/depiction")'),  # inside the crate
        ("crates/authoring/attributes/tests/structure.rs",
         'const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");',
         'const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");'),
        ("tools/cli/tests/r.rs", 'concat!(env!("CARGO_MANIFEST_DIR"), "/../../server/tests/traces/t.json")',
         'concat!(env!("CARGO_MANIFEST_DIR"), "/../../crates/server/tests/traces/t.json")'),  # K-4
        ("tools/cli/tests/r.rs", 'repository("packages/tests/fixtures/depiction")',
         'repository("crates/packages/tests/fixtures/depiction")'),  # K-4
        ("clients/3d-spike/scripts/checks/d.gd", 'const DEFAULT_CORPUS := "../../packages/tests/fixtures/depiction"',
         'const DEFAULT_CORPUS := "../../crates/packages/tests/fixtures/depiction"'),  # K-5
        ("sdk/python/tests/scripted.py", 'FRAMES = Path(__file__).resolve().parents[3] / "server" / "tests"',
         'FRAMES = Path(__file__).resolve().parents[3] / "crates" / "server" / "tests"'),  # K-3
        ("scripts/package.py", 'PACKAGING = ROOT / "packaging"', 'PACKAGING = ROOT / "scripts" / "bundle"'),
        ("scripts/package.py", 'Client("2d", "clients/2d", "mineworld-2d", "res://")',
         'Client("2d", "clients/2d", "mineworld-2d", "res://")'),  # P-2
        ("scripts/ci_changes.py", 'CLIENT_FILES = {"mineworld-2d", "mineworld-slice"}',
         'CLIENT_FILES = {"bin/mineworld-2d", "bin/mineworld-slice"}'),  # K-6
        ("README.md", "run ./mineworld-2d --seat visitor", "run ./bin/mineworld-2d --seat visitor"),  # K-8
        ("README.md", "the [mineworld-2d] log prefix", "the [mineworld-2d] log prefix"),  # P-2
        (".dockerignore", "mineworld-slice", "bin/mineworld-slice"),
        ("Cargo.toml", 'members = ["kernel", "systems/*"]', 'members = ["crates/kernel", "systems/*"]'),  # K-7
        ("crates/kernel/Cargo.toml", 'mineworld-contracts = { path = "../contracts" }',
         'mineworld-contracts = { path = "../contracts" }'),
        ("crates/authoring/src/section.rs", "$WORKSPACE/authoring/src/section.rs",
         "$WORKSPACE/crates/authoring/src/section.rs"),  # K-7 trybuild stderr
        ("docs/decisions/ARC-1.md", "see server/PROTOCOL.md", "see server/PROTOCOL.md"),  # P-3
        (".structured-coding/plans/p.md", "ran server/PROTOCOL.md [l](../../server/PROTOCOL.md)",
         "ran server/PROTOCOL.md [l](../../crates/server/PROTOCOL.md)"),  # Q-RL-7: links only
        ("tests/acceptance/tests/precursor_vocabulary.rs",
         f'// {PRESERVE_BEGIN}\n    path: "authoring/src/section.rs",\n// {PRESERVE_END}',
         f'// {PRESERVE_BEGIN}\n    path: "authoring/src/section.rs",\n// {PRESERVE_END}'),  # P-1
        ("README.md", "https://github.com/o/r/blob/main/server/PROTOCOL.md",
         "https://github.com/o/r/blob/main/server/PROTOCOL.md"),  # P-4: URL path
    ]
    failures = 0
    for file, before, expected in cases:
        after, _ = rewrite_text(layout, file, before)
        again, _ = rewrite_text(layout, file, after)
        if after != expected or again != after:
            failures += 1
            print(f"FAIL {file}: {before!r}\n  got      {after!r}\n  expected {expected!r}\n  again    {again!r}")
    print(f"relayout self-test: {len(cases) - failures}/{len(cases)} cases pass (idempotence checked)")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--move", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--exists", action="store_true")
    parser.add_argument("--links", action="store_true")
    parser.add_argument("--normalise-metadata", type=Path)
    parser.add_argument("--reverse", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--stage", choices=("c1", "spike"), default="c1")
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args()
    mapping = C1_MAP if args.stage == "c1" else C2_MAP
    deletions = () if args.stage == "c1" else SPIKE_DELETE
    if args.reverse:
        mapping, deletions = {new: old for old, new in mapping.items()}, ()
    root = args.root.resolve()
    if args.self_test:
        return self_test()
    if args.normalise_metadata:
        print(normalise_metadata(args.normalise_metadata, mapping))
        return 0
    if args.links:
        broken = broken_links(root)
        print("\n".join(broken))
        print(f"relayout --links: {len(broken)} relative Markdown links broken", file=sys.stderr)
        return 0
    if args.exists:
        missing = exists_check(root, mapping)
        print("\n".join(missing))
        print(f"relayout --exists: {len(missing)} literals resolve nowhere", file=sys.stderr)
        return 1 if missing else 0
    if args.check or args.list:
        found = run(root, mapping, write=False)
        if args.list:
            for path, edit in found:
                print(f"{edit.kind}\t{path}:{edit.line}\t{edit.before}\t→ {edit.after}")
        kinds: dict[str, int] = {}
        for _, edit in found:
            kinds[edit.kind] = kinds.get(edit.kind, 0) + 1
        print(f"relayout: {len(found)} rewrites remain {kinds}", file=sys.stderr)
        return 1 if (args.check and found) else 0
    if args.move:
        for line in do_move(root, mapping, deletions):
            print(f"moved: {line}")
        if args.stage == "c1":
            for line in patch_launchers(root, args.reverse):
                print(f"patched: {line}")
            if not args.reverse:
                for line in mark_preserved(root, Layout.of(tracked(root), mapping)):
                    print(f"preserve markers: {line}")
    found = run(root, mapping, write=True)
    if args.stage == "c1" and not args.reverse:
        for line in patch_depth(root):
            print(f"patched: {line}")
    print(f"relayout: {len(found)} references rewritten", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
