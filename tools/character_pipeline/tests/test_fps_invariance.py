"""`mwcast.fps_invariance.judge` (PR S34-f §15 session 14): a person's pose recorded at several frame rates
is judged equal within the tolerance file's smallest contact bound and two drift ticks; a seated person that
turns, or a pose that moves with the frame rate, fails; the probe's record is parsed strictly; and the drift
step is read from the client's own script."""

from __future__ import annotations

import copy
import math
from pathlib import Path

import pytest
from conftest import REPO_ROOT

from mwcast import fps_invariance
from mwcast.fps_invariance import Record, Sample
from mwcast.tolerances import Tolerances

STEP = 0.0006


def rows(yaw: float = 90.0, foot_x: float = 0.1) -> list[Sample]:
    return [
        Sample(
            t_s=t,
            yaw_deg=yaw,
            points={
                "node": (0.0, 0.0, 0.0),
                "Hips": (0.0, 0.9, 0.0),
                "LeftShoulder": (0.1, 1.4, 0.0),
                "LeftFoot": (foot_x, 0.05, 0.1),
            },
            state="move",
            off_rest_deg=84.0,
            stand_advance_s=1.0,
        )
        for t in range(1, fps_invariance.SECONDS + 1)
    ]


def records() -> dict[int, Record]:
    rec = Record(standing=rows(), seated=rows(), seated_facing_deg=90.0, seated_loop_wrapped=True)
    return {rate: copy.deepcopy(rec) for rate in fps_invariance.RATES}


def test_a_standing_person_at_rest_makes_the_check_fail() -> None:
    # a frozen standing person (rest pose, the state machine still at Start) compared rest poses and passed
    recs = records()
    for rate in fps_invariance.RATES:
        for row in recs[rate].standing:
            row.state = "Start"
            row.off_rest_deg = 0.04
    found = fps_invariance.judge(recs, Tolerances.load(), STEP)
    assert found and all(f.what == "not in its standing loop (deg from rest)" for f in found)


def test_a_standing_person_held_in_a_clip_pose_makes_the_check_fail() -> None:
    # red team, re-check of 0479b908: frozen in a clip pose at rate 0 -- in `move`, drawn off its rest,
    # identical at every rate -- passed the off-rest condition; its Stand clip does not advance
    recs = records()
    for rate in fps_invariance.RATES:
        for row in recs[rate].standing:
            row.stand_advance_s = 0.0
    found = fps_invariance.judge(recs, Tolerances.load(), STEP)
    assert found and all(f.what == "its Stand clip did not play (s advanced in 1 s)" for f in found)


def test_equal_records_pass_and_small_differences_stay_inside() -> None:
    tol = Tolerances.load()
    recs = records()
    # a tick's drift and a millimetre: inside the bounds
    recs[240].standing[2].yaw_deg = 90.0 + math.degrees(STEP)
    recs[240].seated[3].points["LeftFoot"] = (0.101, 0.05, 0.1)
    assert fps_invariance.judge(recs, tol, STEP) == []


def test_a_seated_turn_and_a_rate_dependent_pose_fail() -> None:
    tol = Tolerances.load()
    recs = records()
    # the seated person turned on the seat by 3 ticks (the seated drift); at every rate alike, so only the
    # facing check can see it
    for rate in fps_invariance.RATES:
        recs[rate].seated[4].yaw_deg = 90.0 + 3.0 * math.degrees(STEP)
    found = fps_invariance.judge(recs, tol, STEP)
    assert {f.what for f in found} == {"turned from the seat's facing deg"}
    recs = records()
    # a foot 5 mm elsewhere at 144 frames/s than at 30: beyond item.overlap.parts
    recs[144].standing[0].points["LeftFoot"] = (0.105, 0.05, 0.1)
    found = fps_invariance.judge(recs, tol, STEP)
    assert [(f.who, f.rate, f.what) for f in found] == [("standing", 144, "LeftFoot position difference mm")]


def probe_row(t: int) -> dict[str, object]:
    """A row as `fps_invariance.gd` writes it (JSON numbers and arrays)."""
    return {
        "t_s": t,
        "yaw_deg": 90.0,
        "node": [0.0, 0.0, 0.0],
        "Hips": [0.0, 0.9, 0.0],
        "LeftShoulder": [0.1, 1.4, 0.0],
        "LeftFoot": [0.1, 0.05, 0.1],
        "state": "move",
        "off_rest_deg": 84.0,
        "stand_advance_s": 1.0,
    }


def test_the_probes_record_is_parsed_and_a_missing_field_is_refused() -> None:
    standing = [probe_row(t) for t in range(1, fps_invariance.SECONDS + 1)]
    raw: dict[str, object] = {
        "standing": standing,
        "seated": [probe_row(t) for t in range(1, fps_invariance.SECONDS + 1)],
        "seated_facing_deg": 90.0,
        "seated_loop_wrapped": True,
    }
    assert fps_invariance.parse_record(raw) == records()[fps_invariance.RATES[0]]
    # a record without the Stand clip's advance is never read as an advance of 0 or of 1: it is an error
    del standing[0]["stand_advance_s"]
    with pytest.raises(fps_invariance.FpsInvarianceError):
        fps_invariance.parse_record(raw)


def test_the_drift_step_is_the_clients_own() -> None:
    assert fps_invariance.drift_step(REPO_ROOT) == STEP


def test_a_larger_drift_step_is_refused_not_a_wider_bound(tmp_path: Path) -> None:
    scripts = tmp_path / "clients" / "3d-spike" / "scripts"
    scripts.mkdir(parents=True)
    (scripts / "npc.gd").write_text("\t\trotation.y += sin(_t * 0.35) * 0.0012\n", encoding="utf-8")
    with pytest.raises(fps_invariance.FpsInvarianceError):
        fps_invariance.drift_step(tmp_path)
