"""The arm bake's tables (`mwcast/arm_tables.py`, format 2: one block per locomotion clip) and their rows
(`mwcast/arm_bake.clip_rows`): a later round's table adds onto the earlier one frame by frame in every clip,
the rounds stop when a round adds nothing in any clip, each clip is indexed by its own playback position, and
the strap grip's arm is skipped in Stand only."""

from __future__ import annotations

from pathlib import Path

import pytest

from mwcast import arm_bake, arm_tables, ground


def _block(theta: list[float], shift: list[float], unreached: list[str] | None = None) -> dict[str, object]:
    return {
        "frames": len(theta),
        "arms": {"Left": {"theta_deg": theta, "shift_m": shift}},
        "unreached": unreached or [],
    }


def _table(**clips: dict[str, object]) -> dict[str, object]:
    still = _block([0.0, 0.0], [0.0, 0.0])
    return {"body": "b", "clips": {"Stand": still, "Walk": still, "Jog_Fwd": still, **clips}}


def test_a_later_round_adds_onto_the_earlier_one_frame_by_frame_in_every_clip() -> None:
    first = _table(Stand=_block([12.0, 12.5, 13.0], [0.0, 0.0, 0.001]), Walk=_block([3.0, 0.0], [0.0, 0.0]))
    later = _table(Stand=_block([0.0, 1.2, 0.3], [0.0, 0.002, 0.0]), Walk=_block([0.5, 0.25], [0.0, 0.0]))

    combined = arm_tables._combined(first, later)  # pyright: ignore[reportPrivateUsage]

    clips = combined["clips"]
    assert isinstance(clips, dict)
    stand = {"Left": {"theta_deg": [12.0, 13.7, 13.3], "shift_m": [0.0, 0.002, 0.001]}}
    assert clips["Stand"]["arms"] == stand
    assert clips["Walk"]["arms"] == {"Left": {"theta_deg": [3.5, 0.25], "shift_m": [0.0, 0.0]}}


def test_a_round_that_adds_nothing_in_any_clip_ends_the_rounds() -> None:
    adds = arm_tables._adds  # pyright: ignore[reportPrivateUsage]
    assert not adds(_table())
    # a frame found short by less than the search's resolution (0.1 deg, 1 mm) is settled
    assert not adds(_table(Walk=_block([0.0625, 0.0], [0.0, 0.0005])))
    assert adds(_table(Jog_Fwd=_block([0.0, 0.4], [0.0, 0.0])))
    assert adds(_table(Walk=_block([0.0, 0.0], [0.0, 0.0], ["Left clip frame 3"])))


def test_the_strap_grip_arm_is_skipped_in_stand_only() -> None:
    vera = ground.Body("vera-lindgren", None, "Left")
    bob = ground.Body("bob-achterberg", Path("character.yaml"))
    assert arm_tables.skips(vera) == {"Stand": ["Left"], "Walk": [], "Jog_Fwd": []}
    assert arm_tables.skips(bob) == {"Stand": [], "Walk": [], "Jog_Fwd": []}


def test_each_clip_is_indexed_by_its_own_playback_position() -> None:
    # a walk cycle (40 frames at 30 fps) dumped from mid-clip, half a frame off the clip's grid: row i is the
    # dumped frame whose position is nearest i / 30 s, not the i-th frame dumped
    length = 40 / 30
    positions = [((17 + k) % 40 + 0.4) / 30 for k in range(40)]
    rows = arm_bake.clip_rows(positions, length, 30.0)
    assert len(rows) == 40
    assert rows[17] == 0 and rows[0] == 23 and rows[39] == 22
    # a jog cycle (28 frames) read from 0 instead of where the clip was would map row 0 to dumped frame 0
    jog = [((5 + k) % 28) / 30 for k in range(28)]
    assert arm_bake.clip_rows(jog, 28 / 30, 30.0)[0] == 23


def test_a_dump_that_does_not_cover_the_clip_is_refused() -> None:
    # every dumped frame in the first half of the walk: the second half has no frame within half a frame
    positions = [k / 30 for k in range(20)] * 2
    with pytest.raises(arm_bake.BakeError, match="clip frame 20"):
        arm_bake.clip_rows(positions, 40 / 30, 30.0)
