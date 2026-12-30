"""The 100-person gate in parts (`ARC-430`; pr-s28g-parts.md §3): a chain of parts gives the memory of one pass, and a
person whom somebody absorbed later changes is seen. Each part starts from files alone, as its job does.

The chain runs on two worlds: the café, long enough for days to be consolidated and weeks to be summed up, and a town
that `tools/worldgen/town.py` makes, with other people, another number of them and uneven parts. No plan here is the
shipped one, so a number or a name written into the code fails here. What refuses a wrong or damaged hand-over is in
`memory_gate.py --self-test`.
"""

from __future__ import annotations

import subprocess
import sys
from dataclasses import replace
from pathlib import Path

import pytest
import scale_harness
from binary import REPOSITORY, binary
from mineworld_sdk.wire.ids import WorldInstanceId
from scale_checks import check
from scale_gate import a_part, blocks, memory_gate, people, spec_of, the_world
from scale_harness import (
    GroupJob,
    RanWorld,
    ScaleRun,
    absorb_group,
    absorb_part,
    memory_choice,
)

from mineworld_cognition.memory.home import MemoryHome, SeatView

pytestmark = [pytest.mark.scale_probe, pytest.mark.real_binary]

COMMIT = "a-commit"


def _made_town(out: Path) -> Path:
    town = out / "larkfield-30"  # the generator names a town after its spec and its residents
    spec = REPOSITORY / "worlds" / "_specs" / "larkfield.yaml"
    subprocess.run(
        [
            sys.executable,
            str(REPOSITORY / "tools" / "worldgen" / "town.py"),
            *("--spec", str(spec), "--residents", "30", "--occupancy", "ibc"),
            *("--binary", str(binary()), "--out", str(town)),
        ],
        cwd=REPOSITORY,
        check=True,
        timeout=600,
    )
    return town


def _plan(days: int, seed: int, parts: tuple[int, ...]) -> memory_gate.GatePlan:
    system = memory_gate.SystemPlan(
        "here", sys.platform, "no-runner", memory_gate.ONE, parts, max(parts)
    )
    return replace(
        memory_gate.PLAN, days=days, seed=seed, frame=700, sample=2, systems=(system,), tiled_to=0
    )


def _larger_than_its_views(run: ScaleRun) -> bool:
    """S-2's lower half alone is broken: the file was read, and its people are within their bounds."""
    (home,) = run.homes
    return 0 < home.logical < home.physical and home.logical <= home.in_file * run.bounds.bound


def _text(path: Path, instance: str) -> list[str]:
    with MemoryHome.open(path, WorldInstanceId(instance)) as home:
        return list(home.dump_lines())


def _chain(
    plan: memory_gate.GatePlan, world: Path, root: Path
) -> tuple[memory_gate.WorldRecord, list[ScaleRun]]:
    system = plan.systems[0]
    handover, nightly = root / "handover", root / "weekly"
    record = the_world(plan, system, world, handover, nightly, root / "run", COMMIT)
    runs = [
        a_part(plan, system, k, world, handover, nightly, root / f"part-{k}", COMMIT)
        for k in range(1, len(system.parts) + 1)
    ]
    return record, runs


