"""What the page tells a person of their own state (`ARC-419`).

The sentences here are of packs that exist only in this file, about a shipyard: whatever a pack says is shown alike. The
observations are the repository's recordings, made before any pack said anything of this kind.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import pytest
from memory_fixtures import open_view
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityKey, EventId

from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger, build_request
from mineworld_cognition.controller.situation import OpenedFood, Situation
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.retrieve import MemorySection

RECORDED = Path(__file__).resolve().parents[3] / "tests" / "fixtures" / "observations" / "needs"
NIGHT, SLEEPER = "market-town-night", "commute-sleeper"
BOB, EVE = "9001", "9002"
FISH = "Talking to them scares the fish."


def _recorded(name: str = NIGHT) -> dict[str, Any]:
    value: dict[str, Any] = json.loads((RECORDED / f"{name}.json").read_text(encoding="utf-8"))
    return value


def _line(text: str, *refs: dict[str, Any], **more: object) -> dict[str, Any]:
    return {"words": {"text": text, "refs": list(refs), "rule": None}, **more}


def _told(raw: dict[str, Any], *lines: dict[str, Any], whom: str | None = None) -> dict[str, Any]:
    """The recording, with these sentences told to its observer about themself, or about `whom`."""
    told: dict[str, Any] = json.loads(json.dumps(raw))
    whom = whom or told["observer"]
    record = {"component_type": "own-state", "entity": whom, "schema_version": 1}
    person = next(e for e in told["entities"] if e["id"] == whom)
    person["components"].append(record | {"payload": list(lines)})
    return told


def _with(raw: dict[str, Any], person: str, *, in_reach: bool) -> dict[str, Any]:
    """The recording, with one more person beside me."""
    more: dict[str, Any] = json.loads(json.dumps(raw))
    me = next(e for e in more["entities"] if e["id"] == more["observer"])
    talk = next(offer for offer in more["affordances"] if offer["action_type"] == "talk")
    more["entities"].append({**me, "id": person, "components": []})
    more["affordances"].append(
        {
            **talk,
            "target": person,
            "available": in_reach,
            "unavailable_reason": None if in_reach else "too_far_away",
        }
    )
    return more


def _situation(raw: dict[str, Any]) -> Situation:
    return Situation.of(Observation.model_validate(raw), NameBook.load(open_view()))


def _page(raw: dict[str, Any]) -> str:
    trigger = Trigger(event=EventId("9"), kind="arrived", speaker=None, words="")
    memory = MemorySection(lines=())
    request = build_request(EntityKey("seat"), Persona(), _situation(raw), memory, trigger, ())
    return request.messages[1].text


def _kind(raw: dict[str, Any]) -> tuple[str, str]:
    """A kind of the recording's catalogue: its id and its name."""
    for entity in raw["entities"]:
        for record in entity["components"]:
            if record["component_type"] == "item-catalogue":
                kind: dict[str, Any] = record["payload"]["kinds"][0]
                return str(kind["item"]["entity"]), str(kind["name"])
    raise AssertionError("the recording has a catalogue")


def test_each_sentence_is_a_line_of_its_own_in_the_order_told_with_its_names() -> None:
    raw = _recorded()
    kind, name = _kind(raw)
    dock = _line("In my dock: 2 of {0}.", {"kind": kind})
    tide = _line("The tide turns in {0}.", {"duration": 5400})
    lines = _page(_told(raw, _line("My hull is dry."), dock, tide)).splitlines()
    at = lines.index("My hull is dry.")
    assert lines[at + 1 : at + 3] == [
        f"In my dock: 2 of {name}.",
        "The tide turns in 1 hour 30 minutes.",
    ]


def test_they_stand_after_how_i_feel_and_before_my_sleep() -> None:
    raw = _told(_recorded(), _line("My hull is dry."))
    me = next(e for e in raw["entities"] if e["id"] == raw["observer"])
    asleep = {"since": 3600, "alarm": None}
    record = {"component_type": "asleep", "entity": raw["observer"], "schema_version": 1}
    me["components"].append(record | {"payload": asleep})
    lines = _page(raw).splitlines()
    feel = next(at for at, line in enumerate(lines) if line.startswith("How I feel: "))
    sleep = next(at for at, line in enumerate(lines) if line.startswith("I am asleep since "))
    assert feel < lines.index("My hull is dry.") < sleep


@pytest.mark.parametrize("name", [NIGHT, SLEEPER, "commute-late", "market-town-food-energy"])
def test_a_world_whose_packs_say_nothing_has_the_page_and_the_log_it_had(name: str) -> None:
    raw = _recorded(name)
    assert _page(_told(raw)) == _page(raw)
    logged = _situation(raw).model_dump(mode="json")
    assert "own_state" not in logged and "opened" not in logged


def test_a_sentence_about_others_is_shown_while_i_can_talk_to_one_of_them() -> None:
    line = _line(FISH, about=[BOB, EVE])
    near, far = (_with(_recorded(), BOB, in_reach=reach) for reach in (True, False))
    assert _page(_told(near, line)).splitlines().count(FISH) == 1
    assert FISH not in _page(_told(far, line))
    assert FISH not in _page(_told(near, _line(FISH, about=[EVE])))


def test_what_somebody_else_is_told_is_not_on_my_page() -> None:
    raw = _with(_recorded(), BOB, in_reach=True)
    assert "My hull is dry." not in _page(_told(raw, _line("My hull is dry."), whom=BOB))


def test_an_old_row_with_started_foods_still_reads() -> None:
    logged = _situation(_recorded()).model_dump(mode="json")
    logged["opened"] = [{"name": "Apple", "left": 2, "of": 3}]
    old = Situation.model_validate_json(json.dumps(logged))
    assert old.opened == (OpenedFood(name="Apple", left=2, of=3),)
    assert old.model_dump(mode="json") == logged
