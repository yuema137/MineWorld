"""The offline arm-clearance search (PR S26-ac revision 5, `mwcast/arm_bake.py`) on a box trunk with a
hand-placed arm: the answer is checkable by hand, and the search's own instrument is G-9w's
(`contact.inside`)."""

from __future__ import annotations

import math
from dataclasses import replace

import numpy as np
import pytest
from contact_shapes import box

from mwcast import arm_bake
from mwcast.contact import TriMesh

C = 0.005
SHOULDER = np.array([0.18, 1.45, 0.0])
ELBOW = np.array([0.18, 1.15, 0.0])
WRIST = np.array([0.18, 0.90, 0.0])


def _pose(upper_x: float, lower_x: float, *, at_pivot: bool = False) -> arm_bake.Pose:
    """A box trunk (x ±0.15 m, y 0.9-1.5 m, z ±0.1 m) and a left arm hanging beside it: 6 upper-arm points at
    x = `upper_x` (y 1.30-1.15), 6 forearm points at x = `lower_x` (y 1.10-0.95). Forward is +z, so the body's
    left is +x."""
    # with `at_pivot` the trunk reaches past the shoulder (x to 0.25 m) and one upper-arm point sits on the
    # shoulder's own axis, inside it: no abduction moves that point at all
    v, f = box((-0.15, 0.9, -0.1), (0.25 if at_pivot else 0.15, 1.5, 0.1))
    ys_up = np.linspace(1.30, 1.15, 6)
    ys_low = np.linspace(1.10, 0.95, 6)
    arm: list[tuple[float, float, float]] = [(upper_x, float(y), 0.0) for y in ys_up]
    arm += [(lower_x, float(y), 0.0) for y in ys_low]
    if at_pivot:
        arm[0] = (float(SHOULDER[0]), float(SHOULDER[1]), 0.0)
    pts = np.vstack([v, np.array(arm)])
    n = v.shape[0]
    upper = np.arange(n, n + 6, dtype=np.int64)
    lower = np.arange(n + 6, n + 12, dtype=np.int64)
    group = np.array(["torso"] * n + ["upper_arm"] * 6 + ["sleeve"] * 6)
    weight = np.array([0.0] * n + [1.0] * 12)
    return arm_bake.Pose(
        pts,
        TriMesh(v, f),
        upper,
        lower,
        weight,
        SHOULDER,
        ELBOW,
        WRIST,
        np.array([0.0, 1.55, 0.0]),
        np.array([0.0, 1.0, 0.0]),
        np.array([0.0, 0.0, 1.0]),
        np.array([1.0, 0.0, 0.0]),
        group,
    )


def _turned_clear(pose: arm_bake.Pose, deg: float) -> bool:
    r = arm_bake.rotation(np.array([0.0, 0.0, 1.0]), deg)
    moved = SHOULDER + (pose.positions[np.concatenate([pose.upper, pose.lower])] - SHOULDER) @ r.T
    return bool(arm_bake.signed_m(pose.core, moved).min() >= C)


def test_an_arm_inside_the_trunk_is_abducted_by_the_smallest_clearing_angle() -> None:
    pose = _pose(0.14, 0.14)

    found = arm_bake.solve(pose, C)

    assert not found.unreached and found.shift_m == 0.0
    assert found.theta_deg > 0.0
    assert _turned_clear(pose, found.theta_deg)
    assert not _turned_clear(pose, found.theta_deg - 2 * arm_bake.THETA_TOL_DEG)  # bisected, not the 2° grid

    # by hand: a point d below the shoulder and 0.04 m inboard of it reaches x = 0.155 (c outside the face at
    # 0.15) turning by asin(-0.025 / R) + atan2(0.04, d), R = hypot(d, 0.04); the binding point is the one
    # nearest the shoulder (the shallowest radius), not the deepest
    def need(d: float) -> float:
        return math.degrees(math.asin(-0.025 / math.hypot(d, 0.04)) + math.atan2(0.04, d))

    by_hand = max(
        need(1.45 - y) for y in np.concatenate([np.linspace(1.30, 1.15, 6), np.linspace(1.10, 0.95, 6)])
    )
    assert found.theta_deg == pytest.approx(by_hand, abs=arm_bake.THETA_TOL_DEG)


def test_an_arm_already_clear_by_c_bakes_to_zero_exactly() -> None:
    found = arm_bake.solve(_pose(0.16, 0.16), C)

    assert (found.theta_deg, found.shift_m, found.unreached) == (0.0, 0.0, False)


def test_an_arm_no_legal_abduction_clears_is_unreached_and_never_forced() -> None:
    found = arm_bake.solve(_pose(0.14, 0.14, at_pivot=True), C)

    assert found.unreached and (found.theta_deg, found.shift_m) == (0.0, 0.0)
    # the deepest point is 100 mm inside (the z faces at ±0.1 m), so the residual is that plus c
    assert found.residual_mm == pytest.approx(105.0, abs=0.5)


def test_the_sign_is_g9ws_inside_negative_outside_positive() -> None:
    pose = _pose(0.14, 0.16)
    signed = arm_bake.signed_m(pose.core, np.array([[0.14, 1.2, 0.0], [0.16, 1.2, 0.0]]))

    assert signed[0] == pytest.approx(-0.01, abs=1e-6) and signed[1] == pytest.approx(0.01, abs=1e-6)


def test_the_two_bone_solve_keeps_both_lengths_and_moves_the_wrist_only_outward() -> None:
    bent = ELBOW + np.array([0.0, 0.0, 0.06])  # a relaxed elbow, bent forward
    target = WRIST + np.array([0.03, 0.0, 0.0])
    solved = arm_bake._two_bone(SHOULDER, bent, WRIST, target)  # pyright: ignore[reportPrivateUsage]

    assert solved is not None
    elbow, _r1, flexion = solved
    assert float(np.linalg.norm(elbow - SHOULDER)) == pytest.approx(float(np.linalg.norm(bent - SHOULDER)))
    assert float(np.linalg.norm(target - elbow)) == pytest.approx(float(np.linalg.norm(WRIST - bent)))
    assert float(elbow[2]) > 0.0  # the pole held: the elbow stays bent forward
    assert 0.0 <= flexion <= arm_bake.ELBOW_FLEXION_MAX_DEG
    out_of_reach = WRIST + np.array([0.0, -1.0, 0.0])
    assert arm_bake._two_bone(SHOULDER, bent, WRIST, out_of_reach) is None  # pyright: ignore[reportPrivateUsage]


def test_a_forearm_in_the_thigh_after_the_abduction_takes_the_lateral_wrist_offset() -> None:
    pose = _pose(0.16, 0.16)
    # a thigh box at forearm height, reaching 10 mm past the forearm (x to 0.17 m); the elbow is bent forward
    tv, tf = box((0.0, 0.85, -0.08), (0.17, 1.12, 0.08))
    trunk = pose.core
    core = TriMesh(np.vstack([trunk.vertices, tv]), np.vstack([trunk.faces, tf + trunk.vertices.shape[0]]))
    bent = ELBOW + np.array([0.0, 0.0, 0.06])
    pose = replace(pose, core=core, elbow=bent)

    found = arm_bake.solve(pose, C)

    assert not found.unreached
    assert found.theta_deg == 0.0  # the upper arm was clear: the offset alone moves the forearm out
    assert 0.0 < found.shift_m <= 0.05
