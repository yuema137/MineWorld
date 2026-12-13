#!/usr/bin/env python3
"""Does this change need the build? CI's `changes` job: `code=true` or `code=false` (documentation only),
and `clients=true|false`: whether the per-PR far-field job runs (RL-e0 Q-FF-5; `touches_clients`).

The operator's requirement (2026-10-09): a documentation-only update must not run the build. The
design and the audit that fixes the docs set are step-14 §16 (`.structured-coding/plans/mvp0/`);
the decision is `docs/DECISIONS.md` ARC-48's note of 2026-10-09 for 13x. This script decides; the
workflow only reads its output.

It fails closed. A path is documentation only if it is in the audited docs set (`is_docs`): no CI
command reads it, or the only readers are the pure-Python doc checks the `docs` layer still runs.
Everything else is code, and so is every change it cannot see: an empty diff, an unknown event, a
base that is the null id (a new branch), missing from the clone, or not an ancestor (a force-push),
and any `git` failure. A push to `main` and a dispatch are code without diffing, so `main` is always
fully verified.

Since the operator's policy of 2026-10-18 (`docs/DECISIONS.md` ARC-154, speed first), revised by the
operator's ruling of 2026-11-27 (ARC-154's dated note: every PR runs the tests its change can reach), it
also decides which tests a code change runs, as one `mode`:

    docs      documentation only: the `docs` layer, as above.
    impact    a pull request: `fast`, plus the tests `scripts/ci_impact.py` selects from the change set
              (Linux; macOS and Windows only for platform-specific changes). The required gates judge the
              selected jobs, and say what was selected and why.
    deferred  a push to `main` and a plain dispatch: `fast` only. `main` is covered by the nightly.
    full      a dispatch with `milestone=true`, a PR labelled `milestone`, a scratch branch, or a pull
              request whose change set or selection cannot be computed, or that touches a build root or
              the CI definition (ci_impact.py GLOBAL_*): every layer on every operating system.

It fails closed in the direction that matters: a change set this script cannot compute is code, and on a
pull request it is `full`.

    python3 scripts/ci_changes.py --event E --ref R --base SHA --head SHA [--labels a,b]
                                  [--milestone true|false] [--github-output FILE]
    python3 scripts/ci_changes.py --self-test

Standard library only: it runs on the bare runner, before any toolchain exists.
"""

from __future__ import annotations

import argparse
import json
import posixpath
import re
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import ci_impact  # noqa: E402  (beside this script: the per-PR selection)
import ci_layer  # noqa: E402  (the Python areas' commands)
import ci_python_shard  # noqa: E402  (how many shards a native Python leg needs)

NULL = "0" * 40

# The audited docs set (step-14 §16.3). Widening it is a change to that table, after the same audit.
DOCS_PREFIXES = ("docs/", ".structured-coding/plans/")
DOCS_FILES = {"CLAUDE.md"}

# Files under docs/ that a test reads, so a change to them runs the build (`docs/DECISIONS.md` ARC-90):
# the generated reference, which `mineworld reference --check` compares (a hand edit there is exactly
# what it exists to catch), and the guide, whose every page `tools/cli/tests/guide.rs` executes
# against the binary (`docs/GUIDE_FORMAT.md`): a guide page that stops working must turn CI red.
GENERATED_PREFIXES = ("docs/reference/", "docs/guide/")

# A guide page's links are checked by the guide test too (`docs/GUIDE_FORMAT.md` §§7, 8.3): a heading renamed in a
# specification the guide links into, such as `docs/CORE_CONCEPTS.md`, breaks a guide link. So every file a guide
# page links to is read by a test, and a change to it runs the build (finding F-25d-2, fixed in PR 25e). The set is
# read from the guide pages in this checkout, so a new link is covered the moment it is written.
GUIDE = ROOT / "docs" / "guide"
LINK = re.compile(r"\]\(([^)\s#]+)(?:#[^)\s]*)?\)")
_guide_targets: set[str] | None = None


