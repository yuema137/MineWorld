"""The shards of the `python` layer (#611): its area commands, and `cognition/lm-controller`'s test files one by
one, spread over N jobs by weight, so no one job carries the whole Python suite.

One `python` job ran every area serially: on Windows `pytest cognition/lm-controller` alone took 3 772 s (run
46100024262) and the job was cancelled at its 75-minute cap before `clients/agent` ran. Sharded, each job builds
the binary once (when its commands need it) and runs its share.

    units      every lm-controller test file (`tests/test_*.py`, found on disk, so a new file is never left out),
               and every other area command as one unit, in the layer's order
    weights    Windows seconds, the OS whose shards reach the cap: a file's Linux seconds (run 46348497567, pytest -v
               timestamps) x WINDOWS_PER_LINUX; a command's measured Windows seconds (COMMAND_SECONDS, 2026-12-08);
               a unit missing from the tables weighs DEFAULT_FILE or DEFAULT_COMMAND, so a new one is still placed
    placing    heaviest first, each into the lightest shard so far (ties: the lower shard); deterministic
    a shard    shard 1 also runs the static checks; the lm-controller files a shard holds run as one pytest
               command, in file order; the other commands keep the layer's order

Every unit lands in exactly one shard, and the shards together run what the unsharded layer runs
(`scripts/test_ci_execution.py`).
"""

from __future__ import annotations

from pathlib import Path

LM = "cognition/lm-controller"
"""The area whose test files are placed one by one: it is most of the layer's time."""

DEFAULT_FILE = 10.0
"""The weight of an lm-controller test file the table does not list: the ~75 unlisted files took about 130 s
together, so this over-counts them, and a new file is still placed."""

DEFAULT_COMMAND = 60.0
"""The weight of an area command the table does not list."""

LM_FILE_SECONDS: dict[str, float] = {
    "test_home_retention_real.py": 278.5,
    "test_retention_policies.py": 243.0,
    "test_milestone_d_fallback.py": 237.3,
    "test_milestone_d_100_days.py": 223.3,
    "test_inspect_cli.py": 183.9,
    "test_retention_real.py": 157.7,
    "test_ac10.py": 142.6,
    "test_home_golden.py": 127.8,
    "test_home_scale.py": 126.4,
    "test_home_transparency_frames.py": 100.6,
    "test_retention_size.py": 98.2,
    "test_home_transparency.py": 74.4,
    "test_controller_resilience.py": 64.2,
    "test_retention_host.py": 62.5,
    "test_home_isolation.py": 46.7,
    "test_inspect_real.py": 46.6,
    "test_home_summaries.py": 42.4,
    "test_home_transparency_real.py": 34.8,
    "test_retention_forgotten.py": 29.4,
    "test_scale_harness.py": 28.7,
}
"""Seconds per lm-controller test file on Linux; files under ~20 s weigh DEFAULT_FILE."""

WINDOWS_PER_LINUX = 2.0
"""Windows seconds per Linux table second for lm-controller's files: a shard's measured Windows pytest over the
table weight of its files was 2.05, 2.44, 1.97, 1.42 and 1.73 on the passing shards of full runs 47935012830 and
47942220640 (2026-12-08; mean 1.92). Windows is the OS whose shards reach the 75-minute cap (Linux's took at most
35 min there), so the shards are balanced in Windows seconds."""

COMMAND_SECONDS: dict[str, float] = {
    "test_memory_scale_probe": 1083.5,
    "clients/agent": 900.8,
    "lockstep_run": 600.0,
    "tools/onboarding": 145.2,
    "price_reporter_lm": 51.4,
    "correction_memory": 37.1,
    "milestone_d": 33.8,
}
"""Windows seconds per other area command, keyed by a word of the command: the larger of two full runs' `[ci] exit
N after S s` lines on windows-2025 (47935012830 and 47942220640, 2026-12-08). The memory scale probe weighed an
estimated 300 (Linux) and took 1083 s on Windows; with it, shard 2/3 outran 75 minutes on #683's run (job
147060001481, a 2264 s pytest before it). `lockstep_run` (MA-3b, ARC-383) is still an estimate, twice the 300 Linux
seconds it was given: no full run has measured it. A command not listed weighs DEFAULT_COMMAND x WINDOWS_PER_LINUX."""


def lm_files(root: Path) -> list[str]:
    """lm-controller's test files, relative to the repository, sorted."""
    return sorted(path.relative_to(root).as_posix() for path in (root / LM / "tests").glob("test_*.py"))


def weight_of_command(command: list[str]) -> float:
    """A command's weight in Windows seconds."""
    for word, seconds in COMMAND_SECONDS.items():
        if any(word in part for part in command):
            return seconds
    return DEFAULT_COMMAND * WINDOWS_PER_LINUX


def place(weights: list[float], count: int) -> list[int]:
    """Each unit's shard (0-based): heaviest first into the lightest shard so far, ties to the lower shard."""
    loads = [0.0] * count
    shard_of = [0] * len(weights)
    for unit in sorted(range(len(weights)), key=lambda index: (-weights[index], index)):
        lightest = min(range(count), key=lambda shard: (loads[shard], shard))
        shard_of[unit] = lightest
        loads[lightest] += weights[unit]
    return shard_of


def units(area_commands: list[tuple[str, list[str]]], root: Path) -> tuple[list[str], list[list[str]], list[float]]:
    """The layer's units: lm-controller's test files (when its pytest command is among `area_commands`), the other
    area commands, and every unit's weight in Windows seconds, files first."""
    lm_pytest = ["uv", "run", "--locked", "pytest", LM]
    others = [command for _, command in area_commands if command != lm_pytest]
    files = lm_files(root) if any(command == lm_pytest for _, command in area_commands) else []
    weights = [LM_FILE_SECONDS.get(Path(name).name, DEFAULT_FILE) * WINDOWS_PER_LINUX for name in files]
    weights += [weight_of_command(command) for command in others]
    return files, others, weights


FULL_SHARDS = 4
"""The full run's `python` shards per OS (ci.yml's matrix; test_ci_execution checks they agree). Three outran the
75-minute cap on Windows (#683's run 47935012830, fix/leave-waits-closing's 47942220640): about 3 700 s of tests per
Windows third plus a 6-10 min build. Four carry about 2 900 s each."""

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
    shard_of = place(weights, count)
    wanted = {index - 1 for index in indices}
    mine_files = [name for unit, name in enumerate(files) if shard_of[unit] in wanted]
    mine_others = [command for unit, command in enumerate(others, start=len(files)) if shard_of[unit] in wanted]
    lm = [["uv", "run", "--locked", "pytest", *mine_files]] if mine_files else []
    return lm, mine_others
