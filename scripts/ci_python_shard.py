"""The shards of the `python` layer (#611): its area commands, and `cognition/lm-controller`'s test files one by
one, spread over N jobs by weight, so no one job carries the whole Python suite.

One `python` job ran every area serially: on Windows `pytest cognition/lm-controller` alone took 3 772 s (run
46100024262) and the job was cancelled at its 75-minute cap before `clients/agent` ran. Sharded, each job builds
the binary once (when its commands need it) and runs its share.

    units      every lm-controller test file (`tests/test_*.py`, found on disk, so a new file is never left out),
               and every other area command as one unit, in the layer's order
    weights    Windows seconds, the OS whose shards reach the cap, all measured on windows-2025: a file's from the log
               timestamps of its pytest result lines (LM_FILE_SECONDS), a command's from `[ci] exit` (COMMAND_SECONDS);
               a unit missing from the tables weighs DEFAULT_FILE or DEFAULT_COMMAND, so a new one is still placed
    placing    heaviest first, each into the lightest shard so far (ties: the lower shard); deterministic. The files
               that share one 100-day world run are placed as one unit (ONE_WORLD_RUN)
    a shard    shard 1 also runs the static checks; the lm-controller files a shard holds run as one pytest
               command, in file order; the other commands keep the layer's order

Every unit lands in exactly one shard, and the shards together run what the unsharded layer runs
(`scripts/test_ci_execution.py`).
"""

from __future__ import annotations

from pathlib import Path

LM = "cognition/lm-controller"
"""The area whose test files are placed one by one: it is most of the layer's time."""

DEFAULT_FILE = 5.0
"""The Windows weight of an lm-controller test file the table does not list: the 99 unlisted files took 201 s
together on run 51562191315 (about 2 s each), so this over-counts them, and a new file is still placed. A new file that
starts the binary takes minutes, not seconds: list it, or its shard runs long (`test_lockstep_closings.py` did)."""

DEFAULT_COMMAND = 120.0
"""The Windows weight of an area command the table does not list."""

LM_FILE_SECONDS: dict[str, float] = {
    "test_milestone_d_fallback.py": 1126.5,
    "test_ac10.py": 1061.4,
    "test_milestone_d_100_days.py": 913.3,
    "test_lockstep_run.py": 893.1,
    "test_lockstep_daily_life.py": 432.9,
    "test_lockstep_closings.py": 399.1,
    "test_inspect_cli.py": 351.3,
    "test_retention_policies.py": 289.7,
    "test_occasion_push.py": 292.6,
    "test_home_retention_real.py": 236.8,
    "test_home_scale.py": 213.6,
    "test_home_golden.py": 171.8,
    "test_inspect_recollected_run.py": 162.0,
    "test_retention_real.py": 155.8,
    "test_inspect_claims_run.py": 145.0,
    "test_words_and_act_run.py": 145.0,
    "test_home_transparency_frames.py": 135.3,
    "test_home_transparency.py": 130.6,
    "test_lockstep_scheduled.py": 122.6,
    "test_retention_size.py": 109.0,
    "test_inspect_real.py": 104.9,
    "test_retention_host.py": 86.0,
    "test_controller_resilience.py": 84.8,
    "test_home_transparency_real.py": 69.8,
    "test_scale_harness.py": 68.1,
    "test_home_isolation.py": 62.1,
    "test_home_summaries.py": 58.5,
    "test_controller_unconfirmed_leave.py": 57.6,
    "test_worded_genesis.py": 34.5,
    "test_memory_explain.py": 28.7,
    "test_home_kill.py": 27.5,
    "test_controller_server.py": 27.2,
    "test_inspect_reports.py": 26.8,
    "test_home_export.py": 26.5,
    "test_retention_forgotten.py": 23.7,
    "test_inspect_one_step.py": 23.0,
    "test_recorded_facts.py": 22.0,
}
"""Windows seconds per lm-controller test file: the largest over three full runs on windows-2025 (2026-12-24, all of
#861 and #900: 51562191315, 51581820917, 51599332256), because runners differ by up to a half and the budget must hold
on a slow one. In a run, a file's seconds are each pytest result line's GitHub timestamp minus the previous one's,
summed. Files that stayed under 20 s weigh DEFAULT_FILE.

Four are estimates, no Windows run has them yet. `test_inspect_claims_run.py` and `test_words_and_act_run.py` took 68
and 66 s on ubuntu-latest (run 51631913086), and the files known on both take 2.1 times as long on Windows (median of
24). `test_recorded_facts.py` took 12.3 s on an M-series Mac, where `test_worded_genesis.py` (34.5 s) took 19.3 s.
`test_inspect_recollected_run.py` took 89 s there, where `test_inspect_claims_run.py` took 79.5 s.
`test_occasion_push.py` (#871) is from run 51644147741, the one Windows run that has it.

Three files are taken from fewer runs. `test_lockstep_closings.py` was made shorter after the first. The two retention
files of ONE_WORLD_RUN are from the last run only, the one in which `test_ac10.py` paid for the world of all three. The
memory scale probe's file is deselected in these runs and weighs nothing here; its own command is COMMAND_SECONDS'."""