def guide_link_targets() -> set[str]:
    """Every repository file a guide page or mirror links to, as a path relative to the repository root."""
    global _guide_targets
    if _guide_targets is None:
        targets: set[str] = set()
        for page in sorted(GUIDE.rglob("*.md")):
            folder = page.parent.relative_to(ROOT).as_posix()
            for target in LINK.findall(page.read_text(encoding="utf-8")):
                if "://" in target or target.startswith("mailto:"):
                    continue
                targets.add(posixpath.normpath(posixpath.join(folder, target)))
        _guide_targets = targets
    return _guide_targets


def is_docs(path: str) -> bool:
    """Whether a changed path is in the audited docs set."""
    if path.startswith(GENERATED_PREFIXES) or path in guide_link_targets() or ci_impact.python_data_areas(path):
        return False
    if path.startswith(DOCS_PREFIXES) or path in DOCS_FILES:
        return True
    # README*.md at the repository root only: subdirectory READMEs are code (some are read by tests).
    return "/" not in path and path.startswith("README") and path.endswith(".md")


CLIENT_PREFIXES = ("clients/", "presentation/")
CLIENT_FILES = {"mineworld-2d", "mineworld-slice", "tools/cli/tests/client_far_field.rs"}


def touches_clients(path: str) -> bool:
    """Whether a changed path is one the far-field checks render (RL-e0 Q-FF-5): a client, a
    Presentation Pack, a launcher, or the checks' own harness."""
    return path.startswith(CLIENT_PREFIXES) or path in CLIENT_FILES


def clients(code: bool, paths: list[str]) -> bool:
    """Whether the per-PR far-field job runs. Fails closed like `code`: a run that is code without a
    known change set (a dispatch, a push to main, any unknown) runs it."""
    if not code:
        return False
    if not paths:
        return True
    return any(touches_clients(path) for path in paths)


class Unknown(Exception):
    """The change set cannot be computed: the verdict is code."""


def git(*arguments: str) -> str:
    result = subprocess.run(["git", *arguments], cwd=ROOT, capture_output=True, text=True)
    if result.returncode != 0:
        raise Unknown(f"`git {' '.join(arguments)}` failed: {result.stderr.strip()}")
    return result.stdout


def git_diff(base: str, head: str, push: bool) -> list[str]:
    """The paths `base...head` changed, renames split into deletion and addition."""
    if not base or base == NULL:
        raise Unknown(f"no base ({base or 'empty'}): a new branch or an event without one")
    if not head:
        raise Unknown("no head")
    for name, sha in (("base", base), ("head", head)):
        try:
            git("cat-file", "-e", f"{sha}^{{commit}}")
        except Unknown as error:
            raise Unknown(f"{name} {sha} is not a commit in this clone") from error
    if push:
        try:
            git("merge-base", "--is-ancestor", base, head)
        except Unknown as error:
            raise Unknown(f"{base} is not an ancestor of {head}: a force-push") from error
    listed = git("diff", "--name-only", "--no-renames", "-z", f"{base}...{head}")
    return [path for path in listed.split("\0") if path]


Diff = Callable[[str, str, bool], list[str]]


def decide(event: str, ref: str, base: str, head: str, diff: Diff = git_diff) -> tuple[bool, str, list[str]]:
    """`(code, reason, paths)` for one workflow run."""
    if event == "workflow_dispatch":
        return True, "a dispatch runs everything", []
    if event == "push" and ref == "refs/heads/main":
        return True, "a push to main runs everything: main stays fully verified", []
    if event not in ("pull_request", "push"):
        return True, f"unknown event {event!r}", []
    try:
        paths = diff(base, head, event == "push")
    except Unknown as error:
        return True, f"change set unknown: {error}", []
    if not paths:
        return True, "an empty diff", []
    code = [path for path in paths if not is_docs(path)]
    if code:
        return True, f"{len(code)} of {len(paths)} changed path(s) are code", paths
    return False, f"all {len(paths)} changed path(s) are documentation", paths


# ------------------------------------------------------------------- now or at the milestone (ARC-154)

MILESTONE_LABEL = "milestone"
DEFERRED_NOTE = "deferred to milestone (operator policy 2026-10-18, docs/DECISIONS.md ARC-154)"
IMPACT_NOTE = "impact-selected tests only (operator ruling 2026-11-27, docs/DECISIONS.md ARC-154)"
DOCS_NOTE = "documentation only: no test layer runs (ARC-48's note of 2026-10-09)"


