"""The facts and records that the tests of words-and-act and of `received` write by hand have the shape the world sends.

`fixtures/recorded_records.json` holds one record of each kind from a run of Market Town on the real server
(`test_words_and_act_run.py`, seed 7); the walk, the needs (their derived numbers left out) and the sleeper are of two
others. A record written by hand may leave a field out. It may not have one that the
recorded record lacks, nor one of another type: a reader that was tested only on such a record reads nothing in a real
world.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any, cast

import pytest
import reasons_town
from test_lockstep_seat import step
from test_notice_received import (
    BREAD,
    SOUP,
    _bought,  # pyright: ignore[reportPrivateUsage]
    _comes_in,  # pyright: ignore[reportPrivateUsage]
    _handed,  # pyright: ignore[reportPrivateUsage]
    _seen,  # pyright: ignore[reportPrivateUsage]
)
from test_speaking_hold import (
    _bob,  # pyright: ignore[reportPrivateUsage]
    _ended,  # pyright: ignore[reportPrivateUsage]
    _line,  # pyright: ignore[reportPrivateUsage]
)

RECORDED = json.loads(
    (Path(__file__).parent / "fixtures" / "recorded_records.json").read_text(encoding="utf-8")
)
FACTS = {fact["event_type"]: fact["payload"]["payload"] for fact in RECORDED["facts"]}
COMPONENTS = {record["component_type"]: record["payload"] for record in RECORDED["components"]}


def unlike(made: Any, real: Any, where: str = "") -> list[str]:  # noqa: ANN401
    """Where `made` differs in shape from `real`."""
    if isinstance(made, dict) and isinstance(real, dict):
        ours, theirs = cast(dict[str, Any], made), cast(dict[str, Any], real)
        differs: list[str] = []
        for key, value in ours.items():
            at = f"{where}.{key}"
            differs += unlike(value, theirs[key], at) if key in theirs else [at]
        return differs
    if isinstance(made, list) and isinstance(real, list):
        ours, theirs = cast(list[Any], made), cast(list[Any], real)
        return [found for each in ours for found in unlike(each, theirs[0], f"{where}[]")]
    return [] if type(cast(object, made)) is type(cast(object, real)) else [where]


@pytest.mark.parametrize(
    "fact",
    [
        _line("2", at=30, ends=40),
        _line("2", at=30, ends=None),
        _ended("2", 30),
        _comes_in("2", 30),
        _handed("2", BREAD, "5", 30),
        *_bought(2, BREAD, 30),
        reasons_town.bob_says("2", 30),
        reasons_town.walk_started("2", 30),
        reasons_town.walk_replaced("2", 30),
        reasons_town.sold("2", 30),
        reasons_town.handed("2", 30),
    ],
    ids=lambda fact: fact["event_type"],
)
def test_a_fact_written_by_hand_has_the_recorded_shape(fact: dict[str, Any]) -> None:
    assert unlike(fact["payload"]["payload"], FACTS[fact["event_type"]]) == []


def test_a_component_written_by_hand_has_the_recorded_shape() -> None:
    here = _seen(step(30), {BREAD: 1, SOUP: 2})["observation"]["entities"]
    walks = reasons_town.seen(30, walking=True, asleep=True, bread=1, felt=reasons_town.FELT)
    entities = (*here, _bob(40), *walks["entities"])
    records = [record for entity in entities for record in entity["components"]]
    assert {record["component_type"] for record in records} == set(COMPONENTS)
    for record in records:
        assert unlike(record["payload"], COMPONENTS[record["component_type"]]) == [], record


def test_a_reference_where_the_world_writes_a_bare_id_is_found() -> None:
    made = _handed("2", BREAD, "5", 30)["payload"]["payload"]
    made["from"] = {"entity": "5", "entity_type": "person"}
    assert unlike(made | {"giver": "5"}, FACTS["items-transferred"]) == [".from", ".giver"]
