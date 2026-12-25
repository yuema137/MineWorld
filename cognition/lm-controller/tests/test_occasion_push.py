"""T-14 (`pr-mt2-drive-occasions.md`, `ARC-398`): with the thinking rhythm off, an LM seat still thinks when its Person's
own life turns, because `mineworld run --cognition` steps it at that instant.

The host steps an external seat every 30 world seconds, at `genesis + k + 30n`, so before MT-2 a felt word that changed
or a part of the day that began between two steps was seen up to 30 s late. Now the seat is also stepped when its
Person's state changes with time alone, and is shown the new state and nothing else. The triggers are the shipped ones
and the model is LDL's scripted daily one; no prompt text is involved.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import pytest
from test_lockstep_daily_life import (
    SEATS,
    _config,  # pyright: ignore[reportPrivateUsage]
    _log,  # pyright: ignore[reportPrivateUsage]
    _run,  # pyright: ignore[reportPrivateUsage]
)

STEP_S = 30
GENESIS = 7 * 3_600
"""Market Town begins at 07:00 of day 0."""


def _consults(root: Path, seat: str) -> list[dict[str, Any]]:
    return [line["input"] for line in _log(root, seat) if line.get("kind") == "decision"]


@pytest.mark.real_binary
def test_a_seat_without_a_rhythm_thinks_the_instant_its_day_or_its_body_turns(
    tmp_path: Path,
) -> None:
    _run(tmp_path, _config(tmp_path, think=0))
    resolved = json.loads((tmp_path / "seats.json").read_text(encoding="utf-8"))
    roster = [seat["seat"] for seat in resolved["seats"]]
    agenda: list[tuple[str, int, int]] = []
    feeling_off_the_grid = 0
    for seat in SEATS:
        # The remainder of every instant the seat is stepped at anyway.
        steps = (GENESIS + roster.index(seat)) % STEP_S
        for consult in _consults(tmp_path, seat):
            at, kind = consult["observation"]["at"], consult["trigger"]["kind"]
            assert kind != "rhythm", (seat, at)
            if kind == "agenda":
                agenda.append((seat, at, consult["situation"]["now_part"]["since"]))
            elif kind == "feeling" and at % STEP_S != steps:
                feeling_off_the_grid += 1
    late = [turn for turn in agenda if turn[1] != turn[2]]
    print(json.dumps({"agenda": agenda, "feeling_off_the_grid": feeling_off_the_grid}))
    assert len(agenda) >= len(SEATS), agenda
    assert not late, "a part of the day seen after it began"
    assert feeling_off_the_grid > 0, "a felt word that changed between two steps was seen at once"