def mode_of(event: str, ref: str, code: bool, labels: tuple[str, ...] = (), milestone: bool = False) -> str:
    """`docs`, `impact`, `deferred` or `full` for one run, before the selection is known (`resolve`
    turns an `impact` whose selection cannot be made into `full`)."""
    if not code:
        return "docs"
    if event == "workflow_dispatch" and milestone:
        return "full"
    if event == "pull_request" and MILESTONE_LABEL in labels:
        return "full"
    # A scratch branch exists to show a mutation turning CI red (step-14 §9.0 R-4): it runs everything.
    if event == "push" and ref.startswith("refs/heads/scratch/"):
        return "full"
    if event == "pull_request":
        return "impact"
    return "deferred"


def note_of(mode: str) -> str:
    return {"docs": DOCS_NOTE, "deferred": DEFERRED_NOTE, "impact": IMPACT_NOTE}.get(mode, "")


def resolve(mode: str, paths: list[str], workspace: Callable[[], ci_impact.Workspace],
            readers: ci_impact.Readers, lines: Callable[[], list[str]],
            versions: Callable[[], Callable[[str], list[str]]]) -> tuple[str, list[str], dict]:
    """The final mode, why, and the impact outputs. An `impact` run whose change set is unknown, whose
    selection fails (a file's text unreadable among them, #713 R2), or that touches a global path becomes `full`
    (fail closed). `versions` builds the reader of a changed file's texts at the merge base and the head."""
    empty = {"core": "false", "select": "{}", "shards": "[]", "python": "", "python_shards": "[]",
             "python_probe": "false", "godot": "false", "farfield": "false", "seat3d": "false",
             "removability": "false", "platforms": "false", "python_native": "",
             "python_native_shards": "[]"}
    if mode != "impact":
        return mode, [], empty
    if not paths:
        return "full", ["change set unknown: the whole run"], empty
    try:
        built = workspace()
        selection = ci_impact.select(paths, built, readers, lines(), is_docs, versions())
    except (ci_impact.Unknown, OSError) as error:
        return "full", [f"selection failed: {error}"], empty
    if selection.full:
        return "full", selection.full, empty
    core = selection.core(built)
    outputs = {
        "core": "true" if core["units"] else "false",
        "select": json.dumps(core, separators=(",", ":")),
        "shards": json.dumps(selection.shards(built)),
        # The memory scale probe (#736, about 13 min) is its own job, `impact-python-probe`, never added to the areas'
        # job: lm-controller's whole area plus the probe outran 75 minutes on Linux (#788's run 48228567320). Same
        # selection rule as before (ci_impact PROBE_PATHS puts PROBE_AREA in `selection.python`), split at output.
        "python": ",".join(sorted(selection.python - {ci_layer.PROBE_AREA})),
        # The areas' job on Linux, sharded like the native legs so no shard carries more than NATIVE_SHARD_SECONDS:
        # lm-controller's whole area and `clients/agent` serially outran 75 minutes (#773's run 48367925973).
        "python_shards": json.dumps(native_shards(selection.python - {ci_layer.PROBE_AREA})),
        "python_probe": str(ci_layer.PROBE_AREA in selection.python).lower(),
        "godot": str(selection.godot).lower(),
        "farfield": str(selection.farfield).lower(),
        "seat3d": str(selection.seat3d).lower(),
        "removability": str(selection.removability).lower(),
        "platforms": str(selection.platforms).lower(),
        # The native Python legs (#713 R1): only the areas that hold a platform-marked changed file, sharded so no
        # shard carries more than a full-run third (ci_python_shard.shard_count).
        "python_native": ",".join(sorted(selection.native_python)),
        "python_native_shards": json.dumps(native_shards(selection.native_python)),
    }
    return "impact", selection.reasons, outputs


def native_shards(areas: set[str]) -> list[str]:
    """`K/N` for each Python shard the areas need (ci_python_shard.shard_count); none for no areas. Used for the
    native legs and, since #773's cap, for the Linux areas' job too."""
    if not areas:
        return []
    chosen = [(area, command) for area, command in ci_layer.PYTHON_AREA_COMMANDS if area in areas]
    count = ci_python_shard.shard_count(chosen, ROOT)
    return [f"{index}/{count}" for index in range(1, count + 1)]


