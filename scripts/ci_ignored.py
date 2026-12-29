"""Every `#[ignore]`d Rust test is run by a CI job, or listed here with the reason it is not (#913).

An ignored test that no job runs breaks unseen: `client_advance`'s six tests failed on main for eleven days, and
eleven more Godot test files ran nowhere, like every long acceptance run. `ci_godot.py --self-test`, which `fast` runs,
calls `self_test` below, so a new ignored test that nobody placed is an error in its own pull request.

    ignored    every `#[ignore…]` and the `fn` it stands on, in every tracked `.rs` file, read as text (no build). One
               whose own `fn` cannot be read, as inside a macro, or that is outside `tests/<target>.rs`, is an error
    run        the test commands with `--ignored` or `--run-ignored` of ci_layer.py's layers that a workflow names,
               with their `--exact`, name filters and `--skip`; ci_godot.py's targets; and ELSEWHERE
    NOT_RUN    the rest, one reason each. An entry that a job runs, or that names no ignored test, is an error too
    KNOWN_FAILING  tests that fail on main, with their issue. `ci_ignored.py known-failing`, in the `acceptance`
               layer, runs them and notes them for the night's report. It fails when one passes, fails in another
               way than its issue describes, or gives no result

A test is `target::name`, with its modules in the name, in mineworld-cli, and `crate/target::name` in any other crate.
This says where a test runs, not that it passed: the job's verdict does that. It does not see an `#[ignore]` that a macro
builds, nor whether a test behind `#[cfg(windows)]` exists on the OS of its job. Workflows and ELSEWHERE's files are read
as text, so it does not see a job with `if: false`, a workflow without a trigger, a Python test marked to be skipped, or
that a file names a test only in a comment.
"""

from __future__ import annotations

import contextlib
import io
import re
import subprocess
import sys
import tempfile
import tomllib
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CLI = "mineworld-cli"

KNOWN_FAILING: dict[str, tuple[str, str]] = {
    "needs_town::motivated_towns_sleep_by_the_two_process_model_and_go_for_food":
        ("#730", r"^FAIL .*(?:AC-Nc3-1 sleep per person per day|AC-Nc3-3 nobody famished)"),
    "rhythm::motivated_keeps_the_atus_rhythm_and_the_agenda":
        ("#920", r'^failed acceptance criteria: \["AC-DLb-4"\]'),
    "fx24::agendas_stay_feasible_at_24_12_and_6_times": ("#920", r"^FX-24 fails at \[[\d, ]+\]"),
    "punctuality::market_town_walks_seldom_stall":
        ("#920", r"^stalled more than 8 times: "
                 r"(?:seed 7: (?:9|1[0-2])(?:, seed 42: (?:9|1[0-4]))?|seed 42: (?:9|1[0-4]))$"),
    "station_visit::people_meet_at_the_station": ("#920", r"day \d+: someone speaks at the station$"),
    "bodies_yard::thirty_days_of_bodies_yard_at_seeds_7_8_and_9":
        ("#920", r"no stopped-short by an object in bucket \d+ over the seeds$"),
}
"""Tests that fail on main, `{test: (its issue, what its output says when it fails for that reason)}`, the second a
pattern searched in each line. A line that begins with `FAIL ` and does not match it is another failure. The
stalled walks are counted per seed, and the limit stays 8: the test does not meet it for two of its three seeds, 9 walks
at seed 7 and 11 at seed 42, all between people who stand close together in the café (#920). Fewer is still
the known failure, and there is room for three more at each; more than that, or another seed, asks to be read. The
nightly runs them without counting these failures, and its report names each issue every night, so a known cause does not
hide the next failure and is not forgotten either. Anything else fails the step: a crash, a time-out or another assertion
is a new failure, and one that passes belongs in ci_layer.py's ACCEPTANCE."""
STALLS = "punctuality::market_town_walks_seldom_stall"
STALLED = r"^stalled more than 8 times: .*"
"""What `STALLS` says when it fails, known or not: the night's report gives its numbers either way."""
BY_HAND_SAVES = "compares or reads long saves made by hand, named by environment variables"
RECORDS = "writes fixtures or prints numbers for a person to read; it checks nothing"
NOT_RUN: dict[str, str] = {
    # A person starts these.
    "correction_memory::the_bounded_live_gate": "a live model, started and paid for by the operator",
    "mineworld-weather/checkpoint::cp_tw_b": BY_HAND_SAVES,
    "mineworld-weather/record_checkpoint::cp_tw_d": BY_HAND_SAVES,
    "mineworld-weather/moves_nobody::where_the_non_weather_facts_differ": BY_HAND_SAVES,
    "mineworld-weather/moves_nobody::weather_moves_nobody": BY_HAND_SAVES,
    "mineworld-weather/moves_nobody::the_record_moves_nobody_but_process_ids": BY_HAND_SAVES,
    "save_retention::verify_from_retained_anchors_of_a_real_save": BY_HAND_SAVES,
    "request_rate_2d::the_2d_walker_submits_a_few_requests_a_second":
        "a wall-clock rate measured on an operator's machine; its trace is replayed by a test in `core`",
    "request_rate_2d::the_2d_walker_with_the_keys_submits_a_few_requests_a_second":
        "a wall-clock rate measured on an operator's machine",
    "milestone_d::record_the_milestone_d_cassette": RECORDS + " (a cassette, from a local model)",
    "needs_fixtures::record_market_town_night": RECORDS,
    "needs_fixtures::record_commute_late": RECORDS,
    "needs_fixtures::record_commute_sleeper": RECORDS,
    "needs_fixtures::record_market_town_food_energy": RECORDS,
    "needs_fixtures::export_food_energy_copy": RECORDS,
    "food_liquidity::aliveness_before_and_after_is_recorded": RECORDS,
    "food_liquidity::all_motivated_market_town_is_recorded": RECORDS,
    "food_liquidity::idle_spells_are_recorded": RECORDS,
    "fx24::shift_presence_diagnostic_at_the_default_pace": RECORDS,
    "deltas::cp_c1_whole_typed_and_json_patch_bytes_on_a_hosted_town": RECORDS + " (the bytes that decided DEP-15)",
}
# Run by a job through something other than a layer's `cargo test`: the file that names the test, and after it the words
# a command must give that file, where another of its subcommands does not run the test.
# A used layer must run that file (`runs_file`), or it is a workflow; a Python test file's area is what a pull request
# that changes the test runs too (ci_impact.py).
ELSEWHERE: dict[str, str] = {
    "guide::cold_start": ".github/workflows/cold-start.yml",
    "perceived::a_resume_of_a_long_save_does_not_stall_the_world": "scripts/ci_stability.py replay",
    "mineworld-worldpack/place_uses::it_is_so_in_a_generated_town": "tools/worldgen/tests/test_town_real.py",
}
IGNORED = re.compile(r"#\s*(?P<inner>!\s*)?\[\s*(?:ignore|(?P<cfg>cfg_attr))\b")
# What `code_of` blanks: comments (a block comment's nesting is counted by hand), strings and character literals.
LITERAL = re.compile(r"""//[^\n]*|(?P<block>/\*)|\b(?:br|cr|r)(?P<hashes>\#*)".*?"(?P=hashes)|"(?:\\.|[^"\\])*"
                     |'(?:\\[^\n][^'\n]*|[^'\\\n])'""", re.DOTALL | re.VERBOSE)
