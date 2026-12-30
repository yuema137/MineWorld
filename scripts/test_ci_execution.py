#!/usr/bin/env python3
"""Focused CI orchestration regressions; real archive fixture is opt-in via --integration."""

from __future__ import annotations

import ast
import contextlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import ci_archive
import ci_changes
import ci_godot
import ci_layer
import ci_python_shard
import ci_removability
import ci_results
import ci_shard


def incomplete_shards(workflow: str) -> list[str]:
    """The K/N sets that one workflow's text gives a layer on one platform, or a job's matrix, where not every K of one N
    is there once. Read as text, without YAML; a matrix computed at run time (`fromJSON`) is not seen."""
    sets: dict[tuple[str, str], list[tuple[int, int]]] = {}
    jobs = re.split(r"^  ([\w-]+):\n", workflow[workflow.index("\njobs:\n") + 7:], flags=re.MULTILINE)
    for job, body in zip(jobs[1::2], jobs[2::2]):
        platform = re.search(r"^    runs-on: (.*)$", body, re.MULTILINE)
        layer = f"job {job}"  # until a step names its layer: a matrix comes before the steps
        for line in body.splitlines():
            if line.lstrip().startswith("#"):
                continue
            if named := re.match(r"\s+layer: ([\w-]+)$", line):
                layer = named[1]
            for ks, n in re.findall(r"\b(\d+(?:,\d+)*)/(\d+)", line.partition("shard: ")[2]):
                key = layer, platform[1] if platform else ""
                sets.setdefault(key, []).extend((int(k), int(n)) for k in ks.split(","))
    return [f"{layer} on {platform}: {', '.join(f'{k}/{n}' for k, n in sorted(found))}"
            for (layer, platform), found in sets.items()
            if sorted(found) != [(k, found[0][1]) for k in range(1, found[0][1] + 1)]]


def fixture_readers(sources: dict[str, str], fixture: str) -> set[str]:
    """The `test_*.py` files, among modules `{stem: source}`, that can reach `fixture`: by a parameter, by any string
    equal to its name (`usefixtures`, `getfixturevalue`, a parametrized name), or through a fixture, function or class
    that does so, in conftest, in the file, or imported (`import *` too). An `autouse` fixture of conftest that reaches
    it reaches every file. It rather names a file too many than one too few. Its limit: a name put together at run time,
    and a pytest plugin or conftest outside `sources`, are not seen."""
    trees = {stem: ast.parse(source) for stem, source in sources.items()}
    reaching = {stem: set() for stem in trees}  # each module's names that lead to `fixture`
    shared = {fixture}  # conftest's fixtures, which every module sees by name
    everywhere = False  # an autouse fixture of conftest leads to it

    def asks(node: ast.AST, own: set[str]) -> bool:
        return any(isinstance(part, ast.arg) and part.arg in shared | own
                   or isinstance(part, ast.Constant) and isinstance(part.value, str) and part.value in shared | own
                   or isinstance(part, ast.Name) and part.id in own for part in ast.walk(node))

    def imported(tree: ast.AST) -> set[str]:
        found = set()
        for node in ast.walk(tree):
            if isinstance(node, ast.ImportFrom):
                there = reaching.get((node.module or "").split(".")[-1], set())
                for name in node.names:
                    found |= there if name.name == "*" else {name.asname or name.name} if name.name in there else set()
            elif isinstance(node, ast.Import):
                found |= {name.asname or name.name for name in node.names if reaching.get(name.name.split(".")[-1])}
        return found

    grew = True
    while grew:
        before = (sum(map(len, reaching.values())), len(shared), everywhere)
        for stem, tree in trees.items():
            reaching[stem] |= imported(tree)
            for node in ast.walk(tree):
                if not isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                    continue
                if not asks(node, reaching[stem]):
                    continue
                reaching[stem].add(node.name)
                for mark in node.decorator_list:
                    if ast.unparse(mark).split("(")[0].split(".")[-1] != "fixture":
                        continue
                    given = {word.arg: word.value for word in getattr(mark, "keywords", ())}
                    name = getattr(given.get("name"), "value", node.name)
                    reaching[stem].add(name)
                    if stem == "conftest":
                        shared.add(name)
                        everywhere |= "autouse" in given
        grew = before != (sum(map(len, reaching.values())), len(shared), everywhere)
    return {f"{stem}.py" for stem, tree in trees.items()
            if stem.startswith("test_") and (everywhere or reaching[stem] or asks(tree, set()))}