# ------------------------------------------------------------------------------------------ self-test


def fixed(paths: list[str]) -> Diff:
    def diff(base: str, head: str, push: bool) -> list[str]:
        return paths

    return diff


# DP-2 (operator approval of 2026-12-05, dual-platform): `fast` installs Godot and runs the GDScript parse and the
# slice-probe exit regression only when a change can reach them: a file Godot reads at parse time (below), the
# pinned Godot build (scripts/ci_godot.py), the parse itself, or the Godot action; always on a full run and when the
# change set is unknown (fail closed).
GDSCRIPT_INPUTS = ("scripts/ci_godot.py", "scripts/ci_gdparse.py", ".github/actions/godot/action.yml")
# What Godot reads when it parses and loads the clients' scripts, by file suffix and by file name (#697 review,
# item 8): scripts and shaders and their includes, scenes and resources, the UID sidecars (preload and `uid://`
# resolve through them at parse time), GDExtension manifests, and the project's own configuration files.
GDSCRIPT_SUFFIXES = (".gd", ".gdshader", ".gdshaderinc", ".tscn", ".tres", ".uid", ".gdextension")
GDSCRIPT_NAMES = ("project.godot", ".gdignore", "override.cfg", "export_presets.cfg")


def gdscript_changed(mode: str, paths: list[str]) -> tuple[bool, str]:
    """Whether `fast` runs its Godot steps, and why."""
    if mode == "full":
        return True, "a full run"
    if not paths:
        return True, "the change set is unknown"
    for path in paths:
        if path.endswith(GDSCRIPT_SUFFIXES) or path.rsplit("/", 1)[-1] in GDSCRIPT_NAMES or path in GDSCRIPT_INPUTS:
            return True, f"{path} reaches the Godot parse"
    return False, "no GDScript, Godot project file or Godot pin changed"


# One representative path per trigger: the self-test checks the table covers GDSCRIPT_SUFFIXES, GDSCRIPT_NAMES and
# GDSCRIPT_INPUTS exactly, so an entry dropped from either side fails by name.
GDSCRIPT_TRIGGERS = {
    ".gd": "clients/2d/scripts/app.gd",
    ".gdshader": "clients/3d-spike/shaders/water.gdshader",
    ".gdshaderinc": "clients/3d-spike/shaders/common.gdshaderinc",
    ".tscn": "clients/3d-spike/scenes/slice.tscn",
    ".tres": "clients/2d/theme/default.tres",
    ".uid": "clients/3d-spike/scripts/slice/slice_main.gd.uid",
    ".gdextension": "clients/3d-spike/addons/x/x.gdextension",
    "project.godot": "clients/3d-spike/project.godot",
    ".gdignore": "clients/3d-spike/assets/raw/.gdignore",
    "override.cfg": "clients/2d/override.cfg",
    "export_presets.cfg": "clients/runtime/export_presets.cfg",
    "scripts/ci_godot.py": "scripts/ci_godot.py",
    "scripts/ci_gdparse.py": "scripts/ci_gdparse.py",
    ".github/actions/godot/action.yml": ".github/actions/godot/action.yml",
}

GDSCRIPT_CASES: list[tuple[str, str, list[str], bool]] = [
    *[(f"trigger {key}", "impact", [path], True) for key, path in GDSCRIPT_TRIGGERS.items()],
    ("a config file that is not Godot's", "impact", ["clients/agent/config.cfg"], False),
    ("a Rust change only", "impact", ["kernel/src/lib.rs", "Cargo.toml"], False),
    ("a Python change only", "impact", ["clients/agent/src/mineworld_agent/player.py"], False),
    ("docs only", "docs", ["docs/MVP.md"], False),
    ("a full run", "full", ["kernel/src/lib.rs"], True),
    ("an unknown change set", "deferred", [], True),
]


