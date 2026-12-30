"""The self-test of `scripts/ci_impact.py`: a synthetic workspace of MineWorld's shape and the cases its
selection must give (run by `ci_impact.py --self-test` and by `ci_changes.py --self-test`, in `fast`).

Kept apart from the selection itself so that module stays reviewable (#540 red-team note 2).
Python >= 3.11 (`ci_shard.py` reads TOML with `tomllib`); run it with `uv run python` where the system Python
is older.
"""

from __future__ import annotations

import subprocess
import tempfile
from collections.abc import Callable
from pathlib import Path

import ci_shard
import re

from ci_impact import (BINARY_AREAS, FARFIELD_CLIENT_PREFIXES, MAX_SHARDS, PROBE_AREA, PYTHON_AREAS,
                       PYTHON_PLATFORM_MARKER, PYTHON_PLATFORM_MARKERS, SEAT3D_PATHS, WORD, Selection, Unknown,
                       Workspace, file_versions, git_readers, git_text, reaches_seat3d, select)


def synthetic() -> Workspace:
    """A workspace of MineWorld's shape: a hub (kernel), a leaf System Pack, the installed set, the CLI
    that links everything, the server, the scan suite and a dev-only test helper."""

    def package(name, directory, tests=(), deps=(), lib=True, binary=False, homes=None):
        targets = [{"kind": ["lib"], "name": name, "src_path": f"/w/{directory}/src/lib.rs"}] if lib else []
        if binary:
            targets.append({"kind": ["bin"], "name": name, "src_path": f"/w/{directory}/src/main.rs"})
        for test in tests:
            home = (homes or {}).get(test, f"tests/{test}.rs")
            targets.append({"kind": ["test"], "name": test, "src_path": f"/w/{directory}/{home}"})
        return {"name": name, "manifest_path": f"/w/{directory}/Cargo.toml", "targets": targets,
                "dependencies": [{"name": d, "path": f"/w/{p}"} for d, p in deps] + [{"name": "serde"}]}

    return Workspace.from_metadata({"workspace_root": "/w", "packages": [
        package("mw-contracts", "contracts", ["schema"]),
        package("mw-kernel", "kernel", ["clock"], [("mw-contracts", "contracts")]),
        package("mw-economy", "systems/economy", ["ledger"], [("mw-kernel", "kernel")]),
        package("mw-weather", "systems/weather", [], [("mw-kernel", "kernel")]),
        package("mw-installed", "systems/installed", [], [("mw-economy", "systems/economy"),
                                                          ("mw-weather", "systems/weather"),
                                                          ("mw-posture", "systems/posture")]),
        package("mw-server", "server", ["handshake"], [("mw-kernel", "kernel")]),
        package("mw-cli", "tools/cli", ["market_town", "guide", "client_2d", "milestone_d", "speech_both_ways",
                                    "posture_life", "client_far_field"],
                [("mw-installed", "systems/installed"), ("mw-server", "server"), ("mw-support", "tests/support")],
                lib=False, binary=True, homes={"guide": "tests/guide/main.rs"}),
        package("mw-support", "tests/support", ["scratch"]),
        package("mw-acceptance", "tests/acceptance", ["client_rules", "newcomers_admission", "newcomers_refusals",
                                                         "newcomers_resume", "newcomers_variants"],
                [("mw-kernel", "kernel")]),
        package("mw-posture", "systems/posture", ["worlds"], [("mw-kernel", "kernel")]),
        package("mw-worldpack", "worldpack", ["place_uses", "loading"], [("mw-contracts", "contracts")]),
    ]})


SYNTHETIC_READERS = {
    # Content roots are searched by the root's own name (B-2): an include_str! fixture in a crate's source,
    # a directory-listing test, a CLI test.
    # As git grep -w finds them: "worlds", join("../../worlds"), concat!(…, "/../../worlds/…").
    "word:worlds": ["systems/weather/src/fixture.rs", "tools/cli/tests/market_town.rs",
                    "systems/posture/tests/worlds.rs", "tools/cli/tests/guide.rs"],
    "clients/2d": ["tools/cli/tests/client_2d.rs", "tools/cli/src/launch.rs", "tools/cli/tests/godot2d/mod.rs"],
    # #674: the far-field check reads the 3D client; nothing else here does.
    "clients/3d-spike": ["tools/cli/tests/client_far_field.rs"],
    "clients/shared": ["tests/acceptance/tests/client_rules.rs"],
    "mod godot2d;": ["tools/cli/tests/client_2d.rs"],
    # #664: a fixture directory, named by the one test that reads it (`concat!(…, "/tests/fixtures/posture_life")`).
    "fixtures/posture_life": ["tools/cli/tests/posture_life.rs"],
    # #674 review: a data file in a test module's directory, read by the module by bare name and by one target by path.
    # The same outside the scan package (which joins every selection whole, so it cannot tell): a data file in
    # mw-cli's `godot2d` module, read by the module by bare name and by `guide.rs` by path.
    "godot2d/scene.txt": ["tools/cli/tests/guide.rs"],
    # Named by path by guide.rs alone; nothing in the module names it: only `mod godot2d;` links client_2d.
    "godot2d/config.txt": ["tools/cli/tests/guide.rs"],
    "scene.txt": ["tools/cli/tests/godot2d/mod.rs"],
    "newcomers/arrivals.yaml": ["tests/acceptance/tests/newcomers_refusals.rs"],
    "arrivals.yaml": ["tests/acceptance/tests/newcomers/mod.rs", "tests/acceptance/tests/newcomers_refusals.rs"],
    "mod newcomers;": ["tests/acceptance/tests/newcomers_admission.rs", "tests/acceptance/tests/newcomers_refusals.rs",
                        "tests/acceptance/tests/newcomers_resume.rs", "tests/acceptance/tests/newcomers_variants.rs"],
    "docs/guide": ["tools/cli/tests/guide/page_run.rs", "kernel/src/lib.rs", "tools/cli/tests/client_far_field.rs"],
    "scripts/depiction_variant.py": ["tools/cli/tests/guide.rs"],
    # A synthetic Rust reader of an area's script: the area does not end the classification (#665 review).
    "scripts/check_optional_packs.py": ["tools/cli/tests/guide.rs"],
    "sdk/python": [],
    # #660: a Python area's tests. A Rust test runs a script from the directory (and that script imports its
    # siblings); the binary's source names one test file by its full path, in a doc comment, as pages.rs does.
    "clients/agent": ["tools/cli/tests/market_town.rs", "tools/cli/src/reference/pages.rs"],
    # As git grep -F finds them: every file that names a path below the directory names the directory too.
    "clients/agent/tests": ["tools/cli/tests/market_town.rs", "tools/cli/src/reference/pages.rs",
                            "tests/support/src/lib.rs"],
    "clients/agent/tests/test_reference_pages.py": ["tools/cli/src/reference/pages.rs"],
    # A fixtures directory below the tests that a source lists: its files select that source's package.
    "clients/agent/tests/fixtures": ["tests/support/src/lib.rs"],
    # Readers of the CI definition and build configuration, so that only GLOBAL_PREFIXES (not the "nothing
    # reads it" fallback) can make these paths full (coordinator mutation of 2026-11-29).
    ".github/workflows": ["tools/cli/tests/guide.rs"],
    ".cargo/config.toml": ["tools/cli/tests/guide.rs"],
    ".config/nextest.toml": ["tools/cli/tests/guide.rs"],
    "scripts/test_ci_execution.py": ["tools/cli/tests/guide.rs"],
}

