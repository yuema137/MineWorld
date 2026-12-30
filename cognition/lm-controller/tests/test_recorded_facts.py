"""Every reader of a fact's payload reads the payload that the packs write.

A reader decodes what it finds and passes over the rest, so one that looks for a field no pack writes reads nothing and
says nothing. `fixtures/recorded_facts.json` holds one fact of each kind from a real run (`record_facts.py`, which says
how to record it again). A run of the real binary checks that the packs still write those shapes, and the source is
searched for the kinds it names, so neither a changed payload nor a new reader passes unseen.
"""

from __future__ import annotations

import ast
import copy
import json
import re
from pathlib import Path
from typing import Any

import pytest
from binary import REPOSITORY
from memory_fixtures import seat_view
from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId
from pydantic import JsonValue
from record_facts import FIXTURE, SECOND, kinds, record

import mineworld_cognition
from mineworld_cognition.controller import triggers
from mineworld_cognition.controller.received import Received, SoldAt
from mineworld_cognition.controller.triggers import complaint_line, detect
from mineworld_cognition.inspect.claims.lines import Line, line_of
from mineworld_cognition.inspect.claims.owned import World, entity_of
from mineworld_cognition.inspect.claims.promises import WITHIN_S, promises
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.render import RENDERERS, decode

RECORDED: dict[str, dict[str, Any]] = json.loads(FIXTURE.read_text(encoding="utf-8"))
FACTS = {
    name: PerceivedEvent.model_validate_json(json.dumps(each["fact"]))
    for name, each in RECORDED.items()
}
"""By their names: the kind, or a name of `SECOND`."""
NOT_A_FACT = frozenset(
    {
        "day-began",
        "shift-started",
        "acquaintance-authored",
        "alarm-set",
        "fell-asleep",
        "goods-seen",
        "happening-announced",
        "happening-began",
        "happening-ended",
        "invited-to-stay",
        "items-consumed",
        "message-not-sent",
        "message-undeliverable",
        "object-moved",
        "person-shoved",
        "portion-used",
        "weather-changed",
        "woke",
    }
)
"""Kinds the source names without reading a payload: a new day only makes a seller's notice due, `told.LEFT_OUT` names
the start of a shift, a tie from before the world and an invitation to stay to leave them out, and the tie's kind also keeps
it out of the recent events. The other fourteen have a wording (`ARC-396`), which memory shows as it is, and
`told.LEFT_OUT` names them to leave them out."""


def _me(name: str) -> EntityId:
    """Whose fact it is in the record."""
    return EntityId(RECORDED[name]["me"])


def _shape(value: JsonValue) -> object:
    """The field names and the types of `value`, without what it says."""
    if isinstance(value, dict):
        return {key: _shape(each) for key, each in value.items()}
    if isinstance(value, list):
        return [
            json.loads(each)
            for each in sorted({json.dumps(_shape(each), sort_keys=True) for each in value})
        ]
    return type(value).__name__


def _shapes(recorded: dict[str, dict[str, Any]]) -> dict[str, object]:
    return {name: _shape(each["fact"]["payload"]["payload"]) for name, each in recorded.items()}


@pytest.mark.real_binary
def test_the_packs_still_write_the_shapes_that_are_recorded(tmp_path: Path) -> None:
    """A field that a pack renames, removes, adds, or gives another type is a difference here: record again, and the
    other tests tell whether a reader misses it. What the facts say may differ.

    A changed world can fail this too, with no field changed: a walk's `facing` is null in some runs and an
    object in others."""
    assert _shapes(record(tmp_path)) == _shapes(RECORDED)


def test_a_fact_of_every_kind_that_is_read_is_recorded() -> None:
    assert RECORDED.keys() == kinds() | SECOND.keys()


def test_every_kind_that_the_source_names_is_among_the_kinds_that_are_read() -> None:
    declared = {
        kind
        for source in (REPOSITORY / "systems").rglob("src/**/*.rs")
        for kind in re.findall(
            r'EventTypeId::from_static\(\s*"([^"]+)"', source.read_text(encoding="utf-8")
        )
    }
    named = {
        node.value
        for source in Path(mineworld_cognition.__path__[0]).rglob("*.py")
        for node in ast.walk(ast.parse(source.read_text(encoding="utf-8")))
        if isinstance(node, ast.Constant) and isinstance(node.value, str)
    }
    assert (declared & named) - NOT_A_FACT == kinds()


@pytest.mark.parametrize(
    "name", sorted(name for name, fact in FACTS.items() if fact.event_type in RENDERERS)
)
def test_a_renderer_reads_the_recorded_fact(name: str) -> None:
    fact = FACTS[name]
    with seat_view() as store:
        rendered = RENDERERS[fact.event_type](fact, _me(name), NameBook.load(store))
    assert not rendered.fallback


def test_a_conversation_that_ended_with_a_leave_is_told_with_who_took_it() -> None:
    name = "conversation-ended, farewell"
    with seat_view() as store:
        told = RENDERERS["conversation-ended"](FACTS[name], _me(name), NameBook.load(store))
    assert told.gist.endswith("; I took leave")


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


def test_an_absence_is_told_to_the_employee_and_to_the_manager() -> None:
    name = "late-for-shift, absent"
    body = RECORDED[name]["fact"]["payload"]["payload"]
    with seat_view() as store:
        names = NameBook.load(store)
        for role, called in (("employee", "Bob"), ("employer", "Station News")):
            names.learn(EntityId(body[role]["entity"]), called)
        manager = EntityId(body["manager"]["entity"])
        told = [complaint_line(body, me, names) for me in (_me(name), manager)]
    rest = "shift at Station News — the second time. It is a warning."
    assert told == [f"I did not come to my {rest}", f"Bob did not come to the {rest}"]


def test_an_item_that_is_handed_over_keeps_an_offer() -> None:
    fact = FACTS["items-transferred"]
    body = fact.payload.payload
    assert isinstance(body, dict)
    to, item = str(body["to"]), entity_of(body["item"])
    offer = Line(1, fact.at, "1", to, "I'll get you a coffee.", ())
    later = fact.model_copy(update={"at": fact.at + 2 * WITHIN_S})
    (promise,) = promises([fact, later], [offer], World(items={item: "Coffee"}))
    assert promise.kept


def test_what_is_handed_over_names_its_giver_and_a_purchase_its_place() -> None:
    fact, received = FACTS["items-transferred"], Received()
    body = RECORDED["items-transferred"]["fact"]["payload"]["payload"]
    received.heard([fact], EntityId(body["to"]))
    (given,) = received.state.handed
    assert (given.giver, given.item) == (body["from"], body["item"]["entity"])
    assert (given.count, given.at) == (body["count"], fact.at)
    sale = decode(SoldAt, FACTS["sold"])
    assert sale is not None
    assert sale.place.entity == RECORDED["sold"]["fact"]["payload"]["payload"]["place"]["entity"]