OPENING = re.compile(r"(?:\bmod\s+(?:r\#)?(?P<mod>\w+)\s*|(?P<macro>\w+\s*!\s*(?:\w+\s*)?))?[{(\[]|[})\]]")
# A layer that a workflow runs: an action's `layer:` input, a matrix's `layers:`, or `ci_layer.py <layer>` in a step.
WORKFLOW_LAYERS = re.compile(r"""(?:\blayers?:\s*["']?|\bci_layer\.py\s+)([a-z0-9][a-z0-9 -]*)""")
KNOWN_FAILING_COMMAND = ["python3", "scripts/ci_ignored.py", "known-failing"]
GODOT_COMMAND = ["python3", "scripts/ci_godot.py", "tests"]  # what runs ci_godot.py's own lists, in a layer
FUNCTION = re.compile(r"\s*(?:pub(?:\s*\([^)]*\))?\s+)?(?:(?:default|const|async|unsafe|extern)\s+)*fn\s+(?:r#)?(\w+)")


def code_of(source: str) -> str:
    """`source` with every comment, string and character literal blanked, newlines and positions kept."""
    out, at = [], 0
    while found := LITERAL.search(source, at):
        end = found.end()
        depth = 1 if found["block"] else 0
        while depth and (mark := re.compile(r"/\*|\*/").search(source, end)):
            depth, end = depth + (1 if mark[0] == "/*" else -1), mark.end()
        out += [source[at:found.start()], re.sub(r"[^\n]", " ", source[found.start():end])]
        at = end
    return "".join([*out, source[at:]])


def end_of(code: str, start: int) -> int:
    """The position after the bracket that closes the one at `start`."""
    depth = 0
    for mark in re.compile(r"[\[\](){}]").finditer(code, start):
        depth += 1 if mark[0] in "[({" else -1
        if depth == 0:
            return mark.end()
    return len(code)


