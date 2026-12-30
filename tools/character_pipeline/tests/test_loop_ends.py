"""A looped clip ends as it starts where its spec asks for it (#1058): the method on made-up joints, and every
committed clip library against its own spec, whichever specs there are."""

from __future__ import annotations

import importlib.util
import json
import math
from pathlib import Path
from types import ModuleType
from typing import Any

import pytest

from mwcast.glb import accessor, read_glb

CLIENT = Path(__file__).resolve().parents[3] / "clients" / "3d-spike"
BLENDER = CLIENT / "tools" / "blender"
SPECS = sorted((BLENDER / "clips").glob("*.json"))
# A joint's turn between the two ends of a loop that ends as it starts: what single precision leaves, degrees.
SAME_DEG = 0.1


def _module() -> ModuleType:
    spec = importlib.util.spec_from_file_location("loop_ends", BLENDER / "loop_ends.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


loop_ends: Any = _module()
Quat = tuple[float, float, float, float]


def _about(axis: tuple[float, float, float], deg: float) -> Quat:
    half = math.radians(deg) / 2.0
    return (math.cos(half), *(math.sin(half) * a for a in axis))  # type: ignore[return-value]


def _apart(a: Quat, b: Quat) -> float:
    return math.degrees(2.0 * math.acos(min(1.0, abs(sum(x * y for x, y in zip(a, b, strict=True))))))


# No clip of the library: a tail that wags about the upright while it drifts by `ends` degrees
# about a slant axis, and 3 cm.
SLANT = (0.6, 0.0, 0.8)


def _wag(ends: float, frames: int = 31) -> tuple[list[Quat], list[tuple[float, float, float]]]:
    shares = [i / (frames - 1) for i in range(frames)]
    # the drift is about another axis than the wag: only then does the side matter on which it is taken back
    wag = [_about((0.0, 1.0, 0.0), 40.0 + 25.0 * math.sin(2.0 * math.pi * s)) for s in shares]
    turns = [loop_ends.times(_about(SLANT, ends * s), w) for s, w in zip(shares, wag, strict=True)]
    return turns, [(0.03 * s, 1.0, 0.0) for s in shares]


@pytest.mark.parametrize("ends", [4.0, -17.0, 0.0])
def test_a_joints_track_ends_as_it_starts_and_no_frame_leaves_the_recording_by_more_than_the_step(
    ends: float,
) -> None:
    turns, places = _wag(ends)
    closed, moved, spread = loop_ends.spread(turns, places, 20.0)
    assert spread == pytest.approx(abs(ends), abs=1e-6)
    assert closed[0] == pytest.approx(turns[0]) and moved[0] == pytest.approx(places[0])
    assert _apart(closed[-1], closed[0]) < 1e-4 and moved[-1] == pytest.approx(places[0])
    for i, (was, now) in enumerate(zip(turns, closed, strict=True)):
        assert _apart(was, now) == pytest.approx(abs(ends) * i / (len(turns) - 1), abs=1e-3)


def test_the_two_signs_of_one_rotation_are_no_step() -> None:
    turns, places = _wag(3.0)
    turns[-1] = tuple(-x for x in turns[-1])  # type: ignore[assignment]
    assert loop_ends.spread(turns, places, 20.0)[2] == pytest.approx(3.0, abs=1e-6)


def test_a_loop_whose_ends_are_further_apart_than_the_clip_allows_is_refused() -> None:
    with pytest.raises(loop_ends.LoopError, match="17.00 deg apart, more than the 12 deg"):
        loop_ends.spread(*_wag(17.0), 12.0)


@pytest.mark.parametrize(
    "action",
    [
        {"spread_step_deg": 5.0},
        {"loop": True, "there_and_back": True, "spread_step_deg": 5.0},
        {"loop": True, "spread_step_deg": 0},
        {"loop": True, "spread_step_deg": True},
        {"loop": True, "spread_step_deg": "5"},
    ],
)
def test_a_spec_that_asks_for_it_wrongly_is_refused(action: dict[str, object]) -> None:
    with pytest.raises(loop_ends.LoopError, match="wag"):
        loop_ends.limit_of({"name": "wag", **action})


def test_a_spec_that_does_not_ask_gets_nothing() -> None:
    assert loop_ends.limit_of({"name": "wag", "loop": True}) is None


def _closed_actions() -> list[tuple[str, str]]:
    return [
        (path.stem, action["name"])
        for path in SPECS
        for action in json.loads(path.read_text(encoding="utf-8")).get("actions", [])
        if action.get("there_and_back") or "spread_step_deg" in action
    ]


def test_only_the_clip_the_operator_approved_asks_for_its_recording_to_be_changed() -> None:
    """PR S34-f §16: another clip here needs the operator's yes first, not an edit of this line."""
    asking = [
        (path.stem, action["name"])
        for path in SPECS
        for action in json.loads(path.read_text(encoding="utf-8")).get("actions", [])
        if "spread_step_deg" in action
    ]
    assert asking == [("sit_chair_lib", "SitIdle")]


@pytest.mark.parametrize(("library", "action"), _closed_actions())
def test_a_committed_loop_ends_as_its_spec_says(library: str, action: str) -> None:
    """The library was made again after its spec was changed: every joint ends the loop as it starts it."""
    glb = read_glb(CLIENT / "assets" / "characters" / f"{library}.glb")
    animations: Any = glb.document["animations"]
    nodes: Any = glb.document["nodes"]
    animation = next(a for a in animations if a["name"] == action)
    worst = (0.0, "")
    for channel in animation["channels"]:
        if channel["target"]["path"] != "rotation":
            continue
        track = accessor(glb, animation["samplers"][channel["sampler"]]["output"])
        first, last = track[0], track[-1]
        worst = max(worst, (_apart(first, last), nodes[channel["target"]["node"]]["name"]))  # type: ignore[arg-type]
    assert worst[0] < SAME_DEG, (
        f"{library} {action}: {worst[1]} turns by {worst[0]:.2f} deg where the loop starts over"
    )
