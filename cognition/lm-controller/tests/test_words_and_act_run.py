"""One decision with words and an act against the real world (`parts`, `ARC-402`): the real binary and the shipped
`--lockstep` entry. No live model: `lockstep_two_part.py` supplies a scripted one."""

from __future__ import annotations

import re
from pathlib import Path
from typing import Any

import pytest
from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId
from test_lockstep_closings import Lane

from mineworld_cognition.controller.received import Received


def _parts(decision: dict[str, Any]) -> dict[str, dict[str, Any]]:
    return {part["part"]: part for part in decision["record"].get("parts", ())}


@pytest.mark.real_binary
def test_one_decision_speaks_and_acts_in_a_real_world_and_after_a_resume(tmp_path: Path) -> None:
    lane = Lane(tmp_path, script="lockstep_two_part.py")
    config = lane.config()
    config.write_text(
        config.read_text(encoding="utf-8") + "words_with_act = true\nnotice_received = true\n",
        encoding="utf-8",
    )
    lane.run(1, config)
    first_day = len(lane.decisions("alice"))
    lane.run(2, config)

    decisions = lane.decisions("alice") + lane.decisions("bob")
    assert len(lane.decisions("alice")) > first_day, "decided again after the resume"
    both = [
        parts
        for parts in map(_parts, decisions)
        if [parts.get(half, {}).get("end") for half in ("words", "act")] == ["accepted"] * 2
    ]
    assert both, "some decision both spoke and acted"

    facts = {fact["id"]: fact for fact in lane.facts()}
    seen = 0
    for parts in both:
        spoken, acted = (
            [facts[event] for event in parts[half].get("events", ()) if event in facts]
            for half in ("words", "act")
        )
        if not spoken or not acted:
            continue  # Alice did not perceive both
        seen += 1
        assert "spoke" in [fact["event_type"] for fact in spoken]
        assert "spoke" not in [fact["event_type"] for fact in acted]
        assert len({fact["at"] for fact in (*spoken, *acted)}) == 1, "at one world instant"
        assert max(int(fact["id"]) for fact in spoken) < min(int(fact["id"]) for fact in acted)
    assert seen, "Alice perceived both facts of some decision"
    _each_item_is_told_once(lane)


def _each_item_is_told_once(lane: Lane) -> None:
    """`notice_received`: what Alice was handed is what she was told she got, over both runs, and from where. What she
    gave Bob, he was told he has from her."""
    told, last = 0, 0
    for decision in lane.decisions("alice"):
        trigger = decision["input"]["trigger"]
        for line in trigger["words"].split("\n"):
            if not line.startswith("I now have: "):
                continue
            last = decision["input"]["observation"]["at"]
            for item in line.removeprefix("I now have: ").rstrip(".").split("; "):
                assert item.partition(" from ")[2] == "The Daily Bean", line
                count = re.search(r" \((\d+)", item)
                told += 1 if count is None else int(count[1])
    me = lane.decisions("alice")[0]["input"]["observation"]["observer"]
    gifts = [
        item
        for decision in lane.decisions("bob")
        for line in decision["input"]["trigger"]["words"].split("\n")
        if line.startswith("I now have: ")
        for item in line.removeprefix("I now have: ").rstrip(".").split("; ")
        if item.endswith(" from Alice Moreau")
    ]
    assert gifts, "Bob was told what Alice gave him, and by her name"
    facts = [PerceivedEvent.model_validate(fact) for fact in lane.facts()]
    received = Received()
    received.heard([fact for fact in facts if fact.at <= last], EntityId(me))
    assert told, "she was told of something"
    assert told == sum(giver.count for giver in received.state.handed)
