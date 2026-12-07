"""The frame-rate invariance check (PR S34-f §15 session 14, red team 2026-12-06): the pose a person is
drawn in must not depend on the frame rate the client draws at.

`clients/3d-spike/tools/fps_invariance.gd` advances one standing and one seated person (built as the client
draws people, `NPC.make_body`) over the same game time at a fixed frame rate, and records at every whole
second each person's node yaw and position and three bones' world positions (pelvis, a clavicle, a foot).
This module runs it at each rate of `RATES` and compares every rate with the first:

- **positions** (node and bones): within `item.overlap.parts` of the tolerance file, the smallest contact
  bound the seat gate judges (2 mm): a pose that moved more than that between rates could clip at one rate
  and not at the other;
- **yaw**: within two physics ticks of the standing heading drift (`NPC._physics_process`'s step, read from
  the script by `drift_step`): the drift runs per tick, and Godot's frame-to-tick accumulator
  (`main_timer_sync.cpp`) leaves each rate within one tick of the exact count at a sample, so two rates
  within two (measured: 0.0685 deg, two steps, @144 and @240 against @30);
- **the seated facing**: the seated person's yaw at every sample equals the yaw it sat down with, within the
  same bound: a seated person holds the seat's facing (the seated heading drift, fixed in session 14).

A per-frame accumulator in a person's pose (the seated heading drift was one) differs between rates and fails.
Standard library only.
"""

from __future__ import annotations

import json
import math
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from mwcast import pose_sheet
from mwcast.tolerances import Tolerances

PROBE = "res://tools/fps_invariance.gd"
IMPORT_TIMEOUT_S = 3600
PROBE_TIMEOUT_S = 1800
# The rates (red team, 2026-12-06): 30 (the sitting gate's own), 60 (a common display), 144 and 240
# (high-refresh displays; 240 is where the seated drift clipped). Compared with the first.
RATES = (30, 60, 144, 240)
SECONDS = 6
# The standing drift's step the yaw bound was reviewed with (red team, 2026-12-06: the bound must not
# follow the code under test); `drift_step` refuses any other.
PINNED_STEP_RAD = 0.0006
# Drawn off its rest (degrees, the largest bone rotation): the same line as the client's
# `stand_animates_check.gd`, between a frozen body (0.04 deg) and a moving one (80-87 deg); red team, final
# review.
STAND_OFF_REST_DEG = 1.0
# The Stand clip's own advance over each 1 s between rows, seconds. Measured (§15 session 14, R3): a playing
# clip 0.93-1.00 s at every rate, one held at rate 0 exactly 0; half is a line between the two measured.
STAND_ADVANCE_SHARE = 0.5
BONES = ("Hips", "LeftShoulder", "LeftFoot")


class FpsInvarianceError(Exception):
    pass


Point = tuple[float, float, float]


@dataclass
class Sample:
    """One whole-second row of a person, as `fps_invariance.gd` writes it."""

    t_s: int
    yaw_deg: float
    # the node's position and each of BONES' world positions, metres, by name ("node", "Hips", ...)
    points: dict[str, Point]
    # the animation state machine's current node, and the largest bone rotation from rest (deg)
    state: str
    off_rest_deg: float
    # how far the Stand clip played over the second before the row (s)
    stand_advance_s: float


@dataclass
class Record:
    """One rate's run: the standing and the seated person's rows, and the seated person's facing."""

    standing: list[Sample]
    seated: list[Sample]
    seated_facing_deg: float
    seated_loop_wrapped: bool


def _number(raw: Mapping[str, object], key: str) -> float:
    value = raw.get(key)
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise FpsInvarianceError(f"the probe's record has no number {key!r}: {value!r}")
    return float(value)


def _point(raw: Mapping[str, object], key: str) -> Point:
    value = raw.get(key)
    if not isinstance(value, list):
        raise FpsInvarianceError(f"the probe's row has no position {key!r}: {value!r}")
    xyz = [float(c) for c in cast(list[object], value) if isinstance(c, (int, float))]
    if len(xyz) != 3:
        raise FpsInvarianceError(f"the probe's row position {key!r} is not three numbers: {value!r}")
    return (xyz[0], xyz[1], xyz[2])


