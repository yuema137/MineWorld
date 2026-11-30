"""`mwcast.sit_gates.is_cut`: the one rule that accepts a recorded `cut` seat (PR S34-f §5.4; D-s4-1), shared
by the sit-gates probe's recording and `scripts/check_cast.py` CC-13 (red-team review of #608, 2026-11-30)."""

from __future__ import annotations

import importlib.util

from conftest import REPO_ROOT

from mwcast.sit_gates import ROM_DEG, is_cut

HIP_END = ROM_DEG["hip_flexion"][1]


def test_a_cut_is_accepted_only_past_the_hip_range_or_out_of_reach() -> None:
    assert is_cut({"cut": True, "height_m": 0.45, "seat_flexion_deg": HIP_END + 5.0})
    # inside the range a recorded cut is refused (kills an always-true rule)
    assert not is_cut({"cut": True, "height_m": 0.45, "seat_flexion_deg": HIP_END - 5.0})
    assert not is_cut({"cut": True, "height_m": 0.45})  # unmeasured never cuts
    assert not is_cut({"cut": False, "height_m": 0.45, "seat_flexion_deg": HIP_END + 5.0})
    # D-s4-1: the legs reach the floor from neither set
    assert is_cut(
        {"cut": True, "unreached": True, "height_m": 0.45, "reach_m": {"chair": 0.41, "stool": 0.43}}
    )
    assert not is_cut(
        {"cut": True, "unreached": True, "height_m": 0.45, "reach_m": {"chair": 0.41, "stool": 0.46}}
    )


def test_check_cast_judges_a_cut_by_the_same_rule() -> None:
    spec = importlib.util.spec_from_file_location("check_cast", REPO_ROOT / "scripts" / "check_cast.py")
    assert spec is not None and spec.loader is not None
    check_cast = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(check_cast)
    assert check_cast.is_cut is is_cut
    assert check_cast.SIT_ROM_DEG is ROM_DEG
