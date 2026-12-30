"""What I can do at the places that are mine, read as presence discloses it (`ARC-417`). The payload literal has the shape
`systems/presence/tests/place_uses.rs` pins for the Rust writer."""

from __future__ import annotations

from typing import Any

from mineworld_sdk import place_uses
from mineworld_sdk.place_uses import PlaceUse
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId, JsonValue

ME, OTHER = "101", "102"


def _place(entity: str) -> dict[str, JsonValue]:
    return {"entity": entity, "entity_type": "place"}


def _observation(records: dict[str, JsonValue]) -> Observation:
    def record(entity: str, payload: JsonValue) -> dict[str, Any]:
        return {
            "entity": entity,
            "component_type": "place-uses",
            "schema_version": 1,
            "payload": payload,
        }

    return Observation.model_validate(
        {
            "observer": ME,
            "at": 0,
            "self_location": None,
            "entities": [
                {
                    "id": entity,
                    "entity_type": "person",
                    "location": None,
                    "tags": [],
                    "components": [record(entity, payload)],
                }
                for entity, payload in records.items()
            ],
            "relations": [],
            "events": [],
            "affordances": [],
        }
    )


MINE: JsonValue = [
    {
        "place": _place("3"),
        "uses": [
            {"action": "mend-shoes", "words": "I can mend shoes there"},
            {"action": None, "words": "I belong there"},
        ],
    },
    {"place": _place("4"), "uses": [{"action": "sleep", "words": "I can nap there"}]},
]


def test_the_uses_of_my_places_are_read_in_order() -> None:
    assert place_uses.of(_observation({ME: MINE})) == (
        PlaceUse(EntityId("3"), "I can mend shoes there", "mend-shoes"),
        PlaceUse(EntityId("3"), "I belong there"),
        PlaceUse(EntityId("4"), "I can nap there", "sleep"),
    )


def test_what_is_told_about_somebody_else_is_not_mine_and_none_is_none() -> None:
    assert place_uses.of(_observation({OTHER: MINE})) == ()
    assert place_uses.of(_observation({ME: []})) == ()


def test_an_entry_that_is_not_one_is_skipped_and_the_rest_is_read() -> None:
    odd: JsonValue = [
        "a word",
        {"place": "3", "uses": [{"action": None, "words": "bare id"}]},
        {"place": _place("3")},
        {"place": _place("3"), "uses": ["a word", {"action": "x"}, {"action": "x", "words": ""}]},
        {"place": _place("4"), "uses": [{"action": 7, "words": "I can sit there"}]},
    ]
    assert place_uses.read(odd) == (PlaceUse(EntityId("4"), "I can sit there"),)
    assert place_uses.read({"places": MINE}) == ()
