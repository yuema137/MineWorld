#!/usr/bin/env python3
"""The 100-person memory gate in parts (`ARC-430`; pr-s28g-parts.md): its plan, the records its jobs hand on, and
what makes a chain of them whole. Standard library only: the harness (`cognition/lm-controller/tests`), the layer
(`ci_layer.py`), the report (`ci_nightly.py`) and the workflow's own steps all read it.

On each system one job runs the world and hands on its save; the other jobs only read that save. Where one file holds
everybody, each part starts from the file that the part before it left.

    python3 scripts/memory_gate.py ready --system linux --shard 2/3
        Before the layer: exits 0 if what this part needs was handed on whole. Otherwise it writes why to
        artifacts/nightly/probe-memory-gate.txt, which the verdict reads: INCONCLUSIVE when nothing was handed on, FAIL
        when what was handed on is not what the plan and the chain say.
    python3 scripts/memory_gate.py --self-test
"""

from __future__ import annotations

import hashlib
import json
import os
import subprocess
import sys
import tempfile
from collections import Counter
from collections.abc import Mapping, Sequence
from dataclasses import asdict, dataclass, replace
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HANDOVER = ROOT / "artifacts" / "handover"
"""What the jobs hand on: `save/` (the world's save and `world.json`) and `memory-<k>/` (the file part k left and its
`part.json`). Never under artifacts/nightly/, which is the verdict's artifact."""
NIGHTLY = ROOT / "artifacts" / "nightly"
SAVE_FILE = "world.sqlite"
MEMORY_FILE = "memory.sqlite"
WORLD = "world"
"""The shard that runs the world; the others are K/N."""
ONE = "one"
PER_BLOCK = "per-block"


# ---------------------------------------------------------------------------------------------- the plan


class Refused(Exception):
    """What was handed on, or the plan itself, is not what it has to be; the message says what is wrong."""


class Missing(Exception):
    """Nothing was handed on; the message says by which job."""


@dataclass(frozen=True)
class SystemPlan:
    """The parts of one system."""

    system: str
    """Its name in the job names."""
    platform: str
    """Python's `sys.platform` for it."""
    runner: str
    """The hosted runner its jobs run on, as `runs-on` names it."""
    homes: str
    """`one`: one file for everybody, passed from part to part, and a part counts people. `per-block`: one file for
    each block, and a part counts blocks."""
    parts: tuple[int, ...]
    """How many people (`one`) or blocks (`per-block`) each part absorbs, in key order."""
    people_at_most: int
    """The most people one process absorbs."""


@dataclass(frozen=True)
class GatePlan:
    """Every number of the gate, with its reason beside its value (`PLAN`)."""

    source: str
    """The World Pack that is tiled."""
    tiled_to: int
    """People the tiler makes of it. Who takes part is counted from the World Pack it writes, never from here."""
    days: int
    """World days."""
    seed: int
    frame: int
    """Facts absorbed at a time."""
    sample: int
    """People rebuilt alone and compared (S-5), over all parts of a system."""
    systems: tuple[SystemPlan, ...]
    limit_minutes: int
    """Minutes of one job."""
    keep_days: int
    """Days a hand-over is kept."""
    overdue_after: int
    """Days without a finished run after which the nightly raises the alarm."""
    running_at_most: int
    """Days a run may still be going without an alarm."""

    def of(self, system: str) -> SystemPlan:
        for one in self.systems:
            if one.system == system:
                return one
        raise Refused(f"the plan has no system {system!r}")

    def here(self, platform: str = sys.platform) -> SystemPlan:
        for one in self.systems:
            if one.platform == platform:
                return one
        raise Refused(f"the plan has no parts for the platform {platform!r}")


