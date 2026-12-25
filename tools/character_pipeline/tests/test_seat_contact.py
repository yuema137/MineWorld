"""G-13's seat-contact bound has one source, `sit_joint_ranges.json` `seat_contact` (PR S34-f §15 session
14, red team R2, option (b)): every reader of the sit gates takes it from there, and `pose_sheet.gd`
(step-26, on main before S34-f), which keeps its own constant, is pinned equal to it here (existing debt)."""

from __future__ import annotations

import importlib.util
import sys

import pytest
from conftest import REPO_ROOT

from mwcast import sit_gates


def test_the_pose_sheet_keeps_g13_equal_to_the_one_source() -> None:
    text = (REPO_ROOT / "tools/character_pipeline/godot/pose_sheet.gd").read_text(encoding="utf-8")
    line = next(ln for ln in text.splitlines() if ln.startswith("const SEAT_MM := "))
    assert float(line.split(":=")[1]) == sit_gates.seat_contact_mm() == 20.0


def test_check_cast_reads_the_same_source(monkeypatch: pytest.MonkeyPatch) -> None:
    # check_cast imports its neighbour `cast_neck_check` (main's neck gate) from its own directory
    monkeypatch.setattr(sys, "path", [str(REPO_ROOT / "scripts"), *sys.path])
    spec = importlib.util.spec_from_file_location("check_cast", REPO_ROOT / "scripts" / "check_cast.py")
    assert spec is not None and spec.loader is not None
    check_cast = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(check_cast)
    assert check_cast.sit_seat_mm() == sit_gates.seat_contact_mm()
