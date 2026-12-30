"""The foot-grounding judge: every planted foot of every body on the ground under it (PR S36-P4 commit 3).

`clients/3d-spike/tools/feet_course.gd` walks every body the 3D client draws over a seeded course (a flat
stretch, a kerb up and down, a ramp, a flight of stairs, an uneven patch) or across the slice street's kerb,
with the runtime foot grounding on (or off, `--no-ik`), and writes one row per body, per frame, per foot to
`feet.json`. This module judges those rows with the bounds of the tolerance file (I-S36-2), never a literal:

- a **planted** foot (the probe's planted flag) **FAILs** when its lowest point is more than
  `floor.sink.foot` under the ground beneath it, or more than `floor.float.planted` above it;
- a swinging foot is not judged (it leaves the ground on purpose);
- a frame the probe flags `unreached` (a step higher than `max_step_m`, which no leg holds in place) is
  listed, not judged.

- while a body walks, one foot is always down: a frame in which **both** feet are more than
  `floor.float.planted` above the ground beneath them **FAILs** as a hop (#1020). A jog leaves the ground on
  purpose. A foot that is sunk in a step counts as down here, so a change that lifts it out can add a hop: the
  frames in which no foot is within both bounds are printed beside it.

- a walking body's hips go up and down as fast as a person's can: a frame in which they are drawn going faster
  than `JOLT_MPS` **FAILs** as a jolt (#1164).

A foot is named by the stretch of the course it is over itself, not the one its body is over. Where a step
crosses the shoe, the probe also measures the shoe at the step's edge (`foot_sole.gd`); how many verdicts that
changes is printed, so the count never falls silently (#1002).

The faults that are known today are written down per body in `feet_record.json` (`mwcast/feet_record.py`), and
`cast.py feet` fails on more of them, and on fewer until the file says so.

Every body, foot and course segment prints its worst sink and float and the margin to its bound. `run` stages
nothing: the probe runs in the client project itself (`--path clients/3d-spike`), which the nightly's slice
probes have imported already.

Standard library only.
"""

from __future__ import annotations

import json
from collections import Counter
from collections.abc import Mapping, Sequence
from dataclasses import dataclass, field
from pathlib import Path
from typing import cast

from mwcast import pose_sheet
from mwcast.tolerances import Tolerances

FORMAT = 1
SIDES = ("left", "right")
PROBE = "res://tools/feet_course.gd"
# A planted run lasts at least this many frames (0.1 s at 30 fps): S36-P2's reading of G-8
# (pr-s36-p2-gait-contact.md bounded correction 2), so a foot passing the drift rule for a frame in
# mid-swing is not judged as planted.
MIN_RUN = 3
# Nobody's hips go up or down faster than this while they walk: it is the peak speed of the centre of mass of
# trained college basketball players in a full jump, 2.96 +- 0.18 and 3.03 +- 0.19 m/s
# (https://www.researchgate.net/publication/381430943). On stairs of 170 mm it is 0.56 +- 0.08 m/s
# (Foster et al. 2019, https://researchonline.ljmu.ac.uk/id/eprint/11224/, table 2).
JOLT_MPS = 3.0
# The course's stretch that is jogged (`feet_course.gd`).
JOGGED = "jog_flat"
# The probe rounds both readings to 0.01 mm.
ROUNDING_MM = 0.011
IMPORT_TIMEOUT_S = 3600
PROBE_TIMEOUT_S = 1800


class FeetError(Exception):
    """The probe wrote nothing, or its file is malformed. The message names the field."""


@dataclass(frozen=True)
class Failure:
    body: str
    foot: str
    segment: str
    frame: int
    height_mm: float
    why: str

    def line(self) -> str:
        return (
            f"FAIL {self.body} {self.foot} foot, segment {self.segment}, frame {self.frame}: "
            f"{self.height_mm:+.1f} mm ({self.why})"
        )


@dataclass(frozen=True)
class Hop:
    """Consecutive frames of one walking body with neither foot on the ground; heights of the highest one."""

    body: str
    segment: str
    first: int
    last: int
    left_mm: float
    right_mm: float

    @property
    def frames(self) -> int:
        return self.last - self.first + 1

    def line(self) -> str:
        return (
            f"FAIL {self.body} hops, segment {self.segment}, frames {self.first} to {self.last}: "
            f"left {self.left_mm:+.1f} mm, right {self.right_mm:+.1f} mm"
        )


@dataclass(frozen=True)
class Jolt:
    """One frame in which a walking body's hips are drawn going up or down faster than a person's can."""

    body: str
    segment: str
    frame: int
    mps: float

    def line(self) -> str:
        return (
            f"FAIL {self.body} jolts, segment {self.segment}, frame {self.frame}: hips at {self.mps:+.1f} m/s"
        )