def _mapping(raw: object, what: str) -> Mapping[str, object]:
    if not isinstance(raw, dict):
        raise FpsInvarianceError(f"the probe's {what} is not an object: {raw!r}")
    return cast(Mapping[str, object], raw)


def parse_sample(raw: object) -> Sample:
    row = _mapping(raw, "row")
    return Sample(
        t_s=int(_number(row, "t_s")),
        yaw_deg=_number(row, "yaw_deg"),
        points={key: _point(row, key) for key in ("node", *BONES)},
        state=str(row.get("state", "")),
        off_rest_deg=_number(row, "off_rest_deg"),
        stand_advance_s=_number(row, "stand_advance_s"),
    )


def parse_record(raw: object) -> Record:
    """A rate's record from the probe's JSON; a missing or mistyped field is an error, never a default."""
    rec = _mapping(raw, "record")
    rows: dict[str, list[Sample]] = {}
    for who in ("standing", "seated"):
        value = rec.get(who)
        if not isinstance(value, list):
            raise FpsInvarianceError(f"the probe's record has no {who} rows: {value!r}")
        rows[who] = [parse_sample(r) for r in cast(list[object], value)]
    return Record(
        standing=rows["standing"],
        seated=rows["seated"],
        seated_facing_deg=_number(rec, "seated_facing_deg"),
        seated_loop_wrapped=rec.get("seated_loop_wrapped") is True,
    )


@dataclass(frozen=True)
class Finding:
    who: str
    rate: int
    t_s: int
    what: str
    value: float
    bound: float

    def line(self) -> str:
        return (
            f"FAIL fps-invariance {self.who} @{self.rate} vs @{RATES[0]} t={self.t_s}s: {self.what} "
            f"{self.value:.3f} outside {self.bound:.3f}"
        )


def drift_step(repo_root: Path) -> float:
    """The drift step as the client's script writes it (`rotation.y += sin(_t * 0.35) * <step>`)."""
    text = (repo_root / pose_sheet.CLIENT / "scripts" / "npc.gd").read_text(encoding="utf-8")
    marker = "rotation.y += sin(_t * 0.35) * "
    at = text.find(marker)
    if at < 0:
        raise FpsInvarianceError("npc.gd has no heading drift line; update fps_invariance.drift_step")
    step = float(text[at + len(marker) :].split()[0])
    # the bound is not taken from the code under test alone: a changed step fails here instead of widening it
    if step != PINNED_STEP_RAD:
        raise FpsInvarianceError(
            f"npc.gd's drift step is {step} rad, the check pins {PINNED_STEP_RAD}: "
            "review the yaw bound, then the pin"
        )
    return step


def run(
    repo_root: Path, out: Path, manifest: Path, environ: Mapping[str, str], seat_m: float
) -> dict[int, Record]:
    """Import the client project and run the probe at each rate; return {rate: record}."""
    godot = pose_sheet.find_godot(environ)
    project = repo_root / pose_sheet.CLIENT
    out.mkdir(parents=True, exist_ok=True)
    pose_sheet.run_logged(
        [godot, "--headless", "--path", str(project), "--import"], out / "import.log", IMPORT_TIMEOUT_S
    )
    records: dict[int, Record] = {}
    for rate in RATES:
        result = out / f"rate{rate}.json"
        result.unlink(missing_ok=True)
        command = [
            godot,
            "--headless",
            "--path",
            str(project),
            "--fixed-fps",
            str(rate),
            "--script",
            PROBE,
            "--",
            "--rate",
            str(rate),
            "--manifest",
            str(manifest.resolve()),
            "--out",
            str(result.resolve()),
            "--seconds",
            str(SECONDS),
            "--seat",
            repr(seat_m),
        ]
        pose_sheet.run_logged(command, out / f"rate{rate}.log", PROBE_TIMEOUT_S)
        if not result.exists():
            raise FpsInvarianceError(f"Godot wrote no {result}; see {out / f'rate{rate}.log'}")
        records[rate] = parse_record(json.loads(result.read_text(encoding="utf-8")))
    return records


