"""The presence pack's facts: `arrived {person, location}` and `person-entered-place {person, from,
place}`. Another person's comings and goings are `ambient` (F-P4-2); my entering a place is notable.

`arrived` says where a person stands now. Movement states one at every stride, and a shove or a seat states one too, so
it is no coming: `person-entered-place` is, stated once, when the place changes. Mine is therefore `ambient`: held and
citable, not a line of my day, and not counted among its moments. The one exception is where I stood when the world
began, which no other fact tells."""

from __future__ import annotations

from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityIdField

from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.render import Payload, Rendered, counterparts, decode, fallback
from mineworld_cognition.memory.render.conversation import PersonRef


class PlaceRef(Payload):
    entity: EntityIdField


class Location(Payload):
    place: PlaceRef


class Arrived(Payload):
    person: PersonRef
    location: Location


class Entered(Payload):
    person: PersonRef
    place: PlaceRef


MINE = 100
AMBIENT = 50
"""Base importance (pr-fg-b §5.4): my entering a place or beginning in it, and any other standing or coming."""


def arrived(fact: PerceivedEvent, me: EntityId, names: NameBook) -> Rendered:
    payload = decode(Arrived, fact)
    if payload is None:
        return fallback(fact, me, names)
    person = payload.person.entity
    who = counterparts(fact, me)
    if person == me:
        gist = f"I was at {names.place(payload.location.place.entity)}"
        if fact.caused_by == "world_genesis":
            return Rendered(gist, who, "notable", True, MINE)
        return Rendered(gist, who, "ambient", True, AMBIENT)
    return Rendered(f"{names.person(person)} arrived", who, "ambient", False, AMBIENT)


def person_entered_place(fact: PerceivedEvent, me: EntityId, names: NameBook) -> Rendered:
    payload = decode(Entered, fact)
    if payload is None:
        return fallback(fact, me, names)
    person = payload.person.entity
    who = counterparts(fact, me)
    if person == me:
        gist = f"I went to {names.place(payload.place.entity)}"
        return Rendered(gist, who, "notable", True, MINE)
    return Rendered(f"{names.person(person)} came in", who, "ambient", False, AMBIENT)
