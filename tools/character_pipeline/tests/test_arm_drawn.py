"""The drawn arms against the asset's (PR S26-ac AC-2 and AC-5, `mwcast/arm_drawn.py`), on two hand-made runs:
the asset's arm hangs still; the drawn one is turned outward exactly where the table says, and planted escapes
fail."""

from __future__ import annotations

import math
from dataclasses import dataclass
from typing import Any

import numpy as np
import pytest

from mwcast import arm_drawn

BONES = ("Hips", "LeftUpperArm", "LeftLowerArm", "LeftHand")
FRAMES = 60


@dataclass(frozen=True)
class _Frame:
    tag: str
    fwd: Any
    bones: Any


class _Run:
    """The two calls `compare` makes of a dump: its Stand frames and their joints."""

    def __init__(self, turns_deg: list[float], wrist_forward_m: float = 0.0) -> None:
        self.frames = [self._frame(k, turns_deg[k], wrist_forward_m) for k in range(FRAMES)]

    @staticmethod
    def _frame(k: int, deg: float, forward: float) -> _Frame:
        shoulder = np.array([0.18, 1.45, 0.0])
        t = math.radians(deg)

        # the arm hangs straight down; turned outward (+x, the body's left) about the forward axis (+z)
        def turned(down: float) -> Any:
            return shoulder + np.array([math.sin(t) * down, -math.cos(t) * down, 0.0])

        bones = np.array([[0.0, 1.0, 0.0], shoulder, turned(0.3), turned(0.55) + np.array([0, 0, forward])])
        return _Frame(f"stand:{k}", (0.0, 1.0), bones)

    def clip(self, name: str) -> list[_Frame]:
        return self.frames if name == "stand" else []

    def joints(self, frame: _Frame) -> dict[str, Any]:
        return dict(zip(BONES, frame.bones, strict=True))


def _table(theta: list[float]) -> dict[str, object]:
    return {"frames": FRAMES, "arms": {"Left": {"theta_deg": theta, "shift_m": [0.0] * FRAMES}}}


POSITIONS = [k / 30.0 for k in range(FRAMES)]
# the table turns the arm 10 degrees on frames 20-39 and holds 0 elsewhere; the drawn arm ramps at 600 deg/s
THETA = [10.0 if 20 <= k < 40 else 0.0 for k in range(FRAMES)]


def _drawn(theta: list[float], rate: float) -> list[float]:
    out: list[float] = []
    now = 0.0
    for want in theta:
        step = rate / 30.0
        now = min(want, now + step) if want > now else max(want, now - step)
        out.append(now)
    return out


def test_a_drawn_arm_that_follows_its_table_passes_ac2_and_ac5() -> None:
    reports = arm_drawn.compare(
        _Run(_drawn(THETA, 600.0)), _Run([0.0] * FRAMES), _table(THETA), POSITIONS, 720.0
    )

    (left,) = reports
    assert left.failures == ()
    assert left.max_turn_deg == pytest.approx(10.0, abs=1e-6)
    assert left.idle_frames > 0 and left.idle_worst_deg == pytest.approx(0.0, abs=1e-6)
    assert left.max_forward_mm == pytest.approx(0.0, abs=1e-9)


def test_a_wrist_moved_forward_fails_ac2() -> None:
    reports = arm_drawn.compare(
        _Run(_drawn(THETA, 600.0), wrist_forward_m=0.005),
        _Run([0.0] * FRAMES),
        _table(THETA),
        POSITIONS,
        720.0,
    )

    assert any(f.startswith("AC-2 Left") for f in reports[0].failures)


def test_a_correction_where_the_table_holds_zero_fails_ac5a() -> None:
    stray = [3.0] * FRAMES  # turned everywhere, though the table holds 0 outside frames 20-39
    reports = arm_drawn.compare(_Run(stray), _Run([0.0] * FRAMES), _table(THETA), POSITIONS, 720.0)

    assert any(f.startswith("AC-5(a) Left") for f in reports[0].failures)


