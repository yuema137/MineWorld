"""Every reader of a fact's payload reads the payload that the packs write.

A reader decodes what it finds and passes over the rest, so one that looks for a field no pack writes reads nothing and
says nothing. `fixtures/recorded_facts.json` holds one fact of each kind from a real run (`record_facts.py`, which says
how to record it again).
"""

from __future__ import annotations

import copy
import json
import re
from typing import Any

import pytest
from memory_fixtures import seat_view
from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId
from record_facts import FIXTURE, kinds

from mineworld_cognition.controller import triggers
from mineworld_cognition.controller.triggers import detect
from mineworld_cognition.inspect.claims.lines import Line, line_of
from mineworld_cognition.inspect.claims.owned import World, entity_of
from mineworld_cognition.inspect.claims.promises import WITHIN_S, promises
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.render import RENDERERS

RECORDED: dict[str, dict[str, Any]] = json.loads(FIXTURE.read_text(encoding="utf-8"))
FACTS = {
    kind: PerceivedEvent.model_validate_json(json.dumps(each["fact"]))
    for kind, each in RECORDED.items()
}


def _me(kind: str) -> EntityId:
    """Whose fact it is in the record."""
    return EntityId(RECORDED[kind]["me"])


def test_a_fact_of_every_kind_that_is_read_is_recorded() -> None:
    assert RECORDED.keys() == kinds()


@pytest.mark.parametrize("kind", sorted(RENDERERS))
def test_a_renderer_reads_the_recorded_fact(kind: str) -> None:
    with seat_view() as store:
        rendered = RENDERERS[kind](FACTS[kind], _me(kind), NameBook.load(store))
    assert not rendered.fallback


def test_every_kind_the_report_takes_changes_its_world() -> None:
    """In the order they were recorded in, so that a change of price, or an end, finds what it changes. A field that
    is not there would leave an empty value, or the word None, behind."""
    world = World()
    for kind in sorted(World.TAKES, key=lambda each: int(FACTS[each].id)):
        before = copy.deepcopy(world)
        world.take(FACTS[kind])
        assert world != before, f"{kind}: {FACTS[kind].payload.payload}"
        taken = repr(world)
        assert not [nothing for nothing in ("None", "()") if nothing in taken], f"{kind}: {taken}"


def test_a_line_is_read_with_its_two_people_and_is_a_trigger_for_its_listener() -> None:
    fact = FACTS["spoke"]
    line = line_of(fact, ())
    assert line is not None and line.words and {line.speaker, line.listener} == {*fact.participants}
    with seat_view() as store:
        (heard,) = detect([fact], EntityId(line.listener), store, None, fact.at, {}, 0)
    assert (heard.kind, heard.speaker, heard.words) == ("spoken_to", line.speaker, line.words)
    assert heard.until is not None and heard.until > fact.at


@pytest.mark.parametrize("kind", ["arrived", "person-entered-place"])
def test_somebody_who_comes_in_is_a_trigger(kind: str, monkeypatch: pytest.MonkeyPatch) -> None:
    fact = FACTS[kind]

    def people(_: object) -> set[EntityId]:
        return {*fact.participants}

    monkeypatch.setattr(triggers, "_stable_people", people)
    with seat_view() as store:
        (came,) = detect([fact], EntityId("1"), store, fact.place, fact.at, {}, 0)
    assert came.kind == "arrived" and came.speaker in fact.participants


def test_a_complaint_tells_how_late_and_which_time_it_is() -> None:
    fact = FACTS["late-for-shift"]
    with seat_view() as store:
        (told,) = detect([fact], _me("late-for-shift"), store, None, fact.at, {}, 0)
    assert re.fullmatch(r"I was \d+ minutes late for my shift — the first time\.", told.words)


def test_an_item_that_is_handed_over_keeps_an_offer() -> None:
    fact = FACTS["items-transferred"]
    body = fact.payload.payload
    assert isinstance(body, dict)
    to, item = str(body["to"]), entity_of(body["item"])
    offer = Line(1, fact.at, "1", to, "I'll get you a coffee.", ())
    later = fact.model_copy(update={"at": fact.at + 2 * WITHIN_S})
    (promise,) = promises([fact, later], [offer], World(items={item: "Coffee"}))
    assert promise.kept