PLAN = GatePlan(
    source="worlds/social-cafe",  # QS28g-1: no smaller shipped world has a day as full
    tiled_to=100,  # AS28-17: the size of world that memory promises to serve
    days=300,  # AS28-17: as long as the 12-person gate, so that chapters and the plateau are reached
    seed=7,  # every scale gate's seed, so that runs can be compared
    frame=4096,  # pr-s28g §5.3: frames change the time taken, never the memory (I-5)
    sample=10,  # pr-s28g §5.5: S-5 costs one full absorb a person
    systems=(
        # QS28g-2: one file for everybody. The longest part takes about 211 minutes on a slow runner. Q-P-2: a process
        # absorbs at most 34 people.
        SystemPlan("linux", "linux", "ubuntu-24.04", ONE, parts=(34, 34, 32), people_at_most=34),
        # Everything fits into one job, about 279 minutes with the world. A process absorbs one block of 12.
        SystemPlan("mac", "darwin", "macos-26", PER_BLOCK, parts=(9,), people_at_most=12),
        # A runner absorbs four blocks at a time, and block 09 is a short one: two rounds.
        SystemPlan("windows", "win32", "windows-2025", PER_BLOCK, parts=(4, 5), people_at_most=12),
    ),
    limit_minutes=360,  # GitHub's limit for a hosted job
    keep_days=7,  # a week's run can be continued until the next one starts
    overdue_after=8,  # the schedule is weekly, and a day late is not an alarm
    running_at_most=2,  # a run lasts up to about 13 hours and has begun up to 15 hours after its time
)


def divided(system: SystemPlan, blocks: Mapping[str, Sequence[str]]) -> tuple[tuple[str, ...], ...]:
    """The people of each part, in key order. `blocks` is the world's own division: each block's name and its people.
    Refused if the parts do not hold the world exactly, or if one process would absorb more people than it may."""
    units = [[key] for key in sorted(key for keys in blocks.values() for key in keys)]
    what = "people"
    if system.homes == PER_BLOCK:
        units, what = [sorted(blocks[name]) for name in sorted(blocks)], "blocks"
    if sum(system.parts) != len(units) or min(system.parts, default=0) < 1:
        raise Refused(f"{system.system}: the parts {system.parts} hold {sum(system.parts)} {what}, the world has "
                      f"{len(units)}")
    largest = max(system.parts) if system.homes == ONE else max(len(unit) for unit in units)
    if largest > system.people_at_most:
        raise Refused(f"{system.system}: one process would absorb {largest} people, the plan allows "
                      f"{system.people_at_most}")
    out, first = [], 0
    for size in system.parts:
        out.append(tuple(key for unit in units[first:first + size] for key in unit))
        first += size
    return tuple(out)


# ------------------------------------------------------------------------------------------ the jobs


LAYER = "memory-scale-100"


def world_job(system: SystemPlan) -> str:
    return f"{LAYER}-{system.system}-{WORLD}"


def part_job(system: SystemPlan, part: int) -> str:
    return f"{LAYER}-{system.system}-{part}"


def jobs(plan: GatePlan = PLAN) -> tuple[str, ...]:
    """Every job of a week, in the order of the report's rows."""
    return tuple(job for system in plan.systems for job in
                 (world_job(system), *(part_job(system, k) for k in range(1, len(system.parts) + 1))))


def shards(system: SystemPlan) -> tuple[str, ...]:
    return (WORLD, *(f"{k}/{len(system.parts)}" for k in range(1, len(system.parts) + 1)))


def shard_part(system: SystemPlan, shard: str) -> int:
    """0 for the world, else the part's number. Refused if the plan has no such shard."""
    if shard not in shards(system):
        raise Refused(f"{system.system} has the shards {', '.join(shards(system))}, not {shard!r}")
    return shards(system).index(shard)


# ------------------------------------------------------------------------------------------ the records


@dataclass(frozen=True)
class WorldRecord:
    """`world.json`: what the job that ran the world hands on."""

    commit: str
    system: str
    world: str
    instance: str
    seed: int
    days: int
    save_sha256: str
    save_bytes: int
    people: tuple[str, ...]
    """Counted from the World Pack, in key order."""


