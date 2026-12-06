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
) -> dict[int, dict]:
    """Import the client project and run the probe at each rate; return {rate: record}."""
    godot = pose_sheet.find_godot(environ)
    project = repo_root / pose_sheet.CLIENT
    out.mkdir(parents=True, exist_ok=True)
    pose_sheet.run_logged(
        [godot, "--headless", "--path", str(project), "--import"], out / "import.log", IMPORT_TIMEOUT_S
    )
    records: dict[int, dict] = {}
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
        records[rate] = cast(dict, json.loads(result.read_text(encoding="utf-8")))
    return records


def judge(records: Mapping[int, Mapping], tolerances: Tolerances, step_rad: float) -> list[Finding]:
    pos_mm = tolerances.bound("item.overlap.parts")
    # each rate is within one tick of the exact count at a sample, so two rates within two ticks
    yaw_deg = 2.0 * math.degrees(step_rad)
    found: list[Finding] = []
    base = records[RATES[0]]
    for rate, rec in records.items():
        for who in ("standing", "seated"):
            rows = cast(Sequence[Mapping], rec[who])
            ref = cast(Sequence[Mapping], base[who])
            if len(rows) != SECONDS or len(ref) != SECONDS:
                found.append(Finding(who, rate, 0, "samples", float(len(rows)), float(SECONDS)))
                continue
            for a, b in zip(ref, rows, strict=True):
                t = int(b["t_s"])
                d_yaw = abs(float(a["yaw_deg"]) - float(b["yaw_deg"]))
                if d_yaw > yaw_deg:
                    found.append(Finding(who, rate, t, "yaw difference deg", d_yaw, yaw_deg))
                for key in ("node", *BONES):
                    d = math.dist(a[key], b[key]) * 1000.0
                    if d > pos_mm:
                        found.append(Finding(who, rate, t, f"{key} position difference mm", d, pos_mm))
                if who == "seated":
                    turn = abs(float(b["yaw_deg"]) - float(rec["seated_facing_deg"]))
                    if turn > yaw_deg:
                        found.append(
                            Finding(who, rate, t, "turned from the seat's facing deg", turn, yaw_deg)
                        )
        if not rec.get("seated_loop_wrapped", False):
            found.append(Finding("seated", rate, 0, "seated loop never started over", 0.0, 1.0))
        # the standing person is drawn in its standing loop, not at its rest, or the comparison is vacuous
        # (red team, final review R1: a frozen body compared rest poses and passed)
        for row in cast(Sequence[Mapping], rec["standing"]):
            off = float(row.get("off_rest_deg", 0.0))
            if row.get("state") != "move" or off < STAND_OFF_REST_DEG:
                found.append(
                    Finding(
                        "standing",
                        rate,
                        int(row["t_s"]),
                        "not in its standing loop (deg from rest)",
                        off,
                        STAND_OFF_REST_DEG,
                    )
                )
            # and the Stand clip plays: over the second before the row it advances at least this share of it
            # (red team, re-check of 0479b908: a body held in a clip pose at rate 0 is off rest, yet frozen)
            advanced = float(row.get("stand_advance_s", 0.0))
            if advanced < STAND_ADVANCE_SHARE:
                found.append(
                    Finding(
                        "standing",
                        rate,
                        int(row["t_s"]),
                        "its Stand clip did not play (s advanced in 1 s)",
                        advanced,
                        STAND_ADVANCE_SHARE,
                    )
                )
    return found


def table(records: Mapping[int, Mapping]) -> str:
    """Per rate, the largest difference from the first rate (mm, deg) and the seated turn."""
    base = records[RATES[0]]
    lines = ["rate  standing pos mm  standing yaw deg  seated pos mm  seated yaw deg  seated turn deg"]
    for rate, rec in records.items():
        cells = [f"{rate:>4}"]
        for who in ("standing", "seated"):
            pos = max(
                (
                    math.dist(a[k], b[k]) * 1000.0
                    for a, b in zip(base[who], rec[who], strict=False)
                    for k in ("node", *BONES)
                ),
                default=0.0,
            )
            yaw = max(
                (
                    abs(float(a["yaw_deg"]) - float(b["yaw_deg"]))
                    for a, b in zip(base[who], rec[who], strict=False)
                ),
                default=0.0,
            )
            cells += [f"{pos:15.3f}", f"{yaw:16.4f}"]
        turn = max(
            (abs(float(b["yaw_deg"]) - float(rec["seated_facing_deg"])) for b in rec["seated"]), default=0.0
        )
        cells.append(f"{turn:15.4f}")
        lines.append("  ".join(cells))
    return "\n".join(lines)
