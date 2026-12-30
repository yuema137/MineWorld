"""One decision with words and an act against the real world (`parts`, `ARC-402`): the real binary and the shipped
`--lockstep` entry. No live model: `lockstep_two_part.py` supplies a scripted one."""

from __future__ import annotations

import re
import shutil
from pathlib import Path
from typing import Any

import pytest
from lockstep_two_part import WHY, WHY_GIVEN
from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId
from test_lockstep_closings import REPOSITORY, Lane

from mineworld_cognition.controller.received import Received


def _parts(decision: dict[str, Any]) -> dict[str, dict[str, Any]]:
    return {part["part"]: part for part in decision["record"].get("parts", ())}


@pytest.mark.real_binary
def test_one_decision_speaks_and_acts_in_a_real_world_and_after_a_resume(tmp_path: Path) -> None:
    lane = Lane(tmp_path, script="lockstep_two_part.py")
    config = lane.config()
    config.write_text(
        config.read_text(encoding="utf-8")
        + "words_with_act = true\nnotice_received = true\nkeep_reasons = true\n",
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
    _the_reason_stays_with_the_person(lane, first_day)


def _the_reason_stays_with_the_person(lane: Lane, first_day: int) -> None:
    """`keep_reasons`: Alice reads why she bought it beside the thing and beside the memory, also after the resume, and
    no file of the world holds it. So with what she gave Bob, whose own page never says why (#940)."""
    given = [decision["input"] for decision in lane.decisions("alice")]
    held = [[got["reason"]["why"] for got in each["reasons"].get("got", ())] for each in given]
    beside = [
        line["text"]
        for each in given
        for line in each["memory"]["lines"]
        if line.get("reason", {}).get("why") == WHY
    ]
    assert held[0] == [], "nothing yet"
    assert any(held[1:first_day]) and any(held[first_day:]), "beside what she holds, in both runs"
    assert {why for each in held for why in each} == {WHY}
    assert beside and not [text for text in beside if " I " not in text], "only acts of her own"
    gifts = [
        line
        for each in given
        for line in each["memory"]["lines"]
        if "I handed " in line["text"] and " to Bob" in line["text"]
    ]
    # By the second life the first gift is over a day old and no longer on her page.
    assert gifts, "she remembers her gift"
    assert {line.get("reason", {}).get("why") for line in gifts} == {WHY_GIVEN}
    assert sum(len(_given(each)) for each in given) == len(gifts), "and only there"
    assert not [each for each in lane.decisions("bob") if _given(each["input"])]
    files = [path for path in lane.save.rglob("*") if path.is_file()]
    assert files
    assert not [path for path in files if b"Quillfeather" in path.read_bytes()]


def _given(page: dict[str, Any]) -> list[str]:
    """The memories that say why a gift was made."""
    lines = page["memory"]["lines"]
    return [line["text"] for line in lines if line.get("reason", {}).get("why") == WHY_GIVEN]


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


@pytest.mark.real_binary
def test_two_people_say_good_night_and_both_lie_down(tmp_path: Path) -> None:
    """`held_act` (`ARC-420`): the world refuses a sleep while its sleeper is still speaking. Each asks once, is refused,
    and lies down when the line is over, without another question to the model. In this town one may sleep anywhere, so
    that it does not depend on who meets whom at home."""
    town = tmp_path / "market-town"  # a World Pack's id is its directory's name
    shutil.copytree(REPOSITORY / "worlds" / "market-town", town)
    sleep = town / "configure" / "sleep.yaml"
    anywhere = "rules:\n  - { action: sleep, place: place, effect: permit }\n"
    sleep.write_text(sleep.read_text(encoding="utf-8") + anywhere, encoding="utf-8")
    lane = Lane(tmp_path, script="lockstep_good_night.py", world=town)
    config = lane.config()
    config.write_text(config.read_text(encoding="utf-8") + "words_with_act = true\n", "utf-8")
    lane.run(1, config)
    for seat in ("alice", "bob"):
        rows = lane.log(seat)
        both = [
            row for row in rows if row["kind"] == "decision" and _parts(row)["words"]["request"]
        ]
        (night,) = both
        assert _parts(night)["act"]["end"] == "held", seat
        assert night["answers"] == ["accepted", "rejected"]
        (after,) = [row for row in rows if row["kind"] == "held-act"]
        assert (after["became"], after["consult"]) == ("accepted", night["consult"]), seat
        said_at = night["input"]["observation"]["at"]
        assert said_at < after["at"] <= said_at + 60, "at the first step after the line"
        between = [
            row
            for row in rows
            if row["kind"] == "decision"
            and said_at < row["input"]["observation"]["at"] <= after["at"]
        ]
        assert all(_parts(row)["act"]["end"] == "none" for row in between), seat
