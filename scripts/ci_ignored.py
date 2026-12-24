"""Every `#[ignore]`d Rust test is run by a CI job, or listed here with the reason it is not (#913).

An ignored test that no job runs breaks unseen: `client_advance`'s six tests failed on main for eleven days, and
eleven more Godot test files ran nowhere, like every long acceptance run. `ci_godot.py --self-test`, which `fast` runs, calls `self_test` below, so a
new ignored test that nobody placed is an error in its own pull request.

    ignored    every `#[ignore…]` followed by its `fn`, in every tracked `.rs` file, read as text (no build)
    run        the test commands with `--ignored` or `--run-ignored` of ci_layer.py's layers that a workflow names, with their
               `--exact`, name filters and `--skip`; ci_godot.py's targets; and ELSEWHERE
    NOT_RUN    the rest, one reason each. An entry that a job runs, or that names no ignored test, is an error too

This says where a test runs, not that it passed: the job's verdict does that.
"""

from __future__ import annotations

import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

BY_HAND_SAVES = "compares or reads long saves made by hand, named by environment variables"
RECORDS = "writes fixtures or prints numbers for a person to read; it checks nothing"
NOT_RUN: dict[str, str] = {
    # Known to fail on main, each with its owner. A nightly that is always red hides the next failure.
    "needs_town::motivated_towns_sleep_by_the_two_process_model_and_go_for_food":
        "fails on main: motivated residents sleep over the 9.5 h bound (#730)",
    "shop_hours::residents_meet_a_lunchtime_closure_and_neither_buy_there_nor_haunt_it":
        "fails on the legacy `rule` controller; the `drive` controller must keep it (#863)",
    "rhythm::motivated_keeps_the_atus_rhythm_and_the_agenda": "fails on main: AC-DLb-4, recorded in DEP-47",
    **dict.fromkeys(["fx24::agendas_stay_feasible_at_24_12_and_6_times", "punctuality::market_town_walks_seldom_stall",
                     "station_visit::people_meet_at_the_station",
                     "bodies_yard::thirty_days_of_bodies_yard_at_seeds_7_8_and_9"], "fails on main (#920)"),
    # A person starts these.
    "correction_memory::the_bounded_live_gate": "a live model, started and paid for by the operator",
    "checkpoint::cp_tw_b": BY_HAND_SAVES,
    "record_checkpoint::cp_tw_d": BY_HAND_SAVES,
    "moves_nobody::where_the_non_weather_facts_differ": BY_HAND_SAVES,
    "moves_nobody::weather_moves_nobody": BY_HAND_SAVES,
    "moves_nobody::the_record_moves_nobody_but_process_ids": BY_HAND_SAVES,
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
# Run by a job through something other than a layer's `cargo test`: the file that names the test.
ELSEWHERE: dict[str, str] = {
    "guide::cold_start": ".github/workflows/cold-start.yml",
    "perceived::a_resume_of_a_long_save_does_not_stall_the_world": "scripts/ci_stability.py",
}
IGNORED = re.compile(r"^[ \t]*#\[\s*(?:ignore\b|cfg_attr\([^\]]*\bignore\b)", re.MULTILINE)
# A layer that a workflow runs: an action's `layer:` input, a matrix's `layers:`, or `ci_layer.py <layer>` in a step.
WORKFLOW_LAYERS = re.compile(r"""(?:\blayers?:\s*["']?|\bci_layer\.py\s+)([a-z0-9][a-z0-9 -]*)""")
GODOT_COMMAND = ["python3", "scripts/ci_godot.py", "tests"]  # what runs ci_godot.py's own lists, in a layer
FUNCTION = re.compile(r"\bfn\s+(\w+)")


def ignored_in(target: str, source: str) -> set[str]:
    """`<target>::<fn>` of every ignored test in one file's text."""
    return {f"{target}::{found[1]}" for mark in IGNORED.finditer(source)
            if (found := FUNCTION.search(source, mark.end()))}


def ignored_tests() -> set[str]:
    listed = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "*.rs"], cwd=ROOT,
                            capture_output=True, check=True).stdout.decode("utf-8")
    paths = [ROOT / name for name in listed.split("\0") if name]
    return set().union(*(ignored_in(path.stem, path.read_text(encoding="utf-8")) for path in paths if path.is_file()))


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
    names, skips, rest = [], [], iter(command[split + 1:])
    for word in rest:
        if word == "--skip":
            skips.append(next(rest))
        elif not word.startswith("--"):
            names.append(word)
    exact = "--exact" in command

    def matches(filters: list[str], name: str) -> bool:
        return any(name == word if exact else word in name for word in filters)

    return {test for test in tests for target, name in [test.split("::")]
            if target in targets and (not names or matches(names, name)) and not matches(skips, name)}


