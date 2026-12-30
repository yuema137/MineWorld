"""The memory scale harness (pr-s28g-scale-gates.md §5.3): a world run for many days, each person's perceived
facts streamed from `mineworld perceived` into the shipped memory code, and the cost formulas checked (§5.5).

The run is real: `mineworld run`, `mineworld perceived … --json` read through a pipe (never a file of facts), the
stack and retention resolved from `mineworld decisions --json`, `absorb` into `MemoryHome`s opened with
`MemoryConfig()`'s page cache. Each group of people (one home) is absorbed in its own `spawn`ed worker process, so
its peak RSS is its own and never the test process's (F-S28g-8).

`check(...)` holds every S-n of §5.5 in one place and returns each violation as text; the gates assert it is
empty, and the per-PR smoke test shows each message fires on a planted violation. No model is called anywhere.

A run has two stages (`ARC-430`): `run_world` writes the save and `absorb_part` absorbs one part of the people from it.
`run_scale` calls both in one process, for everybody. The 100-person gate runs them as separate jobs, whose plan and
hand-overs are `scripts/memory_gate.py`'s.
"""

from __future__ import annotations

import asyncio
import hashlib
import re
import shutil
import subprocess
import sys
import time
from collections import Counter
from collections.abc import Iterable, Iterator, Mapping, Sequence
from collections.abc import Set as AbstractSet
from concurrent.futures import ProcessPoolExecutor
from dataclasses import dataclass, field, replace
from itertools import chain
from multiprocessing import get_context
from pathlib import Path
from typing import Literal, cast

import yaml
from binary import REPOSITORY, binary
from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId, WorldInstanceId
from retention_stream import draw
from scale_losses import Losses, Perceived
from scale_relations import home_share, private_bytes, shareable_bytes, windows

from mineworld_cognition.controller.assignment import ResolvedDecisions
from mineworld_cognition.forgetting.consolidate import ConsolidateParameters
from mineworld_cognition.memory.config import MemoryConfig
from mineworld_cognition.memory.explain import ExplanationKind, explain
from mineworld_cognition.memory.home import MemoryHome, SeatView
from mineworld_cognition.memory.records import StoreIdentity
from mineworld_cognition.memory.retention.absorb import absorb
from mineworld_cognition.memory.retention.bound import StoreBounds
from mineworld_cognition.memory.retention.registry import PolicyRegistry
from mineworld_cognition.memory.retention.selection import MemoryPolicyChoice, resolve
from mineworld_cognition.memory.scopes.anchored import AnchoredParameters
from mineworld_cognition.memory.scopes.host import recall
from mineworld_cognition.memory.scopes.interface import RecallQuery
from mineworld_cognition.memory.scopes.registry import ScopeRegistry
from mineworld_cognition.memory.scopes.stack import PERSON, MemoryStack, resolve_stack

MIB = 1_048_576
DAY = 86_400
REBUILD_FRAME = 256
CONTINUITY_FROM_DAY = 8
EXPLAINED_IDS = 1_000
EXPLAINED: frozenset[ExplanationKind] = frozenset(
    {"held", "merged", "forgotten", "forgotten-below-watermark"}
)
"""S-9's sound answers for an id that the seat perceived and absorbed. Any other is a defect of memory, above all
`incoherent`: no record, episode, chapter or forgotten range accounts for it. S-9 does not see every lost record: one
that is gone while its episode survives reads `merged`, and one below the watermark reads forgotten."""
SAMPLE_SEED = 7
FILE_SLACK = 8 * MIB
SHARED_STATE = 0.70
"""AS28-12' (a) (step-28 §15.1, operator 2026-12-06): the shareable part's physical bytes at most 0.70 of what the
seats would store alone. A measured bound with a margin, as `K_FILE` is: the largest measured value, 0.577 at
100 days, x 1.2. Complete loss of sharing reads about 1.12."""
PLATEAU = 1.5
"""AS28-12' (b): each seat's private bytes at the end at most 1.5 x at `plateau_day`. Steady state reads about
1.08; a retention that consolidates nothing reads about 3; `consolidate`'s chapters stay under it at any age
while `l2_years` is 5 (§15.1.3)."""
K_FILE = 3.95
"""S-3's factor (QS28g-3): the largest measured `file_bytes / physical` plus 25 %, rounded up to 0.05. Until the
first nightly measures it (C4, INCONCLUSIVE at implementation), FG-b2's 3.13 (G-9) times 1.25 = 3.9125, so 3.95. The
timings file records the measured ratio each night, so the factor is recalibrated from evidence, never guessed."""
DECISIONS = Path(__file__).resolve().parent / "fixtures" / "scale.decisions.yaml"
RUN_TIMEOUT_S = 6 * 3600

