"""How a body holds its arms beside a taken seat (#1159, `mwcast/seated_arms.py`), on a box person whose
answers are checkable by hand: a trunk, two thighs, and a left arm of thin rods with the elbow far out."""

from __future__ import annotations

from dataclasses import replace

import numpy as np
import pytest
from contact_shapes import box

from mwcast import arm_bake, seated_arms
from mwcast.seated_arms import Arm
from mwcast.seated_dump import Moment, Move, Sitter

C = 0.005
SHOULDER, ELBOW, WRIST = (
    np.array([0.18, 0.95, 0.0]),
    np.array([0.36, 0.72, 0.0]),
    np.array([0.24, 0.68, 0.22]),
)


def _sitter(*, thigh_top: float = 0.60) -> Sitter:
    """Trunk x ±0.15, thighs x 0.02 to 0.17 and mirrored, up to `thigh_top`; the arm's vertices lie on its two
    bones and a 4 cm hand."""
    parts = [
        box((-0.15, 0.45, -0.10), (0.15, 1.05, 0.10)),
        box((0.02, 0.45, 0.05), (0.17, thigh_top, 0.50)),
        box((-0.17, 0.45, 0.05), (-0.02, thigh_top, 0.50)),
    ]
    points: list[arm_bake.Floats] = []
    faces: list[arm_bake.Ints] = []
    n = 0
    for v, f in parts:
        points.append(v)
        faces.append(f + n)
        n += len(v)
    t = np.linspace(0.5, 1.0, 6)[:, None]
    upper, lower = SHOULDER + t * (ELBOW - SHOULDER), ELBOW + t * (WRIST - ELBOW)
    hand = np.array([WRIST + (x, y, 0.03) for x in (-0.02, 0.02) for y in (-0.01, 0.01)])
    whole = np.vstack([*points, upper, lower, hand])
    shares = [np.zeros(len(whole)) for _ in range(3)]
    shares[0][n : n + 6] = shares[1][n + 6 : n + 12] = shares[2][n + 12 :] = 1.0
    left = (shares[0], shares[1], shares[2])
    none = (np.zeros(len(whole)), np.zeros(len(whole)), np.zeros(len(whole)))
    still = np.eye(3)
    bones = {
        "LeftUpperArm": Move(still, SHOULDER),
        "LeftLowerArm": Move(still, ELBOW),
        "LeftHand": Move(still, WRIST),
        "LeftUpperLeg": Move(still, np.array([0.1, 0.52, 0.0])),
    }
    f = np.vstack(faces).astype(np.int64)
    seated = Moment("idle", 0.0, bones, whole)
    return Sitter(
        "box", "chair", False, 10.0, f, {"Left": left, "Right": none}, np.ones(len(f), bool), [seated]
    )


def test_the_hand_comes_to_lie_on_the_thigh_and_the_arm_reaches_less() -> None:
    sitter = _sitter()
    seated = sitter.seated()
    arm, core = Arm(sitter, seated, "Left"), sitter.core(seated)
    place = seated_arms.find_place(arm, core, C)
    assert place is not None and place.kind == "leg"
    solved = arm.solve(Move(np.eye(3), place.move), place.elbow_deg, 1.0)
    assert solved is not None
    hand = arm.drawn(solved, arm.palm)
    assert abs(float(hand[:, 1].min()) - 0.60) <= seated_arms.LIES_WITHIN_M
    assert 0.0 < float(hand[:, 0].mean()) < 0.17
    assert place.reach_m < arm.reach_m(arm.points[arm.wide]) - 0.03
    assert float(arm_bake.signed_m(core, arm.drawn(solved, arm.look)).min()) >= -C - 1e-3


def test_an_arm_that_is_narrow_enough_is_moved_as_little_as_it_can_be() -> None:
    near = seated_arms.Place(np.zeros(3), 10.0, seated_arms.ENOUGH_M, "leg", 10.0)
    narrower = replace(near, reach_m=0.15, turned_deg=60.0)
    wide = [replace(near, reach_m=0.320 - k * 0.001, turned_deg=1.0 + k) for k in range(20)]
    assert seated_arms.best_first([*wide, narrower, near])[0] == near
    assert seated_arms.best_first(wide)[0] == wide[17]  # 303 mm, as good as the narrowest, 301
    assert seated_arms.best_first([]) == []


def test_without_a_leg_to_lie_on_the_hand_gets_a_free_place() -> None:
    sitter = _sitter(thigh_top=0.46)
    seated = sitter.seated()
    place = seated_arms.find_place(Arm(sitter, seated, "Left"), sitter.core(seated), C)
    assert place is not None and place.kind == "free"


def test_the_hand_follows_the_thigh() -> None:
    """The place is stored against the thigh bone: when the thigh has sunk, the hand goes along."""
    sitter = _sitter()
    seated = sitter.seated()
    sunk = {**seated.bones, "LeftUpperLeg": Move(np.eye(3), np.array([0.1, 0.47, 0.0]))}
    moments = [replace(seated, phase="down", bones=sunk), seated]
    row, _ = seated_arms.solve_arm(replace(sitter, moments=moments), "Left", C)
    place = np.array(row["place_m"])
    arm = Arm(sitter, moments[0], "Left")
    held = Move(np.eye(3), place)
    solved = arm.solve(arm.leg.then(held).then(arm.hand.back()), 0.0, 1.0)
    before = Arm(sitter, seated, "Left")
    there = before.solve(before.leg.then(held).then(before.hand.back()), 0.0, 1.0)
    assert solved is not None and there is not None
    assert solved.wrist == pytest.approx(there.wrist - (0.0, 0.05, 0.0), abs=1e-6)


def test_the_course_is_one_movement_and_never_faster_than_asked() -> None:
    times = [k / 10 for k in range(20)]
    free = [1.0] * 5 + [0.0] + [1.0] * 7 + [0.4] + [1.0] * 6
    down = seated_arms.course(free, times, 2.0, outward=False)
    assert down[:6] == [0.0] * 6 and down[13] <= 0.4 and down[-1] > 0.9
    assert all(v <= f + 1e-9 for v, f in zip(down, free, strict=True))
    assert max(abs(b - a) for a, b in zip(down, down[1:], strict=False)) <= 0.2 + 1e-3
    up = seated_arms.course(free[::-1], times, 2.0, outward=True)
    assert up == down[::-1]


def test_the_quaternion_turns_as_the_matrix_does() -> None:
    turn = arm_bake.rotation(np.array([0.2, -1.0, 0.4]), 137.0)
    x, y, z, w = seated_arms._quaternion(turn)  # pyright: ignore[reportPrivateUsage]
    p = np.array([0.3, -0.2, 0.9])
    q = np.array([x, y, z])
    assert p + 2 * np.cross(q, np.cross(q, p) + w * p) == pytest.approx(turn @ p, abs=1e-5)


def test_two_boxes_side_by_side_meet_by_their_overlap() -> None:
    v, f = box((0.0, 0.0, 0.0), (0.2, 1.0, 1.0))
    fine = np.vstack([v, [[0.19, 0.5, 0.5]]])
    aside = np.array([0.18, 0.0, 0.0])
    assert seated_arms.depth_mm((fine, f), (v + aside, f)) == pytest.approx(10.0, abs=0.1)
    assert seated_arms.depth_mm((v, f), (v + (0.3, 0.0, 0.0), f)) == 0.0