ONE_WORLD_RUN = ("test_ac10.py", "test_home_retention_real.py", "test_retention_real.py")
"""The files that read `social_cafe_100` (conftest.py), a 100-day world run built once per pytest session. Each shard
that holds one of them runs it again, about 500 s on Windows, so they are placed as one unit. In run 51562191315
`test_ac10.py` paid for it and `test_retention_real.py`, in the same shard, took 250 s; alone it took 726 s."""

COMMAND_SECONDS: dict[str, float] = {
    "test_memory_scale_probe": 1565.1,
    "clients/agent": 425.5,
    "tools/worldgen": 207.0,
    "tools/onboarding": 160.5,
    "b2_dry_case_": 142.1,
    "lockstep_run": 59.0,
    "correction_memory": 57.2,
    "milestone_d": 54.9,
    "worded_parity": 52.5,
    "tools/character_pipeline/tests": 36.9,
    "sdk/python": 34.7,
    "price_reporter_lm": 23.5,
    "contact-items": 6.0,
    "check_optional_packs": 4.2,
    "tools/asset_generation/tests": 0.6,
    "check-characters": 0.3,
    "cast_director": 0.2,
}
"""Windows seconds per other area command, keyed by a word of the command (the first key that matches counts): the
largest `[ci] exit N after S s` over the same three runs. `lockstep_run` is the cargo test of that name; the
lm-controller file `test_lockstep_run.py` is LM_FILE_SECONDS'."""


def lm_files(root: Path) -> list[str]:
    """lm-controller's test files, relative to the repository, sorted."""
    return sorted(path.relative_to(root).as_posix() for path in (root / LM / "tests").glob("test_*.py"))


def weight_of_command(command: list[str]) -> float:
    """A command's weight in Windows seconds."""
    for word, seconds in COMMAND_SECONDS.items():
        if any(word in part for part in command):
            return seconds
    return DEFAULT_COMMAND


def together(files: list[str]) -> list[int]:
    """The units of `files` that share one shard (ONE_WORLD_RUN)."""
    return [unit for unit, name in enumerate(files) if Path(name).name in ONE_WORLD_RUN]


def place(weights: list[float], count: int, joined: list[int]) -> list[int]:
    """Each unit's shard (0-based): heaviest first into the lightest shard so far, ties to the lower shard. The units
    `joined` are placed as one, with their weights added."""
    loads = [0.0] * count
    shard_of = [0] * len(weights)
    blocks = [[unit] for unit in range(len(weights)) if unit not in joined] + ([joined] if joined else [])
    for block in sorted(blocks, key=lambda units: (-sum(weights[unit] for unit in units), units)):
        lightest = min(range(count), key=lambda shard: (loads[shard], shard))
        for unit in block:
            shard_of[unit] = lightest
            loads[lightest] += weights[unit]
    return shard_of


def units(area_commands: list[tuple[str, list[str]]], root: Path) -> tuple[list[str], list[list[str]], list[float]]:
    """The layer's units: lm-controller's test files (when its pytest command is among `area_commands`), the other
    area commands, and every unit's weight in Windows seconds, files first."""
    lm_pytest = ["uv", "run", "--locked", "pytest", LM]
    others = [command for _, command in area_commands if command != lm_pytest]
    files = lm_files(root) if any(command == lm_pytest for _, command in area_commands) else []
    weights = [LM_FILE_SECONDS.get(Path(name).name, DEFAULT_FILE) for name in files]
    weights += [weight_of_command(command) for command in others]
    return files, others, weights


FULL_SHARDS = 4
"""The full run's `python` shards per OS (ci.yml's matrix; test_ci_execution checks they agree). Three outran the
75-minute cap on Windows (#683's run 47935012830, fix/leave-waits-closing's 47942220640): about 3 700 s of tests per
Windows third plus a 6-10 min build. Four carry about 2 720 s each by LM_FILE_SECONDS and COMMAND_SECONDS
(measured 2026-12-24), plus a build of 7 to 12 min."""

NATIVE_SHARD_SECONDS = 3200.0
"""The Windows seconds one shard carries at most: a native impact-python leg is split so that none does (its job
has 90 min), and FULL_SHARDS keeps a full-run shard under it (75 min, the build and setup included)."""


def shard_count(area_commands: list[tuple[str, list[str]]], root: Path, most: int = FULL_SHARDS) -> int:
    """How many shards the selected areas need so that none carries more than NATIVE_SHARD_SECONDS (1..most)."""
    total = sum(units(area_commands, root)[2])
    return max(1, min(most, -int(-total // NATIVE_SHARD_SECONDS)))


def shard_commands(area_commands: list[tuple[str, list[str]]], root: Path, indices: list[int],
                   count: int) -> tuple[list[list[str]], list[list[str]]]:
    """The `pytest` and other area commands of shards `indices` (1-based) of `count`: (lm pytest command, others).
    `area_commands` is the layer's (area, command) list; lm-controller's own pytest command is replaced by its
    files."""
    files, others, weights = units(area_commands, root)
    shard_of = place(weights, count, together(files))
    wanted = {index - 1 for index in indices}
    mine_files = [name for unit, name in enumerate(files) if shard_of[unit] in wanted]
    mine_others = [command for unit, command in enumerate(others, start=len(files)) if shard_of[unit] in wanted]
    lm = [["uv", "run", "--locked", "pytest", *mine_files]] if mine_files else []
    return lm, mine_others
