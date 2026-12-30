"""Nobody is asked to answer somebody while they are saying a line themselves (#1189): the real program and the shipped
`--lockstep` entry, five people of Market Town on a scripted model (`lockstep_greeting.py`). No live model."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import pytest
import test_lockstep_closings
from binary import mineworld
from test_lockstep_closings import Lane

SEATS = ("alice", "bob", "carol", "dev", "erin")


def _speaks_until(observation: dict[str, Any]) -> int:
    """When the observer's own line ends, or 0."""
    return max(
        (
            part["payload"]["until"]
            for entity in observation["entities"]
            if entity["id"] == observation["observer"]
            for part in entity["components"]
            if part["component_type"] == "speaking"
        ),
        default=0,
    )


@pytest.mark.real_binary
def test_a_line_that_ends_while_i_speak_is_asked_about_when_i_have_ended(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    seats = "".join(f"  - {{ seat: {seat}, model: lm }}\n" for seat in SEATS)
    decisions = "models:\n  lm: { fallback: rule }\nassign:\n" + seats
    monkeypatch.setattr(test_lockstep_closings, "DECISIONS", decisions)
    lane = Lane(tmp_path, script="lockstep_greeting.py")
    lane.run(1, lane.config())

    waited = 0
    for seat in SEATS:
        ends = _own_ends(lane, seat)
        for decision in lane.decisions(seat):
            page, trigger = decision["input"]["observation"], decision["input"]["trigger"]
            if trigger["kind"] != "spoken_to":
                continue
            assert _speaks_until(page) <= page["at"], "asked while still speaking"
            waited += trigger["until"] < page["at"] in ends
    assert waited, (
        "some line ended while its hearer was speaking, and was asked about when they had ended"
    )


def _own_ends(lane: Lane, seat: str) -> set[int]:
    """The second at which each of `seat`'s own lines ended."""
    printed = mineworld("perceived", lane.world, "--save", lane.save, "--person", seat, "--json")
    facts = [json.loads(line) for line in printed.splitlines() if line]
    spoken = [fact["payload"]["payload"] for fact in facts if fact["event_type"] == "spoke"]
    me = lane.decisions(seat)[0]["input"]["observation"]["observer"]
    return {line["until"] for line in spoken if line["speaker"]["entity"] == me}
