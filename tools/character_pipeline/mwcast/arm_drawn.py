"""The drawn arms against the asset's, frame by frame (PR S26-ac AC-2 and AC-5; PIPELINE.md §15.4).

Two ground probe runs of one body, the same protocol (two continuous Stand loops, the second dumped), one with
its arm table applied (`--arm-clearance on`) and one without (`off`). The dumps carry every bone's origin on
every Stand frame, so per frame and arm:

- **the turn the table added**: the angle between the upper arm (shoulder to elbow) as drawn and as the asset
  has it;
- **AC-2, no forward escape**: the wrist's displacement along the body's horizontal forward axis (≤ 1 mm: the
  correction is an abduction about that axis and a lateral offset, so the projection's 0);
- **AC-5(a), the idle still drives**: on every frame where the table holds 0 for that arm, and has held 0 for
  at least the rate limiter's settle time (the largest turn the table holds over `max_arm_deg_per_s`), the
  turn is ≤ 0.5°;
- **AC-5, no jitter**: the drawn upper arm's frame-to-frame angular speed is at most the asset's largest plus
  `max_arm_deg_per_s`.

It reads; it decides nothing about the asset (G-9w does). numpy only.
"""

from __future__ import annotations

import math
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from typing import Any, cast

import numpy as np
from numpy.typing import NDArray

from mwcast import contact_gates
from mwcast.frames import Frame, Frames

Floats = NDArray[np.float64]

FORWARD_MAX_MM = 1.0  # AC-2: "the projection's 0", to the float precision of the dump
IDLE_DEG = 0.5  # AC-5(a)


@dataclass(frozen=True)
class ArmReport:
    side: str
    max_turn_deg: float
    max_forward_mm: float
    idle_frames: int
    idle_worst_deg: float
    max_speed_deg_s: float
    asset_max_speed_deg_s: float
    failures: tuple[str, ...]


def _joints(frames: Frames, frame: Frame) -> dict[str, Any]:
    return {
        contact_gates.humanoid(n): np.asarray(p, dtype=np.float64) for n, p in frames.joints(frame).items()
    }


def _angle(a: Floats, b: Floats) -> float:
    cos = float(np.dot(a, b)) / max(float(np.linalg.norm(a) * np.linalg.norm(b)), 1e-12)
    return math.degrees(math.acos(max(-1.0, min(1.0, cos))))


def compare(
    drawn: Any,
    asset: Any,
    table: Mapping[str, object],
    positions_s: Sequence[float],
    max_deg_per_s: float,
    fps: float = 30.0,
) -> list[ArmReport]:
    """AC-2 and AC-5 for every baked arm of one body (module docstring). `positions_s` are the Stand clip
    positions of the dumped Stand frames (the drawn run's `stand_clip.positions_s`)."""
    on = drawn.clip("stand")
    off = asset.clip("stand")
    if len(on) != len(off) or len(on) != len(positions_s):
        raise ValueError(f"{len(on)} drawn, {len(off)} asset Stand frames, {len(positions_s)} positions")
    n = int(cast(int, table["frames"]))
    arms = cast(Mapping[str, Mapping[str, list[float]]], table["arms"])
    out: list[ArmReport] = []
    for side, rows in arms.items():
        theta = np.asarray(rows["theta_deg"], dtype=np.float64)
        shift = np.asarray(rows["shift_m"], dtype=np.float64)
        settle_s = float(theta.max()) / max(max_deg_per_s, 1e-6)
        settle = int(math.ceil(settle_s * fps)) + 1
        turns: list[float] = []
        forward: list[float] = []
        zero_run = 0
        idle_worst = 0.0
        idle_frames = 0
        dirs_on: list[Any] = []
        dirs_off: list[Any] = []
        for k, (a, b) in enumerate(zip(on, off, strict=True)):
            ja, jb = _joints(drawn, a), _joints(asset, b)
            ua = ja[f"{side}LowerArm"] - ja[f"{side}UpperArm"]
            ub = jb[f"{side}LowerArm"] - jb[f"{side}UpperArm"]
            dirs_on.append(ua)
            dirs_off.append(ub)
            turn = _angle(ua, ub)
            turns.append(turn)
            fwd = np.array([a.fwd[0], 0.0, a.fwd[1]])
            forward.append(abs(float((ja[f"{side}Hand"] - jb[f"{side}Hand"]) @ fwd)) * 1000.0)
            f = positions_s[k] * fps
            i0 = int(math.floor(f)) % n
            i1 = (i0 + 1) % n
            zero = theta[i0] == 0.0 and theta[i1] == 0.0 and shift[i0] == 0.0 and shift[i1] == 0.0
            zero_run = zero_run + 1 if zero else 0
            if zero_run >= settle:
                idle_frames += 1
                idle_worst = max(idle_worst, turn)
        speed_on = _speeds(dirs_on, fps)
        speed_off = _speeds(dirs_off, fps)
        failures: list[str] = []
        if max(forward) > FORWARD_MAX_MM:
            failures.append(f"AC-2 {side}: the wrist moved {max(forward):.2f} mm forward or back")
        if idle_worst > IDLE_DEG:
            failures.append(f"AC-5(a) {side}: {idle_worst:.2f} deg off the clip where the table holds 0")
        if max(speed_on) > max(speed_off) + max_deg_per_s:
            failures.append(
                f"AC-5 {side}: the upper arm turns {max(speed_on):.0f} deg/s, over the clip's "
                f"{max(speed_off):.0f} + {max_deg_per_s:.0f}"
            )
        out.append(
            ArmReport(
                side,
                round(max(turns), 2),
                round(max(forward), 3),
                idle_frames,
                round(idle_worst, 3),
                round(max(speed_on), 1),
                round(max(speed_off), 1),
                tuple(failures),
            )
        )
    return out


def _speeds(dirs: Sequence[Any], fps: float) -> list[float]:
    """Frame-to-frame angular speed of a direction, cyclic (the second loop wraps into itself), deg/s."""
    return [_angle(dirs[k], dirs[(k + 1) % len(dirs)]) * fps for k in range(len(dirs))]