# A changed file's texts at the merge base and the head, for the whole-file platform scan (#712 review, #713);
# any other path has none.
SYNTHETIC_TEXTS: dict[str, list[str]] = {
    "sdk/python/mineworld/client.py": ["import json\n\ndef connect():\n    return json.dumps({})\n"],
    "sdk/python/mineworld/branch.py": ["def pick():\n    return 1\n",
                                       'import sys\n\ndef pick():\n    if sys.platform == "win32":\n        return 2\n'],
    "sdk/python/mineworld/console.py": ["import msvcrt\n\ndef key():\n    return msvcrt.getwch()\n"] * 2,
    "cognition/lm-controller/src/mineworld_cognition/backend/winjob.py":
        ["import ctypes\n\ndef assign(handle):\n    return ctypes.windll.kernel32.AssignProcessToJobObject(handle)\n"],
    # The head removes the platform branch: the base still names it, so the change is platform-specific.
    "sdk/python/mineworld/session.py": ["import os\n\ndef detach():\n    os.setsid()\n", "def detach():\n    pass\n"],
    "scripts/check_optional_packs.py": ["import sys\nWINDOWS = sys.platform == 'win32'\n"],
}

# One sample per PYTHON_PLATFORM_MARKERS family (#713 R2): the self-test requires exactly these keys, each sample
# matched by its own family's pattern, so a family dropped or emptied fails by name. Several alternatives per family
# are listed: each is checked on its own (a line per alternative).
PLATFORM_SAMPLES: dict[str, list[str]] = {
    "platform names": ['if sys.platform == "win32":', 'if os.name == "nt":', "platform.system()"],
    "Windows-only modules": ["import ctypes", "import msvcrt", "import winreg", "import _winapi"],
    "POSIX-only modules": ["import fcntl", "import termios", "import pwd", "grp.getgrnam(x)", "import resource",
                           "resource.setrlimit(a, b)"],
    "Windows process creation": ["subprocess.CREATE_NEW_PROCESS_GROUP", "CREATE_NO_WINDOW", "DETACHED_PROCESS",
                                 "subprocess.STARTUPINFO()", "STARTF_USESHOWWINDOW"],
    "one-OS signals and console events": ["signal.CTRL_BREAK_EVENT", "signal.CTRL_C_EVENT", "signal.SIGBREAK",
                                          "signal.SIGKILL", "signal.SIGHUP", "signal.SIGCHLD", "signal.SIGUSR1"],
    "POSIX sessions and process groups": ["Popen(x, start_new_session=True)", "preexec_fn=f", "os.setsid()",
                                          "os.killpg(g, s)", "os.getpgid(p)"],
    "event loops and their OS hooks": ["asyncio.SelectorEventLoop()", "asyncio.ProactorEventLoop()",
                                       "asyncio.WindowsSelectorEventLoopPolicy()", "loop.add_signal_handler(s, f)",
                                       "loop.add_reader(fd, f)", "socket.AF_UNIX"],
    "paths and file modes": ["PurePosixPath(x)", "PureWindowsPath(x)", "os.symlink(a, b)", "os.chmod(p, 0o755)"],
}
# Lines that must not mark a file: signals both OSes have, look-alikes, and the lookups left out on purpose.
NOT_PLATFORM = ["signal.SIGINT", "signal.SIGTERM", "import platformdirs", "self.name", "resources = []",
                "pathlib.Path(x)", "os.path.join(a, b)", "shutil.which('uv')", "os.pathsep", "os.linesep"]


