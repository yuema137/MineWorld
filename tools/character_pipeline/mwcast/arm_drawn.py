"""The drawn arms against the asset's, frame by frame (PR S26-ac AC-2 and AC-5; PR S26-ad per clip and at the
transitions; PIPELINE.md §15.5).

Two ground probe runs of one body, the same protocol (two continuous Stand loops, the second dumped; one walk
and one jog cycle; the cross-fade and the switch), one with its arm table applied (`--arm-clearance on`) and
one without (`off`). The dumps carry every bone's origin on every frame, so per clip (`compare`), frame and
arm:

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
    tag: str = "stand",
) -> list[ArmReport]:
    """AC-2 and AC-5 for every baked arm of one body on one clip (module docstring): `tag` names the dumped
    clip ("stand", "walk", "jog"), `table` is that clip's block and `positions_s` the clip positions of its
    dumped frames (the drawn run's `stand_clip`, `walk_clip` or `jog_clip`)."""
    on = drawn.clip(tag)
    off = asset.clip(tag)
    if len(on) != len(off) or len(on) != len(positions_s):
        raise ValueError(f"{len(on)} drawn, {len(off)} asset {tag} frames, {len(positions_s)} positions")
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


# --- the per-clip identity check at weights below 1 (PR S26-ad §2.5, AC-5(a))
# ----------------------------------------------------------------------------


@dataclass(frozen=True)
class IdentityReport:
    """AC-5(a) over the transition frames of one arm: the frames checked, how many of those had a clip at a
    weight strictly between 0 and 1, how many had a summed row of 0 (the design's literal case), the worst
    disagreement between the drawn turn and the turn the summed row asks for, and the failures."""

    side: str
    checked: int
    partial: int
    zero: int
    worst_deg: float
    failures: tuple[str, ...]


def row_at(block: Mapping[str, object], side: str, t: float) -> tuple[float, float]:
    """A clip block's θ and s for `side` at clip time `t`, interpolated between frames as the client does
    (`ArmClearance.at`). A side the block did not bake reads 0."""
    arms = cast(Mapping[str, Mapping[str, list[float]]], block["arms"])
    if side not in arms:
        return 0.0, 0.0
    n = int(cast(int, block["frames"]))
    f = (t * float(cast(float, block["fps"]))) % n
    i0 = int(math.floor(f)) % n
    i1 = (i0 + 1) % n
    u = f - math.floor(f)
    th, sh = arms[side]["theta_deg"], arms[side]["shift_m"]
    return th[i0] + (th[i1] - th[i0]) * u, sh[i0] + (sh[i1] - sh[i0]) * u


CLIP_ORDER = ("Stand", "Walk", "Jog_Fwd")  # the order of a track entry's `w` and `pos` (`probe_gait.gd`)


def summed(
    clips: Mapping[str, Mapping[str, object]], side: str, entry: Mapping[str, object]
) -> tuple[float, float]:
    """The client's summed correction (θ degrees, s metres) for `side` in a recorded frame: Σ weight × the
    clip's row at its recorded position (`ArmClearance.summed`)."""
    w = cast(Sequence[float], entry["w"])
    pos = cast(Sequence[float], entry["pos"])
    theta = shift = 0.0
    for clip, wc, pc in zip(CLIP_ORDER, w, pos, strict=True):
        if wc > 0.0:
            th, sh = row_at(clips[clip], side, pc)
            theta += wc * th
            shift += wc * sh
    return theta, shift


def _turned(u: Floats, axis: Floats, deg: float) -> float:
    """The angle (degrees) between `u` and `u` turned by `deg` about the unit `axis` (Rodrigues)."""
    t = math.radians(deg)
    v = u * math.cos(t) + np.cross(axis, u) * math.sin(t) + axis * float(axis @ u) * (1.0 - math.cos(t))
    return _angle(u, v)


def transition_identity(
    drawn: Any,
    asset: Any,
    clips: Mapping[str, Mapping[str, object]],
    tracks: Mapping[str, Sequence[Mapping[str, object]]],
    max_deg_per_s: float,
    fps: float = 30.0,
) -> list[IdentityReport]:
    """AC-5(a) per clip at weights below 1 (PR S26-ad §2.5) on the transition frames (`tracks`: dump tag ->
    each dumped frame's recorded weights and positions; `blend_track` and `switch`): the drawn upper arm is
    the asset's turned by the summed row the record asks for, within 0.5°. Where the summed row is 0 (the
    design's literal case) that is "drawn as the clip"; elsewhere it is the same comparison with the expected
    turn, the angle between the asset's upper arm and that arm turned by θ about the body's forward axis. The
    positions are the probe's record, read independently of the client's own reading, so a client that reads a
    clip at another position than the one recorded, or weights the clips otherwise, turns the arm by another
    angle, and fails. A frame with a wrist offset (s ≠ 0) is not checked here (the turn alone does not model
    the two-bone solve); a frame within the rate limiter's reach of a larger target change (more than
    `max_deg_per_s` / `fps` from the previous frame's) is skipped for as many frames as the limiter
    needs."""
    sides = sorted({s for block in clips.values() for s in cast(Mapping[str, object], block["arms"])})
    step = max(max_deg_per_s, 1e-6) / fps
    out: list[IdentityReport] = []
    for side in sides:
        checked = partial = zero = 0
        worst = 0.0
        for tag, track in tracks.items():
            on, off = drawn.clip(tag), asset.clip(tag)
            if len(on) != len(track) or len(off) != len(track):
                raise ValueError(f"{tag}: {len(on)} drawn, {len(off)} asset frames, {len(track)} recorded")
            previous: float | None = None
            lag = 0
            for a, b, entry in zip(on, off, track, strict=True):
                theta, shift = summed(clips, side, entry)
                if previous is not None and abs(theta - previous) > step:
                    lag = int(math.ceil(abs(theta - previous) / step)) - 1
                elif lag > 0:
                    lag -= 1
                previous = theta
                if lag > 0 or shift != 0.0:
                    continue
                ja, jb = _joints(drawn, a), _joints(asset, b)
                ub = jb[f"{side}LowerArm"] - jb[f"{side}UpperArm"]
                turn = _angle(ja[f"{side}LowerArm"] - ja[f"{side}UpperArm"], ub)
                axis = np.array([a.fwd[0], 0.0, a.fwd[1]], dtype=np.float64)
                axis /= max(float(np.linalg.norm(axis)), 1e-12)
                worst = max(worst, abs(turn - _turned(ub, axis, theta)))
                checked += 1
                zero += int(theta == 0.0)
                partial += int(any(0.0 < float(w) < 1.0 for w in cast(Sequence[float], entry["w"])))
        failures = (
            (
                f"AC-5(a) {side}: the drawn arm is {worst:.2f} deg off the clips turned by the summed table "
                "(transitions)",
            )
            if worst > IDLE_DEG
            else ()
        )
        out.append(IdentityReport(side, checked, partial, zero, round(worst, 3), failures))
    return out