@dataclass(frozen=True)
class PartRecord:
    """`part.json`: what one part did."""

    commit: str
    system: str
    part: int
    parts: int
    save_sha256: str
    """Of the save this part read."""
    started_from: str | None
    """The SHA-256 of the file it began with: null where it began with none."""
    left: str | None
    """The SHA-256 of the one file it leaves: null where each block has its own."""
    absorbed: tuple[str, ...]
    """The people this part absorbed."""
    digests: dict[str, str]
    """Everybody in the file so far, with the SHA-256 of their canonical text, taken right after that person."""
    rebuilt: tuple[str, ...]
    """The people this part rebuilt alone and compared (S-5)."""
    people_in_one_process: int


def sha256_of(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as file:
        while chunk := file.read(1 << 20):
            digest.update(chunk)
    return digest.hexdigest()


def write_record(record: WorldRecord | PartRecord, path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(asdict(record), indent=1, sort_keys=True) + "\n", encoding="utf-8")


def read_world(path: Path) -> WorldRecord:
    data = json.loads(path.read_text(encoding="utf-8"))
    return WorldRecord(**{**data, "people": tuple(data["people"])})


def read_part(path: Path) -> PartRecord:
    data = json.loads(path.read_text(encoding="utf-8"))
    return PartRecord(**{**data, "absorbed": tuple(data["absorbed"]), "rebuilt": tuple(data["rebuilt"])})


def world_record_name() -> str:
    return "world.json"


def part_record_name(part: int) -> str:
    return f"part-{part}.json"


def current_commit() -> str:
    done = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True, check=True)
    return done.stdout.strip()


# ------------------------------------------------------------------------------------------ taking over


@dataclass(frozen=True)
class Taken:
    """What a part starts from."""

    world: WorldRecord
    save: Path
    """The directory of the save."""
    before: PartRecord | None
    memory: Path | None
    """The file that the part before it left."""


def take_over(handover: Path, system: SystemPlan, part: int, commit: str) -> Taken:
    """What part `part` starts from, checked before anything opens it: `inspect` and `perceived` open a save for
    writing. `Missing` if a job handed nothing on, `Refused` if it is another commit's, another save's, another part's,
    or damaged."""
    save = handover / "save"
    if not (save / "world.json").is_file() or not (save / SAVE_FILE).is_file():
        raise Missing(f"not run: {world_job(system)} handed on no save")
    world = read_world(save / "world.json")
    _same("the save", "commit", world.commit, commit)
    _same("the save", "system", world.system, system.system)
    _same("the save", "SHA-256", sha256_of(save / SAVE_FILE), world.save_sha256)
    if system.homes != ONE or part == 1:
        return Taken(world, save, None, None)
    left = handover / f"memory-{part - 1}"
    what = f"the file of part {part - 1}"
    if not (left / "part.json").is_file() or not (left / MEMORY_FILE).is_file():
        raise Missing(f"not run: {part_job(system, part - 1)} passed on no file")
    before = read_part(left / "part.json")
    _same(what, "commit", before.commit, commit)
    _same(what, "system", before.system, system.system)
    _same(what, "part", f"{before.part}/{before.parts}", f"{part - 1}/{len(system.parts)}")
    _same(what, "save", before.save_sha256, world.save_sha256)
    _same(what, "SHA-256", sha256_of(left / MEMORY_FILE), before.left)
    return Taken(world, save, before, left / MEMORY_FILE)


def _same(what: str, field: str, found: str, wanted: str | None) -> None:
    if found != wanted:
        raise Refused(f"{what} was refused: its {field} is {found}, not {wanted}")


# ------------------------------------------------------------------------------------------ the whole week