def cases() -> list[tuple[str, list[str], list[str], dict]]:
    """(name, paths, changed lines, expected facts). Facts: full (bool), packages (exact set), tests (subset
    that must be selected), notests, absent (packages that must not be), python (exact set), python_has
    (subset), godot, removability, platforms, shards (exact count)."""
    binary = set(BINARY_AREAS)
    return [
        # The memory scale probe (step-28 §15.1.6): its paths select it; other content roots and the rest of
        # cognition do not.
        ("probe: a memory module selects the cognition area and the probe",
         ["cognition/lm-controller/src/mineworld_cognition/memory/retrieve.py"], [],
         {"full": False, "python": {"cognition/lm-controller", PROBE_AREA}}),
        ("probe: the scale harness selects the cognition area and the probe",
         ["cognition/lm-controller/tests/scale_harness.py"], [],
         {"full": False, "python": {"cognition/lm-controller", PROBE_AREA}}),
        # Data a Python area's tests read from outside the area (#829 red-team N2): an evidence cassette (inside
        # the docs set, so is_docs must let it through) and a live gate route fixture select the cognition area.
        ("python data: an evidence cassette under the plans selects the cognition area",
         [".structured-coding/plans/mvp0/dialogue-memory-evidence/session-x/calls.jsonl"], [],
         {"full": False, "python": {"cognition/lm-controller"}}),
        ("python data: a plan's Markdown stays docs and selects nothing",
         [".structured-coding/plans/research-use/overall.md"], [],
         {"full": False, "python": set()}),
        ("python data: a live gate route fixture selects the cognition area",
         ["tools/cli/tests/fixtures/correction-gate/haiku.toml"], [],
         {"python_has": {"cognition/lm-controller"}}),
        ("probe: a controller module selects the cognition area only",
         ["cognition/lm-controller/src/mineworld_cognition/controller/seat.py"], [],
         {"full": False, "python": {"cognition/lm-controller"}}),
        ("probe: the café world selects the binary areas and the probe",
         ["worlds/social-cafe/world.yaml"], [],
         {"full": False, "python": binary | {PROBE_AREA}}),
        ("probe: another world selects the binary areas, not the probe",
         ["worlds/market-town/world.yaml"], [],
         {"full": False, "python": binary}),
        ("single crate: a leaf System Pack reaches the binary, so Godot and Python run (M-1)",
         ["systems/weather/src/lib.rs"], [],
         {"full": False, "packages": {"mw-weather", "mw-installed", "mw-cli", "mw-acceptance"},
          "absent": {"mw-kernel", "mw-economy", "mw-server"}, "python": binary, "godot": True, "platforms": False}),
        ("kernel: every dependent, transitively", ["kernel/src/lib.rs"], [],
         {"full": False, "packages": {"mw-kernel", "mw-economy", "mw-weather", "mw-installed", "mw-server",
                                      "mw-cli", "mw-acceptance", "mw-posture"}, "absent": {"mw-contracts", "mw-support"},
          "godot": True, "python": binary}),
        ("contracts: the clients and the SDK run (M-1)", ["contracts/src/lib.rs"], [],
         {"full": False, "godot": True, "python": binary}),
        ("one test file: that target only", ["tools/cli/tests/market_town.rs"], [],
         {"full": False, "packages": {"mw-acceptance"}, "tests": {"market_town"}, "notests": {"guide", "client_2d"},
          "godot": False, "python": set()}),
        ("B-1: a Godot test file runs the Godot client tests", ["tools/cli/tests/client_2d.rs"], [],
         {"full": False, "tests": {"client_2d"}, "godot": True, "absent": {"mw-cli"}}),
        ("B-1: an LM-only test file runs its Python area", ["tools/cli/tests/milestone_d.rs"], [],
         {"full": False, "tests": {"milestone_d"}, "python": {"cognition/lm-controller"}, "godot": False}),
        ("#1037: a test file whose ignored test a Python file starts runs that file's area", ["worldpack/tests/place_uses.rs"],
         [], {"full": False, "tests": {"place_uses"}, "python": {"tools/worldgen"}, "godot": False}),
        ("#1037: another test file of the same crate does not", ["worldpack/tests/loading.rs"], [],
         {"full": False, "tests": {"loading"}, "python": set()}),
        ("B-1: a test file only a nightly layer runs: full", ["tools/cli/tests/speech_both_ways.rs"], [],
         {"full": True}),
        ("#913: a test file on a nightly-only list: a reason, never a full run", ["tools/cli/tests/posture_life.rs"], [],
         {"full": False, "tests": {"posture_life"}, "godot": False}),
        ("a test target's module directory", ["tools/cli/tests/guide/page_run.rs"], [],
         {"full": False, "tests": {"guide"}, "notests": {"market_town"}}),
        ("a shared Godot test module: its targets and the Godot tests", ["tools/cli/tests/godot2d/mod.rs"], [],
         {"full": False, "tests": {"client_2d"}, "notests": {"market_town", "guide"}, "godot": True}),
        ("a shared test module nobody declares: every target, a nightly one among them: full",
         ["tools/cli/tests/common/mod.rs"], [], {"full": True}),
        # #664: test data under tests/ is data, not a shared module: it selects its readers alone.
        ("#664: a fixture file selects the test that names its directory, not every target",
         ["tools/cli/tests/fixtures/posture_life/SOURCE.md"], [],
         {"full": False, "tests": {"posture_life"}, "notests": {"speech_both_ways", "market_town", "guide"}}),
        ("#664: its whole change set stays an impact run",
         ["tools/cli/tests/fixtures/posture_life/SOURCE.md", "tools/cli/tests/market_town.rs"], [],
         {"full": False, "tests": {"posture_life", "market_town"}, "notests": {"speech_both_ways"}}),
        ("#674 review: data in a test module's directory selects every target that declares the module, and its readers",
         ["tests/acceptance/tests/newcomers/arrivals.yaml"], [],
         {"full": False, "tests": {"newcomers_admission", "newcomers_refusals", "newcomers_resume", "newcomers_variants"}}),
        ("#674 review: data in a module's directory is the union of its readers and the module's users, not the first hit",
         ["tools/cli/tests/godot2d/scene.txt"], [],
         {"full": False, "tests": {"client_2d", "guide"}, "notests": {"market_town", "milestone_d"}}),
        ("#674 review C: data in a module's directory that another target names still selects the module's users",
         ["tools/cli/tests/godot2d/config.txt"], [], {"full": False, "tests": {"client_2d", "guide"}}),
        ("#684: specifications a guide page links into select the guide test alone: no Godot, no far-field",
         ["docs/CORE_CONCEPTS.md", "docs/MODULE_SPEC.md", "docs/decisions/ARC-379.md", "docs/decisions/INDEX.md"], [],
         {"full": False, "tests": {"guide"}, "notests": {"client_far_field", "market_town"}, "godot": False,
          "farfield": False, "absent": {"mw-kernel"}}),
        ("test data nothing names fails closed: every target, a nightly one among them: full",
         ["tools/cli/tests/fixtures/orphan/data.txt"], [], {"full": True}),
        ("a dev-only helper reaches its users", ["tests/support/src/lib.rs"], [],
         {"full": False, "packages": {"mw-support", "mw-cli", "mw-acceptance"}, "absent": {"mw-kernel"}}),
        ("python-only: the SDK", ["sdk/python/mineworld/client.py"], [],
         {"full": False, "packages": set(), "python": {"sdk/python"}, "godot": False, "removability": True,
          "shards": 0}),
        ("python-only: the lock", ["uv.lock"], [],
         {"full": False, "packages": set(), "python": set(PYTHON_AREAS)}),
        ("#660: a Python area's test file: its area and the Rust tests that run scripts from its directory; a "
         "source mentioning another test file does not select the binary, so no Godot and no farfield",
         ["clients/agent/tests/test_play_mcp.py"], [],
         {"full": False, "python": {"clients/agent"}, "tests": {"market_town"}, "absent": {"mw-cli"},
          "godot": False, "farfield": False}),
        ("#660: the area's source keeps the directory match: the binary, Godot and farfield",
         ["clients/agent/src/mineworld_agent/player.py"], [],
         {"full": False, "packages_has": {"mw-cli"}, "godot": True, "farfield": True}),
        ("#660: a test file a source names by its full path still selects that source's package",
         ["clients/agent/tests/test_reference_pages.py"], [],
         {"full": False, "packages_has": {"mw-cli"}, "farfield": True}),
        ("#660: a file in a fixtures directory a source lists selects that package",
         ["clients/agent/tests/fixtures/market-town-start.json"], [],
         {"full": False, "packages_has": {"mw-support"}, "absent": {"mw-cli"}, "farfield": False}),
        ("#712 review: a changed Python line that branches on sys.platform runs its area natively",
         ["sdk/python/mineworld/branch.py"], ['    if sys.platform == "win32":'],
         {"full": False, "python": {"sdk/python"}, "platforms": True, "native": {"sdk/python"}}),
        ("#712 review: an edit to a file that imports msvcrt, on a line that names no platform, runs it natively",
         ["sdk/python/mineworld/console.py"], ["    return 1"],
         {"full": False, "python": {"sdk/python"}, "platforms": True, "native": {"sdk/python"}}),
        ("#712 review: a module that drives the OS through ctypes (winjob.py; its name matches no platform "
         "segment) runs natively", ["cognition/lm-controller/src/mineworld_cognition/backend/winjob.py"], ["x = 1"],
         {"full": False, "python_has": {"cognition/lm-controller"}, "platforms": True,
          "native": {"cognition/lm-controller"}}),
        ("#713: removing a platform branch is platform-specific (the base names it)",
         ["sdk/python/mineworld/session.py"], ["    pass"],
         {"full": False, "platforms": True, "native": {"sdk/python"}}),
        ("#713 R1: only the marked file's area runs natively, never the whole selection: a marked file beside a "
         "Rust change that reaches the binary", ["sdk/python/mineworld/console.py", "server/src/lib.rs"], [],
         {"full": False, "python_has": set(BINARY_AREAS), "platforms": True, "native": {"sdk/python"}}),
        ("#713 R1: an unmarked area changed beside a marked one stays on Linux",
         ["tools/onboarding/src/onboarding/plan.py", "sdk/python/mineworld/console.py"], [],
         {"full": False, "python_has": {"tools/onboarding", "sdk/python"}, "native": {"sdk/python"}}),
        ("#713 R1: a platform-specific Rust change keeps the binary areas on Linux", ["kernel/src/windows.rs"], [],
         {"full": False, "platforms": True, "native": set()}),
        ("#713: a marked repository script runs the areas that run it natively", ["scripts/check_optional_packs.py"],
         [], {"full": False, "platforms": True, "native": {"entities"}}),
        ("#712 review: a plain Python change stays on Linux", ["sdk/python/mineworld/client.py"], ["    return 1"],
         {"full": False, "python": {"sdk/python"}, "platforms": False, "native": set()}),
        ("seat3d: a world's decisions cannot move a body into a chair", ["worlds/market-town/configure/weather.yaml"],
         [], {"full": False, "seat3d": False}),
        ("seat3d: a Godot client file that moves no body does not run it", ["clients/3d-spike/scripts/slice/hud.gd"],
         [], {"full": False, "seat3d": False}),
        ("seat3d: a CLI source does not run it", ["tools/cli/src/reference/pages.rs"], [], {"seat3d": False}),
        ("seat3d: docs only", ["docs/MVP.md"], [], {"seat3d": False}),
        ("seat3d (#765 R1): the station's pieces build the depot bench", ["clients/3d-spike/scripts/station/pieces.gd"],
         [], {"seat3d": True}),
        ("seat3d (#765 R1): a gated world's people bind the bodies", ["worlds/lakeside/people/alice.yaml"], [],
         {"seat3d": True}),
        ("seat3d (#765 R1): an ungated world's composition does not run it", ["worlds/bodies-yard/world.yaml"], [],
         {"seat3d": False}),
        ("seat3d: a .uid sidecar of a listed script runs it", ["clients/3d-spike/scripts/human_seat.gd.uid"], [],
         {"seat3d": True}),
        ("seat3d (#1196): a changed chair model runs it",
         ["clients/3d-spike/assets/models/painted_wooden_chair_01/painted_wooden_chair_01.gltf"], [], {"seat3d": True}),
        ("seat3d (#1196): the loading of the models runs it", ["clients/3d-spike/scripts/props.gd"], [], {"seat3d": True}),
        ("seat3d (#1196): how a model stands on the floor runs it", ["clients/3d-spike/scripts/slice/settle.gd"], [],
         {"seat3d": True}),
        ("seat3d (#1196): where a model is put and how it is turned runs it",
         ["clients/3d-spike/scripts/slice/dressing.gd"], [], {"seat3d": True}),
        ("seat3d (#1196): the boxes of the plain tables and benches run it", ["clients/3d-spike/scripts/build.gd"], [],
         {"seat3d": True}),
        ("seat3d (#1196): the figures that walk up, sit and rise run it", ["clients/3d-spike/scripts/slice/figures.gd"],
         [], {"seat3d": True}),
        ("seat3d: a script whose name only starts like a listed one does not",
         ["clients/3d-spike/scripts/human.gd.bak"], [], {"seat3d": False}),
        ("#631: a member's pyproject.toml runs its area and clients/agent's confinement test",
         ["tools/onboarding/pyproject.toml"], [],
         {"full": False, "python": {"tools/onboarding", "clients/agent"}}),
        ("#631: the root pyproject.toml runs every area, clients/agent among them", ["pyproject.toml"], [],
         {"full": False, "python_has": {"clients/agent"}}),
        ("a script an area's command runs selects that area and still its Rust readers (the optional packs' "
         "checker, S30-h1; #665 review)",
         ["scripts/check_optional_packs.py"], [],
         {"full": False, "python_has": {"entities"}, "tests": {"guide"}}),
        ("Godot-only: the 2D client; the CLI source that launches it reaches the binary",
         ["clients/2d/scripts/app.gd"], [],
         {"full": False, "godot": True, "tests": {"client_2d"}, "absent": {"mw-kernel"}, "platforms": False}),
        ("Godot-only: a shared client file", ["clients/shared/hud/hud.gd"], [],
         {"full": False, "godot": True, "python": set(), "absent": {"mw-cli", "mw-kernel"}}),
        ("Godot-only: a launcher", ["mineworld-slice"], [], {"full": False, "godot": True}),
        # #608's red-team note: the client scans are selected by an explicit rule, not because some Rust file
        # names the client's prefix. clients/runtime/ has no Rust reader here, so only the rule can select it.
        ("a client script selects the scans that read client files, with no Rust reader of its prefix",
         ["clients/runtime/boot.gd"], [], {"full": False, "tests": {"client_rules"}, "godot": True}),
        *[(f"a client {kind} does too", [path], [], {"full": False, "tests": {"client_rules"}})
          for kind, path in (("scene", "clients/runtime/x.tscn"), ("resource", "clients/runtime/theme.tres"),
                             ("shader", "clients/runtime/glow.gdshader"),
                             ("shader include", "clients/runtime/common.gdshaderinc"))],
        ("a client's text file that is no script, scene or shader does not", ["clients/runtime/README.txt"], [],
         {"full": False, "notests": {"client_rules"}}),
        # #674: client_far_field runs in farfield, never in impact-godot; farfield runs only when it is selected.
        ("#674: a 3D client change selects client_far_field, so farfield runs", ["clients/3d-spike/scripts/x.gd"], [],
         {"full": False, "tests": {"client_far_field"}, "farfield": True, "godot": True}),
        ("#674: a shared client file: both clients load it, so farfield too",
         ["clients/shared/hud/hud.gd"], [], {"full": False, "farfield": True, "godot": True}),
        ("#674 review C: a protocol file no Rust file names still runs farfield", ["clients/protocol/mineworld/observation.gd"],
         [], {"full": False, "farfield": True, "godot": True}),
        ("#674: a launcher is Godot-only and no client the far-field check loads: no farfield", ["mineworld-slice"], [],
         {"full": False, "farfield": False, "godot": True}),
        ("#674: a change to client_far_field.rs alone runs farfield and not impact-godot",
         ["tools/cli/tests/client_far_field.rs"], [], {"full": False, "farfield": True, "godot": False}),
        ("docs-only", ["docs/MVP.md", "README.md"], [], {"full": False, "packages": set(), "shards": 0,
                                                        "godot": False, "python": set()}),
        ("workflow change: full", [".github/workflows/ci.yml"], [], {"full": True}),
        ("a CI script: full", ["scripts/ci_layer.py"], [], {"full": True}),
        # Each GLOBAL_PREFIXES entry, on a path that a Rust file reads or `fast` names, so that only the prefix
        # rule makes it full.
        ("GLOBAL_PREFIXES .github/: a workflow a test reads is still full", [".github/workflows/nightly.yml"], [],
         {"full": True}),
        ("GLOBAL_PREFIXES .cargo/: full", [".cargo/config.toml"], [], {"full": True}),
        ("GLOBAL_PREFIXES .config/: nextest's profile is full", [".config/nextest.toml"], [], {"full": True}),
        ("GLOBAL_PREFIXES scripts/ci_: a CI script fast self-tests is still full", ["scripts/ci_changes.py"], [],
         {"full": True}),
        ("GLOBAL_PREFIXES scripts/test_ci_: full", ["scripts/test_ci_execution.py"], [], {"full": True}),
        ("the lock file: full", ["Cargo.lock"], [], {"full": True}),
        ("a script fast self-tests: fast covers it", ["scripts/check_cast.py"], [],
         {"full": False, "packages": set(), "shards": 0}),
        ("M-5: a script fast does not run: its Rust readers", ["scripts/depiction_variant.py"], [],
         {"full": False, "tests": {"guide"}}),
        ("M-5: a script nothing in fast or Rust names: full", ["scripts/far_field_variant.py"], [], {"full": True}),
        ("B-2, D-1: a world file: include_str! fixtures, relative-path and directory readers, Godot, Python",
         ["worlds/market-town/configure/weather.yaml"], [],
         {"full": False, "tests": {"market_town", "worlds", "guide"}, "godot": True, "python_has": binary,
          "packages_has": {"mw-weather"}}),
        ("B-2: presentation adds the character pipeline", ["presentation/mineworld-default/3D/x.yaml"], [],
         {"full": False, "godot": True, "python_has": {"tools/character_pipeline"}}),
        ("unknown path: full", ["mystery/thing.bin"], [], {"full": True}),
        ("a specification a guide page links: the guide test", ["docs/MODULE_SPEC.md"], [],
         {"full": False, "tests": {"guide"}, "notests": {"market_town"}, "absent": {"mw-cli"}}),
        ("the server: Rust, Python drivers and Godot", ["server/src/lib.rs"], [],
         {"full": False, "packages": {"mw-server", "mw-cli", "mw-acceptance"}, "python": binary, "godot": True}),
        ("platform path in a package: macOS and Windows run", ["kernel/src/windows.rs"], [],
         {"full": False, "platforms": True}),
        ("D-2: a platform file nothing reads: full", ["tools/install.ps1"], [], {"full": True}),
        ("platform line: a cfg(windows) branch", ["kernel/src/lib.rs"], ["#[cfg(windows)]"],
         {"full": False, "platforms": True}),
        ("M-2: a nested cfg", ["kernel/src/lib.rs"], ['#[cfg(all(unix, not(target_os = "macos")))]'],
         {"platforms": True}),
        ("M-2: a platform module import", ["kernel/src/lib.rs"], ["use std::os::unix::fs::PermissionsExt;"],
         {"platforms": True}),
        ("M-2: a GDScript platform branch", ["clients/shared/hud/hud.gd"], ['if OS.get_name() == "Windows":'],
         {"platforms": True}),
        ("no platform marker: Linux only", ["kernel/src/lib.rs"], ["let x = 1;"], {"platforms": False}),
        ("M-3: a new reader of the 3D client runs removability", ["tools/cli/tests/market_town.rs"],
         ['let scene = root.join("clients/3d-spike/scenes/slice.tscn");'], {"removability": True}),
        ("a crate manifest: removability", ["systems/economy/Cargo.toml"], [],
         {"full": False, "removability": True, "packages": {"mw-economy", "mw-installed", "mw-cli",
                                                             "mw-acceptance"}}),
    ] + farfield_prefix_cases()


