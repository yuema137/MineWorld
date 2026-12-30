"""The signs of shops on the page (`ARC-420`; `pr-drive-remembers-shops.md` §4.3, T-11): read at the shop and at its door,
nowhere else, in the words `economy` gives them. The record has the shape `systems/economy/src/sign.rs` writes; the town
is made up: a quay with one doorway, to a smokery, and a net loft that is further away."""

from __future__ import annotations

from typing import Any

from memory_fixtures import ALICE, open_view
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId, EventId, JsonValue
from test_place_labels import _place, _ways  # pyright: ignore[reportPrivateUsage]

from mineworld_cognition.controller import Situation
from mineworld_cognition.controller.prompt import Trigger, told
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.retrieve import MemorySection

QUAY, SMOKERY, LOFT = EntityId("801"), EntityId("802"), EntityId("803")
SAYS = "Open 04:10 to 11:50. New goods at 07:20."


def _shop(place: EntityId, sign: JsonValue) -> dict[str, JsonValue]:
    written: dict[str, JsonValue] = {
        "place": {"entity": place, "entity_type": "place"},
        "open": False,
        "stocked": [],
    }
    return written if sign is None else {**written, "sign": sign}


def _sign(text: str) -> JsonValue:
    return {"goods_at": ["07:20"], "wording": {"text": text, "refs": []}}


def _at(here: EntityId, shops: list[JsonValue]) -> Observation:
    places = [
        _place(QUAY, ["quay"], [(SMOKERY, ["smokery"])]),
        _place(SMOKERY, ["smokery"], [(QUAY, ["quay"])]),
        _place(LOFT, ["loft"], []),
    ]
    location = {
        "place": {"entity": here, "entity_type": "place"},
        "local": None,
        "facing": None,
    }
    stock: dict[str, Any] = {
        "entity": ALICE,
        "component_type": "shop-stock",
        "schema_version": 2,
        "payload": {"shops": shops},
    }
    me = {
        "id": ALICE,
        "entity_type": "person",
        "location": location,
        "tags": [],
        "components": [_ways([QUAY, SMOKERY, LOFT]), stock],
    }
    return Observation.model_validate(
        {
            "observer": ALICE,
            "at": 30_000,
            "self_location": location,
            "entities": [next(place for place in places if place["id"] == here), me],
            "relations": [],
            "events": [],
            "affordances": [],
        }
    )


def _signs(here: EntityId, shops: list[JsonValue]) -> tuple[str, ...]:
    return Situation.of(_at(here, shops), NameBook.load(open_view())).signs


BOTH: list[JsonValue] = [_shop(SMOKERY, _sign(SAYS)), _shop(LOFT, _sign("Closed."))]


def test_a_sign_is_read_at_the_shop_and_at_its_door_and_nowhere_else() -> None:
    at_smokery = (f"The sign of smokery says: {SAYS}",)
    assert _signs(SMOKERY, BOTH) == at_smokery
    assert _signs(QUAY, BOTH) == at_smokery
    assert _signs(LOFT, BOTH) == ("The sign of loft says: Closed.",)


def test_the_sign_stands_on_the_page() -> None:
    situation = Situation.of(_at(QUAY, BOTH), NameBook.load(open_view()))
    page = told(
        situation,
        MemorySection(lines=()),
        Trigger(event=EventId("9"), kind="feeling", speaker=None, words=""),
    )
    assert f"\nThe sign of smokery says: {SAYS}\n" in page
    assert "Closed." not in page


def test_a_world_without_signs_shows_and_logs_nothing_of_them() -> None:
    assert _signs(QUAY, [_shop(SMOKERY, None)]) == ()
    assert _signs(QUAY, [_shop(SMOKERY, {"goods_at": []}), "no shop", None]) == ()
    situation = Situation.of(_at(QUAY, [_shop(SMOKERY, None)]), NameBook.load(open_view()))
    assert "signs" not in situation.model_dump()