def chain_faults(plan: GatePlan, commit: str, worlds: Mapping[str, WorldRecord],
                 parts: Mapping[tuple[str, int], PartRecord]) -> tuple[list[str], list[str]]:
    """What the jobs' records say against the week: (what is wrong, what is not known because a record is missing).
    Both empty means that on every system everybody of the world was absorbed exactly once, from one save of this
    commit, in one unbroken chain."""
    wrong: list[str] = []
    unknown: list[str] = []
    for system in plan.systems:
        name = system.system
        world = worlds.get(name)
        if world is None:
            unknown.append(f"{name}: no record of the world")
            continue
        found = {k: parts[name, k] for k in range(1, len(system.parts) + 1) if (name, k) in parts}
        unknown += [f"{name}: no record of part {k}" for k in range(1, len(system.parts) + 1) if k not in found]
        for what, record in (("the world", world), *((f"part {k}", one) for k, one in found.items())):
            if record.commit != commit:
                wrong.append(f"{name}: {what} is of commit {record.commit[:12]}, the run is of {commit[:12]}")
            if record.system != name:
                wrong.append(f"{name}: {what} was made on {record.system}")
        if (world.days, world.seed) != (plan.days, plan.seed):
            wrong.append(f"{name}: the world ran {world.days} days with seed {world.seed}, the plan says {plan.days} "
                         f"and {plan.seed}")
        for k, record in found.items():
            if (record.part, record.parts) != (k, len(system.parts)):
                wrong.append(f"{name}: part {k} says it is part {record.part} of {record.parts}")
            if record.save_sha256 != world.save_sha256:
                wrong.append(f"{name}: part {k} read another save than the one its world job made")
            if record.people_in_one_process > system.people_at_most:
                wrong.append(f"{name}: one process of part {k} absorbed {record.people_in_one_process} people, the plan "
                             f"allows {system.people_at_most}")
            if system.homes != ONE:
                continue
            before = found.get(k - 1)
            if k == 1 and record.started_from is not None:
                wrong.append(f"{name}: part 1 started from a file")
            elif k > 1 and (record.started_from is None or
                            (before is not None and record.started_from != before.left)):
                wrong.append(f"{name}: part {k} did not start from the file that part {k - 1} left")
            changed = sorted(key for key, digest in (before.digests.items() if before is not None else ())
                             if record.digests.get(key) != digest)
            if changed:
                wrong.append(f"{name}: part {k} does not hold {', '.join(changed[:5])} as part {k - 1} left them")
        if len(found) < len(system.parts):
            continue  # who is missing follows from the part that is
        times = Counter(key for record in found.values() for key in record.absorbed)
        missing = sorted(set(world.people) - set(times))
        strangers = sorted(set(times) - set(world.people))
        twice = sorted(key for key, count in times.items() if count > 1)
        for what, keys in (("nobody absorbed", missing), ("absorbed, but not of this world:", strangers),
                           ("absorbed more than once:", twice)):
            if keys:
                wrong.append(f"{name}: {what} {', '.join(keys[:5])} ({len(keys)} of {len(world.people)} people)")
        rebuilt = {key for record in found.values() for key in record.rebuilt}
        if len(rebuilt) != min(plan.sample, len(world.people)):
            wrong.append(f"{name}: {len(rebuilt)} people were rebuilt alone, the plan says {plan.sample}")
    if len({world.people for world in worlds.values()}) > 1:
        wrong.append("the systems did not run a world with the same people")
    return wrong, unknown


def read_week(artifacts: Path, plan: GatePlan = PLAN,
              prefix: str = "weekly-") -> tuple[dict[str, WorldRecord], dict[tuple[str, int], PartRecord]]:
    """The records in the verdict artifacts of a week's jobs. A record that cannot be read counts as missing."""
    worlds: dict[str, WorldRecord] = {}
    parts: dict[tuple[str, int], PartRecord] = {}
    for system in plan.systems:
        path = artifacts / f"{prefix}{world_job(system)}" / world_record_name()
        try:
            worlds[system.system] = read_world(path)
        except (OSError, ValueError, KeyError, TypeError):
            pass
        for k in range(1, len(system.parts) + 1):
            path = artifacts / f"{prefix}{part_job(system, k)}" / part_record_name(k)
            try:
                parts[system.system, k] = read_part(path)
            except (OSError, ValueError, KeyError, TypeError):
                pass
    return worlds, parts


def week_line(worlds: Mapping[str, WorldRecord], parts: Mapping[tuple[str, int], PartRecord]) -> str:
    """What the week covered, for the report: S-4 sees no more people in a process than this."""
    out = []
    for name, world in worlds.items():
        most = max((one.people_in_one_process for (system, _), one in parts.items() if system == name), default=0)
        out.append(f"{name}: {len(world.people)} people, {world.days} days, at most {most} people per process, "
                   f"save {world.save_bytes / 1_000_000:.0f} MB")
    return "; ".join(out)


