#!/usr/bin/env python3
"""Which tests a pull request's change can reach: CI's per-PR impact selection.

Operator ruling of 2026-11-27 (`docs/decisions/ARC-154.md`, dated note): a pull request runs `fast` plus the
tests relevant to what it changed; the full matrix runs only at a milestone (the `milestone` label or a
milestone dispatch) and in the nightly. `scripts/ci_changes.py` owns the mode; this module owns the
selection, from the change set and the workspace's own description of itself (`cargo metadata`), so no
table of crates, worlds or tests is kept by hand. Design: `pr-ci-test-economy.md` §2.4, with the departures
recorded in `pr-ci-test-economy-contract.md` (E4).

Rules, applied to every changed path (the first that names a path decides its kind):

    docs          the audited docs set (ci_changes.is_docs): nothing.
    global        the build's roots, the CI definition and its scripts (GLOBAL_*): the whole run is `full`.
    fast-covered  a file a `fast` command names (a script and its self-test), and packaging inputs.
    package file  a path inside a Cargo package:
                    tests/<t>.rs or tests/<t>/...  -> that test target only (a stale expectation is caught);
                    a shared test module           -> every test target of the package;
                    anything else (src, manifest)  -> the package and every package that depends on it,
                                                      by any dependency kind, transitively (all targets).
    data          any other path: the Rust files that name its directory (`git grep`) select their test
                  target, and their whole package when a crate's source names it (an `include_str!`
                  fixture). Under a content root (CONTENT_ROOTS: worlds/, presentation/, ...) the search is
                  for the root's own name, and the Godot client tests and the binary-driving Python areas
                  run too. Python members, Godot clients, the removability inputs and platform-specific paths
                  set their own flags. A data path that nothing names and no flag claims, a platform file among them, is `full`.

Then every selected test must run somewhere (frozen I-1; `cover_selected`): a target whose tests need
`--ignored` adds the layer that runs them (the Godot client tests, a Python area); a changed test file whose
tests only a nightly layer runs makes the run `full`. A selection that reaches the binary's package
(`tools/cli`, which links every crate) also runs the Godot client tests and the binary-driving Python areas.
`removability` also runs when a changed line names the LM controller or the 3D client; `platforms` runs the
Rust selection natively on macOS and Windows for a platform path or a changed line that branches on the
platform. The repository-scan suite (`tests/acceptance`) joins every non-empty Rust selection.

    python3 scripts/ci_impact.py --base SHA --head SHA     print the selection of a real diff
    python3 scripts/ci_impact.py --self-test               synthetic cases (also run by ci_changes.py)

Standard library only, like ci_changes.py: it runs on the bare runner. Python >= 3.11 (`ci_shard.py` reads TOML
with `tomllib`): the hosted runners have it; where the system Python is older (macOS's 3.9), run it as
`uv run python scripts/ci_impact.py ...`. The self-test's synthetic workspace and cases are in
`ci_impact_selftest.py`.
"""

from __future__ import annotations

import json
import math
import posixpath
import re
import subprocess
import sys
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import ci_godot  # noqa: E402  (the Godot client test targets)
import ci_ignored
import ci_layer  # noqa: E402  (the layers: fast's commands, the Python areas, the ignored-test commands)
import ci_shard  # noqa: E402  (the partition units and their weights, ARC-110)

# The build's roots and the CI definition: a change here can reach any test, so the run is full.
GLOBAL_FILES = frozenset({
    "Cargo.lock", "Cargo.toml", "rust-toolchain.toml", "Dockerfile", "deny.toml", "clippy.toml",
    ".gitattributes", ".dockerignore",
})
GLOBAL_PREFIXES = (".github/", ".cargo/", ".config/", "scripts/ci_", "scripts/test_ci_")
# Packaging inputs, whose self-test (`package.py --self-test`) runs in `fast`. A script is covered by `fast`
# only when a `fast` command names it (`fast_covered`); any other script falls through to the readers rule.
FAST_COVERED_PREFIXES = ("packaging/",)

# The Python areas (ci_layer.py PYTHON_AREA_COMMANDS, not restated here): a change under one tests that area.
PYTHON_AREAS = tuple(dict.fromkeys(area for area, _ in ci_layer.PYTHON_AREA_COMMANDS))
# A repository script that an area's command runs (`[sys.executable, "scripts/x.py", ...]`) belongs to that
# area: an edit to it re-runs the command, as an edit under the area's path does (e.g. the optional packs'
# checker and its `run`, S30-h1). Read from the commands, not restated here.
# A script two areas run selects both (a set, never a last-wins choice).
PYTHON_AREA_SCRIPTS: dict[str, set[str]] = {}
for _area, _command in ci_layer.PYTHON_AREA_COMMANDS:
    for _argument in _command:
        if isinstance(_argument, str) and _argument.startswith("scripts/") and _argument.endswith(".py"):
            PYTHON_AREA_SCRIPTS.setdefault(_argument, set()).add(_area)
