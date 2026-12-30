"""`mwcast.sit_gates.is_cut`: the one rule that accepts a recorded `cut` seat (PR S34-f §5.4; D-s4-1), shared
by the sit-gates probe's recording and `scripts/check_cast.py` CC-14 (red-team review of #608, 2026-11-30);
and `set_for`, the set a seat takes (SD-34f-2's rule, coordinator decision 2 of 2026-12-01)."""

from __future__ import annotations

import importlib.util
import sys

import pytest
from conftest import REPO_ROOT

from mwcast.sit_gates import ROM_DEG, is_cut, set_for

HIP_END = ROM_DEG["hip_flexion"][1]
ORDER = ["chair", "stool"]
# hana-sato's recorded reaches (session 11): the takes' seat heights measured on her body; midpoint 0.4682 m
HANA = {"chair": 0.444957, "stool": 0.491535}


def seat(height: float, reach: dict[str, float], **more: object) -> dict[str, object]:
    return {"height_m": height, "reach_m": reach, "sets_by_take": ORDER, **more}


def test_a_cut_is_accepted_only_past_the_hip_range_or_out_of_reach() -> None:
    assert is_cut({"cut": True, "height_m": 0.45, "seat_flexion_deg": HIP_END + 5.0})
    # inside the range a recorded cut is refused (kills an always-true rule)
    assert not is_cut({"cut": True, "height_m": 0.45, "seat_flexion_deg": HIP_END - 5.0})
    assert not is_cut({"cut": True, "height_m": 0.45})  # unmeasured never cuts
    assert not is_cut({"cut": False, "height_m": 0.45, "seat_flexion_deg": HIP_END + 5.0})
    # D-s4-1 with SD-34f-2's set: a 0.45 m seat is below hana's midpoint, so it takes the chair set, which
    # does not reach; the stool set reaching it does not count
    assert is_cut(seat(0.45, HANA, cut=True, unreached=True))
    # a set that reaches the seat it takes: a recorded reach cut is refused
    assert not is_cut(seat(0.45, {"chair": 0.46, "stool": 0.48}, cut=True, unreached=True))
    # on a seat above both reaches too
    assert is_cut(seat(0.6893, HANA, cut=True, unreached=True))
    # no recorded reach or take order: not cut (unmeasured never cuts)
    assert not is_cut({"cut": True, "unreached": True, "height_m": 0.45, "reach_m": HANA})


def test_the_stool_set_only_at_or_above_the_midpoint() -> None:
    assert set_for(seat(0.45, HANA)) == "chair"
    assert set_for(seat(0.47, HANA)) == "stool"
    assert set_for(seat(0.5, {"chair": 0.4, "stool": 0.6})) == "stool"
    # out of its reach the feet hang whatever the set: the lowest take, not the half-standing one (#1169)
    assert set_for(seat(0.6893, HANA)) == "chair"
    assert set_for(seat(0.499, {"chair": 0.4, "stool": 0.6})) == "chair"
    # the higher take is the takes' fact: reaches a hair apart in the other order still put a seat well below
    # their midpoint on the chair set (ines-duarte's 0.4899 / 0.4901, either way round, at the 0.4475 m bench)
    assert set_for(seat(0.4475, {"chair": 0.490058, "stool": 0.489891})) == "chair"
    assert set_for(seat(0.45, {"chair": -1.0, "stool": 0.79})) is None


def test_check_cast_judges_a_cut_by_the_same_rule(monkeypatch: pytest.MonkeyPatch) -> None:
    # check_cast imports its neighbour `cast_neck_check` (main's neck gate) from its own directory
    monkeypatch.setattr(sys, "path", [str(REPO_ROOT / "scripts"), *sys.path])
    spec = importlib.util.spec_from_file_location("check_cast", REPO_ROOT / "scripts" / "check_cast.py")
    assert spec is not None and spec.loader is not None
    check_cast = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(check_cast)
    assert check_cast.is_cut is is_cut
    assert check_cast.set_for is set_for
    assert check_cast.SIT_ROM_DEG is ROM_DEG