# ------------------------------------------------------------------------------------------ commands


def ready(system: SystemPlan, shard: str, handover: Path, out: Path, commit: str) -> int:
    part = shard_part(system, shard)
    try:
        if part:
            take_over(handover, system, part, commit)
    except (Missing, Refused) as error:
        verdict = "INCONCLUSIVE" if isinstance(error, Missing) else "FAIL"
        out.mkdir(parents=True, exist_ok=True)
        (out / "probe-memory-gate.txt").write_text(f"verdict {verdict}\n{error}\n", encoding="utf-8")
        print(f"[memory-gate] {verdict}: {error}", flush=True)
        return 1
    print(f"[memory-gate] {system.system} {shard}: ready", flush=True)
    return 0


def main(arguments: list[str]) -> int:
    if arguments == ["--self-test"]:
        return self_test()
    if len(arguments) == 5 and arguments[0] == "ready" and arguments[1::2] == ["--system", "--shard"]:
        return ready(PLAN.of(arguments[2]), arguments[4], HANDOVER, NIGHTLY, current_commit())
    print("usage: memory_gate.py ready --system NAME --shard world|K/N | --self-test", file=sys.stderr)
    return 2


# ------------------------------------------------------------------------------------------ self-test


SMALL = GatePlan(
    source="a-town", tiled_to=7, days=5, seed=3, frame=10, sample=2, limit_minutes=9, keep_days=1, overdue_after=4,
    running_at_most=1,
    systems=(
        SystemPlan("sea", "sea", "sea-1", ONE, (3, 2, 2), 3),
        SystemPlan("hill", "hill", "hill-1", PER_BLOCK, (1, 2), 4),
    ),
)
"""Another plan than the shipped one: other people, other parts, other days. What is written into the code fails on it."""
SMALL_BLOCKS = {"01": ["ada", "bo", "cy", "di"], "02": ["eli", "fay"], "03": ["gus"]}


def _digest(text: str) -> str:
    return hashlib.sha256(text.encode()).hexdigest()


def _small_week() -> tuple[dict[str, WorldRecord], dict[tuple[str, int], PartRecord]]:
    everyone = tuple(sorted(key for keys in SMALL_BLOCKS.values() for key in keys))
    worlds, parts = {}, {}
    for system in SMALL.systems:
        name = system.system
        worlds[name] = WorldRecord("c1", name, "a-town", "i", SMALL.seed, SMALL.days, _digest(f"save {name}"), 1, everyone)
        left, held = None, {}
        for k, people in enumerate(divided(system, SMALL_BLOCKS), start=1):
            held = {**(held if system.homes == ONE else {}), **{key: _digest(key) for key in people}}
            started, left = left, (_digest(f"{name} {k}") if system.homes == ONE else None)
            parts[name, k] = PartRecord("c1", name, k, len(system.parts), _digest(f"save {name}"), started, left, people,
                                        dict(held), tuple(set(people) & {"ada", "gus"}), 3)
    return worlds, parts


def _refusal(plan: SystemPlan, blocks: Mapping[str, Sequence[str]] = SMALL_BLOCKS) -> str:
    try:
        divided(plan, blocks)
    except Refused as error:
        return str(error)
    return ""


def _take(handover: Path, part: int, commit: str = "c1") -> str:
    try:
        take_over(handover, SMALL.of("sea"), part, commit)
    except (Missing, Refused) as error:
        return f"{type(error).__name__}: {error}"
    return "taken"


def _handed_on(root: Path) -> Path:
    """The save and the file of part 1 of `sea`, as its jobs hand them on."""
    worlds, parts = _small_week()
    (root / "save").mkdir(parents=True)
    (root / "memory-1").mkdir()
    (root / "save" / SAVE_FILE).write_text("save sea")
    (root / "memory-1" / MEMORY_FILE).write_text("sea 1")
    write_record(worlds["sea"], root / "save" / "world.json")
    write_record(parts["sea", 1], root / "memory-1" / "part.json")
    return root