def around(code: str, position: int) -> tuple[list[str], bool]:
    """The modules around `position`, outermost first, and whether a macro's body or call is around it."""
    stack: list[re.Match[str]] = []
    for mark in OPENING.finditer(code, 0, position):
        if mark[0][-1] in "{([":
            stack.append(mark)
        elif stack:
            stack.pop()
    return [mark["mod"] for mark in stack if mark["mod"]], any(mark["macro"] for mark in stack)


def ignored_in(target: str, source: str) -> tuple[set[str], list[int]]:
    """`<target>::<modules::fn>` of every ignored test in one file's text, and the lines of the `#[ignore]`s whose own
    `fn` cannot be read: the attributes after it are stepped over, and then its `fn` must come. An `#![ignore]` stands
    inside its `fn`, so it cannot be read either."""
    code = code_of(source)
    tests, unread = set(), []
    for mark in IGNORED.finditer(code):
        at = end_of(code, mark.start() + 1)
        if mark["cfg"] and not re.search(r"\bignore\b", code[mark.start():at]):
            continue
        while more := re.compile(r"\s*#\s*(?=\[)").match(code, at):
            at = end_of(code, more.end())
        found = FUNCTION.match(code, at)
        modules, in_macro = around(code, mark.start())
        if found and not in_macro and not mark["inner"]:
            tests.add("::".join([target, *modules, found[1]]))
        else:
            unread.append(code.count("\n", 0, mark.start()) + 1)
    return tests, unread


@cache
def crate_of(folder: Path) -> str:
    return tomllib.loads((folder / "Cargo.toml").read_text(encoding="utf-8"))["package"]["name"]


def ignored_tests() -> tuple[set[str], list[str]]:
    """Every ignored test, and what cannot be placed: an unreadable `#[ignore]`, or one outside a test target's file."""
    listed = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "*.rs"], cwd=ROOT,
                            capture_output=True, check=True).stdout.decode("utf-8")
    tests, wrong = set(), []
    for name in filter(None, listed.split("\0")):
        path = ROOT / name
        source = path.read_text(encoding="utf-8") if path.is_file() else ""
        if "ignore" not in source:
            continue
        own, unread = ignored_in(path.stem, source)
        wrong += [f"{name}:{line}: #[ignore] whose own `fn` cannot be read here; write the test outside the macro"
                  for line in unread]
        if own and not (path.parent.name == "tests" and (path.parent.parent / "Cargo.toml").is_file()):
            wrong.append(f"{name}: ignored tests outside a `tests/<target>.rs`: {', '.join(sorted(own))}")
            continue
        crate = crate_of(path.parent.parent) if own else CLI
        tests |= own if crate == CLI else {f"{crate}/{test}" for test in own}
    return tests, wrong


def parts(test: str) -> tuple[str, str, str]:
    """A test's crate, target and name with its modules."""
    crate, _, rest = test.rpartition("/")
    return (crate or CLI, *rest.split("::", 1))


def run_by(command: list[str], tests: set[str]) -> set[str]:
    """The ignored `tests` that one command runs: `cargo test --test … -- --ignored …` or `cargo nextest run --test …
    --run-ignored only -- …`, by libtest's filter rules, which nextest follows after `--`."""
    if "--" not in command or "--list" in command:
        return set()
    split = command.index("--")
    asked = ({"--ignored", "--include-ignored"} & set(command[split:]) if command[:2] == ["cargo", "test"]
             else {"only", "all"} & set(command[:split]) if command[:3] == ["cargo", "nextest", "run"]
             and "--run-ignored" in command else set())
    if not asked:
        return set()
    targets = {command[at + 1] for at, word in enumerate(command[:split]) if word == "--test"}
    crates = {command[at + 1] for at, word in enumerate(command[:split]) if word in ("-p", "--package")}
    names, skips, rest = [], [], iter(command[split + 1:])
    for word in rest:
        if word == "--skip":
            skips.append(next(rest))
        elif not word.startswith("--"):
            names.append(word)
    exact = "--exact" in command

    def matches(filters: list[str], name: str) -> bool:
        return any(name == word if exact else word in name for word in filters)

    return {test for test in tests for crate, target, name in [parts(test)]
            if target in targets and (not crates or crate in crates) and (not names or matches(names, name)) and not matches(skips, name)}


def workflow_layers(text: str) -> set[str]:
    """The words that the workflows give as layers, comments left out."""
    lines = [line for line in text.splitlines() if not line.lstrip().startswith("#")]
    return {word for line in lines for found in WORKFLOW_LAYERS.findall(line) for word in found.split()}


