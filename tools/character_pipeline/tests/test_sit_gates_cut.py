"""`mwcast.sit_gates.is_cut`: the one rule that accepts a recorded `cut` seat (PR S34-f §5.4; D-s4-1), shared
by the sit-gates probe's recording and `scripts/check_cast.py` CC-13 (red-team review of #608, 2026-11-30);
and `set_for`, the set a seat takes (SD-34f-2's rule, coordinator decision 2 of 2026-12-01)."""

from __future__ import annotations

import importlib.util

from conftest import REPO_ROOT

from mwcast.sit_gates import ROM_DEG, is_cut, set_for

HIP_END = ROM_DEG["hip_flexion"][1]
# hana-sato's recorded reaches (session 11): the takes' seat heights measured on her body; midpoint 0.4682 m
HANA = {"chair": 0.444957, "stool": 0.491535}


def test_a_cut_is_accepted_only_past_the_hip_range_or_out_of_reach() -> None:
    assert is_cut({"cut": True, "height_m": 0.45, "seat_flexion_deg": HIP_END + 5.0})
    # inside the range a recorded cut is refused (kills an always-true rule)
    assert not is_cut({"cut": True, "height_m": 0.45, "seat_flexion_deg": HIP_END - 5.0})
    assert not is_cut({"cut": True, "height_m": 0.45})  # unmeasured never cuts
    assert not is_cut({"cut": False, "height_m": 0.45, "seat_flexion_deg": HIP_END + 5.0})
    # D-s4-1 with SD-34f-2's set: a 0.45 m seat is below hana's midpoint, so it takes the chair set, which
    # does not reach; the stool set reaching it does not count
    assert is_cut({"cut": True, "unreached": True, "height_m": 0.45, "reach_m": HANA})
    # a set that reaches the seat it takes: a recorded reach cut is refused
    assert not is_cut(
        {"cut": True, "unreached": True, "height_m": 0.45, "reach_m": {"chair": 0.46, "stool": 0.41}}
    )
    # on a seat above the midpoint the stool set is judged
    assert is_cut({"cut": True, "unreached": True, "height_m": 0.6893, "reach_m": HANA})
    # no recorded reach: not cut (unmeasured never cuts)
    assert not is_cut({"cut": True, "unreached": True, "height_m": 0.45})


def test_the_set_is_the_take_seat_height_nearest_the_seat() -> None:
    assert set_for({"height_m": 0.45, "reach_m": HANA}) == "chair"
    assert set_for({"height_m": 0.47, "reach_m": HANA}) == "stool"
    # at the midpoint the higher take is chosen ("the stool set only at or above the midpoint")
    assert set_for({"height_m": 0.5, "reach_m": {"chair": 0.4, "stool": 0.6}}) == "stool"
    assert set_for({"height_m": 0.499, "reach_m": {"chair": 0.4, "stool": 0.6}}) == "chair"
    assert set_for({"height_m": 0.45, "reach_m": {"chair": -1.0, "stool": 0.79}}) is None


def test_check_cast_judges_a_cut_by_the_same_rule() -> None:
    spec = importlib.util.spec_from_file_location("check_cast", REPO_ROOT / "scripts" / "check_cast.py")
    assert spec is not None and spec.loader is not None
    check_cast = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(check_cast)
    assert check_cast.is_cut is is_cut
    assert check_cast.set_for is set_for
    assert check_cast.SIT_ROM_DEG is ROM_DEG
