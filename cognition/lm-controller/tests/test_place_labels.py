"""Place labels in the prompt come from what the world discloses (D-P6-43; pr-s10-p6 §5.2.2; ARC-363).

A place is disclosed by its tags, its own to whoever stands in it and each doorway's `to_tags` to whoever
stands beside it (ARC-82); a world that names its places discloses the names to the same observers, the
place's own `display-name` and the `door-names` entry over each doorway (ARC-363, pr-pdn AC-PDN-6). A name
wins over a tag label; a place the world names nowhere keeps its tag label. These tests read a real
observation the server sent before places had names (`clients/agent/tests/fixtures/market-town-street.json`,
recorded by `record.py`, see its `SOURCE.md`) — the unnamed case — and observations built in the same wire
form. Expected labels are literals or read from the recorded file, never from the code under test.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from memory_fixtures import ALICE, CAFE, PARK, open_view
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId

from mineworld_cognition.controller import Situation
from mineworld_cognition.controller.situation import Place
from mineworld_cognition.memory.names import NameBook

REPOSITORY = Path(__file__).resolve().parents[3]
STREET = REPOSITORY / "clients" / "agent" / "tests" / "fixtures" / "market-town-street.json"
SHORE = EntityId("5000000003")


def _place(
    entity: EntityId, tags: list[str], doors: list[tuple[EntityId, list[str]]]
) -> dict[str, Any]:
    components: list[dict[str, Any]] = []
    if doors:
        components.append(
            {
                "entity": entity,
                "component_type": "passages",
                "schema_version": 1,
                "payload": {
                    "leads_to": [
                        {
                            "to": {"entity": to, "entity_type": "place"},
                            "here": None,
                            "there": None,
                            "to_tags": to_tags,
                        }
                        for to, to_tags in doors
                    ]
                },
            }
        )
    return {
        "id": entity,
        "entity_type": "place",
        "location": None,
        "tags": tags,
        "components": components,
    }


def _named(entity: EntityId, name: str) -> dict[str, Any]:
    return {
        "entity": entity,
        "component_type": "display-name",
        "schema_version": 1,
        "payload": {"name": name},
    }


def _ways(places: list[EntityId]) -> dict[str, Any]:
    return {
        "entity": ALICE,
        "component_type": "ways",
        "schema_version": 1,
        "payload": [
            {"place": {"entity": place, "entity_type": "place"}, "doors": 1, "length": 4000}
            for place in places
        ],
    }


def _observation(here: EntityId, places: list[dict[str, Any]], ways: list[EntityId]) -> Observation:
    me = {
        "id": ALICE,
        "entity_type": "person",
        "location": {
            "place": {"entity": here, "entity_type": "place"},
            "local": None,
            "facing": None,
        },
        "tags": [],
        "components": [_named(ALICE, "Alice"), _ways(ways)],
    }
    return Observation.model_validate(
        {
            "observer": ALICE,
            "at": 30_000,
            "self_location": me["location"],
            "entities": [*places, me],
            "relations": [],
            "events": [],
            "affordances": [],
        }
    )


def test_the_recorded_street_names_its_own_place_and_every_doorway_by_their_tags() -> None:
    raw = json.loads(STREET.read_text(encoding="utf-8"))
    observation = Observation.model_validate(raw)
    here = raw["self_location"]["place"]["entity"]
    street = next(entity for entity in raw["entities"] if entity["id"] == here)
    passages = next(c for c in street["components"] if c["component_type"] == "passages")
    expected = {here: "/".join(street["tags"])} | {
        door["to"]["entity"]: "/".join(door["to_tags"]) for door in passages["payload"]["leads_to"]
    }
    assert len(expected) == 6  # the street and its five doorways (SOURCE.md)
    names = NameBook.load(open_view())
    situation = Situation.of(observation, names)
    assert situation.place == "public/street"
    assert {entity: names.place(EntityId(entity)) for entity in expected} == expected
    assert "somewhere" not in expected.values()


def test_a_cafe_world_labels_its_place_and_the_places_a_go_may_name() -> None:
    street = EntityId("5000000009")
    cafe = _place(CAFE, ["cafe", "public"], [(street, ["public", "street"])])
    observation = _observation(CAFE, [cafe], [street])
    situation = Situation.of(observation, NameBook.load(open_view()))
    assert situation.place == "cafe/public"
    assert situation.places == (Place(label="public/street", entity=street),)


def test_a_lakeside_world_gets_its_own_tags_and_equal_tags_stay_unique() -> None:
    """A second world's vocabulary, with two doorways to places tagged alike: labels are made unique as
    person labels are, so a `go` still names exactly one place."""
    lane = _place(
        PARK,
        ["lane", "outdoor", "public"],
        [(CAFE, ["bakery", "indoor"]), (SHORE, ["bakery", "indoor"])],
    )
    observation = _observation(PARK, [lane], [CAFE, SHORE])
    situation = Situation.of(observation, NameBook.load(open_view()))
    assert situation.place == "lane/outdoor/public"
    assert [place.label for place in situation.places] == ["bakery/indoor", "bakery/indoor (2)"]


def test_a_display_name_wins_over_tags_and_a_tag_label_never_replaces_a_name() -> None:
    view = open_view()
    named = _place(CAFE, ["cafe", "public"], [])
    named["components"].append(_named(CAFE, "The Blue Door"))
    Situation.of(_observation(CAFE, [named], []), NameBook.load(view))
    later = Situation.of(
        _observation(CAFE, [_place(CAFE, ["cafe", "public"], [])], []), NameBook.load(view)
    )
    assert later.place == "The Blue Door"


def test_a_place_two_doors_away_is_labelled_by_the_tags_its_way_carries() -> None:
    """The operator's ruling of 2026-12-22 (F-MT2-36): a person knows what kind of place each place they can
    walk to is, not only the ones behind the next door."""
    observation = _observation(CAFE, [_place(CAFE, ["cafe", "public"], [])], [SHORE])
    record = next(c for c in observation.entities[1].components if c.component_type == "ways")
    assert isinstance(record.payload, list) and isinstance(record.payload[0], dict)
    record.payload[0]["tags"] = ["outdoor", "shore"]
    view = open_view()
    situation = Situation.of(observation, NameBook.load(view))
    assert situation.places == (Place(label="outdoor/shore", entity=SHORE),)


def test_a_place_never_perceived_stays_somewhere_and_a_learned_label_is_remembered() -> None:
    """A way to a place without tags says only an id, so it is `somewhere`; once its tags were perceived, the
    seat's name book keeps the label after it walked away."""
    view = open_view()
    street = EntityId("5000000009")
    at_cafe = _observation(
        CAFE, [_place(CAFE, ["cafe", "public"], [(street, ["public", "street"])])], [street, SHORE]
    )
    assert [p.label for p in Situation.of(at_cafe, NameBook.load(view)).places] == [
        "public/street",
        "somewhere",
    ]
    at_shore = _observation(SHORE, [_place(SHORE, ["outdoor", "shore"], [])], [CAFE])
    assert [p.label for p in Situation.of(at_shore, NameBook.load(view)).places] == ["cafe/public"]