def run_in_layers(layers: dict[str, list[list[str]]], used: set[str], tests: set[str], godot: set[str]) -> set[str]:
    """The ignored `tests` that the `used` layers run: a layer no workflow runs places nothing, for `godot`, the test
    files of ci_godot.py's lists, too."""
    commands = [command for name in used & set(layers) for command in layers[name]]
    run = {test for test in tests if GODOT_COMMAND in commands and parts(test)[0] == CLI
           and parts(test)[1] in godot}
    if KNOWN_FAILING_COMMAND in commands:
        run |= run_by(failing_command(), tests)
    return run.union(*(run_by(command, tests) for command in commands))


NARROWED = re.compile(r"(-m|-k|--(self-test|collect-only|ignore|ignore-glob|deselect)(=.*)?)$")


def runs_file(command: list[str], entry: str) -> bool:
    """Whether a command runs all of an ELSEWHERE `entry`: it holds the file and the entry's words, one after another, or
    it is pytest and names a folder above the file. One that may leave tests out (`-m`, `-k`, `--deselect`, `--ignore`)
    or only checks itself (`--self-test`) does not."""
    if any(NARROWED.match(word) for word in command):
        return False
    words, file = entry.split(), Path(entry)
    return (any(command[at:at + len(words)] == words for at in range(len(command)))
            or ("pytest" in command and file.match("test_*.py") and any(
                str(folder) in command for folder in file.parents if folder != Path("."))))


def run_elsewhere(elsewhere: dict[str, str], layers: dict[str, list[list[str]]], used: set[str]) -> set[str]:
    """The tests of `elsewhere` whose file a job runs: a workflow, or a file that a command of a `used` layer runs."""
    commands = [command for name in used & set(layers) for command in layers[name]]
    return {test for test, entry in elsewhere.items()
            if entry.startswith(".github/workflows/") or any(runs_file(command, entry) for command in commands)}


def names(text: str, test: str) -> bool:
    """Whether `text` holds the test's name as a word of its own, not as a part of another name."""
    return re.search(rf"(?<!\w){re.escape(parts(test)[2])}(?!\w)", text) is not None


def not_elsewhere(elsewhere: dict[str, str], named: set[str], started: set[str]) -> list[str]:
    """The entries of `elsewhere` that do not hold: the file is not there or does not name the test, or no job runs it."""
    return [f"{test}: ELSEWHERE says {elsewhere[test]} runs it, but {why}"
            for held, why in ((named, "there is no such file, or it does not name the test"),
                              (started, "no job runs that"))
            for test in sorted(set(elsewhere) - held)]


def unplaced(tests: set[str], run: set[str], not_run: dict[str, str]) -> list[str]:
    return ([f"{test}: ignored, and no job runs it; give it a layer (ci_layer.py), a Godot list (ci_godot.py) or, "
             "with its reason, NOT_RUN (ci_ignored.py)" for test in sorted(tests - run - set(not_run))]
            + [f"{test}: in NOT_RUN, but a job runs it" for test in sorted(run & set(not_run))]
            + [f"{test}: in NOT_RUN, but no such ignored test" for test in sorted(set(not_run) - tests)])


def stale(name: str, listed: set[str], tests: set[str]) -> list[str]:
    return [f"{test}: in {name}, but no such ignored test runs" for test in sorted(listed - tests)]


def failures(godot_targets: set[str], layers: dict[str, list[list[str]]] | None = None,
             elsewhere: dict[str, str] | None = None) -> list[str]:
    """What is wrong on this tree. `godot_targets`: the test files ci_godot.py runs whole on some OS. `layers` and
    `elsewhere`: other ones than ci_layer.py's and ELSEWHERE, for the self-test."""
    import ci_layer  # here: ci_layer's own programs start ci_godot, which calls this

    layers = ci_layer.LAYERS if layers is None else layers
    elsewhere = ELSEWHERE if elsewhere is None else elsewhere
    tests, wrong = ignored_tests()
    workflows = "\n".join(path.read_text(encoding="utf-8") for path in (ROOT / ".github").rglob("*.yml"))
    used = workflow_layers(workflows)
    run = run_in_layers(layers, used, tests, godot_targets)
    named = {test for test, entry in elsewhere.items() for file in [ROOT / entry.split()[0]]
             if file.is_file() and names(file.read_text(encoding="utf-8"), test)}
    acceptance = {f"{target}::{name}" for target, tests_of in ci_layer.ACCEPTANCE.items() for name in tests_of}
    return (wrong + stale("KNOWN_FAILING", set(KNOWN_FAILING), tests) + stale("ELSEWHERE", set(elsewhere), tests)
            + stale("ACCEPTANCE", acceptance, {test.rpartition("/")[2] for test in run})
            + not_elsewhere(elsewhere, named, run_elsewhere(elsewhere, layers, used))
            + unplaced(tests, run | (named & tests), NOT_RUN))