@dataclass
class Extent:
    """The worst planted sink (most negative) and float (most positive) of one body, foot and segment."""

    sink_mm: float = 0.0
    float_mm: float = 0.0
    planted: int = 0
    unreached: int = 0
    # the least contact-point drift as a share of the body's speed, over the moving frames (-1: none moved)
    min_drift_share: float = -1.0

    def add(self, height_mm: float) -> None:
        self.planted += 1
        self.sink_mm = min(self.sink_mm, height_mm)
        self.float_mm = max(self.float_mm, height_mm)


@dataclass
class Verdict:
    sink_bound_mm: float
    float_bound_mm: float
    failures: list[Failure] = field(default_factory=lambda: list[Failure]())
    unreached: list[str] = field(default_factory=lambda: list[str]())
    extents: dict[tuple[str, str, str], Extent] = field(
        default_factory=lambda: dict[tuple[str, str, str], Extent]()
    )
    frames: int = 0
    # walked frames, the hops among them, and the frames in which no foot is within both bounds
    walked: int = 0
    hops: list[Hop] = field(default_factory=lambda: list[Hop]())
    jolts: list[Jolt] = field(default_factory=lambda: list[Jolt]())
    unsupported: Counter[str] = field(default_factory=lambda: Counter[str]())
    bodies: list[str] = field(default_factory=lambda: list[str]())
    # failures by the support points alone that the measurement at a step's edge clears, and the ones it adds
    edge_cleared: list[str] = field(default_factory=lambda: list[str]())
    edge_added: int = 0

    @property
    def passed(self) -> bool:
        return not self.failures and not self.hops and not self.jolts and self.frames > 0

    def split(self) -> str:
        by_segment = Counter(f.segment for f in self.failures)
        rows = ", ".join(f"{segment} {count}" for segment, count in by_segment.most_common()) or "none"
        hopped = Counter[str]()
        for hop in self.hops:
            hopped[hop.segment] += hop.frames
        hop_rows = ", ".join(f"{segment} {count}" for segment, count in hopped.most_common()) or "none"
        jolt_rows = (
            ", ".join(f"{s} {n}" for s, n in Counter(j.segment for j in self.jolts).most_common()) or "none"
        )
        longest = max((hop.frames for hop in self.hops), default=0)
        return "\n".join(
            [
                f"failing foot-frames by stretch: {rows}",
                f"neither foot down while walking, by stretch: {hop_rows}",
                f"  {hopped.total()} of {self.walked} walked frames in {len(self.hops)} hops, the longest "
                f"{longest} frames; no foot within both bounds in {self.unsupported.total()}",
                f"hips faster than {JOLT_MPS:.1f} m/s while walking, by stretch: {jolt_rows}",
                f"measured at a step's edge: {len(self.edge_cleared)} foot-frames failed by the support "
                f"points alone and pass, {self.edge_added} passed and fail",
                *(f"  cleared: {line}" for line in self.edge_cleared),
            ]
        )

    def table(self) -> str:
        lines = [
            f"bounds: sink {self.sink_bound_mm:.1f} mm (floor.sink.foot), "
            f"float {self.float_bound_mm:.1f} mm (floor.float.planted)",
            f"{'body':<20}{'foot':<7}{'segment':<14}{'planted':>8}{'sink':>9}{'margin':>8}"
            f"{'float':>9}{'margin':>8}{'unreached':>11}{'drift':>7}",
        ]
        for (body, foot, segment), e in sorted(self.extents.items()):
            lines.append(
                f"{body:<20}{foot:<7}{segment:<14}{e.planted:>8}{e.sink_mm:>9.1f}"
                f"{self.sink_bound_mm + e.sink_mm:>8.1f}{e.float_mm:>9.1f}"
                f"{self.float_bound_mm - e.float_mm:>8.1f}{e.unreached:>11}"
                + (f"{e.min_drift_share:>7.2f}" if e.min_drift_share >= 0.0 else f"{'-':>7}")
            )
        return "\n".join(lines)


def _number(row: Mapping[str, object], key: str, where: str) -> float:
    value = row.get(key)
    if isinstance(value, bool) or not isinstance(value, int | float):
        raise FeetError(f"{where}: {key!r} is not a number")
    return float(value)