type Homes = Literal["one", "per-block"]


@dataclass(frozen=True)
class ScaleSpec:
    world: Path
    days: int
    seed: int
    frame: int
    homes: Homes
    workers: int
    sample: int
    """Seats rebuilt alone and compared (S-5)."""
    continuity: bool
    """C-7 / C-8 recall points (S-8, S-9): the café only."""
    steady: bool = False
    """AS28-12' (a) and (c) (S-7a, S-7c): the café only."""
    plateau_day: int | None = None
    """AS28-12' (b) (S-7b): the day, counted from each seat's first fact, its private bytes are measured at."""
    anchors_max: int | None = None
    """A smaller limit on known places and things than the fixture's, so that S-6 sees the limit at work;
    which row goes is `test_scope_tables.py`'s."""
    window_checks: bool = False
    """The probe's R-W0 and R-W1 (S-7w, step-28 §15.1.6): `consolidate` only."""
    keys: frozenset[str] | None = None
    """The people this process absorbs, by key; None for everybody. Who they are is `memory_gate.divided`'s."""


@dataclass(frozen=True)
class SeatResult:
    seat: str
    facts: int
    passes: int
    largest_size: int
    """The largest `view.size()` after any absorb call."""
    largest_after_pass: int
    """The largest `PassReport.bytes_after` of any pass."""
    size: int
    dump_sha256: str | None
    """Sampled seats only."""
    l2_empty_days: tuple[int, ...] = ()
    most_met_in_l3: bool | None = None
    l2_days_asked: int = 0
    """The days on which S-8 looked at the L2 section."""
    losses: Losses | None = None
    """S-9b (`scale_losses`): followed seats, and every seat of the probe."""
    explained_as: Mapping[str, int] | None = None
    """How many of the drawn ids `explain` gave each class (S-9); followed seats only."""
    shareable: int = 0
    """`l0` + `l0_who` bytes at the end (AS28-12' (a))."""
    private_at_plateau: int | None = None
    private_end: int = 0
    fact_days: tuple[int, ...] = ()
    """The world days on which the seat absorbed at least one fact, ascending (AS28-12' (c))."""
    day_passes: tuple[int, ...] = ()
    """The day of every daily pass, in order: one per fact day after the first (c)."""
    rw0_covered: int | None = None
    rw0_broken: int = 0
    rw1_covered: int | None = None
    rw1_broken: int = 0


@dataclass(frozen=True)
class HomeResult:
    path: str
    seats: tuple[SeatResult, ...]
    physical: int
    logical: int
    file_bytes: int
    peak_rss: int
    anchor_rows_max: int
    anchors_max: int
    places_met_max: int
    """The most different places one seat's facts happened in. S-6 saw the limit at work only if it is larger than
    `anchors_max`."""
    wall: dict[str, float] = field(default_factory=dict[str, float])
    shared_physical: int = 0
    """The `fact`, `access` and `fact_who` lines' bytes (AS28-12' (a))."""
    distinct_held: int = 0
    held_copies: int = 0
    in_file: int = 0
    """How many people the file holds: more than `seats` where an earlier part began it (S-2)."""
    digests: dict[str, str] = field(default_factory=dict[str, str])
    """Everybody in the file, with the sha256 of their canonical text, taken right after that person."""
    changed: tuple[str, ...] = ()
    """Those whose text at the end is another: somebody absorbed later changed it (S-10)."""
    peaks: tuple[tuple[str, int], ...] = ()
    """This process's peak memory after each person it absorbed."""