# One representative path under every prefix the Godot clients load (#674 review D: dropping clients/runtime/
# survived when only protocol and shared were pinned). Each must run farfield; `FARFIELD_PREFIX_PATHS` must cover
# FARFIELD_CLIENT_PREFIXES exactly, so a prefix dropped from either fails by name.
FARFIELD_PREFIX_PATHS = {
    "clients/2d/": "clients/2d/scripts/hud/status.gd",
    "clients/3d-spike/": "clients/3d-spike/scripts/slice/slice_main.gd",
    "clients/shared/": "clients/shared/settings/menu.gd",
    "clients/protocol/": "clients/protocol/mineworld/observation.gd",
    "clients/runtime/": "clients/runtime/export_presets.cfg",
    "tools/far-field/": "tools/far-field/README.txt",
}


# One representative path per SEAT3D_PATHS entry (S34-f X-34f-2): each must run seat3d, and the table must cover
# SEAT3D_PATHS exactly, so an entry dropped from either side fails by name.
def seat3d_samples() -> dict[str, str]:
    return {p: (p + "x.yaml" if p.endswith("/") else p) for paths in SEAT3D_PATHS.values() for p in paths}


SEAT3D_EXPECTED = {
    "systems/posture/", "clients/3d-spike/scripts/human.gd", "clients/3d-spike/scripts/human_seat.gd",
    "clients/3d-spike/scripts/npc.gd", "clients/3d-spike/scripts/player.gd", "clients/3d-spike/scripts/posture.gd",
    "clients/3d-spike/scripts/seat_contact.gd", "clients/3d-spike/scripts/foot_grounding.gd",
    "clients/3d-spike/scripts/ground_contact.gd", "clients/3d-spike/scripts/joint_angles.gd",
    "clients/3d-spike/scripts/skin_arrays.gd", "clients/3d-spike/scripts/slice/seating.gd",
    "clients/3d-spike/scripts/slice/player_seat.gd", "clients/3d-spike/scripts/slice/clip_contact.gd",
    "clients/3d-spike/scripts/slice/furnishings.gd", "clients/3d-spike/scripts/slice/client_bodies.gd",
    "clients/3d-spike/scripts/slice/cast_binding.gd", "clients/3d-spike/scripts/slice/character_slot.gd",
    "clients/3d-spike/mineworld_sitting/", "clients/shared/sitting/", "clients/3d-spike/assets/characters/",
    "tools/character_pipeline/", "presentation/mineworld-default/3D/characters/",
    "presentation/mineworld-default/3D/sit_points/", "presentation/mineworld-default/3D/furniture/",
    "presentation/mineworld-default/3D/depictions/", "presentation/mineworld-default/3D/places/",
    "worlds/social-cafe/places/", "worlds/market-town/places/", "worlds/lakeside/places/",
    "clients/3d-spike/scripts/station/", "worlds/social-cafe/world.yaml", "worlds/market-town/world.yaml",
    "worlds/lakeside/world.yaml", "worlds/social-cafe/people/", "worlds/market-town/people/",
    "worlds/lakeside/people/",
    "clients/3d-spike/scripts/slice/slice_probe_seat.gd", "clients/3d-spike/scripts/slice/slice_probe_sit.gd",
    "clients/3d-spike/scripts/slice/slice_probe_bodies.gd", "clients/3d-spike/tools/sit_gates.gd",
    "clients/3d-spike/tools/fps_invariance.gd", "clients/3d-spike/tools/feet_course.gd",
    "tools/presentation/sit_point_variant.py", "tools/presentation/sit_point_depictions.py", "mineworld-slice",
    "scripts/ci_seat3d.py",
    "clients/3d-spike/scripts/props.gd", "clients/3d-spike/scripts/slice/settle.gd", "clients/3d-spike/assets/models/",
    "clients/3d-spike/scripts/slice/dressing.gd", "clients/3d-spike/scripts/build.gd",
    "clients/3d-spike/scripts/slice/figures.gd",
}