# The areas whose tests start the real `mineworld` binary (real_server / real_binary markers).
# The memory scale probe (step-28 §15.1.6) is a pseudo-area that the paths below select, never a content root:
# other worlds, entities and presentation do not reach it.
PROBE_AREA = ci_layer.PROBE_AREA
PROBE_PATHS = (
    "cognition/lm-controller/src/mineworld_cognition/memory/",
    "cognition/lm-controller/src/mineworld_cognition/forgetting/",
    "cognition/lm-controller/src/mineworld_cognition/compress/",
    "cognition/lm-controller/tests/scale_harness.py",
    "cognition/lm-controller/tests/scale_checks.py",
    "cognition/lm-controller/tests/scale_relations.py",
    "cognition/lm-controller/tests/scale_losses.py",
    "cognition/lm-controller/tests/test_memory_scale_probe.py",
    "cognition/lm-controller/tests/scale_gate.py",
    "cognition/lm-controller/tests/test_scale_parts.py",
    "scripts/memory_gate.py",
    "worlds/social-cafe/",
)
BINARY_AREAS = tuple(
    area for area in PYTHON_AREAS if area not in ci_layer.PYTHON_NO_BINARY and area != PROBE_AREA
)
PYTHON_ROOT_FILES = frozenset({"pyproject.toml", "uv.lock", ".python-version"})
# The area whose tests scan the whole repository's Python manifests (`test_mcp_confined.py`, INV-S27-9).
CONFINEMENT_AREA = "clients/agent"
# Data outside a Python area that the area's own tests read (#829 red-team N2), as (prefix, suffix, area): the live
# gate's route fixtures, each loaded through the real `config.load` by `test_gate_routes.py`, and every `.jsonl`
# under the plans, which `test_cassette_roundtrip.py` opens to find the committed cassettes by their header line.
# The second is inside the audited docs set, so ci_changes.is_docs excludes these from it (a PR that adds only
# evidence cassettes still runs the round-trip).
PYTHON_AREA_DATA = (
    ("tools/cli/tests/fixtures/correction-gate/", "", "cognition/lm-controller"),
    (".structured-coding/plans/", ".jsonl", "cognition/lm-controller"),
)


def python_data_areas(path: str) -> set[str]:
    """The Python areas whose tests read `path` as data (PYTHON_AREA_DATA); empty for any other path."""
    return {area for prefix, suffix, area in PYTHON_AREA_DATA if path.startswith(prefix) and path.endswith(suffix)}
# The package that builds the `mineworld` binary. Every Godot client test and every Python real_server test
# drives it, so a selection that reaches this package (any crate it links, by reverse dependency) also runs
# the Godot client tests and the binary-driving Python areas (red-team M-1).
BINARY_PACKAGE_DIR = "tools/cli"

# Content roots: data that the binary, the clients and the Python tools read by listing directories,
# `include_str!` and subprocess as well as by name. A change under one is not mapped by name (red-team B-2):
# it selects every Rust package that names the root, the Godot client tests and the binary-driving Python
# areas (and the character pipeline for presentation/).
CONTENT_ROOTS = ("worlds", "entities", "presentation", "spike", "tests/fixtures")

# The Godot clients, their launchers and what they draw (scripts/ci_godot.py GODOT_TESTS).
GODOT_PREFIXES = (
    "clients/2d/", "clients/3d-spike/", "clients/shared/", "clients/protocol/", "clients/runtime/",
    "presentation/", "tools/presentation/", "tools/far-field/",
)
# The Godot clients and what they load at run time: a change here reaches the far-field check whether or not a
# Rust file names the path (#674: `farfield` runs on an impact run when its selection reaches client_far_field).
FARFIELD_CLIENT_PREFIXES = ("clients/2d/", "clients/3d-spike/", "clients/shared/", "clients/protocol/",
                            "clients/runtime/", "tools/far-field/")
GODOT_FILES = frozenset({"mineworld-2d", "mineworld-3d", "mineworld-slice"})

# S34-f X-34f-2: the 3D seat gate (`seat3d`: `--sit-points` items 1-5 at fixed frame rates, the variant, the
# frame-rate invariance check) runs on an impact run only for a change that can move a seated or standing body or
# the seat under it (coordinator, 2026-12-06: "each PR runs what its change can reach, and no more"). Each entry:
# why it reaches, then the paths (a trailing `/` is a directory). Not all of tools/cli, not every Godot file, not a
# world's whole pack: a world's decisions or prices cannot move a calf into a chair. What this misses (a server-side
# change elsewhere to where a seated Person is placed, the kernel's spatial model, the protocol's pose fields, the
# slice's own scene wiring) is left to the full runs, whose seat3d runs unconditionally (ARC-154).
SEAT3D_PATHS: dict[str, tuple[str, ...]] = {
    "the server's posture system: where a seated or standing Person is and how": ("systems/posture/",),
    "the 3D client's bodies, their skinning, feet, joints and seat contact": (
        "clients/3d-spike/scripts/human.gd", "clients/3d-spike/scripts/human_seat.gd",
        "clients/3d-spike/scripts/npc.gd", "clients/3d-spike/scripts/player.gd",
        "clients/3d-spike/scripts/posture.gd", "clients/3d-spike/scripts/seat_contact.gd",
        "clients/3d-spike/scripts/foot_grounding.gd", "clients/3d-spike/scripts/ground_contact.gd",
        "clients/3d-spike/scripts/joint_angles.gd", "clients/3d-spike/scripts/skin_arrays.gd",
    ),
    "the slice's seating, bodies and furnishings": (
        "clients/3d-spike/scripts/slice/seating.gd", "clients/3d-spike/scripts/slice/player_seat.gd",
        "clients/3d-spike/scripts/slice/clip_contact.gd", "clients/3d-spike/scripts/slice/furnishings.gd",
        "clients/3d-spike/scripts/slice/client_bodies.gd", "clients/3d-spike/scripts/slice/cast_binding.gd",
        "clients/3d-spike/scripts/slice/character_slot.gd", "clients/3d-spike/scripts/slice/figures.gd",
    ),
    "what draws the chairs, stools and benches: the models, their loading, where and how they stand, the plain boxes": (
        "clients/3d-spike/scripts/props.gd", "clients/3d-spike/scripts/slice/settle.gd",
        "clients/3d-spike/scripts/slice/dressing.gd", "clients/3d-spike/scripts/build.gd",
        "clients/3d-spike/assets/models/",
    ),
    "the station's pieces: the depot's bench rows a seated body rests on are built there (pieces.gd)": (
        "clients/3d-spike/scripts/station/",
    ),
    "the sit chain both clients share": ("clients/3d-spike/mineworld_sitting/", "clients/shared/sitting/"),
    "the character assets and their clips": ("clients/3d-spike/assets/characters/",),
    "the character pipeline: the cast, the clips, their fitting": ("tools/character_pipeline/",),
    "the 3D pack's characters, sit-point depictions, furniture, place depictions and shells": (
        "presentation/mineworld-default/3D/characters/", "presentation/mineworld-default/3D/sit_points/",
        "presentation/mineworld-default/3D/furniture/", "presentation/mineworld-default/3D/depictions/",
        "presentation/mineworld-default/3D/places/",
    ),
    "the gated worlds' places: their floors, solids, furnishings and sit points": (
        "worlds/social-cafe/places/", "worlds/market-town/places/", "worlds/lakeside/places/",
    ),
    # A gated world's composition decides whether anybody sits at all (world.yaml loads `sitting` and `posture`
    # and lists the places), and its people decide which bodies the probe requests and where they start
    # (people/<key>.yaml: `appearance.look` binds the cast body, `location` its first place). A change there can
    # leave a body unbuilt or a sitter without a seat, so it runs the gate (#765 review R1; ARC-154's note).
    "the gated worlds' composition and people: which systems seat a body, which bodies, starting where": (
        "worlds/social-cafe/world.yaml", "worlds/market-town/world.yaml", "worlds/lakeside/world.yaml",
        "worlds/social-cafe/people/", "worlds/market-town/people/", "worlds/lakeside/people/",
    ),
    "the seat gate itself: its probes, tools, the variant generator and the launcher flags it runs with": (
        "clients/3d-spike/scripts/slice/slice_probe_seat.gd", "clients/3d-spike/scripts/slice/slice_probe_sit.gd",
        "clients/3d-spike/scripts/slice/slice_probe_bodies.gd", "clients/3d-spike/tools/sit_gates.gd",
        "clients/3d-spike/tools/fps_invariance.gd", "clients/3d-spike/tools/feet_course.gd",
        "tools/presentation/sit_point_variant.py", "tools/presentation/sit_point_depictions.py",
        "mineworld-slice", "scripts/ci_seat3d.py",
    ),
}