@dataclass(frozen=True)
class Begun:
    """A file that an earlier part left, and who is in it."""

    path: Path
    digests: Mapping[str, str]


@dataclass(frozen=True)
class RanWorld:
    """What the first stage leaves."""

    save: Path
    instance: WorldInstanceId


@dataclass(frozen=True)
class Person:
    key: EntityKey
    name: str


@dataclass(frozen=True)
class ScaleRun:
    spec: ScaleSpec
    homes: tuple[HomeResult, ...]
    rebuilt: dict[str, str]
    """Sampled seat → sha256 of its view rebuilt alone."""
    bounds: StoreBounds
    page_cache_kib: int
    wall: dict[str, float]
    people: int
    """How many people this process was to absorb: S-0 asks that each was."""
    sample: int | None = None
    """How many of them were to be rebuilt alone (S-5); None where they are everybody, so that the spec says it."""


# ── The binary ──────────────────────────────────────────────────────────────────────────────────


def _mineworld(*arguments: str | Path) -> str:
    result = subprocess.run(
        [str(binary()), *(str(one) for one in arguments)],
        cwd=REPOSITORY,
        capture_output=True,
        encoding="utf-8",
        timeout=RUN_TIMEOUT_S,
        check=False,
    )
    if result.returncode != 0:
        raise RuntimeError(
            f"mineworld {' '.join(map(str, arguments))} exited {result.returncode}: {result.stderr}"
        )
    return result.stdout


TILER = REPOSITORY / "tools" / "worldgen" / "tile.py"


def tiled_world(source: Path, people: int, out: Path) -> Path:
    """`source` tiled to `people` with the committed tiler (pr-s28g §5.2) into `out/<id>`: generated at use,
    never committed (QS28g-4). Names stay unique per block; the single station hall is dropped (QS28g-1)."""
    world = out / f"{source.name}-{people}"
    subprocess.run(
        [
            sys.executable,
            str(TILER),
            "--source",
            str(source),
            "--people",
            str(people),
            "--id",
            world.name,
            "--out",
            str(world),
            "--unique",
            "name",
            "--drop",
            "settlement",
        ],
        cwd=REPOSITORY,
        check=True,
        timeout=600,
    )
    return world


PACE_S = 900
"""`mineworld run`'s default `--pace` (`tools/cli/src/run.rs` `PACE`), passed explicitly. The run consults each
in-process seat on its lattice only, so it takes up to `pace - 1` seats (`ARC-341` note of 2026-12-13, `ARC-391`)."""


def seat_count(world: Path) -> int:
    manifest = cast(
        dict[str, object], yaml.safe_load((world / "world.yaml").read_text(encoding="utf-8"))
    )
    seats: object = manifest.get("seats") or []
    assert isinstance(seats, list)
    return len(cast(list[object], seats))


def run_world(spec: ScaleSpec, scratch: Path) -> Path:
    """The first stage: the world for its days. Nothing has opened the save it returns."""
    save = scratch / "save"
    assert seat_count(spec.world) < PACE_S, "a run takes at most pace - 1 seats"
    _mineworld(
        "run",
        spec.world,
        "--headless",
        "--seed",
        str(spec.seed),
        "--days",
        str(spec.days),
        "--pace",
        str(PACE_S),
        "--save",
        save,
    )
    return save


def instance_of(save: Path) -> WorldInstanceId:
    found = re.search(r"instance ([0-9a-f]{32})", _mineworld("inspect", save))
    assert found is not None, "mineworld inspect printed no world instance"
    return WorldInstanceId(found.group(1))


def people(world: Path) -> list[Person]:
    """Every person of the world, in key order, with the name their file gives (the `named` fact's name)."""
    out: list[Person] = []
    for path in sorted((world / "people").glob("*.yaml")):
        data = cast(dict[str, object], yaml.safe_load(path.read_text(encoding="utf-8")))
        out.append(Person(EntityKey(path.stem), str(data.get("name", ""))))
    return out