def test_a_jump_faster_than_the_rate_limit_fails_the_jitter_clause() -> None:
    jumpy = [0.0 if k % 2 else 40.0 for k in range(FRAMES)]  # 40 degrees every frame: 1200 deg/s
    reports = arm_drawn.compare(_Run(jumpy), _Run([0.0] * FRAMES), _table([40.0] * FRAMES), POSITIONS, 720.0)

    assert any(f.startswith("AC-5 Left") for f in reports[0].failures)


# --- AC-5(a) per clip at weights below 1 (PR S26-ad §2.5): a Stand -> Walk ramp of 60 frames, recorded with
# each frame's weights and positions; the Walk block turns the arm on its frames 10-19 and holds 0 elsewhere,
# Stand holds 0


class _Tagged(_Run):
    def __init__(self, turns_deg: list[float], tag: str = "blend") -> None:
        super().__init__(turns_deg)
        self.tag = tag

    def clip(self, name: str) -> list[_Frame]:
        return self.frames if name == self.tag else []


WALK_N = 40
WALK_THETA = [8.0 if 10 <= i < 20 else 0.0 for i in range(WALK_N)]


def _block(theta: list[float]) -> dict[str, object]:
    rows = {"theta_deg": theta, "shift_m": [0.0] * len(theta)}
    return {"frames": len(theta), "fps": 30.0, "arms": {"Left": rows}}


CLIPS = {"Stand": _block([0.0] * 395), "Walk": _block(WALK_THETA), "Jog_Fwd": _block([0.0] * 28)}
# Walk's weight rises over the ramp; its position is where the clip has got to (it started at 0.5 s, hidden)
TRACK = [
    {"w": [1.0 - k / FRAMES, k / FRAMES, 0.0], "pos": [k / 30.0, 0.5 + k / 30.0, k / 30.0]}
    for k in range(FRAMES)
]


def _client(read_walk_at: float = 0.0) -> list[float]:
    """The client's summed θ per ramp frame, reading Walk `read_walk_at` seconds off the recorded position."""
    out: list[float] = []
    for entry in TRACK:
        w, pos = entry["w"], entry["pos"]
        f = int(round((pos[1] + read_walk_at) * 30.0)) % WALK_N
        out.append(w[1] * WALK_THETA[f])
    return out


def test_a_client_that_reads_each_clip_where_it_was_recorded_passes_at_weights_below_1() -> None:
    (left,) = arm_drawn.transition_identity(
        _Tagged(_client()), _Tagged([0.0] * FRAMES), CLIPS, {"blend": TRACK}, 720.0
    )
    assert left.failures == ()
    assert left.checked == FRAMES and left.partial == FRAMES - 1  # all but frame 0 (Stand alone) are mid-ramp
    assert 0 < left.zero < FRAMES  # the literal "drawn as the clip" frames, and the turned ones


def test_a_client_that_reads_walk_from_another_position_fails_at_weights_below_1() -> None:
    # e.g. Walk read from 0 when it took over, or at the master's (Stand's) position: 0.5 s off the record
    (left,) = arm_drawn.transition_identity(
        _Tagged(_client(read_walk_at=-0.5)), _Tagged([0.0] * FRAMES), CLIPS, {"blend": TRACK}, 720.0
    )
    assert any(f.startswith("AC-5(a) Left") for f in left.failures)


def test_a_client_that_weights_stand_alone_fails_at_weights_below_1() -> None:
    # the correction scaled by Stand's weight only (S26-ac's applier): Walk's rows never reach the drawn arm
    (left,) = arm_drawn.transition_identity(
        _Tagged([0.0] * FRAMES), _Tagged([0.0] * FRAMES), CLIPS, {"blend": TRACK}, 720.0
    )
    assert any(f.startswith("AC-5(a) Left") for f in left.failures)