def draft_state(raw: str) -> bool:
    """A pull request's live draft state from the API's answer (`gh api repos/R/pulls/N --jq .draft`): exactly
    `true` or `false`, else ValueError. Never a default: an unreadable answer read as "not a draft" would let a
    draft's gates pass unjudged, and read as "draft" would skip a ready one's (#696; ci.yml's `changes` fails on
    the error, and every required gate with it)."""
    answer = raw.strip()
    if answer == "true":
        return True
    if answer == "false":
        return False
    raise ValueError(f"the pull request's draft state is unreadable: {raw!r}")


DRAFT_CASES: list[tuple[str, bool | None]] = [
    ("true", True), ("false", False), ("true\n", True), ("", None), ("null", None), ("True", None),
    ("gh: Not Found (HTTP 404)", None), ('{"message":"Bad credentials"}', None),
]


def self_test() -> int:
    """Each case must get its stated verdict (step-14 §16.5 A-X1)."""
    listed = set(GDSCRIPT_SUFFIXES) | set(GDSCRIPT_NAMES) | set(GDSCRIPT_INPUTS)
    if set(GDSCRIPT_TRIGGERS) != listed:
        print(f"[self-test] FAIL gdscript triggers: the table misses {sorted(listed - set(GDSCRIPT_TRIGGERS))} "
              f"and has extra {sorted(set(GDSCRIPT_TRIGGERS) - listed)}")
        return 1
    expected = {".gd", ".gdshader", ".gdshaderinc", ".tscn", ".tres", ".uid", ".gdextension", "project.godot",
                ".gdignore", "override.cfg", "export_presets.cfg", "scripts/ci_godot.py", "scripts/ci_gdparse.py",
                ".github/actions/godot/action.yml"}
    if listed != expected:
        print(f"[self-test] FAIL gdscript triggers: missing {sorted(expected - listed)}, extra {sorted(listed - expected)}")
        return 1
    for name, mode, paths, want in GDSCRIPT_CASES:
        got, why = gdscript_changed(mode, paths)
        if got != want:
            print(f"[self-test] FAIL gdscript {name}: {got} ({why}), expected {want}")
            return 1
    print(f"[self-test] gdscript passed: {len(GDSCRIPT_CASES)} case(s)")
    for raw, want in DRAFT_CASES:
        try:
            got: bool | None = draft_state(raw)
        except ValueError:
            got = None
        if got != want:
            print(f"[self-test] FAIL draft_state({raw!r}) = {got}, expected {'an error' if want is None else want}")
            return 1
    print(f"[self-test] draft_state passed: {len(DRAFT_CASES)} case(s)")
    pr = ("pull_request", "refs/pull/1/merge", "a" * 40, "b" * 40)
    docs = ["docs/DECISIONS.md", "docs/images/readme/hero-en-dark.svg", "docs/references/MICROVERSE_AUDIT.md",
            ".structured-coding/plans/mvp0/step-14-ci.md", "README.md", "README.zh-CN.md", "CLAUDE.md"]
    cases: list[tuple[str, tuple[str, str, str, str], Diff, bool]] = [
        ("docs-only: every entry of the docs set", pr, fixed(docs), False),
        ("docs-only: one README line", pr, fixed(["README.md"]), False),
        ("mixed: docs and a Rust file", pr, fixed(["docs/MVP.md", "kernel/src/lib.rs"]), True),
        ("code-only", pr, fixed(["systems/economy/src/lib.rs", "Cargo.lock"]), True),
        ("the workflow is code", pr, fixed([".github/workflows/ci.yml"]), True),
        ("a rename out of code (deletion + addition)", pr, fixed(["kernel/NOTES.md", "docs/NOTES.md"]), True),
        ("an empty diff", pr, fixed([]), True),
        ("a push to main, without diffing", ("push", "refs/heads/main", "a" * 40, "b" * 40), fixed(["README.md"]), True),
        ("a dispatch", ("workflow_dispatch", "refs/heads/x", "", ""), fixed(["README.md"]), True),
        ("an unknown event", ("schedule", "refs/heads/main", "", ""), fixed(["README.md"]), True),
        ("a docs-only push to a scratch branch", ("push", "refs/heads/scratch/x", "a" * 40, "b" * 40),
         fixed(["docs/MVP.md"]), False),
        ("unknown base: the null id (a new branch)", ("push", "refs/heads/scratch/x", NULL, "b" * 40), git_diff, True),
        ("unknown base: an empty base", ("pull_request", "refs/pull/1/merge", "", "b" * 40), git_diff, True),
        ("unknown base: not an object in this clone", ("pull_request", "refs/pull/1/merge", "f" * 40, "e" * 40),
         git_diff, True),
    ]
    # Files a CI command reads (step-14 §16.3): never documentation, whatever they look like.
    for path in [
        "cognition/lm-controller/README.md",  # test_provider_scan.py; pyproject `readme`
        "sdk/python/README.md",  # pyproject `readme`
        "server/PROTOCOL.md",  # client_text.rs
        "worlds/social-cafe/README.md",  # inside a World Pack
        ".structured-coding/standards.md",  # not a plan
        "systems/economy/README.md",  # a subdirectory README
        "docs/reference/sections.md",  # generated: tools/cli/tests/reference.rs compares it (ARC-90)
        "docs/reference/schema/world.schema.json",  # generated, likewise
        "docs/guide/02-your-first-world.md",  # executed: tools/cli/tests/guide.rs runs every page
        "docs/guide/examples/corner-shop/world.yaml",  # compared by the guide's `equals`
        "docs/CORE_CONCEPTS.md",  # a guide page links its headings: the guide test checks them (F-25d-2)
        "docs/MODULE_SPEC.md",  # likewise
    ]:
        cases.append((f"a file CI reads is code: {path}", pr, fixed([path]), True))
    failed = 0
    for name, (event, ref, base, head), diff, expected in cases:
        code, reason, _ = decide(event, ref, base, head, diff)
        good = code == expected
        failed += not good
        print(f"[self-test] {'ok  ' if good else 'FAIL'} {name}: code={str(code).lower()} ({reason})")
    # The per-PR far-field job (RL-e0 Q-FF-5): which change sets run it.
    far: list[tuple[str, tuple[str, str, str, str], Diff, bool]] = [
        ("farfield: a client script", pr, fixed(["clients/2d/scripts/app.gd"]), True),
        ("farfield: a Presentation Pack's far field", pr,
         fixed(["presentation/mineworld-default/3D/far_field/social-cafe.yaml"]), True),
        ("farfield: a launcher", pr, fixed(["kernel/src/lib.rs", "mineworld-slice"]), True),
        ("farfield: the checks' harness", pr, fixed(["tools/cli/tests/client_far_field.rs"]), True),
        ("farfield: Rust only does not run it", pr, fixed(["kernel/src/lib.rs", "Cargo.lock"]), False),
        ("farfield: documentation only does not run it", pr, fixed(["docs/MVP.md"]), False),
        ("farfield: a dispatch runs it", ("workflow_dispatch", "refs/heads/x", "", ""), fixed([]), True),
        ("farfield: an unknown change set runs it", ("pull_request", "refs/pull/1/merge", "", "b" * 40),
         git_diff, True),
    ]
    for name, (event, ref, base, head), diff, expected in far:
        code, _, paths = decide(event, ref, base, head, diff)
        runs = clients(code, paths)
        good = runs == expected
        failed += not good
        print(f"[self-test] {'ok  ' if good else 'FAIL'} {name}: clients={str(runs).lower()}")
    cases += far
    # The mode (ARC-154 and its note of 2026-11-27): a PR runs its impact selection; the milestone runs everything.
    modes: list[tuple[str, tuple[str, str, str, str], Diff, tuple[str, ...], bool, str]] = [
        ("a code PR runs its impact selection", pr, fixed(["kernel/src/lib.rs"]), (), False, "impact"),
        ("a Godot-only PR runs its impact selection", pr, fixed(["clients/2d/scripts/app.gd"]), (), False, "impact"),
        ("a PR changing the workflow runs everything", pr, fixed([".github/workflows/ci.yml"]), (), False, "full"),
        ("a PR changing Cargo.lock runs everything", pr, fixed(["Cargo.lock", "kernel/src/lib.rs"]), (), False,
         "full"),
        ("a docs-only PR is docs", pr, fixed(["docs/MVP.md"]), (), False, "docs"),
        ("a PR labelled milestone runs everything", pr, fixed(["kernel/src/lib.rs"]), ("bug", "milestone"), False,
         "full"),
        ("a docs-only PR labelled milestone is still docs", pr, fixed(["docs/MVP.md"]), ("milestone",), False, "docs"),
        ("a push to main is deferred", ("push", "refs/heads/main", "a" * 40, "b" * 40), fixed([]), (), False,
         "deferred"),
        ("a plain dispatch is deferred", ("workflow_dispatch", "refs/heads/main", "", ""), fixed([]), (), False,
         "deferred"),
        ("a milestone dispatch runs everything", ("workflow_dispatch", "refs/heads/main", "", ""), fixed([]), (),
         True, "full"),
        ("milestone=true outside a dispatch is ignored", pr, fixed(["kernel/src/lib.rs"]), (), True, "impact"),
        ("a scratch push runs everything", ("push", "refs/heads/scratch/x", "a" * 40, "b" * 40),
         fixed(["kernel/src/lib.rs"]), (), False, "full"),
        ("an unknown change set on a PR runs everything",
         ("pull_request", "refs/pull/1/merge", "", "b" * 40), git_diff, (), False, "full"),
        ("an unknown change set on a push is code, so deferred (fast runs, not docs)",
         ("push", "refs/heads/feature", "", "b" * 40), git_diff, (), False, "deferred"),
    ]
    def no_lines() -> list[str]:
        return []

    for name, (event, ref, base, head), diff, labels, milestone, expected in modes:
        code, _, paths = decide(event, ref, base, head, diff)
        mode, _, _ = resolve(mode_of(event, ref, code, labels, milestone), paths, ci_impact.synthetic,
                             lambda prefix: [], no_lines, lambda: lambda path: [])
        good = mode == expected and (note_of(mode) != "") == (mode != "full")
        failed += not good
        print(f"[self-test] {'ok  ' if good else 'FAIL'} mode: {name}: mode={mode}")
    # A selection that cannot be computed (no cargo, a broken manifest) is a full run, never a silent pass.
    def broken() -> ci_impact.Workspace:
        raise ci_impact.Unknown("cargo metadata failed")

    mode, why, _ = resolve("impact", ["kernel/src/lib.rs"], broken, lambda prefix: [], no_lines, lambda: lambda path: [])
    good = mode == "full" and "selection failed" in why[0]
    failed += not good
    print(f"[self-test] {'ok  ' if good else 'FAIL'} mode: a failed selection runs everything: mode={mode}")

    # #713 R2: a changed Python file whose text cannot be read cannot be judged for platform markers: full.
    def unreadable(path: str) -> list[str]:
        raise ci_impact.Unknown(f"`git show HEAD:{path}` failed")

    mode, why, _ = resolve("impact", ["sdk/python/mineworld/client.py"], ci_impact.synthetic, lambda prefix: [],
                           no_lines, lambda: unreadable)
    good = mode == "full" and "selection failed" in why[0]
    failed += not good
    print(f"[self-test] {'ok  ' if good else 'FAIL'} mode: an unreadable changed file runs everything: mode={mode}")
    # And one whose base or head cannot be found at all (the reader cannot be built): full.
    def no_reader() -> Callable[[str], list[str]]:
        raise ci_impact.Unknown("`git merge-base` failed")

    mode, why, _ = resolve("impact", ["sdk/python/mineworld/client.py"], ci_impact.synthetic, lambda prefix: [],
                           no_lines, no_reader)
    good = mode == "full" and "selection failed" in why[0]
    failed += not good
    print(f"[self-test] {'ok  ' if good else 'FAIL'} mode: no merge base runs everything: mode={mode}")
    # The native outputs: only the marked file's area, sharded by weight (#713 R1).
    _, _, outputs = resolve("impact", ["sdk/python/mineworld/console.py"], ci_impact.synthetic, lambda prefix: [],
                            lambda: ["    return 1"], lambda: lambda path: ["import msvcrt\n"])
    good = outputs.get("python_native") == "sdk/python" and outputs.get("python_native_shards") == '["1/1"]'
    failed += not good
    print(f"[self-test] {'ok  ' if good else 'FAIL'} mode: a marked SDK file runs the SDK natively in one shard: "
          f"{outputs.get('python_native')!r} {outputs.get('python_native_shards')}")
    heavy = native_shards({"cognition/lm-controller"})
    good = heavy == ["1/3", "2/3", "3/3"]
    failed += not good
    print(f"[self-test] {'ok  ' if good else 'FAIL'} mode: lm-controller natively takes three shards: {heavy}")
    cases += modes  # type: ignore[arg-type]
    print(f"[self-test] {'passed' if not failed else f'FAILED: {failed} case(s)'}: {len(cases) + 1} case(s)")
    # The selection's own cases: single crate, kernel, Python-only, Godot-only, docs-only, workflow (ci_impact.py).
    return 1 if failed or ci_impact.self_test(is_docs) else 0