def failing_command() -> list[str]:
    targets = sorted({parts(test)[1] for test in KNOWN_FAILING})
    # nextest's default profile: `ci`'s would write its JUnit file over the acceptance tests' own.
    return ["cargo", "nextest", "run", "--cargo-profile", "release", "--locked", "--no-fail-fast", "--run-ignored",
            "only", "-p", CLI, *[part for target in targets for part in ("--test", target)],
            "--", "--exact", *[parts(test)[2] for test in KNOWN_FAILING]]


STATUS = re.compile(r"\s+(?!SLOW\b)([A-Z][A-Z0-9 +-]*?) \[ *[0-9.]+s\] (?:\([^)]*\) )?(\S+)::(\w+) (\S+)$")
PASSES, AS_KNOWN, DIFFERENT = "PASSES NOW", "still fails", "FAILS DIFFERENTLY"


def results(lines: list[str]) -> tuple[dict[str, str], dict[str, list[str]]]:
    """Each test's status, from nextest's status lines, and the output it prints after each."""
    status: dict[str, str] = {}
    output: dict[str, list[str]] = {}
    current = None
    for line in (re.sub(r"\x1b\[[0-9;]*m", "", line).rstrip() for line in lines):
        if found := STATUS.match(line):
            current = f"{found[3]}::{found[4]}" if found[2] == CLI else f"{found[2]}/{found[3]}::{found[4]}"
            status.setdefault(current, found[1])
        elif current:
            output.setdefault(current, []).append(line.strip())
    return status, output


def matched(lines: list[str]) -> dict[str, str]:
    """The words of each known failure's output that its pattern matches, for the log and the night's report; of STALLS,
    the numbers it printed, whether they are the known ones or not."""
    _, output = results(lines)
    return {test: "; ".join(dict.fromkeys(found[0] for line in output.get(test, [])
                                               if (found := re.search(STALLED if test == STALLS else words, line))))
            for test, (_, words) in KNOWN_FAILING.items()}


def states(lines: list[str]) -> dict[str, str]:
    """Each known failure's state. LEAK is a pass (the test passed and left a process); any status but FAIL, such as
    TIMEOUT or SIGSEGV, is another failure. A test without a status line has no state."""
    status, output = results(lines)
    return {test: PASSES if status[test] in ("PASS", "LEAK")
            else AS_KNOWN if status[test] == "FAIL"
            and any(re.search(words, line) for line in output.get(test, []))
            and all(re.search(words, line) for line in output.get(test, []) if line.startswith("FAIL "))
            else DIFFERENT for test, (_, words) in KNOWN_FAILING.items() if test in status}


def summary(found: dict[str, str], words: dict[str, str]) -> list[str]:
    """The night's notes, short because its table cuts a row at 500 characters: what needs a hand, then the issues, then
    the numbers of the failure that has room to get worse (STALLS), so that a rise is seen."""
    def named(state: str) -> list[str]:
        return [test for test in sorted(found) if found[test] == state]

    failing = [KNOWN_FAILING[test][0] for test in named(AS_KNOWN)]
    counts = ", ".join(f"{issue} ({failing.count(issue)})" for issue in sorted(set(failing)))
    return ([f"{test} passes now ({KNOWN_FAILING[test][0]}): move it to ACCEPTANCE" for test in named(PASSES)]
            + [f"{test} fails differently from {KNOWN_FAILING[test][0]}: read it" for test in named(DIFFERENT)]
            + ([f"known failures, run and not counted: {counts}"] if counts else [])
            + ([f"{STALLS}: {words[STALLS]}"] if words.get(STALLS) and found.get(STALLS) in (AS_KNOWN, DIFFERENT) else []))


def known_failing(command: list[str], notes: Path) -> int:
    """Runs KNOWN_FAILING. The exit is 0 only when every one still fails as its issue says."""
    process = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    assert process.stdout is not None
    lines = []
    for raw in process.stdout:
        lines.append(raw.decode("utf-8", "replace"))
        print(lines[-1], end="", flush=True)
    process.wait()
    found, words = states(lines), matched(lines)
    for test, (issue, _) in KNOWN_FAILING.items():
        print(f"[known failing] {test} ({issue}): {found.get(test, 'DID NOT RUN')}"
              + (f": {words[test]}" if words[test] and found.get(test) in (AS_KNOWN, DIFFERENT) else ""), flush=True)
    said = summary(found, words)
    print("\n".join(f"[known failing] {line}" for line in said), flush=True)
    notes.parent.mkdir(parents=True, exist_ok=True)
    with open(notes, "a", encoding="utf-8", newline="\n") as out:
        out.writelines(f"{line}\n" for line in said)
    return 0 if found == dict.fromkeys(KNOWN_FAILING, AS_KNOWN) else 1


