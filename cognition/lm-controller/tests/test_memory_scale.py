"""The nightly memory scale gates (pr-s28g §5.5; step-28 AS28-17, AS28-12's steady state, AS28-18's 300-day C-7 and
C-8): 12 people for 300 days on social-cafe, and the 100-person gate in parts (`ARC-430`), through the real binary
and the shipped memory code. Marker `scale`: deselected by the member's `addopts`, run by the nightly
`memory-scale-12` layer and the weekly `memory-scale-100` layer on Linux, macOS and Windows. Each gate writes its measurements to
`artifacts/nightly/timings-memory-scale.json` and asserts `check(...) == []`; every S-n lives in `check`.
"""

from __future__ import annotations

import os
import sys
from pathlib import Path

import pytest
from binary import REPOSITORY
from scale_checks import check, write_timings
from scale_gate import a_part, gate_world, memory_gate, the_world
from scale_harness import ScaleSpec, run_scale

pytestmark = [pytest.mark.scale, pytest.mark.real_binary]

DAYS = 300
PLATEAU_DAY = 100
"""AS28-12' (b): private bytes at day 100 against day 300 (step-28 section 15.1.3)."""
CAFE = REPOSITORY / "worlds" / "social-cafe"
PLAN, HANDOVER, NIGHTLY = memory_gate.PLAN, memory_gate.HANDOVER, memory_gate.NIGHTLY
HERE = PLAN.here()
"""This system's parts. One file for 100 people on Linux (QS28g-2), one for each block on macOS and Windows; every
person's memory is the same either way (I-S28-2)."""
PARTS = tuple(range(1, len(HERE.parts) + 1))
current_commit = memory_gate.current_commit


def _release_binary() -> None:
    """The nightly builds the release binary (the layer's first command); the harness uses it when it exists."""
    suffix = ".exe" if sys.platform == "win32" else ""
    release = REPOSITORY / "target" / "release" / f"mineworld{suffix}"
    if "MINEWORLD_BIN" not in os.environ and release.is_file():
        os.environ["MINEWORLD_BIN"] = str(release)


def test_twelve_people_for_three_hundred_days(tmp_path: Path) -> None:
    _release_binary()
    spec = ScaleSpec(
        world=CAFE,
        days=DAYS,
        seed=7,
        frame=4096,
        homes="one",
        workers=1,
        sample=10,
        continuity=True,
        steady=True,
        plateau_day=PLATEAU_DAY,
    )
    run = run_scale(spec, tmp_path)
    write_timings(run, "memory-scale")
    assert check(run) == []


def _hundred(tmp_path: Path) -> Path:
    _release_binary()
    return gate_world(PLAN, tmp_path / "worlds")


def test_the_world_of_the_hundred(tmp_path: Path) -> None:
    """The first job of a system (`ARC-430`): the world for its days, and its save handed on."""
    the_world(PLAN, HERE, _hundred(tmp_path), HANDOVER, NIGHTLY, tmp_path, current_commit())


@pytest.mark.parametrize("part", PARTS, ids=[f"{part}-of-{len(PARTS)}" for part in PARTS])
def test_a_part_of_the_hundred(part: int, tmp_path: Path) -> None:
    """One later job: its people absorbed from that save. The file is handed on before the checks are asserted, so a
    failed check does not stop the parts after it."""
    world = _hundred(tmp_path)
    run = a_part(PLAN, HERE, part, world, HANDOVER, NIGHTLY, tmp_path, current_commit())
    write_timings(run, f"memory-scale-{part}")
    assert check(run) == []