def _door_names(entity: EntityId, doors: list[tuple[EntityId, str]]) -> dict[str, Any]:
    """The naming pack's `door-names` record about `entity`, in its wire form (ARC-363)."""
    return {
        "entity": entity,
        "component_type": "door-names",
        "schema_version": 1,
        "payload": {
            "leads_to": [
                {
                    "to": {"entity": to, "entity_type": "place"},
                    "name": name,
                    "forms": {"zh_Hans": "某处"},
                }
                for to, name in doors
            ]
        },
    }


def test_a_named_cafe_is_named_from_inside_and_from_the_street_beside_it() -> None:
    """AC-PDN-6: the café's name, not `cafe/public`, both where one stands in it and over its door from the
    street; the default name, never a form in another language (pr-pdn OQ-3)."""
    street = EntityId("5000000009")
    inside = _place(CAFE, ["cafe", "public"], [(street, ["public", "street"])])
    inside["components"] += [
        _named(CAFE, "Test Kettle"),
        _door_names(CAFE, [(street, "Test Street")]),
    ]
    situation = Situation.of(_observation(CAFE, [inside], [street]), NameBook.load(open_view()))
    assert situation.place == "Test Kettle"
    assert situation.places == (Place(label="Test Street", entity=street),)

    outside = _place(street, ["public", "street"], [(CAFE, ["cafe", "public"]), (SHORE, ["shore"])])
    outside["components"].append(_door_names(street, [(CAFE, "Test Kettle")]))
    situation = Situation.of(
        _observation(street, [outside], [CAFE, SHORE]), NameBook.load(open_view())
    )
    assert [place.label for place in situation.places] == ["Test Kettle", "shore"], (
        "the unnamed doorway keeps its tag label"
    )


def test_a_door_name_is_never_replaced_by_a_later_tag_label() -> None:
    view = open_view()
    street = EntityId("5000000009")
    outside = _place(street, ["public", "street"], [(CAFE, ["cafe", "public"])])
    outside["components"].append(_door_names(street, [(CAFE, "Test Kettle")]))
    Situation.of(_observation(street, [outside], [CAFE]), NameBook.load(view))
    # Later, the same doorway is seen with its tags only (a world without naming discloses no door names).
    bare = _place(street, ["public", "street"], [(CAFE, ["cafe", "public"])])
    later = Situation.of(_observation(street, [bare], [CAFE]), NameBook.load(view))
    assert [place.label for place in later.places] == ["Test Kettle"]