def exit_code_cases() -> list[tuple[str, bool]]:
    """`known_failing` on a program that prints what nextest would, for each way a night can go."""
    said = {"needs_town": "FAIL market-town seed 1 (motivated): AC-Nc3-1 sleep per person per day in [7.0 h, 9.5 h]: 9.72 h",
            "rhythm": 'failed acceptance criteria: ["AC-DLb-4"]', "fx24": "FX-24 fails at [24, 12, 6]x",
            "punctuality": "stalled more than 8 times: seed 7: 9, seed 42: 11",
            "station_visit": "lakeside day 1: someone speaks at the station",
            "bodies_yard": "AO-2 (a): no stopped-short by an object in bucket 1 over the seeds"}
    first = next(iter(KNOWN_FAILING))

    def night(status: str = "FAIL", output: str | None = None, left_out: bool = False) -> int:
        lines = []
        for test in KNOWN_FAILING:
            _, target, name = parts(test)
            if test == first and left_out:
                continue
            lines += [f"        {status if test == first else 'FAIL'} [  23.5s] (1/7) {CLI}::{target} {name}",
                      "  stderr ───", f"    {said[target] if test != first or output is None else output}"]
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()):
            program = "import sys; sys.stdout.reconfigure(encoding='utf-8'); print(sys.argv[1]); sys.exit(100)"
            return known_failing([sys.executable, "-c", program, "\n".join(lines)], Path(folder) / "n" / "notes.txt")

    return [("known failures: every one fails as its issue says, exit 0", night() == 0),
            ("known failures: one that passes, exit 1", night("PASS", "") == 1),
            ("known failures: a leaking pass is a pass",
             states([f"        LEAK [  23.5s] (1/7) {CLI}::{first}".replace(f"{parts(first)[1]}::", f"{parts(first)[1]} ")])
             == {first: PASSES}),
            ("known failures: one that fails with other words, exit 1", night(output="called unwrap() on None") == 1),
            ("known failures: a second verdict that fails beside the known one, exit 1",
             night(output=said["needs_town"] + "\n    FAIL market-town: AC-Nc3-2 at most two sleeps") == 1),
            ("known failures: a time-out or a crash, exit 1, whatever was printed before it",
             [night("TIMEOUT"), night("SIGSEGV")] == [1, 1]),
            ("known failures: one without a result, exit 1", night(left_out=True) == 1)]


def elsewhere_cases(godot_targets: set[str]) -> list[tuple[str, bool]]:
    """ELSEWHERE, through `failures`, on this tree with one thing changed. Each change is one error, about that test."""
    import ci_layer

    replay, worldgen = "scripts/ci_stability.py", "tools/worldgen"
    resumed = "perceived::a_resume_of_a_long_save_does_not_stall_the_world"
    town = "mineworld-worldpack/place_uses::it_is_so_in_a_generated_town"

    def only(test: str, why: str, layers: dict[str, list[list[str]]] | None = None,
             elsewhere: dict[str, str] | None = None) -> bool:
        said = [line for line in failures(godot_targets, layers, elsewhere) if "ELSEWHERE" in line]
        return len(said) == 1 and said[0].startswith(f"{test}: ") and said[0].endswith(why)

    def without(*words: str) -> dict[str, list[list[str]]]:
        return {name: [command for command in commands if not set(words) <= set(command)]
                for name, commands in ci_layer.LAYERS.items()}

    unused = without("pytest", worldgen) | {"no-workflow-names-this": [["uv", "run", "pytest", worldgen]]}
    renamed = ELSEWHERE | {"guide::cold_start": ".github/workflows/renamed.yml"}
    # ci_layer.py holds `cold_start` only inside `ci_cold_start.py`; here a used layer runs it, so only the name is wrong.
    inside, runner = "scripts/ci_layer.py", ["python3", "scripts/ci_layer.py", "self"]
    held = {**ci_layer.LAYERS, "fast": [*ci_layer.LAYERS["fast"], runner]}
    return [
        ("a listed file that a job runs and that holds the test's name only inside another name is an error",
         "cold_start" in (ROOT / inside).read_text(encoding="utf-8") and
         only("guide::cold_start", "it does not name the test", held, ELSEWHERE | {"guide::cold_start": f"{inside} self"})),
        ("a listed test whose subcommand no layer runs is an error, though another one of the file runs",
         any(replay in command and "restarts" in command for commands in without(replay, "replay").values()
             for command in commands) and only(resumed, "no job runs that", without(replay, "replay"))),
        ("a listed test whose file only an unused layer runs is an error", only(town, "no job runs that", unused)),
        ("a listed workflow that is gone is said in words",
         only("guide::cold_start", "it does not name the test", elsewhere=renamed)),
        ("a script's name that holds a test's name does not name the test",
         [names(text, "guide::cold_start") for text in ("python ci_cold_start.py clean", "guide/cold_start_mutations.toml",
                                                        "guide --exact cold_start --nocapture")] == [False, False, True]),
    ]