def memory_choice(world: Path, anchors_max: int | None = None) -> MemoryPolicyChoice:
    """The fixture's `memory.default`, read through `mineworld decisions --json` and the controller's document
    model. Every person gets it, seats or not: memory is the controller's, and every person perceives.
    `anchors_max` replaces the limit of every scope but `person`, which has none."""
    document = ResolvedDecisions.model_validate_json(
        _mineworld("decisions", world, "--decisions", DECISIONS, "--json")
    )
    choices = {
        entry.memory.model_dump_json() for entry in document.seats if entry.memory is not None
    }
    assert len(choices) == 1, (
        f"the scale fixture gives every seat one memory choice, not {len(choices)}"
    )
    choice = MemoryPolicyChoice.model_validate_json(choices.pop())
    if anchors_max is None:
        return choice
    scopes = tuple(
        one
        if one.id == PERSON
        else one.model_copy(update={"parameters": {**one.parameters, "anchors_max": anchors_max}})
        for one in choice.scopes or ()
    )
    return choice.model_copy(update={"scopes": scopes})


def frames(
    world: Path,
    save: Path,
    person: EntityKey,
    size: int,
    split_days: bool,
    split_at: int | None = None,
) -> Iterator[list[PerceivedEvent]]:
    """The person's perceived facts in frames of `size`, read from the binary's pipe. With `split_days`, a frame
    also ends at each first fact of a new day (that fact included), where a day's pass runs; with `split_at`, at
    the first fact of that day counted from the first fact's (the plateau point, AS28-12' (b)). Frames never
    change memory (I-5), only where a measurement can be taken."""
    command = [
        str(binary()),
        "perceived",
        str(world),
        "--save",
        str(save),
        "--person",
        str(person),
        "--json",
    ]
    with subprocess.Popen(
        command, cwd=REPOSITORY, stdout=subprocess.PIPE, encoding="utf-8"
    ) as process:
        assert process.stdout is not None
        frame: list[PerceivedEvent] = []
        day: int | None = None
        first_day: int | None = None
        for text in process.stdout:
            if not text.strip():
                continue
            one = PerceivedEvent.model_validate_json(text)
            frame.append(one)
            new_day = day is not None and one.at // DAY > day
            day = one.at // DAY
            if first_day is None:
                first_day = day
            at_mark = split_at is not None and new_day and day - first_day == split_at
            if len(frame) >= size or (split_days and new_day) or at_mark:
                yield frame
                frame = []
        if frame:
            yield frame
        if process.wait() != 0:
            raise RuntimeError(f"mineworld perceived --person {person} exited {process.returncode}")


def _named(one: PerceivedEvent) -> tuple[EntityId, str] | None:
    if one.event_type != "named":
        return None
    body = one.payload.payload
    if not isinstance(body, dict):
        return None
    who = body.get("person")
    name = body.get("name")
    if not isinstance(who, dict) or not isinstance(name, str):
        return None
    entity = who.get("entity")
    return (EntityId(entity), name) if isinstance(entity, str) else None


# ── One group, in a worker ──────────────────────────────────────────────────────────────────────