class ExecutionTests(unittest.TestCase):
    def test_repeat_is_a_test_but_build_is_not(self):
        commands = ci_layer.repeat_commands(
            ci_shard.commands(["x", ci_shard.DOC], "cargo")
        )
        self.assertEqual([ci_layer.is_test(c) for c in commands], [False, True, True])
        self.assertFalse(
            ci_layer.is_test(["python3", "other.py", "--", "cargo", "test"])
        )

    def test_failures_continue_and_first_status_survives(self):
        commands = ci_layer.repeat_commands(
            ci_shard.commands(["x", ci_shard.DOC], "cargo")
        )
        with (
            tempfile.TemporaryDirectory() as directory,
            patch.object(ci_layer, "FAILED_TESTS", Path(directory) / "fail.md"),
            patch.object(ci_layer, "commands_of", return_value=commands),
            patch.object(ci_layer, "report"),
            patch.object(ci_layer, "disk"),
            patch.object(ci_layer, "result"),
            patch.object(
                ci_layer, "stream", side_effect=[(0, []), (17, []), (23, [])]
            ) as stream,
            contextlib.redirect_stdout(io.StringIO()),
        ):
            self.assertEqual(ci_layer.run("core-repeat"), 17)
            self.assertEqual(stream.call_count, 3)
            self.assertIn("exit 23", ci_layer.FAILED_TESTS.read_text())

    def test_a_test_killed_at_its_limit_makes_the_layer_inconclusive_never_a_pass(self):
        """#777: a `cargo test` whose every failure panicked with `INCONCLUSIVE:` (a Godot check killed at its slice
        limit) is recorded `inconclusive at:` with the test and its first message line, and the layer still fails;
        one real failure beside it, a non-INCONCLUSIVE panic, or counts that do not match, and it is `failed at:`.
        The lines are libtest's own, as farfield-windows printed them (job 147014777372)."""
        unreached = ["thread 'the_plain_shot_set' (10180) panicked at tools\\cli\\tests\\client_far_field.rs:578:9:",
                     "INCONCLUSIVE: the shots did not finish in 3600s; reached: [farfield] shot ff_plain_n at 3383 s"]
        real = ["thread 'other' panicked at tools/cli/tests/client_far_field.rs:90:5:", "assertion failed: x"]
        summary = lambda n: [f"test result: FAILED. 11 passed; {n} failed; 0 ignored; 0 measured; 0 filtered out"]
        self.assertEqual(ci_layer.inconclusive_in([*unreached, *summary(1)]),
                         ["the_plain_shot_set: " + unreached[1]])
        self.assertEqual(ci_layer.inconclusive_in([*unreached, *real, *summary(2)]), [])
        self.assertEqual(ci_layer.inconclusive_in([*unreached, *summary(2)]), [], "a failure with no panic line")
        self.assertEqual(ci_layer.inconclusive_in(summary(1)), [])
        self.assertEqual(ci_layer.inconclusive_in([*unreached]), [], "no count: nothing proved")
        # stream() keeps exactly what inconclusive_in reads: the panic line, its message, the summary.
        with tempfile.TemporaryDirectory() as directory:
            printer = Path(directory) / "printer.py"
            noise = ["test the_plain_shot_set ... [godot] Godot Engine v4.7.2", "[godot] [startup] 5561 ms"]
            printer.write_text(f"print({chr(10).join([*noise, *unreached, *summary(1)])!r})\n", encoding="utf-8")
            with contextlib.redirect_stdout(io.TextIOWrapper(io.BytesIO())):  # stream() echoes to stdout's buffer
                status, kept = ci_layer.stream([sys.executable, str(printer)])
        self.assertEqual(status, 0)
        self.assertEqual(kept, [*unreached, *summary(1)])
        command = ["cargo", "test", "-p", "mineworld-cli", "--test", "client_far_field", "--", "--ignored"]
        for lines, want in (([*unreached, *summary(1)], "inconclusive at: "), ([*real, *summary(1)], "failed at: ")):
            recorded: list[str] = []
            with (
                tempfile.TemporaryDirectory() as directory,
                patch.object(ci_layer, "FAILED_TESTS", Path(directory) / "fail.md"),
                patch.object(ci_layer, "commands_of", return_value=[command]),
                patch.object(ci_layer, "report"),
                patch.object(ci_layer, "disk"),
                patch.object(ci_layer, "result", side_effect=lambda _layer, line: recorded.append(line)),
                patch.object(ci_layer, "stream", return_value=(101, lines)),
                contextlib.redirect_stdout(io.StringIO()),
            ):
                self.assertEqual(ci_layer.run("farfield-3d"), 101)
            self.assertEqual(len(recorded), 2, recorded)
            self.assertTrue(recorded[1].startswith(want), recorded)
            if want == "inconclusive at: ":
                self.assertIn("the_plain_shot_set: INCONCLUSIVE: the shots did not finish", recorded[1])

    def test_build_failure_stops(self):
        commands = ci_shard.commands(["x", ci_shard.DOC])
        with (
            tempfile.TemporaryDirectory() as directory,
            patch.object(ci_layer, "FAILED_TESTS", Path(directory) / "fail.md"),
            patch.object(ci_layer, "ROOT", Path(directory)),
            patch.object(ci_layer, "commands_of", return_value=commands),
            patch.object(ci_layer, "report"),
            patch.object(ci_layer, "disk"),
            patch.object(ci_layer, "result"),
            patch.object(ci_layer, "stream", return_value=(9, [])) as stream,
            contextlib.redirect_stdout(io.StringIO()),
        ):
            self.assertEqual(ci_layer.run("core"), 9)
            self.assertEqual(stream.call_count, 1)

    def test_python_shards_together_run_the_layer_once(self):
        """#611: every area command and every lm-controller test file runs in exactly one shard, a new
        test file included, and shard 1 alone runs the static checks."""
        lm_pytest = ["uv", "run", "--locked", "pytest", ci_python_shard.LM]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in ["test_home_retention_real.py", "test_ac10.py", "test_brand_new.py"]:
                path = root / ci_python_shard.LM / "tests" / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("", encoding="utf-8")
            with patch.object(ci_layer, "ROOT", root):
                shards = [ci_layer.commands_of("python", f"{k}/3") for k in (1, 2, 3)]
                both = ci_layer.commands_of("python", "1,3/3")
            on_disk = ci_python_shard.lm_files(root)
        files: list[str] = []
        others: list[list[str]] = []
        for commands in shards:
            for command in commands:
                area_command = command in [c for _, c in ci_layer.PYTHON_AREA_COMMANDS]
                if command[:4] == lm_pytest[:4] and command[4].startswith(f"{ci_python_shard.LM}/tests/") and not area_command:
                    files += command[4:]
                elif area_command:
                    others.append(command)
            self.assertEqual(commands[0], ["uv", "sync", "--locked"])
            self.assertEqual(commands[-1][1:3], ["scripts/check_scratch.py", "left"])
        self.assertEqual(sorted(files), on_disk)
        self.assertEqual(len(files), 3)
        expected = [c for _, c in ci_layer.PYTHON_AREA_COMMANDS if c != lm_pytest]
        self.assertEqual(sorted(map(tuple, others)), sorted(map(tuple, expected)))
        self.assertTrue(all(command in shards[0] for command in ci_layer.PYTHON_STATIC))
        self.assertFalse(any(ci_layer.PYTHON_STATIC[1] in commands for commands in shards[1:]))

        def units(commands: list[list[str]]) -> set[str]:
            found = set()
            for command in commands:
                if command[:4] == lm_pytest[:4] and command[4].startswith(f"{ci_python_shard.LM}/tests/"):
                    found |= set(command[4:])
                elif command in expected:
                    found.add(" ".join(command))
            return found

        self.assertEqual(units(both), units(shards[0]) | units(shards[2]))

    def test_every_full_run_python_shard_fits_its_windows_budget(self):
        """2026-12-08: with three shards Windows 2/3 outran 75 minutes (the memory scale probe, weighed at an
        estimated 300 s, took 1083 s there). Over the repository's real units, each of the FULL_SHARDS shards carries at
        most NATIVE_SHARD_SECONDS Windows seconds, and three would not have fitted."""
        files, others, weights = ci_python_shard.units(ci_layer.PYTHON_AREA_COMMANDS, ci_layer.ROOT)
        self.assertGreater(len(files), 50)
        probe = [w for c, w in zip(others, weights[len(files):]) if ci_layer.MEMORY_SCALE_PROBE in c]
        # Measured 1083 and 1175 s on windows-2025; an estimate below that is what overran 2/3 on #683's run.
        self.assertEqual(len(probe), 1)
        self.assertGreaterEqual(probe[0], 1083.5)

        def loads(count: int) -> list[float]:
            shard_of = ci_python_shard.place(weights, count, ci_python_shard.together(files))
            return [sum(w for u, w in enumerate(weights) if shard_of[u] == k) for k in range(count)]

        self.assertLessEqual(max(loads(ci_python_shard.FULL_SHARDS)), ci_python_shard.NATIVE_SHARD_SECONDS)
        # Every measured file still exists (a renamed file would silently fall back to DEFAULT_FILE), and the
        # shards stay within 10 % of one another by the measured weights (2026-12-09: Windows 3/4 was 59 min).
        # The 10 % check tests the placement (no unit too heavy for a quarter), not the weights: whether the tables
        # match real runner times only a hosted run shows (#795 review).
        names = {Path(name).name for name in files}
        self.assertFalse(set(ci_python_shard.LM_FILE_SECONDS) - names)
        balanced = loads(ci_python_shard.FULL_SHARDS)
        self.assertLessEqual(max(balanced), 1.1 * min(balanced), balanced)
        self.assertGreater(max(loads(3)), ci_python_shard.NATIVE_SHARD_SECONDS, "three shards are not enough")

    def test_the_files_that_share_a_world_run_share_a_shard(self):
        """Exactly the test files that read `social_cafe_100`, themselves or through another fixture, land in one
        shard, so a full run builds that 100-day world once per OS and not once per shard (#900: Windows 2/4 took 68
        of its 75 minutes)."""
        tests = ci_layer.ROOT / ci_python_shard.LM / "tests"
        readers = fixture_readers({path.stem: path.read_text(encoding="utf-8") for path in tests.glob("*.py")},
                                  "social_cafe_100")
        self.assertEqual(set(ci_python_shard.ONE_WORLD_RUN), readers)
        count = ci_python_shard.FULL_SHARDS
        holding = [k for k in range(1, count + 1)
                   if any(Path(part).name in readers
                          for command in ci_layer.commands_of("python", f"{k}/{count}") for part in command)]
        self.assertEqual(len(holding), 1, holding)

    def test_a_fixture_is_followed_through_the_fixtures_that_ask_for_it(self):
        """`fixture_readers` finds each way pytest hands a test a fixture, and not a namesake in another file."""
        finds = ("direct", "through_conftest", "owner", "importer", "marked", "asked", "named", "variable", "parametrized",
                 "keyword", "helped", "wrapped", "starred", "inherited", "module")
        modules = {
            "conftest": "@pytest.fixture\ndef world(): ...\n@pytest.fixture(scope='session')\ndef town(world): ...\n"
                        "@pytest.fixture(name='village')\ndef make(town): ...\n",
            "helper": "def use(request): return request.getfixturevalue('town')",
            "test_direct": "def test_a(world): ...",
            "test_through_conftest": "class TestTown:\n    async def test_a(self, *, town): ...",
            "test_owner": "@pytest.fixture(scope='module')\ndef run(town): ...\ndef test_a(run): ...",
            "test_importer": "from test_owner import run as kept\ndef test_a(kept): ...",
            "test_marked": "@pytest.mark.usefixtures('town')\ndef test_a(): ...",
            "test_asked": "def test_a(request): request.getfixturevalue('world')",
            "test_named": "def test_a(village): ...",
            "test_variable": "WANTED = 'world'\ndef test_a(request): request.getfixturevalue(WANTED)",
            "test_parametrized": "@pytest.mark.parametrize('n', ['town'])\ndef test_a(request, n): ...",
            "test_keyword": "def test_a(request): request.getfixturevalue(argname='world')",
            "test_helped": "from helper import use\ndef test_a(request): use(request)",
            "test_wrapped": "from test_helped import test_a as base\ndef test_b(request): base(request)",
            "test_starred": "from helper import *\ndef test_a(request): use(request)",
            "test_inherited": "from test_through_conftest import TestTown\nclass TestMore(TestTown): ...",
            "test_module": "import helper\ndef test_a(request): helper.use(request)",
            "test_namesake": "@pytest.fixture\ndef run(): ...\ndef test_a(run): ...",
            "test_mention": "NOTE = 'world and town'\ndef test_a(): ...",
        }
        self.assertEqual(fixture_readers(modules, "world"), {f"test_{name}.py" for name in finds})
        modules["conftest"] += "@pytest.fixture(autouse=True)\ndef always(town): ...\n"
        self.assertEqual(fixture_readers(modules, "world"), {f"{name}.py" for name in modules if name[:5] == "test_"})

    def test_every_file_that_starts_the_binary_has_a_measured_weight(self):
        """An unlisted file weighs DEFAULT_FILE, a few seconds; one that starts the binary can take minutes
        (`test_lockstep_closings.py` took 1 106 s on Windows, #900). So each is in LM_FILE_SECONDS, or here because
        it was seen to be fast. "Starts" is read as: takes `real_binary`, or imports `binary` or a helper module that does.
        A file that is slow without the binary is not caught. A new file that fails this: measure it, then list it in one of the two."""
        fast = {"test_anchored_c3.py", "test_assignment.py", "test_home_bound.py", "test_home_gc.py",
                "test_home_read_only.py", "test_home_transparency_large.py", "test_memory_quality.py",
                "test_memory_render.py", "test_memory_scale.py", "test_memory_scale_probe.py", "test_recollection.py",
                "test_scale_losses.py", "test_scale_parts.py", "test_scope_selection.py", "test_structural_isolation.py",
                "test_supervised_process.py"}
        tests = ci_layer.ROOT / ci_python_shard.LM / "tests"
        sources = {path.stem: path.read_text(encoding="utf-8") for path in tests.glob("*.py")}
        starting, grew = {"binary"}, True
        while grew:
            named = re.compile(rf"real_binary|^\s*(?:from|import) (?:{'|'.join(sorted(starting))})\b", re.MULTILINE)
            found = starting | {stem for stem, source in sources.items() if stem != "conftest" and named.search(source)}
            grew, starting = found != starting, found
        starting = {f"{stem}.py" for stem in starting if stem.startswith("test_")}
        self.assertEqual(starting - set(ci_python_shard.LM_FILE_SECONDS), fast)

    def test_the_workflow_runs_every_python_shard_on_every_os(self):
        """#622 review: the python job's matrix is exactly {ubuntu, windows, macos} x {1/N .. N/N}, and every leg
        passes its shard to the layer, so a shard dropped from the matrix cannot leave a Python area unrun on a
        full run. Read as text, without YAML."""
        text = (ci_layer.ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        start = text.index("\n  python:\n")
        job = text[start : text.index("\n\n", start + 1)]
        oses = re.search(r"^        os: \[(.*)\]$", job, re.MULTILINE)
        shards = re.search(r"^        shard: \[(.*)\]$", job, re.MULTILINE)
        self.assertIsNotNone(oses, job)
        self.assertIsNotNone(shards, job)
        self.assertEqual(
            sorted(o.strip() for o in oses.group(1).split(",")),
            ["macos-26", "ubuntu-24.04", "windows-2025"],
        )
        listed = [s.strip() for s in shards.group(1).split(",")]
        count = len(listed)
        self.assertGreater(count, 0)
        self.assertEqual(listed, [f"{k}/{count}" for k in range(1, count + 1)])
        # The placement plans for the matrix's count (2026-12-08: four, so a Windows shard fits its 75 minutes).
        self.assertEqual(count, ci_python_shard.FULL_SHARDS)
        self.assertIn("shard: ${{ matrix.shard }}", job)
        # Off Linux the shard goes through the shared native action (#713), which passes it to the layer.
        self.assertIn("uses: ./.github/actions/python-native\n        with:\n          shard: ${{ matrix.shard }}", job)
        action = (ci_layer.ROOT / ".github" / "actions" / "python-native" / "action.yml").read_text(encoding="utf-8")
        # The saves the tests write go to the Windows runner's faster disk (#1054).
        scratch = "if: runner.os == 'Windows'\n      shell: bash\n      run: |\n        "
        self.assertIn(scratch + 'echo "TEMP=$RUNNER_TEMP" >> "$GITHUB_ENV"\n        echo "TMP=$RUNNER_TEMP"', action)
        self.assertIn('ci_layer.py python --shard "$SHARD"', action)
        self.assertIn('ci_layer.py python --areas "$AREAS" --shard "$SHARD"', action)

    def test_a_draft_is_read_live_and_a_required_gate_fails_on_it_never_skips(self):
        """#685: a run started by a push made while the pull request was a draft, kept by the concurrency group
        after a `ready_for_review` seconds later, read `github.event.pull_request.draft == true` and skipped every
        required gate, which branch protection counts as passed. No workflow reads the payload's draft flag; every
        gated job reads `changes`' live `draft`; each required gate runs on every pull request and fails on a
        draft, so it is never reported skipped. Read as text, without YAML."""
        workflows = ci_layer.ROOT / ".github" / "workflows"
        for path in sorted(workflows.glob("*.yml")):
            self.assertNotIn("pull_request.draft", path.read_text(encoding="utf-8"), path.name)
        text = (workflows / "ci.yml").read_text(encoding="utf-8")
        changes = text[text.index("\n  changes:\n") : text.index("\n  fast:\n")]
        self.assertIn("draft: ${{ steps.draft.outputs.draft || 'false' }}", changes)
        self.assertIn("pull-requests: read", changes)
        # The live read fails closed (#696 review): the step runs under `set -euo pipefail`, so a failed `gh api`
        # fails it; the answer goes through ci_changes.draft_state, which takes exactly true or false and exits 1
        # on anything else (its self-test); and the step never assigns a draft value of its own.
        step = changes[changes.index("      - id: draft\n") : changes.index("      - id: classify\n")]
        self.assertIn("shell: bash", step)
        self.assertEqual(step.split("run: |\n", 1)[1].splitlines()[0].strip(), "set -euo pipefail", step)
        self.assertIn('raw=$(gh api "repos/$REPO/pulls/$NUMBER" --jq .draft)', step)
        self.assertIn('draft=$(python3 scripts/ci_changes.py --draft-state "$raw")', step)
        self.assertEqual(re.findall(r"\bdraft=", step), ["draft=", "draft="], "only the checked value and its output")
        self.assertNotIn("||", step.split("run: |\n", 1)[1], "no fallback after the read")
        self.assertIn("checkout", changes[: changes.index("      - id: draft\n")], "the script is checked out first")
        with self.assertRaises(ValueError):
            ci_changes.draft_state("null")
        self.assertIs(ci_changes.draft_state("false"), False)
        for gate in ("test", "test-macos", "test-windows", "removability"):
            start = text.index(f"\n  {gate}:\n")
            body = text[start : text.index("\n\n", start + 1)]
            head = body[: body.index("\n    steps:")]
            # The gate runs on every pull request: no draft condition in its `if`.
            self.assertIn("github.event_name == 'pull_request' ||", head, gate)
            self.assertNotIn("outputs.draft", head, gate)
            self.assertIn("DRAFT: ${{ needs.changes.outputs.draft }}", body, gate)
            self.assertIn('if [ "$DRAFT" = true ]; then echo "draft:', body, gate)
            self.assertIn('exit 1; fi', body[body.index('if [ "$DRAFT" = true ]') :], gate)
        gated = re.findall(r"github\.event_name == 'pull_request' && needs\.changes\.outputs\.draft != 'true'", text)
        self.assertGreaterEqual(len(gated), 10, "the gated jobs read the live draft state")

    def test_an_impact_run_judges_farfield_in_test_when_it_selected_client_far_field(self):
        """#674: client_far_field left impact-godot for `farfield`, which runs on an impact run only when the
        selection names it (`impact_farfield`); the required `test` gate judges farfield's result then, as it
        judged impact-godot's: wanted, only success passes; not wanted, it is not judged. Read as text, without YAML."""
        text = (ci_layer.ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        start = text.index("\n  farfield:\n")
        farfield = text[start : text.index("\n    steps:", start)]
        self.assertIn("needs.changes.outputs.impact_farfield == 'true'", farfield)
        self.assertNotIn("impact_godot", farfield)
        gate_start = text.index("\n  test:\n")
        gate = text[gate_start : text.index("\n\n", gate_start + 1)]
        needs = re.search(r"^    needs: \[(.*)\]$", gate, re.MULTILINE)
        self.assertIsNotNone(needs, gate)
        self.assertIn("farfield", [n.strip() for n in needs.group(1).split(",")])
        # The gate's WANT_FARFIELD is farfield's own selection, verbatim (#697): one rule for every mode.
        selection = re.search(r"    if: >-\n(.*?)\) && \(\n", farfield, re.DOTALL)
        self.assertIsNotNone(selection, farfield)
        want = re.search(r"WANT_FARFIELD: \$\{\{ (.*) \}\}", gate)
        self.assertIsNotNone(want, gate)
        self.assertEqual(" ".join(want.group(1).split()), " ".join(selection.group(1).split())[1:])
        self.assertIn('[ "$FARFIELD" = success ] || farfield=1; fi', gate)
        self.assertNotIn('"$FARFIELD" = skipped', gate)
        self.assertEqual(gate.count('if [ "$WANT_FARFIELD" = true ]'), 1, "judged in one place")
        impact = text[text.index("\n  impact-godot:\n") :]
        self.assertIn("layer: clients-impact", impact[: impact.index("\n\n")])

    def test_the_linux_impact_python_job_is_sharded_like_the_native_legs(self):
        """#773's run 48367925973: lm-controller's whole area (3348 s) and clients/agent in one Linux impact-python
        job outran 75 minutes. The job is a matrix over `impact_python_shards` (ci_python_shard.shard_count over the
        selected areas, the probe excepted), every shard passing its K/N and the areas to the layer; the shards are
        1/N..N/N, none dropped, and together run every selected unit once."""
        import ci_changes
        import ci_impact

        def outputs(path: str) -> dict:
            mode, _, found = ci_changes.resolve("impact", [path], ci_impact.synthetic, lambda prefix: [],
                                                lambda: ["    return 1"], lambda: lambda p: [""])
            self.assertEqual(mode, "impact", path)
            return found

        heavy = outputs("cognition/lm-controller/src/mineworld_cognition/controller/consult.py")
        shards = json.loads(heavy["python_shards"])
        areas = set(heavy["python"].split(","))
        chosen = [(a, c) for a, c in ci_layer.PYTHON_AREA_COMMANDS if a in areas]
        count = ci_python_shard.shard_count(chosen, ci_layer.ROOT)
        self.assertGreater(count, 1, "lm-controller's area needs more than one shard")
        self.assertEqual(shards, [f"{k}/{count}" for k in range(1, count + 1)])
        self.assertEqual(json.loads(outputs("sdk/python/mineworld/client.py")["python_shards"]), ["1/1"])
        # Together the shards run each selected unit exactly once (as the full run's shards do).
        files, others, _ = ci_python_shard.units(chosen, ci_layer.ROOT)
        seen_files: list[str] = []
        seen_others: list[list[str]] = []
        for shard in shards:
            lm, rest = ci_python_shard.shard_commands(chosen, ci_layer.ROOT, [int(shard.split("/")[0])], count)
            seen_files += [name for command in lm for name in command[4:]]
            seen_others += rest
        self.assertEqual(sorted(seen_files), sorted(files))
        self.assertEqual(sorted(map(tuple, seen_others)), sorted(map(tuple, others)))
        # The probe is never part of the shard basis (it has its own job, #797): a probe-only selection has no areas'
        # shards, and lm-controller plus the probe shards exactly as lm-controller alone (#809 review mutant).
        def with_python(python: set[str]) -> dict:
            chosen_selection = ci_impact.Selection(python=set(python))
            with patch.object(ci_impact, "select", return_value=chosen_selection):
                return outputs("cognition/lm-controller/src/mineworld_cognition/memory/store.py")

        probe_only = with_python({ci_layer.PROBE_AREA})
        self.assertEqual((probe_only["python_shards"], probe_only["python_probe"], probe_only["python"]),
                         ("[]", "true", ""))
        lm_alone = with_python({"cognition/lm-controller"})
        lm_and_probe = with_python({"cognition/lm-controller", ci_layer.PROBE_AREA})
        self.assertEqual(lm_and_probe["python_shards"], lm_alone["python_shards"])
        self.assertEqual(lm_and_probe["python_probe"], "true")
        text = (ci_layer.ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        self.assertIn("impact_python_shards: ${{ steps.classify.outputs.impact_python_shards }}", text)
        job = self._gate(text, "impact-python")
        self.assertIn("shard: ${{ fromJSON(needs.changes.outputs.impact_python_shards) }}", job)
        self.assertIn("          areas: ${{ needs.changes.outputs.impact_python }}\n          shard: ${{ matrix.shard }}",
                      job)

    def test_the_memory_probe_runs_in_its_own_impact_job_and_test_judges_it(self):
        """#788's run 48228567320: lm-controller's whole area and the memory scale probe in one `impact-python` job
        outran 75 minutes with every test passed. The probe is its own job, selected by the same rule (a probe path puts
        PROBE_AREA in the selection), never among `impact_python`'s areas; `test` judges it when wanted."""
        import ci_changes
        import ci_impact

        def outputs(path: str) -> dict:
            mode, _, found = ci_changes.resolve("impact", [path], ci_impact.synthetic, lambda prefix: [],
                                                lambda: ["    return 1"], lambda: lambda p: [""])
            self.assertEqual(mode, "impact", path)
            return found

        memory = outputs("cognition/lm-controller/src/mineworld_cognition/memory/store.py")
        self.assertEqual(memory["python_probe"], "true")
        self.assertNotIn(ci_layer.PROBE_AREA, memory["python"].split(","))
        self.assertIn("cognition/lm-controller", memory["python"].split(","))
        other = outputs("cognition/lm-controller/src/mineworld_cognition/controller/consult.py")
        self.assertEqual(other["python_probe"], "false")
        text = (ci_layer.ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        self.assertIn("impact_python_probe: ${{ steps.classify.outputs.impact_python_probe }}", text)
        job = self._gate(text, "impact-python-probe")
        self.assertIn("needs.changes.outputs.impact_python_probe == 'true'", job)
        self.assertIn(f"          areas: {ci_layer.PROBE_AREA}\n", job + "\n")
        self.assertIn("          layer: python\n", job)
        gate = self._gate(text, "test")
        needs = re.search(r"^    needs: \[(.*)\]$", gate, re.MULTILINE)
        self.assertIn("impact-python-probe", [n.strip() for n in needs.group(1).split(",")])
        impact = {"CHANGES": "success", "CODE": "true", "MODE": "impact", "WANT_CORE": "false", "WANT_PYTHON": "",
                  "WANT_GODOT": "false", "WANT_FARFIELD": "false", "WANT_PROBE": "true", "PROBE": "success"}
        self._run_gate(gate, [
            ("probe wanted and green", impact, 0),
            ("probe wanted and cancelled at its cap", {**impact, "PROBE": "cancelled"}, 1),
            ("probe wanted and skipped", {**impact, "PROBE": "skipped"}, 1),
            ("probe not wanted: not judged", {**impact, "WANT_PROBE": "false", "PROBE": "skipped"}, 0),
            ("areas green, probe red", {**impact, "WANT_PYTHON": "cognition/lm-controller", "PYTHON": "success",
                                        "PROBE": "failure"}, 1),
        ])

    def _gate(self, text: str, name: str) -> str:
        start = text.index(f"\n  {name}:\n")
        return text[start : text.index("\n\n", start + 1)]

    def _run_gate(self, gate: str, cases: list[tuple[str, dict[str, str], int]]) -> None:
        """Executes a gate's own `run:` script under the runner's bash flags (`bash -e {0}` with pipefail)."""
        bash = shutil.which("bash")
        self.assertIsNotNone(bash, "the gates are bash scripts; fast runs on ubuntu")
        script = "\n".join(line[10:] for line in gate.split("        run: |\n", 1)[1].splitlines())
        with tempfile.TemporaryDirectory() as scratch:
            path = Path(scratch) / "gate.sh"
            path.write_text(script, encoding="utf-8")
            for name, env, want in cases:
                environment = {"PATH": os.environ["PATH"], "GITHUB_STEP_SUMMARY": str(Path(scratch) / "summary"), **env}
                done = subprocess.run(
                    [bash, "--noprofile", "--norc", "-eo", "pipefail", str(path)],
                    env=environment, capture_output=True, text=True, check=False,
                )
                self.assertEqual(done.returncode, want, f"{name}: {done.stdout}{done.stderr}")

    def test_a_full_run_judges_python_farfield_and_platforms_and_an_unselected_job_is_not_judged(self):
        """#697: on a full code run the `python` matrix, `platforms (windows-2025)` and (when clients changed)
        `farfield` ran but fed no required gate, so run 47640381561 reported `test` green with a python shard red.
        `test` now judges python and farfield, `test-windows` judges platforms: selected, only success passes;
        not selected by the mode, the skip is not judged. Executes each gate's own script."""
        text = (ci_layer.ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        selected = "needs.changes.outputs.code == 'true' && needs.changes.outputs.mode == 'full' && ("
        for job in ("test-shard", "python", "platforms"):
            start = text.index(f"\n  {job}:\n")
            self.assertIn(selected, text[start : text.index("\n    steps:", start)], job)
        for name, judged, env in (("test", {"python", "farfield"}, "FULL_PYTHON: ${{ needs.python.result }}"),
                                  ("test-windows", {"platforms"}, "PLATFORMS: ${{ needs.platforms.result }}")):
            gate = self._gate(text, name)
            needs = re.search(r"^    needs: \[(.*)\]$", gate, re.MULTILINE)
            self.assertIsNotNone(needs, gate)
            self.assertLessEqual(judged, {n.strip() for n in needs.group(1).split(",")}, name)
            self.assertIn(env, gate)
        self.assertNotIn("platforms", self._gate(text, "test"), "platforms is Windows-only: test-windows judges it")
        green = {"CHANGES": "success", "CODE": "true", "RESULT": "success", "ARCHIVE": "success"}
        full = {**green, "MODE": "full", "FULL_PYTHON": "success", "WANT_FARFIELD": "true", "FARFIELD": "success"}
        impact = {**green, "MODE": "impact", "FULL_PYTHON": "skipped", "WANT_FARFIELD": "false",
                  "FARFIELD": "skipped", "RESULT": "skipped"}
        self._run_gate(self._gate(text, "test"), [
            ("full, all green", full, 0),
            ("full, a python shard red", {**full, "FULL_PYTHON": "failure"}, 1),
            ("full, python skipped", {**full, "FULL_PYTHON": "skipped"}, 1),
            ("full, python cancelled", {**full, "FULL_PYTHON": "cancelled"}, 1),
            ("full, clients changed, farfield cancelled", {**full, "FARFIELD": "cancelled"}, 1),
            ("full, clients changed, farfield red", {**full, "FARFIELD": "failure"}, 1),
            ("full, clients changed, farfield skipped", {**full, "FARFIELD": "skipped"}, 1),
            ("full, clients unchanged, farfield skipped", {**full, "WANT_FARFIELD": "false", "FARFIELD": "skipped"}, 0),
            ("impact, nothing selected", impact, 0),
            ("impact, core wanted and green", {**impact, "WANT_CORE": "true", "CORE": "success"}, 0),
            ("impact, impact-python wanted and red", {**impact, "WANT_PYTHON": "x", "PYTHON": "failure"}, 1),
            ("impact, farfield wanted and cancelled", {**impact, "WANT_FARFIELD": "true", "FARFIELD": "cancelled"}, 1),
            ("impact, farfield wanted and green", {**impact, "WANT_FARFIELD": "true", "FARFIELD": "success"}, 0),
            ("docs, nothing ran", {**impact, "MODE": "docs", "CODE": "false"}, 0),
        ])
        windows = {**green, "MODE": "full", "PLATFORMS": "success", "WANT": "false", "NATIVE": "skipped"}
        self._run_gate(self._gate(text, "test-windows"), [
            ("full, all green", windows, 0),
            ("full, platforms red", {**windows, "PLATFORMS": "failure"}, 1),
            ("full, platforms skipped", {**windows, "PLATFORMS": "skipped"}, 1),
            ("full, a shard red", {**windows, "RESULT": "failure"}, 1),
            ("impact, platforms not selected", {**windows, "MODE": "impact", "PLATFORMS": "skipped",
                                                "RESULT": "skipped"}, 0),
            ("docs, nothing ran", {**windows, "MODE": "docs", "CODE": "false", "PLATFORMS": "skipped"}, 0),
        ])

    def test_main_writes_the_removability_and_import_caches_and_pull_requests_only_restore_them(self):
        """#698: 8 pull requests' removability Cargo caches held 9.3 GB of the 10 GB budget while main held none, and
        concurrent pull-request jobs raced to save the Godot import. A pull request restores those caches and never
        saves them; main writes them: the nightly's `cache-warm` builds the removability copies (checking nothing)
        under the removability layers' own keys, and its clients job saves the import. Read as text, without YAML."""
        actions = ci_layer.ROOT / ".github" / "actions"
        layer = (actions / "layer" / "action.yml").read_text(encoding="utf-8")
        self.assertIn("uses: actions/cache/restore@", layer)
        self.assertNotIn("uses: actions/cache@", layer, "a combined cache step would save on a pull request")
        save = layer[layer.index("- name: Save the Cargo caches") :]
        self.assertIn("(github.event_name != 'pull_request' || !startsWith(inputs.cache || inputs.layer, "
                      "'removability'))", save)
        self.assertIn("key: cargo-${{ inputs.cache || inputs.layer }}@", layer)
        self.assertLess(layer.index("- name: Prune target/ before the cache is saved"), layer.index(
            "- name: Save the Cargo caches"), "the entry is pruned before it is saved")
        godot = (actions / "godot" / "action.yml").read_text(encoding="utf-8")
        import_save = godot[godot.index("- name: Save the client projects' import cache") :]
        self.assertIn("github.event_name != 'pull_request' &&", import_save[: import_save.index("uses:")])
        nightly = (ci_layer.ROOT / ".github" / "workflows" / "nightly.yml").read_text(encoding="utf-8")
        warm = nightly[nightly.index("\n  cache-warm:\n") :]
        warm = warm[: warm.index("\n\n")]
        self.assertIn("github.ref == 'refs/heads/main'", warm)
        self.assertIn("target: [3d, lm]", warm)
        self.assertIn("layer: removability-${{ matrix.target }}-warm", warm)
        self.assertIn("cache: removability-${{ matrix.target }}", warm)
        # The report needs cache-warm only to note it (ci_nightly.py NOTED_JOBS): never a verdict job (#722 review).
        import ci_nightly
        self.assertNotIn("cache-warm", {job for job, _ in ci_nightly.JOBS}, "warming is not a verdict job")
        self.assertIn("cache-warm", ci_nightly.NOTED_JOBS)
        for target in ("3d", "lm"):
            self.assertEqual(ci_layer.LAYERS[f"removability-{target}-warm"],
                             [[*ci_layer.LAYERS[f"removability-{target}"][0], "--build-only"]])
        # An empty PATH: if the refusal ever regressed, the run would fail at its first git or cargo call instead of
        # building a workspace copy here.
        # The warm commands are the checks' own (#722 review): clippy with its `-- -D warnings` byte for byte (its
        # arguments are part of its fingerprint), the builds, and the workspace's tests built, not run.
        import ci_removability
        self.assertEqual(ci_removability.build_only(ci_removability.COMMANDS_3D),
                         [ci_removability.COMMANDS_3D[1], [*ci_removability.WORKSPACE_TEST, "--no-run"]])
        self.assertIn(["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"],
                      ci_removability.build_only(ci_removability.COMMANDS_3D))
        self.assertEqual(ci_removability.build_only(ci_removability.COMMANDS),
                         [["cargo", "build", "-p", "mineworld-cli"], [*ci_removability.WORKSPACE_TEST, "--no-run"]])
        refused = subprocess.run([sys.executable, "scripts/ci_removability.py", "--build-only", "--shard", "1/6"],
                                 cwd=ci_layer.ROOT, capture_output=True, text=True, env={"PATH": ""})
        self.assertEqual(refused.returncode, 2, "a build-only run takes no shard")

    def test_a_platform_specific_python_change_is_judged_on_each_os_by_its_own_gate(self):
        """#712 review: impact-python ran on ubuntu only, so a Windows-only Python change never ran on Windows.
        A platform-specific change with a selected area runs impact-python-windows and impact-python-macos, and
        `test-windows` / `test-macos` each judge their own OS's leg (beside impact-core-native); without a
        platform-specific change the legs are not selected and not judged. Executes each gate's own script."""
        text = (ci_layer.ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        # #713 R1: only the areas holding a platform-marked file, sharded; the gate's WANT is the job's selection.
        selected = "needs.changes.outputs.mode == 'impact' && needs.changes.outputs.impact_python_native != '' &&"
        for gate, leg, runner in (("test-windows", "impact-python-windows", "windows-2025"),
                                  ("test-macos", "impact-python-macos", "macos-26")):
            job = text[text.index(f"\n  {leg}:\n") :]
            job = job[: job.index("\n\n")]
            self.assertIn(selected, job, leg)
            # The macOS leg routes through LR1's expression, whose hosted fallback is `macos-26` (ARC-387).
            self.assertRegex(job, rf"runs-on: ({runner}|\$\{{\{{ .* \|\| '{runner}' \}}\}})\n", leg)
            self.assertIn("shard: ${{ fromJSON(needs.changes.outputs.impact_python_native_shards) }}", job, leg)
            self.assertIn("uses: ./.github/actions/python-native", job, leg)
            self.assertIn("areas: ${{ needs.changes.outputs.impact_python_native }}", job, leg)
            body = self._gate(text, gate)
            needs = re.search(r"^    needs: \[(.*)\]$", body, re.MULTILINE)
            self.assertIsNotNone(needs, gate)
            self.assertIn(leg, {n.strip() for n in needs.group(1).split(",")}, gate)
            self.assertIn(f"NATIVE_PYTHON: ${{{{ needs.{leg}.result }}}}", body)
            self.assertIn("WANT_PYTHON: ${{ needs.changes.outputs.impact_python_native != '' }}", body)
            base ={"CHANGES": "success", "CODE": "true", "MODE": "impact", "WANT": "false", "NATIVE": "skipped",
                    "WANT_PYTHON": "false", "NATIVE_PYTHON": "skipped", "RESULT": "skipped"}
            self._run_gate(body, [
                (f"{gate}: no platform-specific change", base, 0),
                (f"{gate}: platform Python, its leg green", {**base, "WANT_PYTHON": "true", "NATIVE_PYTHON": "success"}, 0),
                (f"{gate}: platform Python, its leg red", {**base, "WANT_PYTHON": "true", "NATIVE_PYTHON": "failure"}, 1),
                (f"{gate}: platform Python, its leg skipped", {**base, "WANT_PYTHON": "true"}, 1),
                (f"{gate}: platform Rust and Python, Rust red", {**base, "WANT": "true", "NATIVE": "failure",
                                                               "WANT_PYTHON": "true", "NATIVE_PYTHON": "success"}, 1),
                (f"{gate}: platform Rust only, green", {**base, "WANT": "true", "NATIVE": "success"}, 0),
            ])
        # A native leg's shards run exactly the selected areas' commands, each once (ci_layer `--areas --shard`).
        areas = {"cognition/lm-controller", "sdk/python"}
        lm_pytest = ["uv", "run", "--locked", "pytest", "cognition/lm-controller"]
        setup = [["cargo", "build", "-p", "mineworld-cli"], *ci_layer.PYTHON_STATIC]
        whole = [c for c in ci_layer.commands_of("python", None, areas=areas)
                 if c != lm_pytest and c not in setup and "check_scratch.py" not in " ".join(c)]
        shards = [ci_layer.commands_of("python", f"{k}/3", areas=areas) for k in (1, 2, 3)]
        flat = [c for shard in shards for c in shard]
        for command in whole:
            self.assertEqual(flat.count(command), 1, command)
        lm = sorted(f for c in flat if c[:4] == lm_pytest[:4] for f in c[4:] if f.startswith("cognition/lm-controller/"))
        self.assertEqual(lm, ci_python_shard.lm_files(ci_layer.ROOT))
        self.assertFalse([c for c in flat if c not in setup and "clients/agent" in " ".join(c)],
                         "an unselected area's tests never run (the static checks cover every area, as on Linux)")

    def test_the_far_field_jobs_run_client_far_field(self):
        """#746 (#763 review R2): the nightly jobs that own `client_far_field` on Linux and Windows run that target,
        whole, through their layers; job names alone would let a layer run something else."""
        nightly = (ci_layer.ROOT / ".github" / "workflows" / "nightly.yml").read_text(encoding="utf-8")
        for job, layer in (("farfield-linux", "farfield"), ("farfield-windows", "farfield-3d")):
            start = nightly.index(f"\n  {job}:\n")
            body = nightly[start : nightly.index("\n\n", start + 1)]
            self.assertIn(f"          layer: {layer}\n", body, job)
            self.assertIn(f"--layer {layer}", body, job)
            tests = [c for c in ci_layer.LAYERS[layer] if c[:2] == ["cargo", "test"]]
            self.assertTrue(tests, layer)
            for command in tests:
                self.assertEqual(command[command.index("--test") + 1], "client_far_field", (layer, command))
                self.assertIn("--ignored", command, layer)
        # Windows runs the whole target (no `--exact`), so its sector checks and every other test run there.
        self.assertFalse([c for c in ci_layer.LAYERS["farfield-3d"] if "--exact" in c])

    def test_the_variant_shards_server_survives_the_target_prune(self):
        """#765, run 49013976724: the native action prunes target/ after the layer, and the four variant shards then
        found target/debug/mineworld gone. `seat3d-build` copies the binary to ci_seat3d.SERVER, outside target/."""
        import ci_seat3d

        layer = ci_layer.LAYERS["seat3d-build"]
        self.assertEqual(layer[0], ["cargo", "build", "-p", "mineworld-cli"])
        copy = [c for c in layer if c[0] == "cp"]
        self.assertEqual(len(copy), 1)
        self.assertEqual(copy[0][1], "target/debug/mineworld")
        self.assertEqual(ci_layer.ROOT / copy[0][2], ci_seat3d.SERVER)
        self.assertNotIn("target", ci_seat3d.SERVER.relative_to(ci_layer.ROOT).parts)

    def test_the_seat_gate_is_judged_by_test_when_selected_and_only_then(self):
        """S34-f X-34f-2: `seat3d` (worlds x frame rates) and `seat3d-fps` run on every full code run and on an
        impact run whose selection reached SEAT3D_PATHS; `test` judges both exactly then, as farfield: selected, only
        success passes; not selected, not judged. WANT_SEAT3D is the jobs' own selection, verbatim."""
        text = (ci_layer.ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        gate = self._gate(text, "test")
        want = re.search(r"WANT_SEAT3D: \$\{\{ (.*) \}\}", gate)
        self.assertIsNotNone(want, gate)
        for job in ("seat3d", "seat3d-fps"):
            start = text.index(f"\n  {job}:\n")
            body = text[start : text.index("\n    steps:", start)]
            selection = re.search(r"    if: >-\n(.*?)\) && \(\n", body, re.DOTALL)
            self.assertIsNotNone(selection, job)
            self.assertEqual(" ".join(want.group(1).split()), " ".join(selection.group(1).split())[1:], job)
        needs = re.search(r"^    needs: \[(.*)\]$", gate, re.MULTILINE)
        self.assertLessEqual({"seat3d", "seat3d-fps"}, {n.strip() for n in needs.group(1).split(",")})
        seat = text[text.index("\n  seat3d:\n") :]
        self.assertIn("fps: ${{ fromJSON(needs.changes.outputs.mode == 'full' && '[60, 240]' || '[240]') }}", seat)
        base = {"CHANGES": "success", "CODE": "true", "RESULT": "success", "ARCHIVE": "success", "FULL_PYTHON": "success",
                "WANT_FARFIELD": "false", "FARFIELD": "skipped"}
        full = {**base, "MODE": "full", "WANT_SEAT3D": "true", "SEAT3D": "success", "SEAT3D_FPS": "success"}
        impact = {**base, "MODE": "impact", "RESULT": "skipped", "FULL_PYTHON": "skipped", "WANT_SEAT3D": "false",
                  "SEAT3D": "skipped", "SEAT3D_FPS": "skipped"}
        self._run_gate(gate, [
            ("full, seat gate green", full, 0),
            ("full, a seat3d shard red", {**full, "SEAT3D": "failure"}, 1),
            ("full, the invariance check red", {**full, "SEAT3D_FPS": "failure"}, 1),
            ("full, seat3d cancelled (a timeout)", {**full, "SEAT3D": "cancelled"}, 1),
            ("full, seat3d skipped though selected", {**full, "SEAT3D": "skipped"}, 1),
            ("impact, not selected: not judged", impact, 0),
            ("impact, selected and green", {**impact, "WANT_SEAT3D": "true", "SEAT3D": "success",
                                            "SEAT3D_FPS": "success"}, 0),
            ("impact, selected and red", {**impact, "WANT_SEAT3D": "true", "SEAT3D": "failure",
                                          "SEAT3D_FPS": "success"}, 1),
            ("impact, seat selected and red beside a green farfield",
             {**impact, "WANT_SEAT3D": "true", "SEAT3D": "success", "SEAT3D_FPS": "failure", "WANT_FARFIELD": "true",
              "FARFIELD": "success"}, 1),
            ("full, farfield red beside a green seat gate", {**full, "WANT_FARFIELD": "true", "FARFIELD": "failure"}, 1),
        ])
        # #765 review: the seat gate keeps its own flag, so a seat failure is never farfield's and the reverse. The
        # gate's script up to its mode branch, then the two flags it judged.
        script = "\n".join(line[10:] for line in gate.split("        run: |\n", 1)[1].splitlines())
        flags = script[: script.index('if [ "$MODE" = impact ]')] + 'echo "farfield=$farfield seat=$seat"\n'
        bash = shutil.which("bash")
        self.assertIsNotNone(bash)
        for env, want in (({**full, "SEAT3D": "failure", "WANT_FARFIELD": "true", "FARFIELD": "success"},
                           "farfield=0 seat=1"),
                          ({**full, "WANT_FARFIELD": "true", "FARFIELD": "failure"}, "farfield=1 seat=0"),
                          ({**full, "SEAT3D_FPS": "cancelled"}, "farfield=0 seat=1")):
            with tempfile.TemporaryDirectory() as scratch:
                done = subprocess.run(
                    [bash, "--noprofile", "--norc", "-eo", "pipefail", "-c", flags],
                    env={"PATH": os.environ["PATH"], "GITHUB_STEP_SUMMARY": str(Path(scratch) / "summary"), **env},
                    capture_output=True, text=True, check=False)
            self.assertEqual(done.stdout.strip().splitlines()[-1], want, f"{env}: {done.stdout}{done.stderr}")

    def test_the_cast_is_pulled_once_per_run_and_handed_on_as_an_artifact(self):
        """Coordinator ruling 2026-12-08 (ARC-154): `seat3d-lfs` is the run's one LFS source and uploads the objects
        as `cast-lfs-objects`; the shards and seat3d-fps need it and only download that artifact (no cache, which the
        10 GB quota evicted within two hours on run 47927895223). The nightly's `cast-lfs` does the same for its clients
        jobs and writes main's entry (#720)."""
        root = ci_layer.ROOT
        ci = (root / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        roles = {}
        for job in ("seat3d-lfs", "seat3d", "seat3d-fps"):
            start = ci.index(f"\n  {job}:\n")
            body = ci[start : ci.index("\n\n", start + 1)]
            self.assertEqual(body.count("uses: ./.github/actions/cast-lfs"), 1, job)
            roles[job] = re.search(r"uses: \./\.github/actions/cast-lfs\n        with:\n          role: (\w+)$", body,
                                   re.MULTILINE)
            self.assertIsNotNone(roles[job], job)
            if job != "seat3d-lfs":
                self.assertIn("seat3d-lfs", re.search(r"^    needs: \[(.*)\]$", body, re.MULTILINE).group(1), job)
        self.assertEqual({j: m.group(1) for j, m in roles.items()},
                         {"seat3d-lfs": "source", "seat3d": "consumer", "seat3d-fps": "consumer"})
        nightly = (root / ".github" / "workflows" / "nightly.yml").read_text(encoding="utf-8")
        self.assertEqual(nightly.count("uses: ./.github/actions/cast-lfs\n        with:\n          role: source\n"), 1,
                         "one job a night may pull the cast (#720)")
        # Operator ruling 2026-12-12 (option 1): the nightly clients jobs that measure cast bodies (the 3D sit tests)
        # check the cast out, cache first, before Godot runs. The --sit-points probes are the seat gate's alone
        # (option (b)): none stays in the nightly clients-probes.
        self.assertFalse([c for c in ci_layer.LAYERS["clients-probes"] if "--sit-points" in c])
        # On Linux the weights decide which shard holds the sit tests, so every shard that does is held to it.
        # client_sit_checks fails in CI without a real body (#720); on Windows client_3d_sit_player measures the town
        # figure where the cast is absent, and Linux and macOS measure the cast.
        def holds(job: str, system: str, targets: set[str]) -> bool:
            shard = re.search(r"^          shard: (\d/\d)$", nightly[nightly.index(f"\n  {job}:\n"):], re.MULTILINE)
            return bool(targets & set(ci_godot.tests_targets(system, shard.group(1), False)[0] or []))
        sharded = [job for job in ("clients-linux", "clients-linux-2", "clients-linux-3")
                   if holds(job, "Linux", {"client_3d_sit_player", "client_sit_checks"})]
        windows = [job for job in ("clients-windows", "clients-windows-2") if holds(job, "Windows", {"client_sit_checks"})]
        self.assertTrue(sharded and windows)
        for job in ("clients-linux", "clients-mac", *sharded, *windows):
            start = nightly.index(f"\n  {job}:\n")
            body = nightly[start : nightly.index("\n\n", start + 1)]
            step = body.index("uses: ./.github/actions/cast-lfs\n        with:\n          role: consumer\n")
            self.assertLess(step, body.index("uses: ./.github/actions/godot"), job)
            self.assertIn("cast-lfs", re.search(r"^    needs: \[(.*)\]$", body, re.MULTILINE).group(1), job)
        # A pull request's impact-godot: exactly the shard that holds client_sit_checks takes one body, before Godot.
        impact = ci[ci.index("\n  impact-godot:\n") : ci.index("\n  test:\n")]
        shards = [s for s in re.findall(r'"(\d/\d)"', impact)
                  if "client_sit_checks" in (ci_godot.tests_targets("Linux", s, True)[0] or [])]
        # When the seat gate runs, its `seat3d-lfs` is the run's one pull and this shard takes the body from there; the
        # job waits for it, runs when it was skipped, and does not run (so `test` is red) when it failed.
        self.assertEqual(re.findall(r"- if: matrix\.shard == '(\d/\d)'\n        uses: \./\.github/actions/cast-lfs\n"
                                    r"        with:\n          role: \$\{\{ needs\.seat3d-lfs\.result == 'success' && 'consumer' "
                                    r"\|\| 'body' \}\}\n          bodies: nils-aaltonen\n", impact), shards)
        self.assertIn("    needs: [changes, seat3d-lfs]\n", impact)
        self.assertIn("      !cancelled() && needs.changes.result == 'success' &&\n      (needs.seat3d-lfs.result == "
                      "'success' || needs.seat3d-lfs.result == 'skipped') &&\n", impact)
        self.assertLess(impact.index("actions/cast-lfs"), impact.index("actions/godot"))
        action = (root / ".github" / "actions" / "cast-lfs" / "action.yml").read_text(encoding="utf-8")
        steps = action.split("\n    - ")[1:]
        def step(word: str) -> str:
            found = [s for s in steps if word in s]
            self.assertEqual(len(found), 1, word)
            return found[0]
        # The whole cast is saved by the source alone. One body: its own entry first, then the whole cast's; what had to
        # be pulled is saved under the body's key, so a branch's next push does not pull it again.
        missed = "steps.{}-cache.outputs.cache-hit != 'true'"
        own, whole = step("id: body-cache"), step("id: lfs-cache")
        save_whole, save_own = step("name: Save the cast's LFS objects"), step("name: Save the pulled body's LFS objects")
        self.assertEqual((action.count("actions/cache/restore@"), action.count("actions/cache/save@")), (2, 2))
        self.assertIn("if: inputs.role == 'body'\n", own)
        self.assertIn(f"if: inputs.role == 'source' || (inputs.role == 'body' && {missed.format('body')})\n", whole)
        self.assertIn(f"if: inputs.role == 'source' && {missed.format('lfs')}\n", save_whole)
        self.assertIn(f"if: inputs.role == 'body' && {missed.format('body')} && {missed.format('lfs')}\n", save_own)
        self.assertIn("key: ${{ steps.lfs-cache.outputs.cache-primary-key }}", save_whole)
        self.assertIn("key: ${{ steps.body-cache.outputs.cache-primary-key }}", save_own)
        self.assertIn("key: cast-lfs-body-${{ inputs.bodies }}-", own)
        upload, download = step("actions/upload-artifact@"), step("actions/download-artifact@")
        self.assertIn("if: inputs.role == 'source'", upload)
        self.assertIn("if: inputs.role == 'consumer'", download)
        for part in (upload, download):
            self.assertIn("name: cast-lfs-objects\n", part)
            self.assertIn("path: .git/lfs/objects\n", part)
        self.assertIn("include-hidden-files: true", upload)

    def test_a_client_check_that_can_skip_is_judged_wherever_it_runs(self):
        """#720: every client script that prints a `SKIP` line is named only by tests that hand its output to
        `godot2d::no_skip` (on a line of its own, so not commented out), which fails on it in CI (its own test:
        `a_skipped_case_fails_in_ci_and_only_there`). The seat probe's skips are ci_seat3d.py's to judge."""
        clients, tests = ci_layer.ROOT / "clients", ci_layer.ROOT / "tools" / "cli" / "tests"
        skips = {p.name for p in clients.rglob("*.gd")
                 if re.search(r'print\w*\(\s*"\s*SKIP(?!PED \{)', p.read_text(encoding="utf-8"))}
        self.assertIn("slice_probe_seat.gd", skips)
        skips.discard("slice_probe_seat.gd")
        self.assertIn("gait_limit_check.gd", skips)
        sources = {p.name: p.read_text(encoding="utf-8") for p in tests.glob("*.rs")}
        for script in sorted(skips):
            runs = [name for name, text in sources.items() if script in text]
            self.assertTrue(runs, f"{script} prints SKIP and no test runs it")
            self.assertEqual([n for n in runs if "\n    godot2d::no_skip(script, &out);\n" not in sources[n]], [], script)
        helper = (tests / "godot2d" / "mod.rs").read_text(encoding="utf-8")
        self.assertIn('    judge_skips(script, out, std::env::var_os("CI").is_some());\n', helper)

    def test_the_client_scans_are_every_acceptance_test_that_reads_the_clients(self):
        """#608's red-team note: `ci_impact.CLIENT_SCANS` is exactly the acceptance test targets whose sources name
        `clients/` (a module under tests/support/ counts for the targets that declare it), so a new scan of the
        clients is selected by client changes the day it lands. Read with git grep, as the reader search does."""
        import ci_impact
        found = subprocess.run(["git", "grep", "-l", "-F", "clients/", "--", "tests/acceptance/tests/*.rs"],
                               cwd=ci_layer.ROOT, capture_output=True, text=True, check=True).stdout.split()
        targets = set()
        for path in found:
            name = Path(path).stem
            if "/support/" in path or name in ("mod", "support"):
                declared = subprocess.run(["git", "grep", "-l", "-F", f"mod {name};", "--",
                                           "tests/acceptance/tests/*.rs"], cwd=ci_layer.ROOT, capture_output=True,
                                          text=True, check=False).stdout.split()
                targets |= {Path(p).stem for p in declared}
            else:
                targets.add(name)
        self.assertEqual(targets, set(ci_impact.CLIENT_SCANS))

    def test_macos_jobs_run_locally_only_when_ci_runner_is_local_and_never_for_a_fork(self):
        """LR1 (ARC-387): exactly the macOS jobs carry the routing expression. CI_RUNNER unset or `hosted`
        keeps them on `macos-26`; `local` sends them to the operator's runner unless the run is a fork's pull
        request. Nothing else in any workflow names the self-hosted labels, and no workflow has
        `pull_request_target`. The workflow's routing is defence in depth; the runner's hook is the control
        (scripts/ci_runner/selftest.py)."""
        workflows = ci_layer.ROOT / ".github" / "workflows"
        text = (workflows / "ci.yml").read_text(encoding="utf-8")
        local = (
            "vars.CI_RUNNER == 'local' && (github.event_name != 'pull_request' || "
            "github.event.pull_request.head.repo.full_name == github.repository) && "
            "fromJSON('[\"self-hosted\",\"mineworld\",\"macOS\"]')"
        )
        single = "${{ " + local + " || 'macos-26' }}"
        matrix = "${{ matrix.os == 'macos-26' && " + local + " || matrix.os }}"
        jobs = text.index("\njobs:\n")
        jobs_at = [(m.group(1), m.start()) for m in re.finditer(r"^  ([a-z0-9-]+):\n", text[jobs:], re.MULTILINE)]
        jobs_at = [(name, jobs + start) for name, start in jobs_at]
        runs_on = {}
        for (name, start), (_, end) in zip(jobs_at, [*jobs_at[1:], ("", len(text))], strict=True):
            found = re.findall(r"^    runs-on: (.*)$", text[start:end], re.MULTILINE)
            self.assertEqual(len(found), 1, name)
            runs_on[name] = found[0]
        moved = {
            "test-macos-archive": single,
            "test-macos-shard": single,
            "impact-python-macos": single,
            "mac": single,
            "impact-core-native": matrix,
            "python": matrix,
        }
        for name, expected in moved.items():
            self.assertEqual(runs_on[name], expected, name)
        for name, value in runs_on.items():
            if name not in moved:
                self.assertNotIn("macos", value, name)
                self.assertNotIn("self-hosted", value, name)
        # The matrix legs that are not macOS keep their own label: the expression falls back to matrix.os.
        for name in ("impact-core-native", "python"):
            start = text.index(f"\n  {name}:\n")
            self.assertIn("macos-26", text[start : text.index("runs-on:", start)], name)
        self.assertEqual(text.count("self-hosted"), len(moved) + 1)  # the expressions and the header comment
        for path in sorted(workflows.glob("*.yml")):
            body = path.read_text(encoding="utf-8")
            self.assertNotIn("pull_request_target", body, path.name)
            if path.name != "ci.yml":
                self.assertNotIn("self-hosted", body, path.name)

    def test_a_native_cargo_cache_names_the_architecture_and_the_runner_kind(self):
        """LR1 §4: a local runner's warm target/ and a hosted runner's never overwrite or restore each other,
        and a self-hosted job never runs `rustup toolchain install` into its read-only toolchain."""
        actions = ci_layer.ROOT / ".github" / "actions"
        native = (actions / "native" / "action.yml").read_text(encoding="utf-8")
        kind = "native-${{ runner.os }}-${{ runner.arch }}-${{ runner.environment == 'self-hosted' && 'local' || 'hosted' }}-"
        self.assertRegex(native, r"(?m)^\s+key: " + re.escape(kind))
        self.assertRegex(native, r"(?m)^\s+restore-keys: " + re.escape(kind))
        python = (actions / "python-native" / "action.yml").read_text(encoding="utf-8")
        self.assertIn("if: runner.environment != 'self-hosted'\n      shell: bash\n      run: rustup toolchain install", python)

    def test_fast_installs_godot_only_when_the_change_can_reach_the_parse(self):
        """DP-2 (operator, 2026-12-05): `fast`'s Godot action, the GDScript parse and the slice-probe regression run
        only when `changes` says `gdscript`; no other step of `fast` is gated on it. Read as text."""
        text = (ci_layer.ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        self.assertIn("gdscript: ${{ steps.classify.outputs.gdscript }}", text[: text.index("\n  fast:\n")])
        fast = text[text.index("\n  fast:\n") : text.index("\n\n", text.index("\n  fast:\n") + 1)]
        gated = "needs.changes.outputs.gdscript == 'true'"
        for step in ("uses: ./.github/actions/godot", "name: Parse the Godot clients' scripts",
                     "name: Slice-probe failed-check exit regression"):
            head = fast[: fast.index(step)]
            self.assertIn(gated, head[head.rindex("      - if:") :], step)
        self.assertEqual(fast.count(gated), 3, "exactly the three Godot steps")

    def test_no_workflow_drops_a_shard(self):
        """A layer split as K/N runs every K once per platform, so a dropped job or matrix entry cannot leave tests unrun
        while every other job is green. The planted losses are made in the real workflows."""
        folder = ci_layer.ROOT / ".github" / "workflows"
        for path in sorted(folder.glob("*.yml")):
            self.assertEqual(incomplete_shards(path.read_text(encoding="utf-8")), [], path.name)
        for name, old, new in (("nightly.yml", "          layer: clients\n          shard: 2/2\n", "          layer: clients\n"),
                               ("nightly.yml", "shard: 2/5", "shard: 1/5"), ("nightly.yml", "shard: 5/5", "shard: 5/6"),
                               ("ci.yml", ', "8/8"]', "]"), ("ci.yml", 'layers: "core", shard: "4/4"', 'layers: "core"')):
            text = (folder / name).read_text(encoding="utf-8")
            self.assertIn(old, text)
            self.assertEqual(len(incomplete_shards(text.replace(old, new, 1))), 1, (name, old))

    def test_the_workflow_runs_every_removability_shard_and_the_gate_needs_them(self):
        """#646 review: the workflow's removability-shard matrix is exactly {3d, lm} x {1/N .. N/N}, and the
        required gate needs that job, so a shard dropped from the matrix cannot leave tests unrun behind a green
        gate. Read as text, without YAML."""
        text = (ci_layer.ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        start = text.index("\n  removability-shard:\n")
        job = text[start : text.index("\n\n", start + 1)]
        targets = re.search(r"^        target: \[(.*)\]$", job, re.MULTILINE)
        shards = re.search(r"^        shard: \[(.*)\]$", job, re.MULTILINE)
        self.assertIsNotNone(targets, job)
        self.assertIsNotNone(shards, job)
        self.assertEqual([t.strip() for t in targets.group(1).split(",")], ["3d", "lm"])
        listed = [s.strip() for s in shards.group(1).split(",")]
        count = len(listed)
        self.assertGreater(count, 0)
        self.assertEqual(listed, [f"{k}/{count}" for k in range(1, count + 1)])
        self.assertIn("layer: removability-${{ matrix.target }}", job)
        self.assertIn("shard: ${{ matrix.shard }}", job)
        gate = text[text.index("\n  removability:\n") :]
        self.assertIn("needs: [changes, removability-shard]", gate[: gate.index("\n    steps:")])
        self.assertIn('[ "$SHARDS" = success ] || exit 1', gate)

    def test_removability_shards_cover_the_workspace_tests_and_shard_one_the_rest(self):
        """#610: each shard replaces `cargo test --workspace` with its share of `core`'s partition; only
        shard 1 keeps the target's other commands; together the shards test every unit once."""
        units = [ci_shard.LIB_BINS, "a", "b", "c", "kill_and_resume", ci_shard.DOC]
        tested: list[str] = []
        with (
            patch.object(ci_shard, "workspace_units", return_value=units),
            contextlib.redirect_stdout(io.StringIO()),
        ):
            for k in (1, 2, 3):
                commands = ci_removability.sharded(ci_removability.COMMANDS, f"{k}/3")
                others = [c for c in commands if c[:2] != ["cargo", "test"] and c[:3] != ["cargo", "nextest", "run"]]
                self.assertNotIn(ci_removability.WORKSPACE_TEST, commands)
                self.assertEqual(others, [c for c in ci_removability.COMMANDS if c[0] != "cargo" or "build" in c]
                                 if k == 1 else [])
                for command in commands:
                    if ci_shard.is_test_run(command):
                        tested += [command[i + 1] for i, word in enumerate(command) if word == "--test"]
                        tested += [ci_shard.LIB_BINS] if "--lib" in command else []
                        tested += [ci_shard.DOC] if "--doc" in command else []
        self.assertEqual(sorted(tested), sorted(units))

    def test_a_cargo_cache_restores_only_its_own_layer(self):
        """#655 review: `native-<os>-core-` prefix-matched `native-<os>-core-archive-<hash>`, so a shard restored the
        archive job's cache. The layer name ends at `@`, which no layer name holds: every Cargo cache key is
        `<prefix>@<hash>` and its restore key is exactly `<prefix>@`."""
        names = [".github/actions/layer/action.yml", ".github/actions/native/action.yml", ".github/workflows/cold-start.yml"]
        for name in names:
            text = (ci_layer.ROOT / name).read_text(encoding="utf-8")
            keys = re.findall(r"^\s+key: ((?:cargo|native)-.*)$", text, re.MULTILINE)
            restores = re.findall(r"^\s+restore-keys: ((?:cargo|native)-.*)$", text, re.MULTILINE)
            self.assertTrue(keys, name)
            self.assertEqual(len(keys), len(restores), name)
            for key, restore in zip(keys, restores, strict=True):
                self.assertTrue(restore.endswith("@"), (name, restore))
                self.assertEqual(key[: len(restore)], restore, (name, key))
                self.assertNotIn("@", restore[:-1], (name, restore))
        self.assertTrue(all("@" not in layer for layer in ci_layer.LAYERS))

    def test_archive_has_no_regular_cargo_build(self):
        commands = ci_shard.commands(
            [ci_shard.LIB_BINS, "x", "launcher", ci_shard.DOC], archive=Path("a")
        )
        # An archive shard fetches the dependencies first: tests that run Cargo offline read them (run
        # 46513284829, test-windows (5/8), attempt 2).
        fetch, *commands = commands
        self.assertEqual(fetch, ["cargo", "fetch", "--locked"])
        self.assertNotIn(fetch, ci_shard.commands([ci_shard.LIB_BINS, "x"]))
        self.assertEqual(len(commands), 3)
        self.assertEqual(commands[0][:3], ["cargo", "nextest", "run"])
        self.assertNotIn("--workspace", commands[0])
        self.assertIn("kind(test) & binary(=x)", commands[0][-1])
        self.assertNotIn("launcher", commands[0][-1])
        self.assertEqual(commands[1][-2:], ["--test", "launcher"])
        self.assertEqual(commands[2][-1], "--doc")

    def test_results_and_weights_fail_closed(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "junit.xml"
            for payload in (
                "broken",
                "<testsuites/>",
                "<testsuites><testsuite><testcase/></testsuite></testsuites>",
            ):
                path.write_text(payload)
                with self.assertRaises(
                    (ValueError, KeyError, ci_results.ElementTree.ParseError)
                ):
                    ci_results.failures(path)
                with self.assertRaises(
                    (ValueError, KeyError, ci_results.ElementTree.ParseError)
                ):
                    ci_shard.weigh([path])
            path.write_text(
                '<testsuites><testsuite name="pkg::x"><testcase name="a" time="4">'
                '<error type="timeout"/></testcase></testsuite></testsuites>'
            )
            self.assertEqual(ci_results.failures(path), ["`pkg::x`: `a` (timeout)"])
            with self.assertRaises(ValueError):
                ci_shard.weigh([path])
            path.write_text(
                '<testsuites><testsuite name="pkg::x"><testcase name="a" time="4"/>'
                "</testsuite></testsuites>"
            )
            self.assertEqual(ci_shard.weigh([path]), {"x": 4})
            with self.assertRaises(ValueError):
                ci_shard.weigh([path, path])
            for duration in ("NaN", "inf", "-1"):
                path.write_text(
                    path.read_text().replace('time="4"', f'time="{duration}"')
                )
                with self.assertRaises(ValueError):
                    ci_shard.weigh([path])
                path.write_text(
                    path.read_text().replace(f'time="{duration}"', 'time="4"')
                )

    def test_archive_provenance_and_corruption(self):
        with (
            tempfile.TemporaryDirectory() as directory,
            patch.object(ci_archive, "identity", return_value={"os": "test"}),
        ):
            root = Path(directory)
            (root / "tests.tar.zst").write_bytes(b"archive")
            data = {
                "schema": 1,
                "identity": {"os": "test"},
                "units": [ci_shard.LIB_BINS, ci_shard.DOC],
                "sha256": ci_archive.digest(root / "tests.tar.zst"),
            }
            (root / "manifest.json").write_text(json.dumps(data))
            self.assertEqual(ci_archive.verify(root), data)
            for field, value in (
                ("identity", {"os": "wrong"}),
                ("sha256", "wrong"),
                ("units", []),
            ):
                (root / "manifest.json").write_text(json.dumps({**data, field: value}))
                with self.assertRaises(ValueError):
                    ci_archive.verify(root)


def fixture(root: Path) -> None:
    files = {
        "Cargo.toml": '[package]\nname="archive-probe"\nversion="0.1.0"\nedition="2024"\n'
        '[[test]]\nname="launcher"\nharness=false\n',
        "src/lib.rs": "//! ```\n//! assert_eq!(2 + 2, 4);\n//! ```\n"
        '//! ```\n//! panic!("intentional doctest failure");\n//! ```\n'
        "#[test] fn library_pass() {}\n",
        "src/main.rs": 'fn main() { println!("auxiliary binary reached"); }\n',
        "tests/alpha.rs": '#[test] fn first_failure() { panic!("intentional alpha"); }\n'
        '#[test] #[ignore] fn ignored_case() { panic!("ignored"); }\n',
        "tests/beta.rs": '#[test] fn second_failure() { panic!("intentional beta"); }\n'
        "#[test] fn auxiliary() {\n"
        ' assert!(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml").exists());\n'
        ' let out=std::process::Command::new(env!("CARGO_BIN_EXE_archive-probe")).output().unwrap();\n'
        " assert!(out.status.success());\n"
        ' assert!(String::from_utf8(out.stdout).unwrap().contains("auxiliary binary reached"));\n}\n',
        "tests/launcher.rs": 'fn main() { println!("CUSTOM HARNESS REACHED"); std::process::exit(11); }\n',
        ".config/nextest.toml": '[profile.ci]\nfail-fast=false\n[profile.ci.junit]\npath="junit.xml"\n',
    }
    for file, content in files.items():
        path = root / file
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)
    subprocess.run(["git", "init", "-q", str(root)], check=True)
    subprocess.run(["git", "-C", str(root), "add", "."], check=True)
    subprocess.run(
        [
            "git",
            "-C",
            str(root),
            "-c",
            "user.name=CI fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
        check=True,
    )


def check_repeat(root: Path, source: Path, evidence: Path | None) -> None:
    for script in ("ci_repeat.py", "check_scratch.py"):
        (root / "scripts").mkdir(exist_ok=True)
        shutil.copyfile(source / "scripts" / script, root / "scripts" / script)
    repeated = ci_layer.repeat_commands(
        ci_shard.commands(["alpha", ci_shard.DOC], "cargo")
    )
    with (
        patch.object(ci_layer, "commands_of", return_value=repeated),
        patch.object(ci_layer, "report"),
        patch.object(ci_layer, "disk"),
    ):
        assert ci_layer.run("core-repeat", "1/1") != 0
    for name in ("repeat.txt", "repeat-doc.txt"):
        report = root / "artifacts/nightly" / name
        text = report.read_text()
        assert text.count("ran yes") == 2, text
        if evidence:
            shutil.copyfile(report, evidence / name)


def integration() -> None:
    """No shipping assertions change: intentional failures live only in a disposable workspace."""
    source = ci_layer.ROOT
    evidence = (
        Path(os.environ["MINEWORLD_CI_EVIDENCE"])
        if os.environ.get("MINEWORLD_CI_EVIDENCE")
        else None
    )
    with tempfile.TemporaryDirectory(prefix="ci-nextest-fixture-") as directory:
        root = Path(directory).resolve()
        fixture(root)
        (root / "temp").mkdir()
        archive = root / "artifacts/core-archive"
        with (
            patch.dict(
                os.environ,
                {
                    "TMPDIR": str(root / "temp"),
                    "TMP": str(root / "temp"),
                    "TEMP": str(root / "temp"),
                },
            ),
            patch.object(ci_archive, "ROOT", root),
            patch.object(ci_shard, "ROOT", root),
            patch.object(ci_layer, "ROOT", root),
            patch.object(ci_layer, "FAILED_TESTS", root / "failures.md"),
            patch.object(ci_shard, "CUSTOM_HARNESS", frozenset({"launcher"})),
            patch.object(ci_shard, "WEIGHTS", {"alpha": 10, "beta": 10}),
        ):
            assert ci_archive.build(archive) == 0
            baseline = subprocess.check_output(
                [
                    "cargo",
                    "nextest",
                    "list",
                    "--lib",
                    "--bins",
                    "--test",
                    "alpha",
                    "--test",
                    "beta",
                    "--message-format",
                    "json",
                ],
                cwd=root,
                text=True,
            )
            expected = json.loads(baseline)["rust-suites"]
            # Delete every build output. Consumers must extract the archived binaries, including the auxiliary.
            shutil.rmtree(root / "target")
            statuses = []
            identities = set()
            for shard in ("1/2", "2/2"):
                commands, _ = ci_shard.shard_commands(
                    shard, archive=archive, units=ci_archive.verify(archive)["units"]
                )
                with (
                    patch.object(ci_layer, "commands_of", return_value=commands),
                    patch.object(ci_layer, "report"),
                    patch.object(ci_layer, "disk"),
                ):
                    statuses.append(ci_layer.run("core", shard))
                if shard == "1/2":
                    summary = (root / "failures.md").read_text()
                    assert "--test launcher" in summary and "--doc" in summary, summary
                junit = root / "target/nextest/ci/junit.xml"
                if evidence:
                    evidence.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(junit, evidence / f"fixture-shard-{shard[0]}.xml")
                for suite in (
                    ci_results.ElementTree.parse(junit).getroot().findall("testsuite")
                ):
                    identities.update(
                        (suite.attrib["name"], case.attrib["name"])
                        for case in suite.findall("testcase")
                    )
            wanted = {
                (binary, name)
                for binary, suite in expected.items()
                for name, test in suite["testcases"].items()
                if not test["ignored"]
            }
            assert identities == wanted, (identities, wanted)
            assert statuses == [100, 100], statuses
            assert (root / "target/debug/archive-probe").exists()
            check_repeat(root, source, evidence)
            print(
                f"archive integration PASS: two failed shards, {len(identities)} identities match baseline; "
                "custom harness and doctests attempted after nextest failures"
            )


if __name__ == "__main__":
    if sys.argv[1:] == ["--integration"]:
        integration()
    else:
        unittest.main(argv=[sys.argv[0]])