def self_test(godot_targets: set[str]) -> list[tuple[str, bool]]:
    found = failures(godot_targets)
    for failure in found:
        print(f"[self-test] {failure}")
    source = ('#[ignore]\nasync fn a() {}\n#[test]\nfn b() {}\n#[ignore = "two \\\n lines"]\nfn c() {}\n'
              '//! `#[ignore]`d\n#[cfg_attr(\n  not(windows),\n  ignore = "slow"\n)]\nfn d() {}\n'
              '#[test] #[ignore = "a fn too()"]\n#[cfg(unix)]\npub(crate) async fn e() {}\n'
              'mod outer { mod inner {\n  const OPEN: char = \'{\';\n  #[ignore] fn f() {}\n} #[ignore] fn g() {} }\n'
              '/* /* */ #[ignore] fn no() {} */ const S: &str = r#"#[ignore] fn no() {}"#;\n')
    macros = ('macro_rules! m { ($name:ident) => { #[ignore] fn $name() {} } }\nfn other() {}\n'
              'macro_rules! k { () => {\n#[ignore]\nfn named() {} } }\nmake! { #[ignore = "fn x"] a => 1 }\nfn last() {}\n')
    abc = {"t::a", "t::ab", "u::a"}
    cargo = ["cargo", "test", "--test", "t", "--"]
    return [
        ("every ignored Rust test is run by a job or listed with its reason", found == []),
        ("an ignored test is found in every form, with its modules, and prose and strings are not",
         ignored_in("t", source) == ({"t::a", "t::c", "t::d", "t::e", "t::outer::inner::f", "t::outer::g"}, [])),
        ("an #[ignore] whose own fn cannot be read is an error, never the next fn", 
         ignored_in("t", macros) == (set(), [1, 4, 6])),
        ("a cfg_attr is read to its own end, and one without ignore is not an ignored test",
         ignored_in("t", "#[cfg_attr(windows, allow(x[0]), ignore)]\nfn a() {}\n#[cfg_attr(windows, allow(x))]\nfn b() {}\n"
                         "#[ignore]\nfn c() {}\n") == ({"t::a", "t::c"}, [])),
        ("an #![ignore] inside its fn is an error, never the fn after it",
         ignored_in("t", "#[test]\nfn a() {\n    #![ignore]\n    fn helper() {}\n}\n") == (set(), [3])),
        ("stalled walks are the known failure at seeds 7 and 42 with room for three more, and the night's notes count them",
         [summary(states(night), matched(night)) == [note, f"{STALLS}: stalled more than 8 times: seed {said}"]
          for note, saids in (("known failures, run and not counted: #920 (1)",
                               ("7: 9, seed 42: 11", "7: 12, seed 42: 14", "7: 9, seed 42: 9", "7: 9", "42: 11")),
                              (f"{STALLS} fails differently from #920: read it",
                               ("7: 13, seed 42: 11", "7: 9, seed 42: 15", "7: 9, seed 42: 110", "42: 15", "1: 9",
                                "1: 9, seed 7: 9, seed 42: 11", "7: 9, seed 9: 9", "7: 9seed 42: 11")))
          for said in saids
          for night in [[f"        FAIL [  9.0s] (1/1) {CLI}::punctuality market_town_walks_seldom_stall\n",
                         f"    stalled more than 8 times: seed {said}\n"]]] == [True] * 13),
        ("a command runs its own crate's test only",
         [run_by(["cargo", "test", *crate, "--test", "t", "--", "--ignored"], {"t::a", "other/t::a"})
          for crate in (["-p", CLI], ["-p", "other"], [])]
         == [{"t::a"}, {"other/t::a"}, {"t::a", "other/t::a"}]),
        ("a test in a module is run by its whole name",
         run_by([*cargo, "--ignored", "--exact", "m::a"], {"t::m::a", "t::a"}) == {"t::m::a"}),
        ("a stale name of a list is named", len(stale("X", {"t::a", "t::b"}, {"t::a"})) == 1),
        *exit_code_cases(),
        *elsewhere_cases(godot_targets),
        ("a whole target", run_by([*cargo, "--ignored", "--test-threads=1"], abc) == {"t::a", "t::ab"}),
        ("a filter is a substring", run_by([*cargo, "--ignored", "a"], abc) == {"t::a", "t::ab"}),
        ("an exact name", run_by([*cargo, "--ignored", "--exact", "a"], abc) == {"t::a"}),
        ("a skipped name does not run", run_by([*cargo, "--ignored", "--exact", "--skip", "a"], abc) == {"t::ab"}),
        ("nextest's form", [run_by(["cargo", "nextest", "run", "--test", "t", *more, "--", "--exact", "a"], abc)
                            for more in (["--run-ignored", "only"], [])] == [{"t::a"}, set()]),
        ("a run without --ignored runs none", run_by(cargo, abc) == set()),
        ("each known failure names its issue", all(re.fullmatch(r"#\d+", issue) for issue, _ in KNOWN_FAILING.values())),
        ("known failures count as placed only where the nightly runs them",
         [run_in_layers({"x": [KNOWN_FAILING_COMMAND]}, used, set(KNOWN_FAILING), set()) for used in ({"x"}, set())]
         == [set(KNOWN_FAILING), set()]),
        ("a known failure's state is read from nextest's lines, and one that passes is said first",
         summary(states(told := ["        \x1b[31mFAIL\x1b[0m [  23.5s] (15/20) mineworld-cli::station_visit people_meet_at_the_station\n",
                         "    lakeside day 1: someone speaks at the station\n",
                         "     TIMEOUT [ 600.001s] (16/20) mineworld-cli::punctuality market_town_walks_seldom_stall\n",
                         "        PASS [ 196.892s] ( 2/20) mineworld-cli::fx24 agendas_stay_feasible_at_24_12_and_6_times\n",
                         "        SLOW [>300.000s] (---) mineworld-cli::rhythm motivated_keeps_the_atus_rhythm_and_the_agenda\n"]), matched(told))
         == ["fx24::agendas_stay_feasible_at_24_12_and_6_times passes now (#920): move it to ACCEPTANCE",
             "punctuality::market_town_walks_seldom_stall fails differently from #920: read it",
             "known failures, run and not counted: #920 (1)"]),
        ("a workflow's layers are read from inputs, matrices and steps, not from comments",
         workflow_layers("  layer: one\n  # layer: two\n  - { layers: \"three four\", shard: \"1/4\" }\n"
                         "  layer: ${{ matrix.layers }}\n  run: python3 scripts/ci_layer.py five\n"
                         "  run: x verdict --layer six") == {"one", "three", "four", "five"}),
        ("a layer that no workflow runs places nothing, for the Godot lists too",
         [run_in_layers({"x": [[*cargo, "--ignored"]], "y": [GODOT_COMMAND]}, used, abc, {"u"})
          for used in ({"x"}, {"y"}, set())] == [{"t::a", "t::ab"}, {"u::a"}, set()]),
        ("a file runs where a command names it, or pytest a folder above it, and nothing narrows the run",
         [runs_file(command, "a/tests/test_x.py") for command in (
             ["pytest", "a"], ["pytest", "a/tests/test_x.py"], ["python3", "a/tests/test_x.py"], ["pytest", "b"],
             ["ruff", "check", "a"], ["pytest", "a", "-m", "not slow"], ["pytest", "a", "--ignore=a/tests"],
             ["python3", "a/tests/test_x.py", "--self-test"])] == [True] * 3 + [False] * 5),
        ("pytest runs no helper beside its tests", not runs_file(["pytest", "a"], "a/tests/helper.py")),
        ("a listed file counts only when a used layer runs it; a workflow counts by itself",
         [run_elsewhere({"t::a": "a/tests/test_x.py", "t::b": ".github/workflows/b.yml"}, {"x": [["pytest", "a"]]}, used)
          for used in ({"x"}, {"y"})] == [{"t::a", "t::b"}, {"t::b"}]),
        ("a listed file that does not name its test is named, and so is one that no job runs",
         [[line.split(", but ")[1] for line in not_elsewhere({"t::a": "f"}, named, started)]
          for named, started in (({"t::a"}, {"t::a"}), (set(), {"t::a"}), ({"t::a"}, set()))]
         == [[], ["there is no such file, or it does not name the test"], ["no job runs that"]]),
        ("a test in no job and on no list is named", len(unplaced({"t::a", "t::b"}, {"t::a"}, {})) == 1),
        ("a listed test that a job runs is named", len(unplaced({"t::a"}, {"t::a"}, {"t::a": "r"})) == 1),
        ("a listed test that is gone is named", len(unplaced(set(), set(), {"t::a": "r"})) == 1),
    ]


if __name__ == "__main__":
    if sys.argv[1:] != ["known-failing"]:
        print("usage: ci_ignored.py known-failing", file=sys.stderr)
        raise SystemExit(2)
    raise SystemExit(known_failing(failing_command(), ROOT / "artifacts" / "nightly" / "notes.txt"))