@pytest.mark.parametrize(
    ("where", "plan"),
    [("cafe", _plan(9, 5, (3, 4, 1, 4))), ("town", _plan(2, 11, (11, 13, 6)))],
    ids=["cafe", "town"],
)
def test_a_chain_of_parts_gives_the_memory_of_one_pass(
    where: str, plan: memory_gate.GatePlan, tmp_path: Path
) -> None:
    world = REPOSITORY / "worlds" / "social-cafe" if where == "cafe" else _made_town(tmp_path)
    system = plan.systems[0]
    record, runs = _chain(plan, world, tmp_path)
    # Every file passes every check, with one exception: an unfinished file of the town may take more room than its few
    # people's views, who share little (#1252). Nothing else of S-2 is let through.
    for run in runs:
        found = check(run)
        if where == "town" and run is not runs[-1] and _larger_than_its_views(run):
            assert len(found) == 1 and found[0].startswith(f"S-2 {run.homes[0].path}: physical "), (
                found
            )
        else:
            assert found == []
    assert [len(run.homes[0].seats) for run in runs] == list(system.parts)

    whole = absorb_part(
        spec_of(plan, system, world),
        RanWorld(tmp_path / "run" / "save", WorldInstanceId(record.instance)),
        tmp_path / "whole",
    )
    assert check(whole) == []
    one, last = whole.homes[0], runs[-1].homes[0]
    left = tmp_path / "handover" / f"memory-{len(runs)}" / memory_gate.MEMORY_FILE
    assert _text(left, record.instance) == _text(Path(one.path), record.instance)
    assert tuple(seat for run in runs for seat in run.homes[0].seats) == one.seats
    assert (last.digests, last.in_file) == (one.digests, len(record.people))
    assert (last.physical, last.logical) == (one.physical, one.logical)
    assert {key: found for run in runs for key, found in run.rebuilt.items()} == whole.rebuilt

    # The report's own reading of the same records: everybody once, one save, one unbroken chain.
    parts = {
        (system.system, k): memory_gate.read_part(
            tmp_path / "weekly" / memory_gate.part_record_name(k)
        )
        for k in range(1, len(runs) + 1)
    }
    assert memory_gate.chain_faults(plan, COMMIT, {system.system: record}, parts) == ([], [])


def test_somebody_changed_by_a_later_person_is_seen(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    plan = _plan(2, 5, (2, 2, 8))
    world = REPOSITORY / "worlds" / "social-cafe"
    system = plan.systems[0]
    handover, nightly = tmp_path / "handover", tmp_path / "weekly"
    record = the_world(plan, system, world, handover, nightly, tmp_path / "run", COMMIT)
    first, second = record.people[:2]

    def lose_a_record(home: MemoryHome, key: str) -> None:
        view = home.view_of(scale_harness.EntityKey(key))
        with view.transaction() as db:
            db.execute(
                "DELETE FROM episodes WHERE seat = ? AND episode = "
                "(SELECT min(episode) FROM episodes WHERE seat = ?)",
                (view.seat_id, view.seat_id),
            )

    # Within one process: the first person loses an episode while the second is absorbed.
    counted = scale_harness._anchor_rows  # pyright: ignore[reportPrivateUsage]

    def meddle(home: MemoryHome, view: SeatView) -> int:
        if str(view.identity.seat) == second:
            lose_a_record(home, first)
        return counted(home, view)

    everyone = people(world)
    mine = memory_gate.divided(system, blocks(everyone))[0]
    spec = spec_of(plan, system, world, frozenset(mine))
    save = tmp_path / "run" / "save"
    job = GroupJob(
        spec,
        save,
        WorldInstanceId(record.instance),
        tuple(one for one in everyone if str(one.key) in mine),
        tmp_path / "meddled.sqlite",
        frozenset(),
        memory_choice(world),
    )
    with monkeypatch.context() as patched:
        patched.setattr(scale_harness, "_anchor_rows", meddle)
        assert absorb_group(job).changed == (first,)
    assert absorb_group(replace(job, home_path=tmp_path / "sound.sqlite")).changed == ()

    # Across parts: the file part 1 left is changed, and its digest with it, so that only the person's own text tells.
    a_part(plan, system, 1, world, handover, nightly, tmp_path / "part-1", COMMIT)
    left = handover / "memory-1"
    with MemoryHome.open(left / memory_gate.MEMORY_FILE, WorldInstanceId(record.instance)) as home:
        lose_a_record(home, first)
    part = memory_gate.read_part(left / "part.json")
    forged = replace(part, left=memory_gate.sha256_of(left / memory_gate.MEMORY_FILE))
    memory_gate.write_record(forged, left / "part.json")
    run = a_part(plan, system, 2, world, handover, nightly, tmp_path / "part-2", COMMIT)
    messages = check(run)
    assert len(messages) == 1 and messages[0].startswith("S-10") and first in messages[0], messages
