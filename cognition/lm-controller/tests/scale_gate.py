"""The 100-person gate's jobs (`ARC-430`; pr-s28g-parts.md): the harness's two stages joined to the plan and the
hand-overs of `scripts/memory_gate.py`. One call is one job; everything a call needs from another it reads from
`handover`, never from the process."""

from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path

from binary import REPOSITORY
from mineworld_sdk.wire.ids import WorldInstanceId
from scale_harness import (
    Begun,
    RanWorld,
    ScaleRun,
    ScaleSpec,
    absorb_part,
    blocks,
    instance_of,
    people,
    run_world,
    tiled_world,
)

sys.path.insert(0, str(REPOSITORY / "scripts"))
import memory_gate
from memory_gate import GatePlan, PartRecord, SystemPlan, WorldRecord


def gate_world(plan: GatePlan, out: Path) -> Path:
    """The plan's World Pack, made at use. Each job makes it for itself, always the same."""
    return tiled_world(REPOSITORY / plan.source, plan.tiled_to, out)


def spec_of(
    plan: GatePlan, system: SystemPlan, world: Path, keys: frozenset[str] | None = None
) -> ScaleSpec:
    return ScaleSpec(
        world=world,
        days=plan.days,
        seed=plan.seed,
        frame=plan.frame,
        homes="one" if system.homes == memory_gate.ONE else "per-block",
        workers=os.cpu_count() or 2,
        sample=plan.sample,
        continuity=False,
        keys=keys,
    )


def _only_file(path: Path) -> Path:
    """`path`, whose every byte is in the one file: a log beside it would be left behind."""
    beside = [
        one.name for one in path.parent.iterdir() if one.name.startswith(path.name) and one != path
    ]
    assert not beside, f"{path} is not closed: {beside}"
    return path


def the_world(
    plan: GatePlan,
    system: SystemPlan,
    world: Path,
    handover: Path,
    nightly: Path,
    scratch: Path,
    commit: str,
) -> WorldRecord:
    """The first job of a system: the world for its days, and its save handed on."""
    memory_gate.divided(system, blocks(people(world)))  # a plan that does not fit is refused first
    save = run_world(spec_of(plan, system, world), scratch)
    handed = handover / "save"
    handed.mkdir(parents=True, exist_ok=True)
    # Copied and read before `inspect` opens the other copy for writing.
    file = handed / memory_gate.SAVE_FILE
    shutil.copyfile(_only_file(save / memory_gate.SAVE_FILE), file)
    record = WorldRecord(
        commit=commit,
        system=system.system,
        world=world.name,
        instance=str(instance_of(save)),
        seed=plan.seed,
        days=plan.days,
        save_sha256=memory_gate.sha256_of(file),
        save_bytes=file.stat().st_size,
        people=tuple(str(one.key) for one in people(world)),
    )
    print(
        f"[scale] the save after {plan.days} days: {record.save_bytes / 1_000_000:.0f} MB",
        flush=True,
    )
    memory_gate.write_record(record, handed / "world.json")
    memory_gate.write_record(record, nightly / memory_gate.world_record_name())
    return record


def a_part(
    plan: GatePlan,
    system: SystemPlan,
    part: int,
    world: Path,
    handover: Path,
    nightly: Path,
    scratch: Path,
    commit: str,
) -> ScaleRun:
    """One later job: its people absorbed, and the file handed on where one file holds everybody. Nothing is handed on
    before the last commit; a check that fails afterwards does not stop the chain."""
    taken = memory_gate.take_over(handover, system, part, commit)
    everyone = people(world)
    assert taken.world.people == tuple(str(one.key) for one in everyone), (
        "the save is another world's"
    )
    mine = memory_gate.divided(system, blocks(everyone))[part - 1]
    save = scratch / "save"
    save.mkdir(parents=True)
    # A copy, because `perceived` opens it for writing and the next part checks the handed one.
    shutil.copyfile(taken.save / memory_gate.SAVE_FILE, save / memory_gate.SAVE_FILE)
    before = taken.before
    run = absorb_part(
        spec_of(plan, system, world, frozenset(mine)),
        RanWorld(save, WorldInstanceId(taken.world.instance)),
        scratch,
        Begun(taken.memory, before.digests)
        if taken.memory is not None and before is not None
        else None,
    )
    left: str | None = None
    out = handover / f"memory-{part}"
    if system.homes == memory_gate.ONE:
        (home,) = run.homes
        out.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(_only_file(Path(home.path)), out / memory_gate.MEMORY_FILE)
        left = memory_gate.sha256_of(out / memory_gate.MEMORY_FILE)
    record = PartRecord(
        commit=commit,
        system=system.system,
        part=part,
        parts=len(system.parts),
        save_sha256=taken.world.save_sha256,
        started_from=None if before is None else before.left,
        left=left,
        absorbed=tuple(seat.seat for home in run.homes for seat in home.seats),
        digests={key: digest for home in run.homes for key, digest in home.digests.items()},
        rebuilt=tuple(sorted(run.rebuilt)),
        people_in_one_process=max(len(home.seats) for home in run.homes),
    )
    if left is not None:
        memory_gate.write_record(record, out / "part.json")
    memory_gate.write_record(record, nightly / memory_gate.part_record_name(part))
    return run