def reaches_seat3d(path: str) -> str | None:
    """Why `path` can move a seated or standing body or the seat under it (SEAT3D_PATHS), or None."""
    for why, paths in SEAT3D_PATHS.items():
        if any(path.startswith(p) if p.endswith("/") else path in (p, p + ".uid") for p in paths):
            return why
    return None

# IC-7 and ARC-347 (ci_removability.py): what deleting the LM controller or the 3D client touches, by path,
# and by a changed line that names them (a new reader breaks removability too; red-team M-3).
REMOVABILITY_PREFIXES = ("cognition/lm-controller/", "clients/3d-spike/", "sdk/python/", "clients/agent/")
REMOVABILITY_NAMES = ("clients/3d-spike", "lm-controller", "mineworld-slice", "mineworld-3d")

# Platform-specific: a path segment, a script kind, or a changed line that branches on the platform.
PLATFORM_SEGMENT = re.compile(r"(^|/)[^/]*(windows|macos|darwin|win32)[^/]*(/|$)", re.IGNORECASE)
PLATFORM_SUFFIXES = (".ps1", ".bat", ".cmd", ".command")
PLATFORM_PREFIXES = ("tools/launch/",)
PLATFORM_LINE = re.compile(
    r"cfg!?\([^\n]*\b(?:windows|unix|target_os|target_family|target_env|target_vendor)\b"
    r"|std::os::(?:unix|windows)|consts::OS\b|MAIN_SEPARATOR"
    r"|sys\.platform|os\.name\s*==|platform\.system\(\)|OS\.get_name\(|OS\.has_feature\("
)

# A Python file that names the platform anywhere, not only on a changed line (#712 review): an edit inside an
# existing `if sys.platform == "win32":` body, or to a module that imports a Windows-only or POSIX-only module,
# changes behaviour on one OS. The file's area then also runs on Windows and macOS (impact-python-windows/-macos),
# the file's own area only (#713 review R1). The file is read at the base and at the head, so removing a platform
# branch counts too. One entry per family; the self-test holds a sample for each (ci_impact_selftest
# PLATFORM_SAMPLES, exactly these keys), and the PR that adds an entry counts its reach over the tracked Python
# files. An OS difference with no marker (timer resolution, path case, file locking, signal delivery) is invisible
# here: full runs and a scratch branch cover it (ARC-154).
PYTHON_PLATFORM_MARKERS: dict[str, str] = {
    "platform names": r"sys\.platform|\bos\.name\b|platform\.system\(\)",
    "Windows-only modules": r"\bctypes\b|\bmsvcrt\b|\bwinreg\b|\b_winapi\b",
    "POSIX-only modules": r"\bfcntl\b|\btermios\b|\bimport pwd\b|\bpwd\.|\bimport grp\b|\bgrp\.|\bimport resource\b"
                          r"|\bresource\.(?:setrlimit|getrlimit|getrusage)",
    "Windows process creation": r"CREATE_NEW_PROCESS_GROUP|CREATE_NO_WINDOW|DETACHED_PROCESS|STARTUPINFO|STARTF_",
    "one-OS signals and console events": r"CTRL_BREAK_EVENT|CTRL_C_EVENT|\bSIGBREAK\b"
                                         r"|signal\.SIG(?:KILL|HUP|USR1|USR2|CHLD|ALRM|PIPE|QUIT|STOP|CONT|WINCH|TSTP)\b",
    "POSIX sessions and process groups": r"start_new_session|preexec_fn|\bos\.setsid\b|\bos\.killpg\b|\bos\.getpgid\b",
    "event loops and their OS hooks": r"SelectorEventLoop|ProactorEventLoop|EventLoopPolicy|\badd_signal_handler\b"
                                      r"|\badd_reader\b|\bAF_UNIX\b",
    # Not `shutil.which`, `os.pathsep` or `os.linesep` (#713 review nit): 9, 4 and 0 area files on 2026-12-06, used
    # for ordinary lookups far more than for OS branches; their differences are left to full runs (ARC-154).
    "paths and file modes": r"\bPurePosixPath\b|\bPureWindowsPath\b|\bos\.symlink\b|\bos\.chmod\b",
}
PYTHON_PLATFORM_MARKER = re.compile("|".join(f"(?:{pattern})" for pattern in PYTHON_PLATFORM_MARKERS.values()))
NATIVE_RUNS = "macOS and Windows run the Rust selection, and the Python areas that hold a platform-marked file"