def peak_rss_bytes() -> int:
    """This process's peak resident set, per OS."""
    if sys.platform == "win32":
        import ctypes
        from ctypes import wintypes

        class Counters(ctypes.Structure):
            _fields_ = [
                ("cb", wintypes.DWORD),
                ("PageFaultCount", wintypes.DWORD),
                ("PeakWorkingSetSize", ctypes.c_size_t),
                ("WorkingSetSize", ctypes.c_size_t),
                ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
                ("QuotaPagedPoolUsage", ctypes.c_size_t),
                ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
                ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
                ("PagefileUsage", ctypes.c_size_t),
                ("PeakPagefileUsage", ctypes.c_size_t),
            ]

        counters = Counters()
        counters.cb = ctypes.sizeof(Counters)
        psapi = ctypes.WinDLL("psapi", use_last_error=True)
        kernel = ctypes.WinDLL("kernel32")
        kernel.GetCurrentProcess.restype = wintypes.HANDLE
        # Without argtypes, ctypes converts the pseudo-handle (-1 as an unsigned 64-bit HANDLE) as a C int and
        # raises "int too long to convert" (windows-2025, run 46386342390).
        psapi.GetProcessMemoryInfo.argtypes = [
            wintypes.HANDLE,
            ctypes.POINTER(Counters),
            wintypes.DWORD,
        ]
        psapi.GetProcessMemoryInfo.restype = wintypes.BOOL
        if not psapi.GetProcessMemoryInfo(
            kernel.GetCurrentProcess(), ctypes.byref(counters), counters.cb
        ):
            raise ctypes.WinError(ctypes.get_last_error())
        return int(counters.PeakWorkingSetSize)
    if sys.platform == "linux":
        # Not `ru_maxrss`: Linux carries the parent's high-water mark into a child across `exec`
        # (`exec_mmap` folds the old mm's peak into the signal's `maxrss`), and `spawn` starts the
        # worker with vfork + exec from the pytest process, so `ru_maxrss` reads the parent's peak.
        # `VmHWM` is this process's own mm only, which is what S-4 bounds (F-S28g-8, D-g-10).
        for line in Path("/proc/self/status").read_text(encoding="ascii").splitlines():
            if line.startswith("VmHWM:"):
                return int(line.split()[1]) * 1024
        raise RuntimeError("/proc/self/status has no VmHWM line")
    import resource

    return resource.getrusage(resource.RUSAGE_SELF).ru_maxrss


@dataclass(frozen=True)
class GroupJob:
    spec: ScaleSpec
    save: Path
    instance: WorldInstanceId
    group: tuple[Person, ...]
    home_path: Path
    sampled: frozenset[str]
    choice: MemoryPolicyChoice
    begun: Begun | None = None


def _anchor_rows(home: MemoryHome, view: SeatView) -> int:
    rows = 0
    for (table,) in home.connection.execute(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name LIKE '%\\_known' ESCAPE '\\'"
    ).fetchall():
        (count,) = home.connection.execute(
            f"SELECT count(*) FROM {table} WHERE seat = ?", (view.seat_id,)
        ).fetchone()
        rows = max(rows, int(count))
    return rows


def _anchors_max(stack: MemoryStack) -> int:
    caps = [
        bound.parameters.anchors_max
        for bound in stack.scopes
        if isinstance(bound.parameters, AnchoredParameters)
    ]
    return min(caps) if caps else 0


def _file_bytes(path: Path) -> int:
    return sum(
        candidate.stat().st_size
        for candidate in (
            path,
            path.with_name(path.name + "-wal"),
            path.with_name(path.name + "-journal"),
        )
        if candidate.exists()
    )


def _identity(
    instance: WorldInstanceId, person: Person, stream: Iterator[list[PerceivedEvent]]
) -> tuple[StoreIdentity, list[list[PerceivedEvent]]]:
    """The person's entity, from the `named` fact whose name is theirs: frames are read until it appears."""
    held: list[list[PerceivedEvent]] = []
    for frame in stream:
        held.append(frame)
        for one in frame:
            found = _named(one)
            if found is not None and found[1] == person.name:
                return StoreIdentity(
                    world_instance=instance, seat=person.key, self_entity=found[0]
                ), held
    raise AssertionError(f"{person.key}: no `named` fact names {person.name!r}")


def _counterpart(facts: Counter[EntityId], me: EntityId) -> EntityId | None:
    del facts[me]
    return facts.most_common(1)[0][0] if facts else None


def explained_as(
    view: SeatView, drawn: Iterable[EventId], perceived: AbstractSet[EventId]
) -> dict[str, int]:
    """How many of the drawn ids this seat's memory gives each class."""
    return dict(Counter(explain(view, event, perceived).kind for event in drawn))


