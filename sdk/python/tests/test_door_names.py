"""The names over the doorways of the observer's place, read as the naming pack discloses them (`ARC-363`,
pr-pdn C3). The payload literal has the shape `systems/naming/tests/places.rs` pins for the Rust writer."""

from __future__ import annotations

from typing import Any

from mineworld_sdk import door_names
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId, JsonValue

HERE = "7"


def _observation(here: str | None, components: list[dict[str, Any]]) -> Observation:
    location = (
        None
        if here is None
        else {"place": {"entity": here, "entity_type": "place"}, "local": None, "facing": None}
    )
    return Observation.model_validate(
        {
            "observer": "101",
            "at": 0,
            "self_location": location,
            "entities": [
                {
                    "id": HERE,
                    "entity_type": "place",
                    "location": None,
                    "tags": [],
                    "components": components,
                }
            ],
            "relations": [],
            "events": [],
            "affordances": [],
        }
    )


def _record(payload: JsonValue) -> dict[str, Any]:
    return {"entity": HERE, "component_type": "door-names", "schema_version": 1, "payload": payload}


def test_the_door_names_of_my_place_are_read_in_order_and_malformed_entries_skipped() -> None:
    payload: JsonValue = {
        "leads_to": [
            {"to": {"entity": "3", "entity_type": "place"}, "name": "Test Yard"},
            {"to": {"entity": "4", "entity_type": "place"}, "name": ""},
            {"to": "5", "name": "Bare Id"},
            {
                "to": {"entity": "6", "entity_type": "place"},
                "name": "Test Hall",
                "forms": {"zh_Hans": "测试大厅", "fr": 3},
            },
        ]
    }
    found = door_names.of(_observation(HERE, [_record(payload)]))
    assert found == (
        door_names.DoorName(to=EntityId("3"), name="Test Yard"),
        door_names.DoorName(to=EntityId("6"), name="Test Hall", forms={"zh_Hans": "测试大厅"}),
    )
    assert door_names.of(_observation(HERE, [])) == ()
    assert door_names.of(_observation(None, [_record(payload)])) == ()


def test_a_form_is_selected_by_locale_then_language_then_the_default() -> None:
    forms = {"zh_Hans": "铜壶", "pt_BR": "Chaleira", "pt_PT": "Chaleira PT"}
    assert door_names.form("Kettle", forms, "zh_Hans") == "铜壶"
    assert door_names.form("Kettle", forms, "zh") == "铜壶", "the one form of that language"
    assert door_names.form("Kettle", forms, "pt") == "Kettle", "two forms of pt: neither is picked"
    assert door_names.form("Kettle", forms, "fr") == "Kettle"
    assert door_names.form("Kettle", forms, None) == "Kettle"
    assert door_names.form("Kettle", {}, "zh_Hans") == "Kettle"