# The repository-scan suite: joins every non-empty Rust selection.
SCAN_PACKAGE_DIR = "tests/acceptance"
# The repository-scan tests that read the clients' own files (scripts, scenes, resources, shaders): a change to one
# of those files selects them by this rule, whatever else it reaches.
CLIENT_SCANS = ("client_rules", "client_text", "attribute_labels", "attribute_consumers", "currency_names")
CLIENT_FILE_SUFFIXES = (".gd", ".tscn", ".tres", ".gdshader", ".gdshaderinc")

# Seconds of selected tests per Linux shard (ARC-110 weights are Windows seconds, ~1.3x Linux): a hub change
# lands on 6 shards, like the full run, and a single crate on one.
SECONDS_PER_SHARD = 1300
MAX_SHARDS = 6


class Unknown(Exception):
    """The selection cannot be computed: the run is full."""


@dataclass
class Package:
    name: str
    directory: str  # relative to the repository root, `/`-separated, no trailing slash
    tests: dict[str, str]  # test target name -> its home prefix (`tests/x.rs` -> `tests/x`)
    has_lib: bool
    has_bin: bool
    depends_on: set[str]  # workspace packages, every dependency kind


@dataclass
class Workspace:
    packages: dict[str, Package]

    @classmethod
    def from_metadata(cls, metadata: dict) -> Workspace:
        root = Path(metadata["workspace_root"]).resolve()

        def relative(path: str) -> str:
            return Path(path).resolve().relative_to(root).as_posix()

        directories = {
            package["name"]: relative(str(Path(package["manifest_path"]).parent)) for package in metadata["packages"]
        }
        by_directory = {directory: name for name, directory in directories.items()}
        packages: dict[str, Package] = {}
        for package in metadata["packages"]:
            name, directory = package["name"], directories[package["name"]]
            tests: dict[str, str] = {}
            kinds: set[str] = set()
            for target in package["targets"]:
                kinds.update(target["kind"])
                if target["kind"] == ["test"]:
                    home = posixpath.relpath(relative(target["src_path"]), directory or ".")
                    home = home[: -len("/main.rs")] if home.endswith("/main.rs") else home.removesuffix(".rs")
                    tests[target["name"]] = home
            depends = {
                by_directory[relative(dependency["path"])]
                for dependency in package["dependencies"]
                if dependency.get("path") and relative(dependency["path"]) in by_directory
            }
            packages[name] = Package(name, directory, tests, "lib" in kinds or "proc-macro" in kinds,
                                     "bin" in kinds, depends - {name})
        return cls(packages)

    def owner(self, path: str) -> Package | None:
        """The package whose directory is the longest prefix of `path`."""
        best: Package | None = None
        for package in self.packages.values():
            if package.directory and (path.startswith(package.directory + "/")):
                if best is None or len(package.directory) > len(best.directory):
                    best = package
        return best

    def dependents(self, names: set[str]) -> set[str]:
        """`names` and every package that depends on one of them, transitively."""
        found = set(names)
        changed = True
        while changed:
            changed = False
            for package in self.packages.values():
                if package.name not in found and package.depends_on & found:
                    found.add(package.name)
                    changed = True
        return found

    def scan_package(self) -> str | None:
        return next((p.name for p in self.packages.values() if p.directory == SCAN_PACKAGE_DIR), None)


@dataclass
class Selection:
    full: list[str] = field(default_factory=list)  # why the run must be full; empty when it need not be
    packages: set[str] = field(default_factory=set)  # every target of these
    tests: dict[str, set[str]] = field(default_factory=dict)  # test target -> owning packages
    changed_tests: set[str] = field(default_factory=set)  # targets a changed test file selected (rule 1, I-1)
    python: set[str] = field(default_factory=set)
    godot: bool = False
    farfield: bool = False  # a Godot target an impact run gives its own job (ci_godot.IMPACT_OWN_JOB)
    seat3d: bool = False  # the 3D seat gate (SEAT3D_PATHS)
    removability: bool = False
    platforms: bool = False
    native_python: set[str] = field(default_factory=set)  # areas holding a platform-marked changed file (#713)
    reasons: list[str] = field(default_factory=list)

    def add_test(self, target: str, package: str) -> None:
        self.tests.setdefault(target, set()).add(package)

    def core(self, workspace: Workspace) -> dict:
        """The Rust selection as ci_shard.py reads it: partition units, and who owns each."""
        owners: dict[str, set[str]] = {}
        for name in sorted(self.packages):
            for target in workspace.packages[name].tests:
                owners.setdefault(target, set()).add(name)
        for target, names in self.tests.items():
            owners.setdefault(target, set()).update(names)
        lib = sorted(n for n in self.packages if workspace.packages[n].has_lib)
        bins = sorted(n for n in self.packages if workspace.packages[n].has_bin)
        units = ([ci_shard.LIB_BINS] if lib or bins else []) + ([ci_shard.DOC] if lib else []) + sorted(owners)
        return {
            "schema": 1,
            "units": units,
            "lib_packages": lib,
            "bin_packages": bins,
            "owners": {target: sorted(names) for target, names in sorted(owners.items())},
        }

    def shards(self, workspace: Workspace) -> list[str]:
        units = self.core(workspace)["units"]
        if not units:
            return []
        load = sum(ci_shard.WEIGHTS.get(unit, ci_shard.DEFAULT_WEIGHT) for unit in units)
        count = max(1, min(MAX_SHARDS, math.ceil(load / SECONDS_PER_SHARD)))
        return [f"{index}/{count}" for index in range(1, count + 1)]