def seat3d_checks() -> int:
    failed = 0
    listed = set(seat3d_samples())
    if listed != SEAT3D_EXPECTED:
        failed += 1
        print(f"[self-test] FAIL impact: SEAT3D_PATHS is not the reviewed list: missing "
              f"{sorted(SEAT3D_EXPECTED - listed)}, extra {sorted(listed - SEAT3D_EXPECTED)}")
    missed = [path for path in seat3d_samples().values() if reaches_seat3d(path) is None]
    failed += bool(missed)
    print(f"[self-test] {'FAIL' if missed else 'ok  '} impact: every SEAT3D_PATHS entry runs seat3d"
          f"{': misses ' + repr(missed) if missed else ''}")
    return failed


def farfield_prefix_cases() -> list[tuple[str, list[str], list[str], dict]]:
    return [(f"#674: every client prefix runs farfield: {prefix}", [path], [], {"full": False, "farfield": True})
            for prefix, path in FARFIELD_PREFIX_PATHS.items()]

def platform_marker_checks() -> int:
    """Every marker family has samples, each matched by its own family and by the union; the look-alikes are not
    (#713 R2: a family or an alternative dropped fails by name)."""
    failed = 0
    if set(PLATFORM_SAMPLES) != set(PYTHON_PLATFORM_MARKERS):
        failed += 1
        print(f"[self-test] FAIL impact: platform samples and markers differ: "
              f"{sorted(set(PLATFORM_SAMPLES) ^ set(PYTHON_PLATFORM_MARKERS))}")
    for family, samples in PLATFORM_SAMPLES.items():
        pattern = re.compile(PYTHON_PLATFORM_MARKERS.get(family, "(?!)"))
        missed = [sample for sample in samples if not (pattern.search(sample) and PYTHON_PLATFORM_MARKER.search(sample))]
        failed += bool(missed)
        print(f"[self-test] {'FAIL' if missed else 'ok  '} impact: platform marker family {family}"
              f"{': misses ' + repr(missed) if missed else ''}")
    marked = [line for line in NOT_PLATFORM if PYTHON_PLATFORM_MARKER.search(line)]
    failed += bool(marked)
    print(f"[self-test] {'FAIL' if marked else 'ok  '} impact: look-alikes are not platform markers"
          f"{': ' + repr(marked) if marked else ''}")
    return failed