def absorb_group(job: GroupJob) -> HomeResult:
    """Every person of the group, seat-major in key order, into one home (runs in a worker)."""
    spec = job.spec
    started = time.monotonic()
    page_cache_kib = MemoryConfig().page_cache_kib
    loop = asyncio.new_event_loop()
    results: list[SeatResult] = []
    wall: dict[str, float] = {}
    job.home_path.parent.mkdir(parents=True, exist_ok=True)
    digests: dict[str, str] = {}
    peaks: list[tuple[str, int]] = []
    if job.begun is not None:
        shutil.copyfile(job.begun.path, job.home_path)
        digests.update(job.begun.digests)
    anchor_rows = 0
    anchors_max = 0
    places_met = 0
    try:
        with MemoryHome.open(job.home_path, job.instance, page_cache_kib=page_cache_kib) as home:
            for person in sorted(job.group, key=lambda one: one.key):
                retention = resolve(job.choice, PolicyRegistry.installed(), seat=person.key)
                stack = resolve_stack(job.choice, ScopeRegistry.installed(), seat=person.key)
                anchors_max = _anchors_max(stack)
                sampled = str(person.key) in job.sampled
                watched = sampled and spec.continuity
                stream = frames(
                    spec.world,
                    job.save,
                    person.key,
                    spec.frame,
                    split_days=watched,
                    split_at=spec.plateau_day,
                )
                identity, first = _identity(job.instance, person, stream)
                view = home.seat(identity)
                home.bind_scopes(view, stack)
                facts = passes = largest = after = 0
                empty_days: list[int] = []
                met: Counter[EntityId] = Counter()
                names: dict[EntityId, str] = {}
                """The C-8 oracle's names: from the `named` facts this seat perceived, never from memory."""
                parameters = (
                    ConsolidateParameters.model_validate(job.choice.parameters)
                    if job.choice.policy == "consolidate"
                    else None
                )
                perceived = (
                    Perceived(identity.self_entity, parameters)
                    if parameters is not None and (watched or spec.window_checks)
                    else None
                )
                l2_days_asked = 0
                fact_days: set[int] = set()
                places: set[EntityId] = set()
                day_passes: list[int] = []
                private_at_plateau: int | None = None
                for frame in chain(first, stream):
                    began = time.monotonic()
                    report = loop.run_until_complete(absorb(view, frame, frame[-1].id, retention))
                    wall["absorb"] = wall.get("absorb", 0.0) + time.monotonic() - began
                    facts += len(frame)
                    passes += len(report.passes)
                    fact_days.update(one.at // DAY for one in frame)
                    places.update(one.place.entity for one in frame if one.place is not None)
                    day_passes.extend(one.day for one in report.passes if one.cause == "day")
                    if (
                        spec.plateau_day is not None
                        and private_at_plateau is None
                        and frame[-1].at // DAY - min(fact_days) >= spec.plateau_day
                    ):
                        private_at_plateau = private_bytes(view)
                    largest = max(largest, view.size())
                    after = max([after, *(one.bytes_after for one in report.passes)])
                    if perceived is not None:
                        perceived.add(frame)
                        for one in report.passes:
                            perceived.passed(one.trigger, one.forced)
                    if watched:
                        for one in frame:
                            met.update(set(one.participants) | set(one.subjects))
                            found = _named(one)
                            if found is not None:
                                names[found[0]] = found[1]
                        last = frame[-1]
                        day = last.at // DAY
                        if (
                            len(frame) > 1
                            and frame[-2].at // DAY < day
                            and day >= CONTINUITY_FROM_DAY
                        ):
                            l2_days_asked += 1
                            section = recall(
                                view, stack, RecallQuery(at=last.at), on_defect="raise"
                            ).section
                            if not any(line.level == "L2" for line in section.lines):
                                empty_days.append(day)
                most_met_in_l3: bool | None = None
                explained: dict[str, int] | None = None
                if watched and perceived is not None:
                    most = _counterpart(met, identity.self_entity)
                    section = recall(
                        view, stack, RecallQuery(at=spec.days * DAY), on_defect="raise"
                    ).section
                    name = names.get(most, "") if most is not None else ""
                    most_met_in_l3 = bool(name) and any(
                        line.level == "L3" and name in line.text for line in section.lines
                    )
                    ids = perceived.ids
                    drawn = (
                        [
                            EventId(str(ids[draw(SAMPLE_SEED, n, 3) % len(ids)]))
                            for n in range(EXPLAINED_IDS)
                        ]
                        if ids
                        else []
                    )
                    explained = explained_as(view, drawn, frozenset(drawn))
                # Before the next person begins, so that S-10 also sees a change within this process.
                digest = hashlib.sha256(view.dump()).hexdigest()
                digests[str(person.key)] = digest
                found = (
                    windows(
                        view,
                        day_passes[-1] * DAY,
                        parameters,
                    )
                    if spec.window_checks and parameters is not None and day_passes
                    else None
                )
                results.append(
                    SeatResult(
                        seat=str(person.key),
                        facts=facts,
                        passes=passes,
                        largest_size=largest,
                        largest_after_pass=after,
                        size=view.size(),
                        dump_sha256=digest if sampled else None,
                        l2_empty_days=tuple(empty_days),
                        most_met_in_l3=most_met_in_l3,
                        l2_days_asked=l2_days_asked,
                        losses=None if perceived is None else perceived.losses(view),
                        explained_as=explained,
                        shareable=shareable_bytes(view),
                        private_at_plateau=private_at_plateau,
                        private_end=private_bytes(view),
                        fact_days=tuple(sorted(fact_days)),
                        day_passes=tuple(day_passes),
                        rw0_covered=None if found is None else found.rw0_covered,
                        rw0_broken=0 if found is None else found.rw0_broken,
                        rw1_covered=None if found is None else found.rw1_covered,
                        rw1_broken=0 if found is None else found.rw1_broken,
                    )
                )
                anchor_rows = max(anchor_rows, _anchor_rows(home, view))
                places_met = max(places_met, len(places))
                peaks.append((str(person.key), peak_rss_bytes()))
                print(
                    f"[scale] {len(peaks)} of {len(job.group)}: {person.key}, {facts} facts, "
                    f"peak memory {peaks[-1][1]} B, {time.monotonic() - started:.0f} s",
                    flush=True,
                )
            home.reclaim()
            began = time.monotonic()
            physical = sum(len(text.encode("utf-8")) + 1 for text in home.dump_lines())
            wall["dump"] = time.monotonic() - began
            logical = sum(home.view_of(key).size() for key in home.seats())
            in_file = len(home.seats())
            changed = tuple(
                key
                for key, digest in sorted(digests.items())
                if hashlib.sha256(home.view_of(EntityKey(key)).dump()).hexdigest() != digest
            )
            share = home_share(home)
    finally:
        loop.close()
    wall["group"] = time.monotonic() - started
    return HomeResult(
        path=str(job.home_path),
        seats=tuple(results),
        physical=physical,
        logical=logical,
        file_bytes=_file_bytes(job.home_path),
        peak_rss=peak_rss_bytes(),
        anchor_rows_max=anchor_rows,
        anchors_max=anchors_max,
        places_met_max=places_met,
        wall=dict(wall),
        shared_physical=share.shared_physical,
        distinct_held=share.distinct_held,
        held_copies=share.held_copies,
        in_file=in_file,
        digests=digests,
        changed=changed,
        peaks=tuple(peaks),
    )


@dataclass(frozen=True)
class RebuildJob:
    spec: ScaleSpec
    save: Path
    instance: WorldInstanceId
    person: Person
    path: Path
    choice: MemoryPolicyChoice


def rebuild_alone(job: RebuildJob) -> str:
    """The seat rebuilt alone in a fresh one-seat home from a null cursor, frames of 256: its view's sha256."""
    loop = asyncio.new_event_loop()
    try:
        with MemoryHome.open(
            job.path, job.instance, page_cache_kib=MemoryConfig().page_cache_kib
        ) as home:
            retention = resolve(job.choice, PolicyRegistry.installed(), seat=job.person.key)
            stack = resolve_stack(job.choice, ScopeRegistry.installed(), seat=job.person.key)
            stream = frames(
                job.spec.world, job.save, job.person.key, REBUILD_FRAME, split_days=False
            )
            identity, first = _identity(job.instance, job.person, stream)
            view = home.seat(identity)
            home.bind_scopes(view, stack)
            for frame in (*first, *stream):
                loop.run_until_complete(absorb(view, frame, frame[-1].id, retention))
            return hashlib.sha256(view.dump()).hexdigest()
    finally:
        loop.close()


# ── The whole run ───────────────────────────────────────────────────────────────────────────────


def _block(key: EntityKey) -> str:
    found = re.search(r"-(\d\d)$", str(key))
    return found.group(1) if found else "01"


def groups(spec: ScaleSpec, everyone: Sequence[Person]) -> dict[str, tuple[Person, ...]]:
    if spec.homes == "one":
        return {"memory": tuple(everyone)}
    out: dict[str, list[Person]] = {}
    for person in everyone:
        out.setdefault(f"block-{_block(person.key)}", []).append(person)
    return {name: tuple(members) for name, members in sorted(out.items())}


def sampled_seats(everyone: Sequence[Person], count: int) -> list[str]:
    """`count` keys drawn with SplitMix64 (seed 7) over the sorted keys, without repeats."""
    keys = sorted(str(one.key) for one in everyone)
    chosen: list[str] = []
    n = 0
    while len(chosen) < min(count, len(keys)):
        key = keys[draw(SAMPLE_SEED, n, 5) % len(keys)]
        if key not in chosen:
            chosen.append(key)
        n += 1
    return chosen


def blocks(everyone: Sequence[Person]) -> dict[str, list[str]]:
    """The world's own division, for `memory_gate.divided`: each block's name and its people's keys."""
    out: dict[str, list[str]] = {}
    for person in everyone:
        out.setdefault(_block(person.key), []).append(str(person.key))
    return out


def run_scale(spec: ScaleSpec, scratch: Path) -> ScaleRun:
    """Both stages in one process."""
    began = time.monotonic()
    save = run_world(spec, scratch)
    ran = time.monotonic() - began
    run = absorb_part(spec, RanWorld(save, instance_of(save)), scratch)
    return replace(run, wall={"run": ran, **run.wall})


def absorb_part(
    spec: ScaleSpec, world: RanWorld, scratch: Path, begun: Begun | None = None
) -> ScaleRun:
    """The second stage: `spec.keys` absorbed from the save, into the file `begun` where a part before this one left
    it, and the sampled among them rebuilt alone. The sample is drawn over the whole world, so it is the same people
    however the world is divided."""
    assert begun is None or spec.homes == "one", "only one file for everybody is passed on"
    wall: dict[str, float] = {}
    save, instance = world.save, world.instance
    whole = people(spec.world)
    everyone = [one for one in whole if spec.keys is None or str(one.key) in spec.keys]
    choice = memory_choice(spec.world, spec.anchors_max)
    bounds = resolve(choice, PolicyRegistry.installed()).bounds
    mine = {str(one.key) for one in everyone}
    sampled = [key for key in sampled_seats(whole, spec.sample) if key in mine]
    store = scratch / "store" / str(instance)
    jobs = [
        GroupJob(
            spec,
            save,
            instance,
            members,
            store / f"{name}.sqlite",
            frozenset(sampled),
            choice,
            begun,
        )
        for name, members in groups(spec, everyone).items()
    ]
    by_key = {str(one.key): one for one in everyone}
    rebuilds = [
        RebuildJob(
            spec,
            save,
            instance,
            by_key[key],
            scratch / "alone" / str(instance) / f"{key}.sqlite",
            choice,
        )
        for key in sorted(sampled, reverse=True)
    ]
    (scratch / "alone" / str(instance)).mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor(
        # One task per worker: a reused worker's peak would include the group it absorbed before.
        max_workers=max(1, spec.workers),
        mp_context=get_context("spawn"),
        max_tasks_per_child=1,
    ) as pool:
        began = time.monotonic()
        homes = tuple(pool.map(absorb_group, jobs))
        wall["absorb"] = time.monotonic() - began
        began = time.monotonic()
        rebuilt = dict(
            zip(
                (job.person.key for job in rebuilds), pool.map(rebuild_alone, rebuilds), strict=True
            )
        )
        wall["rebuild"] = time.monotonic() - began
    return ScaleRun(
        spec,
        homes,
        {str(k): v for k, v in rebuilt.items()},
        bounds,
        MemoryConfig().page_cache_kib,
        wall,
        len(everyone),
        None if spec.keys is None else len(sampled),
    )