Readers = Callable[[str], list[str]]


# A reader query that starting with WORD matches the rest as a whole word (`git grep -w`): a content root's
# readers name it in any form, `"worlds"`, `join("../../worlds")`, `concat!(…, "/../../worlds/…")`.
WORD = "word:"


def git_readers(prefix: str, root: Path = ROOT) -> list[str]:
    """The tracked Rust files that name `prefix` (as a whole word when it starts with WORD)."""
    word = prefix.startswith(WORD)
    needle = prefix[len(WORD):] if word else prefix
    result = subprocess.run(["git", "grep", "-l", "-F", *(["-w"] if word else []), needle, "--", "*.rs"],
                            cwd=root, capture_output=True, text=True)
    if result.returncode not in (0, 1):
        raise Unknown(f"`git grep {prefix}` failed: {result.stderr.strip()}")
    return [line for line in result.stdout.splitlines() if line]


GUIDE_TEST_TARGET = "guide"
"""The test target that checks the guide's links into the specifications (`tools/cli/tests/guide.rs`)."""


def is_guide_linked_spec(path: str) -> bool:
    """A specification under docs/ that is code only because a guide page links into it (`data_prefix`)."""
    return path.startswith("docs/") and not path.startswith(("docs/guide/", "docs/reference/"))


def data_prefix(path: str) -> str:
    """The directory a reader names: the first two segments of a deeper path, else the path itself. A
    specification under docs/ that is code (ci_changes.is_docs) is so because a guide page links into it:
    its reader is the guide's own test, which names docs/guide."""
    if path.startswith("docs/") and not path.startswith(("docs/guide/", "docs/reference/")):
        return "docs/guide"
    parts = path.split("/")
    return "/".join(parts[:2]) if len(parts) > 2 else path


def python_tests_home(path: str) -> str | None:
    """`<area>/tests` when `path` is under a Python area's own tests directory, else None (#660)."""
    return next((f"{area}/tests" for area in PYTHON_AREAS if path.startswith(f"{area}/tests/")), None)


def target_of(package: Package, inner: str) -> str | None:
    """The test target whose own file or module directory holds `inner` (a path inside the package)."""
    return next((t for t, home in package.tests.items() if inner == home + ".rs" or inner.startswith(home + "/")),
                None)


def module_users(package: Package, inner: str, readers: Readers) -> list[str]:
    """The test targets of `package` that declare the shared test module `inner` (`tests/m.rs` or
    `tests/m/...`) with `mod m;`; every test target when none is found (fail closed)."""
    module = inner.split("/")[1].removesuffix(".rs")
    users = set()
    for reader in readers(f"mod {module};"):
        if reader.startswith(package.directory + "/tests/"):
            target = target_of(package, reader[len(package.directory) + 1:])
            if target is not None:
                users.add(target)
    return sorted(users) or sorted(package.tests)


def data_users(package: Package, inner: str, readers: Readers) -> list[str]:
    """The test targets of `package` that read the test data file `inner` (`tests/...`, not a `.rs` file): the union
    of the targets whose Rust files name its path under `tests/`, name its directory, or (inside that directory, as
    `include_str!("arrivals.yaml")` does) its bare file name, and, when it sits in a test module's directory
    (`tests/m/...`), every target that declares `mod m;`. Never the first hit alone: #674 review, where
    `tests/acceptance/tests/newcomers/arrivals.yaml` is read by `newcomers/mod.rs`, which four targets declare, and
    by name by `newcomers_refusals.rs`. #664: `tests/fixtures/posture_life/SOURCE.md` is named by `posture_life.rs`
    through `"/tests/fixtures/posture_life"`. Empty when nothing reads it: the caller then fails closed. A data file
    is never a shared test module in its own right, which would select every target.

    Only Rust readers in this package are seen. A reader in another package, a Python test or a Godot script is
    invisible here, as it was before: such a file falls under the rule that fails closed when nothing is found."""
    relative = inner[len("tests/"):]
    directory = relative.rsplit("/", 1)[0] if "/" in relative else ""
    tests_dir = package.directory + "/tests/"
    users: set[str] = set()

    def add(reader: str) -> None:
        if reader.startswith(tests_dir):
            within = reader[len(package.directory) + 1:]
            target = target_of(package, within)
            users.update({target} if target is not None else module_users(package, within, readers))

    for reader in readers(relative):
        add(reader)
    if directory:
        for reader in readers(directory):
            add(reader)
        for reader in readers(relative.rsplit("/", 1)[1]):
            if reader.startswith(tests_dir + directory + "/"):
                add(reader)
        if "/" not in directory and target_of(package, inner) is None:
            declared = [r for r in readers(f"mod {directory};") if r.startswith(tests_dir)]
            for reader in declared:
                target = target_of(package, reader[len(package.directory) + 1:])
                if target is not None:
                    users.add(target)
    return sorted(users)


def select_in_package(selection: Selection, workspace: Workspace, package: Package, path: str,
                      readers: Readers) -> None:
    inner = path[len(package.directory) + 1:]
    if inner.startswith("tests/"):
        target = target_of(package, inner)
        if target is not None:
            selection.add_test(target, package.name)
            selection.changed_tests.add(target)
            selection.reasons.append(f"{path}: test target {package.name}::{target}")
            return
        if not inner.endswith(".rs"):
            users = data_users(package, inner, readers)
            if users:
                for target in users:
                    selection.add_test(target, package.name)
                selection.reasons.append(f"{path}: test data of {len(users)} test target(s) of {package.name} "
                                         f"that name it or its directory")
                return
        users = module_users(package, inner, readers)
        for target in users:
            selection.add_test(target, package.name)
            selection.changed_tests.add(target)
        selection.reasons.append(f"{path}: a shared test module of {len(users)} test target(s) of {package.name}")
        return
    reached = workspace.dependents({package.name})
    selection.packages |= reached
    selection.reasons.append(f"{path}: {package.name} and {len(reached) - 1} dependent package(s)")