def workflow_layers(text: str) -> set[str]:
    """The words that the workflows give as layers, comments left out."""
    lines = [line for line in text.splitlines() if not line.lstrip().startswith("#")]
    return {word for line in lines for found in WORKFLOW_LAYERS.findall(line) for word in found.split()}


def run_in_layers(layers: dict[str, list[list[str]]], used: set[str], tests: set[str], godot: set[str]) -> set[str]:
    """The ignored `tests` that the `used` layers run: a layer no workflow runs places nothing, for `godot`, the test
    files of ci_godot.py's lists, too."""
    commands = [command for name in used & set(layers) for command in layers[name]]
    run = {test for test in tests if GODOT_COMMAND in commands and test.split("::")[0] in godot}
    return run.union(*(run_by(command, tests) for command in commands))


def unplaced(tests: set[str], run: set[str], not_run: dict[str, str]) -> list[str]:
    return ([f"{test}: ignored, and no job runs it; give it a layer (ci_layer.py), a Godot list (ci_godot.py) or, "
             "with its reason, NOT_RUN (ci_ignored.py)" for test in sorted(tests - run - set(not_run))]
            + [f"{test}: in NOT_RUN, but a job runs it" for test in sorted(run & set(not_run))]
            + [f"{test}: in NOT_RUN, but no such ignored test" for test in sorted(set(not_run) - tests)])


def failures(godot_targets: set[str]) -> list[str]:
    """What is wrong on this tree. `godot_targets`: the test files ci_godot.py runs whole on some OS."""
    import ci_layer  # here: ci_layer's own programs start ci_godot, which calls this

    tests = ignored_tests()
    workflows = "\n".join(path.read_text(encoding="utf-8") for path in (ROOT / ".github").rglob("*.yml"))
    run = run_in_layers(ci_layer.LAYERS, workflow_layers(workflows), tests, godot_targets)
    elsewhere = {test for test, file in ELSEWHERE.items()
                 if test.split("::")[1] in (ROOT / file).read_text(encoding="utf-8")}
    return ([f"{test}: ELSEWHERE says {ELSEWHERE[test]} runs it, but that file does not name it"
             for test in sorted(set(ELSEWHERE) - elsewhere)] + unplaced(tests, run | (elsewhere & tests), NOT_RUN))


def self_test(godot_targets: set[str]) -> list[tuple[str, bool]]:
    found = failures(godot_targets)
    for failure in found:
        print(f"[self-test] {failure}")
    source = ('#[ignore]\nasync fn a() {}\n#[test]\nfn b() {}\n#[ignore = "two \\\n lines"]\nfn c() {}\n'
              '//! `#[ignore]`d\n#[cfg_attr(\n  not(windows),\n  ignore = "slow"\n)]\nfn d() {}\n')
    abc = {"t::a", "t::ab", "u::a"}
    cargo = ["cargo", "test", "--test", "t", "--"]
    return [
        ("every ignored Rust test is run by a job or listed with its reason", found == []),
        ("an ignored test is found bare, conditional or with its reason over two lines, and prose is not",
         ignored_in("t", source) == {"t::a", "t::c", "t::d"}),
        ("a whole target", run_by([*cargo, "--ignored", "--test-threads=1"], abc) == {"t::a", "t::ab"}),
        ("a filter is a substring", run_by([*cargo, "--ignored", "a"], abc) == {"t::a", "t::ab"}),
        ("an exact name", run_by([*cargo, "--ignored", "--exact", "a"], abc) == {"t::a"}),
        ("a skipped name does not run", run_by([*cargo, "--ignored", "--exact", "--skip", "a"], abc) == {"t::ab"}),
        ("nextest's form", [run_by(["cargo", "nextest", "run", "--test", "t", *more, "--", "--exact", "a"], abc)
                            for more in (["--run-ignored", "only"], [])] == [{"t::a"}, set()]),
        ("a run without --ignored runs none", run_by(cargo, abc) == set()),
        ("a workflow's layers are read from inputs, matrices and steps, not from comments",
         workflow_layers("  layer: one\n  # layer: two\n  - { layers: \"three four\", shard: \"1/4\" }\n"
                         "  layer: ${{ matrix.layers }}\n  run: python3 scripts/ci_layer.py five\n"
                         "  run: x verdict --layer six") == {"one", "three", "four", "five"}),
        ("a layer that no workflow runs places nothing, for the Godot lists too",
         [run_in_layers({"x": [[*cargo, "--ignored"]], "y": [GODOT_COMMAND]}, used, abc, {"u"})
          for used in ({"x"}, {"y"}, set())] == [{"t::a", "t::ab"}, {"u::a"}, set()]),
        ("a test in no job and on no list is named", len(unplaced({"t::a", "t::b"}, {"t::a"}, {})) == 1),
        ("a listed test that a job runs is named", len(unplaced({"t::a"}, {"t::a"}, {"t::a": "r"})) == 1),
        ("a listed test that is gone is named", len(unplaced(set(), set(), {"t::a": "r"})) == 1),
    ]