def main(arguments: list[str]) -> int:
    if arguments == ["--self-test"]:
        return self_test()
    if len(arguments) == 2 and arguments[0] == "--draft-state":
        try:
            print("true" if draft_state(arguments[1]) else "false")
        except ValueError as error:
            print(f"ci_changes.py: {error}", file=sys.stderr)
            return 1
        return 0
    parser = argparse.ArgumentParser(description="Classify a CI run's change set as code or docs.")
    parser.add_argument("--event", required=True)
    parser.add_argument("--ref", required=True)
    parser.add_argument("--base", default="")
    parser.add_argument("--head", default="")
    parser.add_argument("--labels", default="", help="a pull request's labels, comma-separated")
    parser.add_argument("--milestone", default="false", help="a dispatch's `milestone` input")
    parser.add_argument("--draft", default="false", help="whether the pull request is a draft")
    parser.add_argument("--github-output", type=Path)
    options = parser.parse_args(arguments)
    code, reason, paths = decide(options.event, options.ref, options.base, options.head)
    labels = tuple(label.strip() for label in options.labels.split(",") if label.strip())
    mode, why, impact = resolve(mode_of(options.event, options.ref, code, labels, options.milestone == "true"),
                                paths, ci_impact.workspace_of, ci_impact.git_readers,
                                lambda: ci_impact.changed_lines(options.base, options.head),
                                lambda: ci_impact.file_versions(options.base, options.head))
    for path in paths:
        print(f"[changes] {'docs' if is_docs(path) else 'code'}  {path}")
    verdict = "true" if code else "false"
    far = "true" if clients(code, paths) else "false"
    print(f"[changes] code={verdict}: {reason}")
    print(f"[changes] clients={far}: the far-field job {'runs' if far == 'true' and mode == 'full' else 'is skipped'}")
    print(f"[changes] mode={mode}{': ' + note_of(mode) if note_of(mode) else ': every layer on every OS'}")
    if options.draft == "true":
        # ci.yml skips every job but `changes`, `fast` and the required gates on a pull request that is a draft now
        # (its live state, never the event payload); the required gates fail on it, so a draft is never reported
        # as passed by skipping. The mode above is what the run would be once the pull request is ready for review.
        print("[changes] draft: gated jobs skipped and the required gates fail (mark the pull request ready for "
              "review to run them)")
    gdscript, gd_why = gdscript_changed(mode, paths)
    print(f"[changes] gdscript={'true' if gdscript else 'false'}: {gd_why} (DP-2: fast's Godot steps)")
    for line in why:
        print(f"[changes]   {line}")
    if mode == "impact":
        print(f"[changes] impact: core={impact['core']} shards={impact['shards']} python={impact['python'] or '-'} "
              f"godot={impact['godot']} removability={impact['removability']} platforms={impact['platforms']}")
        print(f"[changes] impact: test targets {', '.join(json.loads(impact['select']).get('units', [])) or '-'}")
    if options.github_output:
        with options.github_output.open("a", encoding="utf-8") as output:
            output.write(f"code={verdict}\n")
            output.write(f"clients={far}\n")
            output.write(f"mode={mode}\n")
            output.write(f"note={note_of(mode)}\n")
            output.write(f"gdscript={'true' if gdscript else 'false'}\n")
            for key, value in impact.items():
                output.write(f"impact_{key}={value}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