def select_readers(selection: Selection, workspace: Workspace, path: str, readers: Readers) -> bool:
    """Selects the Rust readers of a data path; whether any was found. A test file that names the path
    selects its target; a package's source that names it (an `include_str!` fixture, a default path, a
    launcher) selects that whole package. Under a content root, the readers are every Rust file that names
    the root itself, since its readers also list directories (red-team B-2)."""
    root = content_root(path)
    home = None if root else python_tests_home(path)
    prefixes = [f"{WORD}{root}"] if root else [home or data_prefix(path)]
    prefix = " or ".join(prefixes)
    # A Python area's own test file (#660): its area runs it (flag_data). A Rust test that runs a script from that
    # directory may import it (correction_mcp_player.py imports test_play_mcp), so test targets are matched by the
    # directory; a package's source only by the file's full path, never by a mention of the area (a doc comment in
    # tools/cli/src/reference/pages.rs selected the whole binary, and farfield with it). A directory below the area's
    # tests (a fixtures directory a source lists) counts as the full path of every file in it.
    named = None
    if home:
        parts = path[len(home) + 1:].split("/")
        named = {r for i in range(1, len(parts) + 1) for r in readers(f"{home}/{'/'.join(parts[:i])}")}
    tests: list[tuple[str, str]] = []
    sources: set[str] = set()
    for reader in sorted({reader for query in prefixes for reader in readers(query)}):
        package = workspace.owner(reader)
        if package is None:
            continue
        inner = reader[len(package.directory) + 1:]
        target = target_of(package, inner)
        if target is not None:
            tests.append((target, package.name))
        elif inner.startswith("tests/"):
            tests += [(name, package.name) for name in module_users(package, inner, readers)]
        elif named is None or reader in named:
            sources.add(package.name)
    if is_guide_linked_spec(path):
        # A specification a guide page links into is read by the guide's own test alone, which checks the links
        # (ci_changes.guide_link_targets, F-25d-2). Other Rust files that name docs/guide (the far-field checks,
        # for example) do not read the specification: #684, a docs-only change, ran the Godot tests through them.
        tests = [(target, name) for target, name in tests if target == GUIDE_TEST_TARGET]
        sources = set()
    for target, package_name in tests:
        selection.add_test(target, package_name)
    selection.packages |= sources
    if tests or sources:
        selection.reasons.append(f"{path}: {len(tests)} test target(s) and {len(sources)} package(s) whose Rust "
                                 f"files name {prefix}")
    return bool(tests or sources)


def content_root(path: str) -> str | None:
    return next((root for root in CONTENT_ROOTS if path.startswith(root + "/")), None)


def fast_covered(path: str) -> bool:
    """Whether a `fast` command names this file (a script and its self-test), or it is a packaging input."""
    if path.startswith(FAST_COVERED_PREFIXES):
        return True
    return any(path in command for command in ci_layer.LAYERS["fast"])


def ignored_coverage() -> dict[str, str]:
    """Test targets whose tests run only with `--ignored`, and where a pull request runs them: `godot` (the
    Godot client tests, ci_godot.GODOT_TESTS), a Python area (the `python` layer's ignored commands, and its test
    files that start one, ci_ignored.ELSEWHERE), or
    `nightly` (any other layer's; no per-PR job runs them). `late` is nightly too, but for a list that a full run does
    not have either (ci_godot.GODOT_NIGHTLY, ci_layer.ACCEPTANCE), so a changed file of it does not make the run full: a
    full run would cost every job and still not run it. Read from the layers, not restated."""
    def target(command: list[str]) -> str | None:
        return command[command.index("--test") + 1] if "--ignored" in command and "--test" in command else None

    coverage = {name: "godot" for name in ci_godot.GODOT_TESTS}
    coverage |= dict.fromkeys([*ci_godot.GODOT_NIGHTLY, *ci_layer.ACCEPTANCE,
                               *(ci_ignored.parts(test)[1] for test in ci_ignored.KNOWN_FAILING)], "late")
    for area, command in ci_layer.PYTHON_AREA_COMMANDS:
        if target(command):
            coverage.setdefault(target(command), area)
        # A test that a Python file of the area starts (#1037).
        coverage |= {ci_ignored.parts(test)[1]: area for test, file in ci_ignored.ELSEWHERE.items()
                     if ci_ignored.runs_file(command, file)}
    for commands in ci_layer.LAYERS.values():
        for command in commands:
            if target(command):
                coverage.setdefault(target(command), "nightly")
    return coverage


def cover_selected(selection: Selection, workspace: Workspace) -> None:
    """Every selected test runs somewhere (frozen I-1): a target whose tests need `--ignored` adds the layer
    that runs them; a changed test file whose layer no PR runs makes the run full (but `late`, `ignored_coverage`). A selection that reaches
    the binary's package also runs the Godot client tests and the binary-driving Python areas (M-1)."""
    coverage = ignored_coverage()
    for target in sorted(selection.tests):
        where = coverage.get(target)
        if where == "godot" and target in ci_godot.IMPACT_OWN_JOB:
            selection.farfield = True
            selection.reasons.append(f"{target}: its ignored tests run in {ci_godot.IMPACT_OWN_JOB[target]}")
        elif where == "godot":
            selection.godot = True
            selection.reasons.append(f"{target}: its ignored tests run in impact-godot")
        elif where == "nightly" and target in selection.changed_tests:
            selection.full.append(f"{target}: a changed test file whose tests only a nightly layer runs")
        elif where in ("nightly", "late"):
            selection.reasons.append(f"{target}: its ignored tests run nightly and at the milestone only")
        elif where is not None:
            selection.python.add(where)
            selection.reasons.append(f"{target}: its ignored tests run in impact-python ({where})")
    binary = next((p.name for p in workspace.packages.values() if p.directory == BINARY_PACKAGE_DIR), None)
    if binary is not None and binary in selection.packages:
        selection.godot = True
        selection.farfield = True
        selection.python.update(BINARY_AREAS)
        selection.reasons.append(f"{binary} is selected: the Godot client tests and the Python areas that "
                                 "drive the binary run too")