def self_test() -> int:
    sea, hill = SMALL.systems
    worlds, parts = _small_week()

    def faults(changed: Mapping[tuple[str, int], PartRecord | None] | None = None, *,
               world: WorldRecord | None = None, commit: str = "c1") -> tuple[list[str], list[str]]:
        week = {key: one for key, one in {**parts, **(changed or {})}.items() if one is not None}
        return chain_faults(SMALL, commit, {**worlds, **({world.system: world} if world else {})}, week)

    second = parts["sea", 2]
    with tempfile.TemporaryDirectory(prefix="mineworld-memory-gate-") as tmp:
        whole = _handed_on(Path(tmp) / "whole")
        empty = Path(tmp) / "empty"
        no_file = _handed_on(Path(tmp) / "no-file")
        (no_file / "memory-1" / MEMORY_FILE).unlink()
        damaged = _handed_on(Path(tmp) / "damaged")
        (damaged / "save" / SAVE_FILE).write_text("save seA")
        other_file = _handed_on(Path(tmp) / "other-file")
        (other_file / "memory-1" / MEMORY_FILE).write_text("sea 9")

        def rewritten(name: str, **changes: object) -> Path:
            root = _handed_on(Path(tmp) / name)
            write_record(replace(parts["sea", 1], **changes), root / "memory-1" / "part.json")  # type: ignore[arg-type]
            return root

        taking = [
            ("what was handed on whole is taken", _take(whole, 2) == "taken"),
            ("part 1 needs the save alone", _take(no_file, 1) == "taken"),
            ("no save: the world job is named", _take(empty, 1) == f"Missing: not run: {LAYER}-sea-world handed on no save"),
            ("no file: the part before is named", _take(no_file, 2) == f"Missing: not run: {LAYER}-sea-1 passed on no file"),
            ("another commit is refused", "Refused: the save was refused: its commit" in _take(whole, 1, "c2")),
            ("a damaged save is refused", "the save was refused: its SHA-256" in _take(damaged, 1)),
            ("a damaged file is refused", "the file of part 1 was refused: its SHA-256" in _take(other_file, 2)),
            ("a file of another commit is refused", "part 1 was refused: its commit" in _take(rewritten("a", commit="c0"), 2)),
            ("a file of another save is refused", "part 1 was refused: its save" in _take(rewritten("b", save_sha256="0"), 2)),
            ("a file of another part is refused", "part 1 was refused: its part is 2/3" in _take(rewritten("c", part=2), 2)),
            ("a file of another division is refused", "its part is 1/4, not 1/3" in _take(rewritten("d", parts=4), 2)),
        ]
        with open(os.devnull, "w", encoding="utf-8") as quiet:
            stdout, sys.stdout = sys.stdout, quiet
            try:
                codes = [ready(sea, "2/3", root, Path(tmp) / f"out-{n}", "c1") for n, root in enumerate((whole, no_file, damaged))]
            finally:
                sys.stdout = stdout
        probes = [path.read_text().splitlines()[0] if path.is_file() else "" for path in
                  (Path(tmp) / f"out-{n}" / "probe-memory-gate.txt" for n in range(3))]
        artifacts = Path(tmp) / "artifacts"
        for name, one in worlds.items():
            write_record(one, artifacts / f"weekly-{LAYER}-{name}-world" / world_record_name())
        for (name, k), one in parts.items():
            write_record(one, artifacts / f"weekly-{LAYER}-{name}-{k}" / part_record_name(k))
        read = read_week(artifacts, SMALL)

    def wrong(changed: Mapping[tuple[str, int], PartRecord | None], text: str) -> bool:
        return any(text in line for line in faults(changed)[0])

    cases = [
        *taking,
        ("ready: 0 when whole, 1 with INCONCLUSIVE when nothing came, 1 with FAIL when damaged",
         codes == [0, 1, 1] and probes == ["", "verdict INCONCLUSIVE", "verdict FAIL"]),
        ("people are divided in key order",
         divided(sea, SMALL_BLOCKS) == (("ada", "bo", "cy"), ("di", "eli"), ("fay", "gus"))),
        ("blocks are divided whole", divided(hill, SMALL_BLOCKS) == (("ada", "bo", "cy", "di"), ("eli", "fay", "gus"))),
        ("parts that leave somebody out are refused", "hold 5 people, the world has 7" in _refusal(replace(sea, parts=(3, 2)))),
        ("parts for more than the world are refused", "hold 4 blocks" in _refusal(replace(hill, parts=(2, 2)))),
        ("an empty part is refused", bool(_refusal(replace(sea, parts=(3, 4, 0), people_at_most=9)))),
        ("a part above what one process may absorb is refused", "the plan allows 2" in _refusal(replace(sea, people_at_most=2))),
        ("a block above what one process may absorb is refused", "the plan allows 3" in _refusal(replace(hill, people_at_most=3))),
        ("the jobs follow the plan", jobs(SMALL) == tuple(f"{LAYER}-{one}" for one in
                                                          ("sea-world", "sea-1", "sea-2", "sea-3", "hill-world", "hill-1", "hill-2"))),
        ("the shards follow the plan", shards(hill) == ("world", "1/2", "2/2") and shard_part(hill, "2/2") == 2),
        ("a whole week has no fault", faults() == ([], [])),
        ("a week is read back as it was written", read == (worlds, parts)),
        ("a missing part is unknown, not wrong", faults({("sea", 2): None}) == ([], ["sea: no record of part 2"])),
        ("a missing world is unknown", chain_faults(SMALL, "c1", {"sea": worlds["sea"]}, parts)[1] == ["hill: no record of the world"]),
        ("another commit is wrong", len(faults(commit="c2")[0]) == 7),
        ("another save is wrong", wrong({("hill", 2): replace(parts["hill", 2], save_sha256="0")}, "read another save")),
        ("a file of another attempt is wrong", wrong({("sea", 2): replace(second, started_from="0")}, "did not start from the file")),
        ("a part that started from nothing is wrong", wrong({("sea", 2): replace(second, started_from=None)}, "did not start")),
        ("part 1 that started from a file is wrong", wrong({("sea", 1): replace(parts["sea", 1], started_from="0")}, "part 1 started")),
        ("somebody changed by a later part is wrong",
         wrong({("sea", 2): replace(second, digests={**second.digests, "bo": "0"})}, "part 2 does not hold bo")),
        ("somebody missing is wrong", wrong({("sea", 3): replace(parts["sea", 3], absorbed=("fay",))}, "nobody absorbed gus")),
        ("somebody counted twice is wrong", wrong({("sea", 2): replace(second, absorbed=("cy", "di", "eli"))}, "more than once: cy")),
        ("a stranger is wrong", wrong({("sea", 2): replace(second, absorbed=(*second.absorbed, "zed"))}, "not of this world: zed")),
        ("too many people in one process is wrong", wrong({("sea", 2): replace(second, people_in_one_process=4)}, "the plan allows 3")),
        ("somebody not rebuilt is wrong", wrong({("sea", 1): replace(parts["sea", 1], rebuilt=())}, "1 people were rebuilt")),
        ("another number of days is wrong", "ran 4 days" in faults(world=replace(worlds["sea"], days=4))[0][0]),
        ("systems with other people are wrong",
         "the systems did not run a world with the same people" in faults(world=replace(worlds["sea"], people=("ada",)))[0]),
        ("the report's line counts from the records", "sea: 7 people, 5 days, at most 3 people per process" in week_line(worlds, parts)),
        ("the shipped plan has each system once", len({one.system for one in PLAN.systems}) == len(PLAN.systems)
         == len({one.platform for one in PLAN.systems})),
        ("on the shipped plan no part of one file is above the most people",
         all(max(one.parts) <= one.people_at_most for one in PLAN.systems if one.homes == ONE)),
    ]
    failed = [name for name, held in cases if not held]
    for name in failed:
        print(f"memory_gate self-test FAILED: {name}")
    print(f"memory_gate self-test: {len(cases) - len(failed)} of {len(cases)} cases hold")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