def git_text_checks() -> int:
    """The real reader of a changed file's texts fails closed (#713 R2): a missing file is None (an addition or a
    deletion), any other git failure raises Unknown, which makes the run full (ci_changes.resolve)."""
    failed = 0
    with tempfile.TemporaryDirectory() as directory:
        repo = Path(directory)
        commit = ["git", "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "x"]
        (repo / "a.py").write_text("import sys\n", encoding="utf-8")
        (repo / "b.py").write_text("import os\nos.setsid()\n", encoding="utf-8")
        for command in (["git", "init", "-q"], ["git", "add", "."], commit):
            subprocess.run(command, cwd=repo, check=True)
        base = subprocess.run(["git", "rev-parse", "HEAD"], cwd=repo, capture_output=True, text=True).stdout.strip()
        (repo / "b.py").write_text("pass\n", encoding="utf-8")  # the head removes the platform call
        for command in (["git", "add", "."], commit):
            subprocess.run(command, cwd=repo, check=True)
        checks = [("a file at the head is read", lambda: git_text("HEAD", "a.py", repo) == "import sys\n"),
                  ("a file the revision lacks is None", lambda: git_text("HEAD", "gone.py", repo) is None),
                  ("a changed file is read at the merge base and the head (a removed platform call is seen)",
                   lambda: file_versions(base, "HEAD", repo)("b.py") == ["import os\nos.setsid()\n", "pass\n"])]
        for name, check in checks:
            good = check()
            failed += not good
            print(f"[self-test] {'ok  ' if good else 'FAIL'} impact: {name}")
        for name, call in (("an unknown revision", lambda: git_text("0" * 40, "a.py", repo)),
                           ("no merge base", lambda: file_versions("0" * 40, "HEAD", repo))):
            try:
                call()
                good = False
            except Unknown:
                good = True
            failed += not good
            print(f"[self-test] {'ok  ' if good else 'FAIL'} impact: {name} raises Unknown (the run is full)")
    return failed


def self_test(is_docs: Callable[[str], bool] | None = None) -> int:
    if is_docs is None:
        import ci_changes  # beside this script; imported late: it imports ci_impact
        is_docs = ci_changes.is_docs
    workspace = synthetic()
    failed = 0
    expected_prefixes = {"clients/2d/", "clients/3d-spike/", "clients/shared/", "clients/protocol/",
                         "clients/runtime/", "tools/far-field/"}
    for what, have in (("FARFIELD_CLIENT_PREFIXES", set(FARFIELD_CLIENT_PREFIXES)),
                       ("FARFIELD_PREFIX_PATHS", set(FARFIELD_PREFIX_PATHS))):
        if have != expected_prefixes:
            failed += 1
            print(f"[self-test] FAIL impact: {what} is not the client prefixes the far-field check needs: "
                  f"missing {sorted(expected_prefixes - have)}, extra {sorted(have - expected_prefixes)}")
    for name, paths, lines, expected in cases():
        got = select(paths, workspace, lambda prefix: SYNTHETIC_READERS.get(prefix, []), lines, is_docs,
                     lambda path: SYNTHETIC_TEXTS.get(path, []))
        core = got.core(workspace)
        problems = []
        if "full" in expected and bool(got.full) != expected["full"]:
            problems.append(f"full={got.full}")
        if "packages" in expected and got.packages != expected["packages"]:
            problems.append(f"packages={sorted(got.packages)}")
        if not expected.get("packages_has", set()) <= got.packages:
            problems.append(f"packages={sorted(got.packages)}")
        if not expected.get("python_has", set()) <= got.python:
            problems.append(f"python={sorted(got.python)}")
        if not expected.get("absent", set()).isdisjoint(got.packages):
            problems.append(f"selected {sorted(expected['absent'] & got.packages)}")
        if not expected.get("tests", set()) <= set(core["owners"]):
            problems.append(f"tests={sorted(core['owners'])}")
        if not expected.get("notests", set()).isdisjoint(core["owners"]):
            problems.append(f"extra tests={sorted(expected['notests'] & set(core['owners']))}")
        for flag in ("python", "godot", "farfield", "seat3d", "removability", "platforms"):
            if flag in expected and getattr(got, flag) != expected[flag]:
                problems.append(f"{flag}={getattr(got, flag)}")
        if "native" in expected and got.native_python != expected["native"]:
            problems.append(f"native={sorted(got.native_python)}")
        if "shards" in expected and len(got.shards(workspace)) != expected["shards"]:
            problems.append(f"shards={got.shards(workspace)}")
        failed += bool(problems)
        print(f"[self-test] {'FAIL' if problems else 'ok  '} impact: {name}{': ' + '; '.join(problems) if problems else ''}")
    # The real reader search (git grep) on a throwaway repository: a content root is matched as a whole word,
    # so a relative path `join("../../worlds")` and `"/../../worlds/x"` are readers and `networlds_fixture`
    # is not (E4 delta D-1). The synthetic reader map above cannot catch a regression here.
    with tempfile.TemporaryDirectory() as directory:
        repo = Path(directory)
        files = {
            "a/tests/relative.rs": 'let w = root.join("../../worlds");\n',
            "b/tests/concat.rs": 'concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/market-town");\n',
            "c/src/substring.rs": "fn networlds_fixture() {}\nlet worldsmith = 1;\n",
        }
        for name, text in files.items():
            (repo / name).parent.mkdir(parents=True, exist_ok=True)
            (repo / name).write_text(text, encoding="utf-8")
        subprocess.run(["git", "init", "-q"], cwd=repo, check=True)
        subprocess.run(["git", "add", "."], cwd=repo, check=True)
        found = sorted(git_readers(f"{WORD}worlds", repo))
        good = found == ["a/tests/relative.rs", "b/tests/concat.rs"]
        failed += not good
        print(f"[self-test] {'ok  ' if good else 'FAIL'} impact: git grep matches a content root as a whole word: {found}")
    failed += platform_marker_checks()
    failed += seat3d_checks()
    failed += git_text_checks()
    # The shard count follows ARC-110's weights: a hub-sized selection takes the full run's six shards.
    heavy = Selection(tests={unit: {"mw-cli"} for unit in ci_shard.WEIGHTS if unit not in (ci_shard.DOC, ci_shard.LIB_BINS)})
    count = len(heavy.shards(workspace))
    good = count == MAX_SHARDS
    failed += not good
    print(f"[self-test] {'ok  ' if good else 'FAIL'} impact: every weighed unit takes {MAX_SHARDS} shards ({count})")
    # The partition stays complete: each shard's units together are the selection's.
    sel = select(["kernel/src/lib.rs"], workspace, lambda prefix: [], [], is_docs, lambda path: [])
    core = sel.core(workspace)
    parts = ci_shard.partition(core["units"], 3, ci_shard.WEIGHTS)
    good = sorted(u for part in parts for u in part) == sorted(core["units"])
    failed += not good
    print(f"[self-test] {'ok  ' if good else 'FAIL'} impact: a selection partitions completely")
    total = len(cases()) + 3
    print(f"[self-test] impact {'passed' if not failed else f'FAILED: {failed} case(s)'}: {total} case(s)")
    return 1 if failed else 0