def flag_data(selection: Selection, path: str) -> bool:
    """Python, Godot and removability flags of a non-package path; whether any claimed it."""
    claimed = False
    if path in PYTHON_ROOT_FILES:
        selection.python.update(PYTHON_AREAS)
        selection.reasons.append(f"{path}: every Python area")
        claimed = True
    for area in PYTHON_AREAS:
        if path.startswith(area + "/"):
            selection.python.add(area)
            selection.reasons.append(f"{path}: Python area {area}")
            claimed = True
    for area in sorted(python_data_areas(path)):
        selection.python.add(area)
        selection.reasons.append(f"{path}: data that Python area {area}'s tests read")
        claimed = True
    if posixpath.basename(path) == "pyproject.toml" and CONFINEMENT_AREA not in selection.python:
        # clients/agent's confinement test (INV-S27-9, test_mcp_confined.py) reads every pyproject.toml in the
        # repository: a member's manifest that declares `mcp` breaks it (#631).
        selection.python.add(CONFINEMENT_AREA)
        selection.reasons.append(f"{path}: {CONFINEMENT_AREA}'s confinement test reads every pyproject.toml")
        claimed = True
    if path.startswith(PROBE_PATHS):
        selection.python.add(PROBE_AREA)
        selection.reasons.append(f"{path}: the memory scale probe ({PROBE_AREA})")
        claimed = True
    root = content_root(path)
    if root is not None:
        selection.godot = True
        selection.farfield = True
        selection.python.update(BINARY_AREAS)
        if root == "presentation":
            selection.python.add(ci_layer.PIPELINE)
        selection.reasons.append(f"{path}: content root {root}/: the Godot client tests and the Python areas "
                                 "that drive the binary")
        claimed = True
    if path.startswith(GODOT_PREFIXES) or path in GODOT_FILES:
        selection.godot = True
        selection.reasons.append(f"{path}: the Godot client tests")
        claimed = True
    if path.startswith(FARFIELD_CLIENT_PREFIXES):
        # Both clients load these at run time, and no Rust file names them, so readers cannot link them to
        # client_far_field: a change here may break the far-field renders (#674 review C).
        selection.farfield = True
        selection.reasons.append(f"{path}: a Godot client the far-field check runs: farfield")
    if path.startswith(REMOVABILITY_PREFIXES) or path in PYTHON_ROOT_FILES:
        selection.removability = True
    return claimed


def is_platform_path(path: str) -> bool:
    return bool(PLATFORM_SEGMENT.search(path)) or path.endswith(PLATFORM_SUFFIXES) or path.startswith(
        PLATFORM_PREFIXES)


def select(paths: list[str], workspace: Workspace, readers: Readers, changed_lines: list[str],
           is_docs: Callable[[str], bool], versions: Callable[[str], list[str]]) -> Selection:
    """The impact selection of a change set. `versions` gives a changed file's texts at the base and the head
    (those that exist): a Python file that names the platform anywhere in either makes the change platform-specific
    and runs its own area natively."""
    selection = Selection()
    rust = False
    for path in paths:
        if is_docs(path):
            continue
        if path in GLOBAL_FILES or path.startswith(GLOBAL_PREFIXES):
            selection.full.append(f"{path}: a build root or the CI definition")
            continue
        if (seat := reaches_seat3d(path)) is not None:
            selection.seat3d = True
            selection.reasons.append(f"{path}: {seat}: seat3d runs")
        area_script = path in PYTHON_AREA_SCRIPTS
        if area_script:
            # Checked before `fast`: a script `fast` runs one way (a scan, a self-test) may also be run another
            # way by an area's command (the optional packs' `run`), which only that area exercises. It then
            # falls through: its Rust readers are selected too, as for any other path.
            areas = sorted(PYTHON_AREA_SCRIPTS[path])
            selection.python.update(areas)
            selection.reasons.append(f"{path}: the script Python area(s) {', '.join(areas)} run")
        elif fast_covered(path):
            selection.reasons.append(f"{path}: covered by fast")
            continue
        marker = None
        if path.endswith(".py"):
            marker = next((m for text in versions(path) if (m := PYTHON_PLATFORM_MARKER.search(text))), None)
        if is_platform_path(path):
            selection.platforms = True
            selection.reasons.append(f"{path}: platform-specific: {NATIVE_RUNS}")
        elif marker is not None:
            selection.platforms = True
            selection.reasons.append(f"{path}: names the platform (`{marker.group(0)}`, anywhere in the file at "
                                     f"the base or the head): {NATIVE_RUNS}")
        if path.endswith(".py") and (marker is not None or is_platform_path(path)):
            owners = {area for area in PYTHON_AREAS if path.startswith(area + "/")} | PYTHON_AREA_SCRIPTS.get(path, set())
            selection.native_python |= owners
            if owners:
                selection.reasons.append(f"{path}: natively on Windows and macOS: {', '.join(sorted(owners))}")
        if path.endswith("/Cargo.toml"):
            selection.removability = True
        package = workspace.owner(path)
        if package is not None:
            rust = True
            select_in_package(selection, workspace, package, path, readers)
            flag_data(selection, path)
            continue
        claimed = flag_data(selection, path) or area_script
        named = select_readers(selection, workspace, path, readers)
        rust = rust or named
        if not (claimed or named):
            # A platform file nothing reads (a new .ps1 or launcher) is unknown too: full, on every OS.
            selection.full.append(f"{path}: no rule names it and no Rust file reads it")
    if any(PLATFORM_LINE.search(line) for line in changed_lines):
        selection.platforms = True
        selection.reasons.append(f"a changed line branches on the platform: {NATIVE_RUNS}")
    if any(name in line for line in changed_lines for name in REMOVABILITY_NAMES):
        selection.removability = True
        selection.reasons.append("a changed line names the LM controller or the 3D client: removability runs")
    scan = workspace.scan_package()
    if rust and scan is not None:
        selection.packages.add(scan)
    # The scans that read the clients' own files, explicitly, for any client script, scene, resource or shader
    # (#608's red-team note, coordinator 2026-12-07): today a client path reaches them only because some Rust files
    # happen to name the client prefixes; this must not rest on that.
    client_files = [path for path in paths if path.startswith("clients/") and path.endswith(CLIENT_FILE_SUFFIXES)]
    if client_files and scan is not None:
        present = [t for t in CLIENT_SCANS if t in workspace.packages[scan].tests]
        for target in present:
            selection.add_test(target, scan)
        if present:
            selection.reasons.append(f"{client_files[0]}: a client file the client scans read: {', '.join(present)}")
    cover_selected(selection, workspace)
    return selection