def judge(report: Mapping[str, object], tolerances: Tolerances) -> Verdict:
    """Judge a `feet.json` document. Raises `FeetError` naming the first malformed field."""
    if report.get("format") != FORMAT:
        raise FeetError(f"feet.json: format {report.get('format')!r}, expected {FORMAT}")
    verdict = Verdict(tolerances.bound("floor.sink.foot"), tolerances.bound("floor.float.planted"))
    bodies = report.get("bodies")
    if not isinstance(bodies, list) or not bodies:
        raise FeetError("feet.json: 'bodies' is not a non-empty list")
    for body_row in cast(list[object], bodies):
        if not isinstance(body_row, dict):
            raise FeetError("feet.json: a body is not an object")
        body = cast(dict[str, object], body_row)
        name = str(body.get("id", "?"))
        frames = body.get("frames")
        if not isinstance(frames, list):
            raise FeetError(f"{name}: 'frames' is not a list")
        rows: list[tuple[int, str, dict[str, dict[str, object]]]] = []
        for index, frame_row in enumerate(cast(list[object], frames)):
            if not isinstance(frame_row, dict):
                raise FeetError(f"{name} frame {index}: not an object")
            frame = cast(dict[str, object], frame_row)
            number = int(_number(frame, "frame", f"{name} frame {index}"))
            feet = frame.get("feet")
            if not isinstance(feet, dict):
                raise FeetError(f"{name} frame {number}: 'feet' is not an object")
            sides: dict[str, dict[str, object]] = {}
            for side in SIDES:
                foot_row = cast(dict[str, object], feet).get(side)
                if not isinstance(foot_row, dict):
                    raise FeetError(f"{name} frame {number}: no {side} foot")
                sides[side] = cast(dict[str, object], foot_row)
            segment = str(frame.get("segment", "?"))
            rows.append((number, segment, sides))
            speed = frame.get("hips_mps")
            if isinstance(speed, int | float) and abs(speed) > JOLT_MPS and _walks(segment, sides):
                verdict.jolts.append(Jolt(name, segment, number, float(speed)))
        verdict.frames += len(rows)
        verdict.bodies.append(name)
        for side in SIDES:
            planted = _runs([bool(feet[side].get("planted", False)) for _, _, feet in rows])
            for (number, segment, feet), is_planted in zip(rows, planted, strict=True):
                over = str(feet[side].get("segment", segment))
                _judge_foot(verdict, name, side, number, over, feet[side], is_planted)
        _judge_hops(verdict, name, rows)
    return verdict


def _walks(segment: str, feet: Mapping[str, Mapping[str, object]]) -> bool:
    body = feet[SIDES[0]].get("body_mps")
    return isinstance(body, int | float) and body > 0.0 and segment != JOGGED


def _judge_hops(
    verdict: Verdict, name: str, rows: Sequence[tuple[int, str, dict[str, dict[str, object]]]]
) -> None:
    hop: Hop | None = None
    for number, segment, feet in rows:
        where = f"{name} frame {number}"
        left, right = (_number(feet[side], "height_mm", f"{where} {side}") for side in SIDES)
        walks = _walks(segment, feet)
        if walks:
            verdict.walked += 1
            verdict.unsupported[name] += not any(
                -verdict.sink_bound_mm <= height <= verdict.float_bound_mm for height in (left, right)
            )
        if not walks or min(left, right) <= verdict.float_bound_mm:
            hop = None
            continue
        if hop is None or hop.last != number - 1:
            hop = Hop(name, segment, number, number, left, right)
            verdict.hops.append(hop)
            continue
        higher = min(left, right) > min(hop.left_mm, hop.right_mm)
        hop = Hop(
            name,
            hop.segment,
            hop.first,
            number,
            left if higher else hop.left_mm,
            right if higher else hop.right_mm,
        )
        verdict.hops[-1] = hop


def _runs(flags: Sequence[bool]) -> list[bool]:
    """Each frame's planted flag, kept only inside a run of at least `MIN_RUN` planted frames. A run goes on
    where one stretch meets the next; a body set down somewhere else has no planted foot at first."""
    out = [False] * len(flags)
    start = 0
    while start < len(flags):
        end = start
        while end < len(flags) and flags[end]:
            end += 1
        if end - start >= MIN_RUN:
            out[start:end] = [True] * (end - start)
        start = max(end, start + 1)
    return out