def _rows(rec: Record, who: str) -> Sequence[Sample]:
    return rec.standing if who == "standing" else rec.seated


def judge(records: Mapping[int, Record], tolerances: Tolerances, step_rad: float) -> list[Finding]:
    pos_mm = tolerances.bound("item.overlap.parts")
    # each rate is within one tick of the exact count at a sample, so two rates within two ticks
    yaw_deg = 2.0 * math.degrees(step_rad)
    found: list[Finding] = []
    base = records[RATES[0]]
    for rate, rec in records.items():
        for who in ("standing", "seated"):
            rows = _rows(rec, who)
            ref = _rows(base, who)
            if len(rows) != SECONDS or len(ref) != SECONDS:
                found.append(Finding(who, rate, 0, "samples", float(len(rows)), float(SECONDS)))
                continue
            for a, b in zip(ref, rows, strict=True):
                d_yaw = abs(a.yaw_deg - b.yaw_deg)
                if d_yaw > yaw_deg:
                    found.append(Finding(who, rate, b.t_s, "yaw difference deg", d_yaw, yaw_deg))
                for key in ("node", *BONES):
                    d = math.dist(a.points[key], b.points[key]) * 1000.0
                    if d > pos_mm:
                        found.append(Finding(who, rate, b.t_s, f"{key} position difference mm", d, pos_mm))
                if who == "seated":
                    turn = abs(b.yaw_deg - rec.seated_facing_deg)
                    if turn > yaw_deg:
                        found.append(
                            Finding(who, rate, b.t_s, "turned from the seat's facing deg", turn, yaw_deg)
                        )
        if not rec.seated_loop_wrapped:
            found.append(Finding("seated", rate, 0, "seated loop never started over", 0.0, 1.0))
        # the standing person is drawn in its standing loop, not at its rest, or the comparison is vacuous
        # (red team, final review R1: a frozen body compared rest poses and passed)
        for row in rec.standing:
            if row.state != "move" or row.off_rest_deg < STAND_OFF_REST_DEG:
                found.append(
                    Finding(
                        "standing",
                        rate,
                        row.t_s,
                        "not in its standing loop (deg from rest)",
                        row.off_rest_deg,
                        STAND_OFF_REST_DEG,
                    )
                )
            # and the Stand clip plays: over the second before the row it advances at least this share of it
            # (red team, re-check of 0479b908: a body held in a clip pose at rate 0 is off rest, yet frozen)
            if row.stand_advance_s < STAND_ADVANCE_SHARE:
                found.append(
                    Finding(
                        "standing",
                        rate,
                        row.t_s,
                        "its Stand clip did not play (s advanced in 1 s)",
                        row.stand_advance_s,
                        STAND_ADVANCE_SHARE,
                    )
                )
    return found


def table(records: Mapping[int, Record]) -> str:
    """Per rate, the largest difference from the first rate (mm, deg) and the seated turn."""
    base = records[RATES[0]]
    lines = ["rate  standing pos mm  standing yaw deg  seated pos mm  seated yaw deg  seated turn deg"]
    for rate, rec in records.items():
        cells = [f"{rate:>4}"]
        for who in ("standing", "seated"):
            pairs = list(zip(_rows(base, who), _rows(rec, who), strict=False))
            pos = max(
                (math.dist(a.points[k], b.points[k]) * 1000.0 for a, b in pairs for k in ("node", *BONES)),
                default=0.0,
            )
            yaw = max((abs(a.yaw_deg - b.yaw_deg) for a, b in pairs), default=0.0)
            cells += [f"{pos:15.3f}", f"{yaw:16.4f}"]
        turn = max((abs(b.yaw_deg - rec.seated_facing_deg) for b in rec.seated), default=0.0)
        cells.append(f"{turn:15.4f}")
        lines.append("  ".join(cells))
    return "\n".join(lines)