# ------------------------------------------------------------------------------------- real inputs


def workspace_of(root: Path = ROOT) -> Workspace:
    """The workspace from `cargo metadata --no-deps` (no build, no network). Any failure is Unknown."""
    try:
        result = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1", "--offline"],
                                cwd=root, capture_output=True, text=True)
    except OSError as error:
        raise Unknown(f"cargo metadata: {error}") from error
    if result.returncode != 0:
        raise Unknown(f"cargo metadata failed: {result.stderr.strip()[:400]}")
    try:
        return Workspace.from_metadata(json.loads(result.stdout))
    except (KeyError, ValueError) as error:
        raise Unknown(f"cargo metadata unreadable: {error}") from error


def git_text(revision: str, path: str, root: Path = ROOT) -> str | None:
    """`path`'s text at `revision`: None when the revision has no such file (an addition or a deletion); any other
    git failure raises Unknown, so the run fails closed to full rather than missing a platform marker (#713 R2)."""
    result = subprocess.run(["git", "show", f"{revision}:{path}"], cwd=root, capture_output=True, text=True,
                            encoding="utf-8", errors="replace")
    if result.returncode == 0:
        return result.stdout
    # git says "exists on disk, but not in <sha>" for a commit it does not have (a shallow fetch) as well as for a
    # file the commit lacks: only a commit that exists makes the answer "no such file".
    known = subprocess.run(["git", "cat-file", "-e", f"{revision}^{{commit}}"], cwd=root, capture_output=True)
    if known.returncode == 0 and ("does not exist" in result.stderr or "exists on disk, but not in" in result.stderr):
        return None
    raise Unknown(f"`git show {revision}:{path}` failed: {result.stderr.strip()}")


def file_versions(base: str, head: str, root: Path = ROOT) -> Callable[[str], list[str]]:
    """A changed file's texts at the merge base of `base` and `head` (where the three-dot diff starts) and at the
    head, those that exist. The merge base is found once; failing to find it raises Unknown (full)."""
    result = subprocess.run(["git", "merge-base", base, head], cwd=root, capture_output=True, text=True)
    if result.returncode != 0 or not result.stdout.strip():
        raise Unknown(f"`git merge-base {base} {head}` failed: {result.stderr.strip()}")
    merge_base = result.stdout.strip()

    def versions(path: str) -> list[str]:
        texts = [git_text(merge_base, path, root), git_text(head, path, root)]
        return [text for text in texts if text is not None]

    return versions


def changed_lines(base: str, head: str) -> list[str]:
    """The added and removed lines of the diff's Rust and Python files."""
    result = subprocess.run(["git", "diff", "-U0", "--no-renames", f"{base}...{head}", "--", "*.rs", "*.py", "*.gd"],
                            cwd=ROOT, capture_output=True, text=True)
    if result.returncode != 0:
        raise Unknown(f"git diff failed: {result.stderr.strip()}")
    return [line[1:] for line in result.stdout.splitlines()
            if line[:1] in "+-" and not line.startswith(("+++", "---"))]


# ------------------------------------------------------------------------------------------ self-test
# The synthetic workspace and the cases live in ci_impact_selftest.py; these two names stay here for callers.


def synthetic() -> Workspace:
    import ci_impact_selftest  # beside this script; imported late: it imports this module

    return ci_impact_selftest.synthetic()


def self_test(is_docs: Callable[[str], bool] | None = None) -> int:
    import ci_impact_selftest

    return ci_impact_selftest.self_test(is_docs)


def main(arguments: list[str]) -> int:
    import ci_changes

    if arguments == ["--self-test"]:
        return self_test(ci_changes.is_docs)
    if len(arguments) == 4 and arguments[0] == "--base" and arguments[2] == "--head":
        base, head = arguments[1], arguments[3]
        paths = ci_changes.git_diff(base, head, False)
        workspace = workspace_of()
        selection = select(paths, workspace, git_readers, changed_lines(base, head), ci_changes.is_docs,
                           file_versions(base, head))
        print("\n".join(f"[impact] {reason}" for reason in selection.reasons + selection.full))
        print(json.dumps({"full": selection.full, "shards": selection.shards(workspace),
                          "python": sorted(selection.python), "godot": selection.godot,
                          "removability": selection.removability, "platforms": selection.platforms,
                          "core": selection.core(workspace)}, indent=1))
        return 0
    print("usage: ci_impact.py --base SHA --head SHA | --self-test", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
