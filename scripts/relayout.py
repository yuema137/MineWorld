#!/usr/bin/env python3
"""Repository relayout tool (repo-layout PR RL1, Option 1; DESIGN FROZEN 2026-11-27).

Design: .structured-coding/plans/repo-layout/pr-rl1-top-level-layout.md (§§1.4, 2.2, 2.5, 4, 6, 7).

    python3 scripts/relayout.py --move        git mv per the path map, the reviewed patches, then rewrite
    python3 scripts/relayout.py               rewrite references only (a branch merged with the moved main)
    python3 scripts/relayout.py --check       exit 1 if a rewrite remains (V-2)
    python3 scripts/relayout.py --list        every site the rewrite would touch, by kind
    python3 scripts/relayout.py --exists      literals that named a path before the move and name nothing
                                              now, single-segment folder lists included (V-10)
    python3 scripts/relayout.py --links       relative Markdown links broken now (V-5; compare with base)
    python3 scripts/relayout.py --normalise-metadata FILE   cargo metadata, paths mapped back (V-1)
    python3 scripts/relayout.py --reverse [--move]          the inverse map (rollback)
    python3 scripts/relayout.py --self-test   cases per K and P class (scripts/relayout_selftest.py)
    --stage spike                             C2's map (renderer spike keep-set) instead of C1's
    --allow-dirty                             run on a tree with uncommitted changes (not recommended)

Guards (red-team M-1, L-7): every writing mode refuses a dirty tree, so a failure is undone with
`git reset --hard` and `git clean -fd`. Rewriting, `--check` and `--exists` refuse a tree that is not
moved yet (a source of the map still tracked, or a destination missing). `--move` refuses a partly moved
tree (a source and its destination both tracked), and runs every reviewed patch in memory first
(`relayout_patches.preflight`), so it never stops half way.

Rules (§2.2): K-1 repo-relative strings (with a `:line` or `::item` suffix); K-2/K-4/K-5 relative literals
re-resolved from the directory they are relative to (a crate's manifest directory beside
CARGO_MANIFEST_DIR, a Godot project, the file); K-3 Python segmented joins after a root expression
(single- or multi-line, forward and reverse); K-6 launcher prefix lists in named files; K-7 TOML paths;
K-8 `./launcher` mentions; K-11 lists of top-level folder names (`["kernel", "contracts"]`); the hand-fix
sites the review named (HAND_SITES). K-9 (Q-RL-8) and the launchers' root are reviewed patches
(relayout_patches.py).
Preserve (§2.5): P-1 marked ranges (`relayout: preserve-begin` … `preserve-end`, inserted by --move) and
PRESERVE_LINES; P-2 launcher names outside path contexts; P-3 docs/decisions/** and CHANGELOG.md; P-4
words, not paths (a token is rewritten only when it named an existing path).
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

import relayout_patches as patches
from relayout_patches import PRESERVE_BEGIN, PRESERVE_END, read, write

ROOT = Path(__file__).resolve().parent.parent

CRATES = (
    "contracts",
    "kernel",
    "persistence",
    "packages",
    "worldpack",
    "server",
    "authoring",
)
LAUNCHERS = ("mineworld-2d", "mineworld-slice", "mineworld-3d")

# Old → new, directories end in '/'. Order matters only for display.
C1_MAP: dict[str, str] = {
    **{f"{name}/": f"crates/{name}/" for name in CRATES},
    **{name: f"bin/{name}" for name in LAUNCHERS},
    "packaging/": "scripts/bundle/",
}
SPIKE_KEEP = ("FINDINGS.md", "README.md", "evidence/", "unreal/", "client-3d/main.gd")
C2_MAP: dict[str, str] = {
    f"spike/{p}": f"docs/history/renderer-spike/{p}" for p in SPIKE_KEEP
}
SPIKE_DELETE = (
    "spike/server/",
    "spike/client-2d/",
    "spike/client-3d/project.godot",
    "spike/client-3d/main.tscn",
    "spike/client-3d/.gitignore",
    "spike/run.sh",
)

TOOL_FILES = (
    "scripts/relayout.py",
    "scripts/relayout_patches.py",
    "scripts/relayout_selftest.py",
)
SKIP_FILES = (
    "CHANGELOG.md",
    "Cargo.lock",
    "uv.lock",
    *TOOL_FILES,
)  # P-3, lock files, the tool
SKIP_PREFIXES = ("docs/decisions/",)  # P-3
LINKS_ONLY_PREFIXES = (".structured-coding/plans/",)  # Q-RL-7 A
LAUNCHER_LIST_FILES = (
    "scripts/ci_changes.py",
    "scripts/check_client_rules.py",
    "scripts/ci_removability.py",
    ".dockerignore",
)
# P-1 by line (L-5): a recorded provenance statement about the old tree stays as written.
PRESERVE_LINES = (
    ("clients/agent/tests/fixtures/SOURCE.md", "whose `server/`, `systems/`"),
)
# Sites the review named that no rule can tell from a word (L-8): (old file, old line, new line).
HAND_SITES = (
    (
        "docs/HUMAN_REVIEW_QUEUE.md",
        "mineworld-2d      # as the visitor",
        "bin/mineworld-2d  # as the visitor",
    ),
    (
        "docs/HUMAN_REVIEW_QUEUE.md",
        "mineworld-3d      # as the visitor",
        "bin/mineworld-3d  # as the visitor",
    ),
)
TEXT_SUFFIXES = {
    ".rs",
    ".py",
    ".gd",
    ".sh",
    ".md",
    ".toml",
    ".yml",
    ".yaml",
    ".json",
    ".txt",
    ".po",
    ".stderr",
    ".in",
    ".hbs",
    ".cfg",
    ".ini",
    ".tscn",
    ".godot",
    ".html",
    ".js",
    ".ts",
    ".cjs",
    ".mjs",
    ".css",
    ".ps1",
    ".bat",
    ".cmd",
    ".gitignore",
    ".dockerignore",
    "",
}
CODE_SUFFIXES = (".rs", ".py", ".gd", ".sh")
PATHCHARS = r"[^\s\"'`)\]<>,;|(]"


@dataclass
class Layout:
    """A path map and the two views of the tree it relates."""

    mapping: dict[str, str]
    current: set[str] = field(
        default_factory=set
    )  # tracked files and their directories, now
    old: set[str] = field(default_factory=set)  # the same, read through the inverse map
    _folders: set[str] | None = None

    def forward(self, path: str) -> str:
        return _apply(path, self.mapping)

    def backward(self, path: str) -> str:
        return _apply(path, {new: old for old, new in self.mapping.items()})

    def moved(self, path: str) -> bool:
        """Whether `path` (a current path) lies at a destination of the map."""
        return self.backward(path) != path

    def folders(self) -> set[str]:
        """Every folder of the old tree (computed once)."""
        if self._folders is None:
            self._folders = {posixpath.dirname(p) for p in self.old if p} - {""}
        return self._folders

    def is_c1(self) -> tuple[bool, bool]:
        """(this is C1's map, it is the inverse)."""
        return "kernel/" in self.mapping, "crates/kernel/" in self.mapping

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
                return target + path[len(source) :]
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


SUFFIX = re.compile(r"(?:::[\w:]+|:\d[\d\-–,]*|:[A-Za-z_]\w*)$")


def _clean(token: str) -> str:
    """A path token without anchors, glob tails, placeholders, a `:line`/`::item` suffix (M-2) or
    trailing punctuation."""
    token = token.split("#")[0].split("?")[0]
    token = re.split(r"[*<{$]", token)[0]
    previous = None
    while previous != token:
        previous = token
        token = token.rstrip(".,")
        token = SUFFIX.sub("", token)
    return token.rstrip(".:/").rstrip("/") if token not in ("", "/") else token


def _norm(path: str) -> str | None:
    joined = posixpath.normpath(path)
    if joined.startswith(("..", "/")):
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


REL = re.compile(
    r"(?<![\w.])(?P<lead>(?<=[\"'])/)?(?P<dots>\.\.(?:/\.\.)*)(?P<rest>/"
    + PATHCHARS
    + r"*)?"
)


def _relative(
    layout: Layout, cur_file: str, line: str, window: str
) -> list[tuple[str, str, str]]:
    """K-2/K-4/K-5: relative literals re-resolved from their base. (kind, before, after) per site."""
    out = []
    old_file = layout.backward(cur_file)
    file_moved = old_file != cur_file
    for match in REL.finditer(line):
        token = match.group(0)
        rest_clean = _clean(match.group("rest") or "")
        for base in _bases(layout, old_file, window):
            old_target = _norm(posixpath.join(base, match.group("dots") + rest_clean))
            if old_target is None or old_target not in layout.old:
                continue
            new_target = layout.forward(old_target)
            new_base = layout.forward(base)
            now = _norm(posixpath.join(new_base, match.group("dots") + rest_clean))
            if (
                not file_moved
                and now is not None
                and now in layout.current
                and now == new_target
            ):
                break  # still right
            new_rel = posixpath.relpath(new_target or ".", new_base or ".")
            tail = (match.group("rest") or "")[len(rest_clean) :]
            replaced = ("/" if match.group("lead") else "") + new_rel + tail
            if replaced != token:
                out.append(("K-2/4/5 relative", token, replaced))
            break
    return out


def _prefix_pattern(layout: Layout) -> re.Pattern[str]:
    names = sorted(
        (s[:-1] for s in layout.mapping if s.endswith("/")), key=len, reverse=True
    )
    alternation = "|".join(re.escape(n) for n in names)
    return re.compile(
        r"(?:(?<![\w./\-$@:])|(?<=\$WORKSPACE/))(?P<dot>\./)?(?P<name>"
        + alternation
        + r")/(?P<rest>"
        + PATHCHARS
        + r"*)"
    )


def _prefix(
    layout: Layout, line: str, pattern: re.Pattern[str]
) -> list[tuple[str, str, str]]:
    """K-1: a repo-relative path naming a moved directory, rewritten only if it named an existing path."""
    out = []
    for match in pattern.finditer(line):
        name, rest = match.group("name"), match.group("rest")
        cleaned = _clean(rest)
        old = f"{name}/{cleaned}".rstrip("/") if cleaned else name
        if old not in layout.old:
            continue
        new = layout.forward(f"{name}/")
        out.append(
            (
                "K-1 repo-relative",
                match.group(0),
                (match.group("dot") or "") + new + rest,
            )
        )
    return out


ROOT_EXPRESSION = (
    r"(?P<root>\bROOT|\bREPOSITORY|parents\[\d\]|repository\(\))(?P<gap>\)?\s*/\s*)"
)


def _segmented(layout: Layout, text: str) -> list[tuple[str, str, str]]:
    """K-3: `ROOT / "server"` (any root expression, any layout of the `/`s) → `ROOT / "crates" / "server"`,
    and back under the inverse map (M-3)."""
    out = []
    for source, target in layout.mapping.items():
        old_parts, new_parts = (
            source.rstrip("/").split("/"),
            target.rstrip("/").split("/"),
        )
        if old_parts == new_parts:
            continue
        body = f'"{re.escape(old_parts[0])}"'
        for index, part in enumerate(old_parts[1:], 1):
            body += rf"(?P<sep{index}>\s*/\s*)" + f'"{re.escape(part)}"'
        pattern = re.compile(ROOT_EXPRESSION + body)
        for match in pattern.finditer(text):
            gap = match.group("gap")
            separator = next(
                (match.group(f"sep{i}") for i in range(1, len(old_parts))), None
            )
            if separator is None:
                separator = gap.removeprefix(")")
            joined = separator.join(f'"{p}"' for p in new_parts)
            out.append(
                ("K-3 segmented", match.group(0), match.group("root") + gap + joined)
            )
    return out


def _launchers(layout: Layout, cur_file: str, line: str) -> list[tuple[str, str, str]]:
    """K-6 (named list files) and K-8 (`./launcher`); P-2 elsewhere."""
    out = []
    for source, target in layout.mapping.items():
        if source.endswith("/"):
            continue
        for match in re.finditer(
            r"(?<![\w/.-])\./" + re.escape(source) + r"(?![\w-])", line
        ):
            out.append(("K-8 ./launcher", match.group(0), "./" + target))
        if layout.backward(cur_file) in LAUNCHER_LIST_FILES:
            if layout.backward(cur_file) == ".dockerignore":
                if line.strip() == source:
                    out.append(("K-6 dockerignore", line.strip(), target))
            else:
                for match in re.finditer(r"\"" + re.escape(source) + r"\"", line):
                    out.append(("K-6 launcher list", match.group(0), f'"{target}"'))
    return out


def _toml(layout: Layout, cur_file: str, line: str) -> list[tuple[str, str, str]]:
    """K-7: a TOML string that is exactly a moved directory (workspace members, path dependencies)."""
    out = []
    if not (
        cur_file.endswith("Cargo.toml")
        or cur_file == ".cargo/config.toml"
        or cur_file == "pyproject.toml"
    ):
        return out
    directory = (
        ""
        if cur_file == ".cargo/config.toml"
        else posixpath.dirname(layout.backward(cur_file))
    )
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


QUOTED_WORD = re.compile(r"\"(?P<w>[\w.\-]+(?:/[\w.\-]+)*)\"")


def _folder_list(layout: Layout, line: str) -> list[tuple[str, str, str]]:
    """K-11 (H-1): a code line whose quoted strings are two or more folder names of the tree, at least one
    moved, as scan roots are (`for crate_dir in ["kernel", "contracts"]`, `tracked(&["systems", …,
    "server"])`). A single quoted name (`"server"`, the subcommand) is a word, never rewritten here;
    --exists reports it when it sits in a path context."""
    words = [m.group("w") for m in QUOTED_WORD.finditer(line)]
    folders = layout.folders()
    named = [w for w in words if w in folders]
    if len(named) < 2 or len(named) != len(words):
        return []
    out = []
    for word in named:
        new = layout.forward(word)
        if new != word:
            out.append(("K-11 folder list", f'"{word}"', f'"{new}"'))
    return out


def _hand_sites(layout: Layout, cur_file: str, line: str) -> list[tuple[str, str, str]]:
    out = []
    forward, reverse = layout.is_c1()
    if not (forward or reverse):
        return out
    for old_file, before, after in HAND_SITES:
        if layout.backward(cur_file) != old_file and cur_file != old_file:
            continue
        if reverse:
            before, after = after, before
        if line.startswith(before):
            out.append(("hand-fix", before, after))
    return out


def _preserved_lines(lines: list[str], old_file: str = "") -> set[int]:
    keep, inside = set(), False
    pinned = [text for file, text in PRESERVE_LINES if file == old_file]
    for index, line in enumerate(lines):
        if PRESERVE_BEGIN in line:
            inside = True
        if inside or any(text in line for text in pinned):
            keep.add(index)
        if PRESERVE_END in line:
            inside = False
    return keep


LINK = re.compile(r"\]\((?P<target>[^)\s]+)\)")


def _line_sites(
    layout: Layout,
    cur_file: str,
    old_file: str,
    line: str,
    window: str,
    prefix: re.Pattern[str],
) -> list[tuple[str, str, str]]:
    if old_file.startswith(LINKS_ONLY_PREFIXES):
        sites = []
        for match in LINK.finditer(line):
            target = match.group("target")
            for kind, before, after in _relative(layout, cur_file, target, window):
                sites.append(
                    (kind, f"]({target})", f"]({target.replace(before, after, 1)})")
                )
        return sites
    sites = (
        _hand_sites(layout, cur_file, line)
        + _relative(layout, cur_file, line, window)
        + _launchers(layout, cur_file, line)
        + _toml(layout, cur_file, line)
    )
    if cur_file.endswith(CODE_SUFFIXES):
        sites += _folder_list(layout, line)
    if not (cur_file.endswith(".md") and posixpath.dirname(old_file)):
        return sites + _prefix(layout, line, prefix)
    # a Markdown file below the root: prose paths are repo-relative, link targets are not
    links = {m.span("target") for m in LINK.finditer(line)}
    for site in _prefix(layout, line, prefix):
        position = line.find(site[1])
        if not any(start <= position < end for start, end in links):
            sites.append(site)
    return sites


def rewrite_text(layout: Layout, cur_file: str, text: str) -> tuple[str, list[Edit]]:
    """Every rewrite of one file's text, and the edits made."""
    old_file = layout.backward(cur_file)
    if (
        old_file in SKIP_FILES
        or cur_file in SKIP_FILES
        or old_file.startswith(SKIP_PREFIXES)
    ):
        return text, []
    prefix = _prefix_pattern(layout)
    edits: list[Edit] = []
    if not old_file.startswith(LINKS_ONLY_PREFIXES) and cur_file.endswith(".py"):
        for kind, before, after in _segmented(layout, text):
            if before in text:
                at = text.index(before)
                text = text[:at] + after + text[at + len(before) :]
                edits.append(Edit(kind, text[:at].count("\n") + 1, before, after))
    lines = text.split("\n")
    keep = _preserved_lines(lines, old_file)
    for index, line in enumerate(lines):
        if index in keep:
            continue
        window = "\n".join(lines[max(0, index - 3) : index + 1])
        new_line, seen = line, set()
        for kind, before, after in _line_sites(
            layout, cur_file, old_file, line, window, prefix
        ):
            if before == after or (before, after) in seen:
                continue
            seen.add((before, after))
            if kind == "K-6 dockerignore":
                new_line = after if new_line.strip() == before else new_line
            elif kind == "hand-fix":
                new_line = after + new_line[len(before) :]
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


# --- V-10: what resolved before and resolves nowhere now -------------------------------------------------

QUOTED_PATH = re.compile(r"[\"'](?P<p>[\w.\-]+(?:/[\w.\-]+)+)/?[\"']")
# The scan-root forms of H-1: a repository-root expression, a directory walk or a git file list.
PATH_CONTEXT = re.compile(
    r"\bROOT\b|\bREPOSITORY\b|parents\[\d\]|read_dir|ls-files|\btracked\(|\bcrate_dir\b|\bsources\("
)


def missing_in(layout: Layout, path: str, text: str) -> list[str]:
    """V-10 for one file: quoted multi-segment literals that named a path before the move and name
    nothing now, and (H-1) quoted single-segment names of a moved folder on a line with a path context."""
    old_path = layout.backward(path)
    if (
        old_path in SKIP_FILES
        or path in SKIP_FILES
        or old_path.startswith(SKIP_PREFIXES + LINKS_ONLY_PREFIXES)
    ):
        return []
    moved_names = {s.rstrip("/") for s in layout.mapping if "/" not in s.rstrip("/")}
    lines = text.split("\n")
    keep = _preserved_lines(lines, old_path)
    out = []
    for number, line in enumerate(lines, 1):
        if number - 1 in keep:
            continue
        for match in QUOTED_PATH.finditer(line):
            literal = match.group("p")
            if (
                literal not in layout.current
                and literal in layout.old
                and layout.forward(literal) != literal
            ):
                out.append(
                    f"{path}:{number}: {literal} (now {layout.forward(literal)})"
                )
        if PATH_CONTEXT.search(line):
            for match in QUOTED_WORD.finditer(line):
                word = match.group("w")
                if (
                    word in moved_names
                    and word not in layout.current
                    and not _already(line, layout.forward(word))
                ):
                    out.append(
                        f"{path}:{number}: folder name {word!r} in a path context (now {layout.forward(word)})"
                    )
    return out


def _already(line: str, new: str) -> bool:
    """Whether `line` already names `new`, whole (`"crates/server"`) or as joined segments
    (`"crates" / "server"`)."""
    parts = new.split("/")
    joined = r"\s*/\s*".join(f'"{re.escape(p)}"' for p in parts)
    return f'"{new}"' in line or re.search(joined, line) is not None


# --- the tree -------------------------------------------------------------------------------------------


def git(*args: str, root: Path = ROOT) -> str:
    return subprocess.run(
        ["git", *args], cwd=root, check=True, capture_output=True, text=True
    ).stdout


def tracked(root: Path) -> list[str]:
    return [p for p in git("ls-files", "-z", root=root).split("\0") if p]


def is_text(root: Path, path: str) -> bool:
    name = posixpath.basename(path)
    suffix = posixpath.splitext(name)[1]
    if suffix not in TEXT_SUFFIXES and not name.startswith("."):
        return False
    full = root / path
    if os.path.islink(full):  # L-3: a link is never read or written through
        return False
    try:
        return b"\0" not in full.read_bytes()[:8192]
    except (FileNotFoundError, IsADirectoryError):
        return False


def _present(files: set[str], path: str) -> bool:
    bare = path.rstrip("/")
    return bare in files or any(f.startswith(bare + "/") for f in files)


def state(root: Path, mapping: dict[str, str]) -> str:
    """`unmoved`, `moved`, or `partial` (a source and its destination both tracked, L-7)."""
    files = set(tracked(root))
    sources = [s for s in mapping if _present(files, s)]
    targets = [t for t in mapping.values() if _present(files, t)]
    if any(_present(files, s) and _present(files, mapping[s]) for s in mapping):
        return "partial"
    if sources:
        return "unmoved" if not targets else "partial"
    return "moved" if len(targets) == len(mapping) else "partial"


def clean(root: Path) -> bool:
    return git("status", "--porcelain", root=root).strip() == ""


def do_move(
    root: Path, mapping: dict[str, str], deletions: tuple[str, ...]
) -> list[str]:
    done = []
    files = set(tracked(root))
    for source, target in mapping.items():
        bare_source, bare_target = source.rstrip("/"), target.rstrip("/")
        if not _present(files, bare_source):
            continue
        (root / bare_target).parent.mkdir(parents=True, exist_ok=True)
        git("mv", bare_source, bare_target, root=root)
        done.append(f"{bare_source} → {bare_target}")
    for path in deletions:
        if _present(files, path):
            git("rm", "-r", "-q", path.rstrip("/"), root=root)
            done.append(f"{path} deleted")
    return done


def run(root: Path, mapping: dict[str, str], write_out: bool) -> list[tuple[str, Edit]]:
    files = tracked(root)
    layout = Layout.of(files, mapping)
    found = []
    for path in files:
        if not is_text(root, path):
            continue
        text = read(root / path)
        new, edits = rewrite_text(layout, path, text)
        found += [(path, e) for e in edits]
        if write_out and new != text:
            write(root / path, new)
    return found


def exists_check(root: Path, mapping: dict[str, str]) -> list[str]:
    files = tracked(root)
    layout = Layout.of(files, mapping)
    missing = []
    for path in files:
        if (
            not path.endswith((*CODE_SUFFIXES, ".yml", ".yaml", ".toml"))
            and posixpath.basename(path) not in LAUNCHERS
        ):
            continue
        if is_text(root, path):
            missing += missing_in(layout, path, read(root / path))
    return missing


def broken_links(root: Path) -> list[str]:
    files = tracked(root)
    view = _with_dirs(files)
    out = []
    for path in files:
        if not path.endswith(".md") or not is_text(root, path):
            continue
        for match in LINK.finditer(read(root / path)):
            target = match.group("target").split("#")[0]
            if not target or re.match(r"^[a-z]+:", target) or target.startswith("/"):
                continue
            resolved = _norm(posixpath.join(posixpath.dirname(path), target))
            if resolved is None or resolved.rstrip("/") not in view:
                out.append(f"{path}: {match.group('target')}")
    return out


def normalise_metadata(path: Path, mapping: dict[str, str]) -> str:
    """V-1: cargo metadata with every absolute path made repo-relative and mapped back to the old tree."""
    data = json.loads(read(path))
    root = data["workspace_root"].rstrip("/") + "/"
    inverse = {new: old for old, new in mapping.items()}

    def fix(value):
        if isinstance(value, str) and value.rstrip("/") + "/" == root:
            return "<root>"  # L-4
        if isinstance(value, str) and value.startswith(root):
            return "<root>/" + _apply(value[len(root) :], inverse)
        if isinstance(value, str) and value.startswith("path+file://" + root):
            rest = value[len("path+file://" + root) :]
            head, _, tail = rest.partition("#")
            return (
                "path+file://<root>/"
                + _apply(head, inverse)
                + ("#" + tail if tail else "")
            )
        if isinstance(value, str) and "(path+file://" + root in value:
            start = value.index("(path+file://" + root) + len("(path+file://" + root)
            end = value.index(")", start)
            return (
                value[: start - len(root)]
                + "<root>/"
                + _apply(value[start:end], inverse)
                + value[end:]
            )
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


def _refuse(message: str) -> int:
    print(f"relayout: {message}", file=sys.stderr)
    return 2


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    for flag in (
        "--move",
        "--check",
        "--list",
        "--exists",
        "--links",
        "--reverse",
        "--self-test",
        "--allow-dirty",
    ):
        parser.add_argument(flag, action="store_true")
    parser.add_argument("--normalise-metadata", type=Path)
    parser.add_argument("--stage", choices=("c1", "spike"), default="c1")
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args()
    mapping = C1_MAP if args.stage == "c1" else C2_MAP
    deletions = () if args.stage == "c1" else SPIKE_DELETE
    if args.reverse:
        mapping, deletions = {new: old for old, new in mapping.items()}, ()
    root = args.root.resolve()
    if args.self_test:
        import relayout_selftest

        return relayout_selftest.run()
    if args.normalise_metadata:
        print(normalise_metadata(args.normalise_metadata, mapping))
        return 0
    if args.links:
        broken = broken_links(root)
        print("\n".join(broken))
        print(
            f"relayout --links: {len(broken)} relative Markdown links broken",
            file=sys.stderr,
        )
        return 0
    now = state(root, mapping)
    if args.list:
        found = run(root, mapping, write_out=False)
        for path, edit in found:
            before, after = (
                json.dumps(edit.before, ensure_ascii=False),
                json.dumps(edit.after, ensure_ascii=False),
            )
            print(f"{edit.kind}\t{path}:{edit.line}\t{before}\t→ {after}")
        print(
            f"relayout: tree {now}; {len(found)} rewrites would be made",
            file=sys.stderr,
        )
        return 0
    if args.move:
        if now == "partial":
            return _refuse(
                "the tree is partly moved (a source and its destination are both tracked); "
                "finish or undo the move by hand first"
            )
    elif now != "moved":
        return _refuse(
            f"the tree is {now}: rewriting, --check and --exists need the moved tree "
            "(merge the moved main first, or run --move)"
        )
    if args.exists:
        missing = exists_check(root, mapping)
        print("\n".join(missing))
        print(
            f"relayout --exists: {len(missing)} literals resolve nowhere",
            file=sys.stderr,
        )
        return 1 if missing else 0
    if args.check:
        found = run(root, mapping, write_out=False)
        kinds: dict[str, int] = {}
        for _, edit in found:
            kinds[edit.kind] = kinds.get(edit.kind, 0) + 1
        print(f"relayout: {len(found)} rewrites remain {kinds}", file=sys.stderr)
        return 1 if found else 0
    if not args.allow_dirty and not clean(root):
        return _refuse(
            "the tree has uncommitted changes; commit or set them aside first (or --allow-dirty)"
        )
    if args.move:
        layout = Layout.of(tracked(root), mapping)
        if args.stage == "c1":
            try:
                patches.preflight(root, args.reverse, layout.forward, layout.backward)
            except patches.PatchError as error:
                return _refuse(f"preflight: {error}; nothing was changed")
        for line in do_move(root, mapping, deletions):
            print(f"moved: {line}")
        if args.stage == "c1":
            for line in patches.apply(root, args.reverse, layout.forward):
                print(f"patched: {line}")
    found = run(root, mapping, write_out=True)
    print(f"relayout: {len(found)} references rewritten", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
