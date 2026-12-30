"""What the observer can do at the places that are their own, wherever they are now (`ARC-417`).

Presence joins it from what the packs say and discloses it to a person about themself: for each place of their own
except the one they stand in, sentences in the words of the pack that provides the use (`I can sleep there`). It is no
permission: the act is still judged when it is attempted. This module only reads the record.
"""

from __future__ import annotations

from typing import NamedTuple

from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId, JsonValue

__all__ = ["PLACE_USES", "PlaceUse", "of", "read"]

PLACE_USES = "place-uses"
"""The component type presence discloses the uses under."""


class PlaceUse(NamedTuple):
    """One thing I can do at one place."""

    place: EntityId
    words: str
    """The pack's sentence."""
    action: str | None = None
    """The action it takes; `None` when it is no act."""


def read(payload: JsonValue) -> tuple[PlaceUse, ...]:
    """The uses of a disclosed `place-uses` payload, in the order disclosed. An entry that is not one is skipped, so a
    newer world's shape is read as far as it is understood."""
    found: list[PlaceUse] = []
    for entry in payload if isinstance(payload, list) else []:
        if not isinstance(entry, dict):
            continue
        place, uses = entry.get("place"), entry.get("uses")
        entity = place.get("entity") if isinstance(place, dict) else None
        if not isinstance(entity, str) or not isinstance(uses, list):
            continue
        for use in uses:
            words = use.get("words") if isinstance(use, dict) else None
            if isinstance(use, dict) and isinstance(words, str) and words:
                action = use.get("action")
                found.append(
                    PlaceUse(EntityId(entity), words, action if isinstance(action, str) else None)
                )
    return tuple(found)


def of(observation: Observation) -> tuple[PlaceUse, ...]:
    """The uses the observation discloses to its observer about themself; empty when none are."""
    for entity in observation.entities:
        if entity.id == observation.observer:
            for record in entity.components:
                if record.component_type == PLACE_USES:
                    return read(record.payload)
    return ()