def _judge_foot(
    verdict: Verdict,
    name: str,
    side: str,
    number: int,
    segment: str,
    foot: Mapping[str, object],
    planted: bool,
) -> None:
    where = f"{name} frame {number} {side}"
    height = _number(foot, "height_mm", where)
    extent = verdict.extents.setdefault((name, side, segment), Extent())
    drift, body = foot.get("drift_mps"), foot.get("body_mps")
    if isinstance(drift, int | float) and isinstance(body, int | float) and drift >= 0.0 and body > 0.0:
        share = float(drift) / float(body)
        extent.min_drift_share = share if extent.min_drift_share < 0.0 else min(extent.min_drift_share, share)
    if not planted:
        return
    if bool(foot.get("unreached", False)):
        extent.unreached += 1
        verdict.unreached.append(f"{where}, segment {segment}: unreached ({height:+.1f} mm)")
        return
    extent.add(height)
    points = _number(foot, "points_mm", where) if "points_mm" in foot else height
    if height > points + ROUNDING_MM:
        raise FeetError(
            f"{where}: 'height_mm' {height} is more than 'points_mm' {points}: "
            "a step's edge may only lower a reading, or it could hide a sunken foot"
        )
    fails = not -verdict.sink_bound_mm <= height <= verdict.float_bound_mm
    if fails and -verdict.sink_bound_mm <= points <= verdict.float_bound_mm:
        verdict.edge_added += 1
    elif not fails and not -verdict.sink_bound_mm <= points <= verdict.float_bound_mm:
        verdict.edge_cleared.append(
            f"{where}, segment {segment}: {points:+.1f} mm, at the edge {height:+.1f} mm"
        )
    if height < -verdict.sink_bound_mm:
        why = f"sinks past {verdict.sink_bound_mm:.1f} mm"
        verdict.failures.append(Failure(name, side, segment, number, height, why))
    elif height > verdict.float_bound_mm:
        why = f"floats past {verdict.float_bound_mm:.1f} mm"
        verdict.failures.append(Failure(name, side, segment, number, height, why))


def load(path: Path) -> dict[str, object]:
    try:
        document: object = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        raise FeetError(f"{path}: {exc}") from exc
    if not isinstance(document, dict):
        raise FeetError(f"{path}: not a JSON object")
    return cast(dict[str, object], document)


def probe_command(
    godot: str, project: Path, bodies: Path, out: Path, seed: int, no_ik: bool, scene: str
) -> list[str]:
    command = [
        godot,
        "--headless",
        "--path",
        str(project),
        "--fixed-fps",
        "30",
        "--script",
        PROBE,
        "--",
        "--bodies",
        str(bodies.resolve()),
        "--seed",
        str(seed),
        "--out",
        str(out.resolve()),
        "--scene",
        scene,
    ]
    if no_ik:
        command.append("--no-ik")
    return command


def run(
    repo_root: Path,
    out: Path,
    listing: Sequence[Mapping[str, object]],
    environ: Mapping[str, str],
    seed: int,
    no_ik: bool,
    scene: str,
) -> dict[str, object]:
    """Import the client project (a no-op when it is current) and run the probe; return its `feet.json`."""
    godot = pose_sheet.find_godot(environ)
    project = repo_root / pose_sheet.CLIENT
    out.mkdir(parents=True, exist_ok=True)
    bodies = out / "bodies.json"
    bodies.write_text(json.dumps(list(listing), indent=2) + "\n", encoding="utf-8")
    result = out / "feet.json"
    result.unlink(missing_ok=True)
    pose_sheet.run_logged(
        [godot, "--headless", "--path", str(project), "--import"], out / "import.log", IMPORT_TIMEOUT_S
    )
    pose_sheet.run_logged(
        probe_command(godot, project, bodies, out, seed, no_ik, scene), out / "probe.log", PROBE_TIMEOUT_S
    )
    if not result.exists():
        raise FeetError(f"Godot wrote no {result}; see {out / 'probe.log'}")
    return load(result)


def self_test(repo_root: Path, out: Path, environ: Mapping[str, str]) -> tuple[bool, list[str]]:
    """The probe's commit-1 and commit-2 checks (`feet_course.gd --self-test`): its verdict lines and whether
    every check passed. The verdict is read from what the probe printed and wrote, never from its exit
    status."""
    godot = pose_sheet.find_godot(environ)
    project = repo_root / pose_sheet.CLIENT
    out.mkdir(parents=True, exist_ok=True)
    (out / "selftest.json").unlink(missing_ok=True)
    pose_sheet.run_logged(
        [godot, "--headless", "--path", str(project), "--import"], out / "import.log", IMPORT_TIMEOUT_S
    )
    log = out / "selftest.log"
    pose_sheet.run_logged(
        [
            godot,
            "--headless",
            "--path",
            str(project),
            "--fixed-fps",
            "30",
            "--script",
            PROBE,
            "--",
            "--self-test",
            "--out",
            str(out.resolve()),
        ],
        log,
        PROBE_TIMEOUT_S,
    )
    lines = log.read_text(encoding="utf-8", errors="replace").splitlines() if log.exists() else []
    verdicts = [line for line in lines if line.startswith(("PASS ", "FAIL ", "feet_course: cost"))]
    passed = "all feet checks pass" in lines and (out / "selftest.json").exists()
    return passed, verdicts or ["the self-test printed no verdict; see " + str(log)]
