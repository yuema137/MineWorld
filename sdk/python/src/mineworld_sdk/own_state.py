"""What the observer is told of their own state, in the words of the packs that own it (`ARC-419`).

Presence joins it from what the packs say and discloses it to a person about themself: `With me: Bread, Soup.` A sentence
may be about people the person perceives (`about`). This module only reads the record; it knows no pack and no sentence.
"""

from __future__ import annotations

from typing import NamedTuple

from pydantic import ValidationError

from mineworld_sdk.wire.contract import Observation, Wording
from mineworld_sdk.wire.ids import EntityId, JsonValue

__all__ = ["OWN_STATE", "OwnLine", "of", "read"]

OWN_STATE = "own-state"
"""The component type presence discloses the sentences under."""


class OwnLine(NamedTuple):
    """One sentence about my own state."""

    words: Wording
    about: tuple[EntityId, ...] = ()
    """The people it is about; empty when it is about me."""


def read(payload: JsonValue) -> tuple[OwnLine, ...]:
    """The sentences of a disclosed `own-state` payload, in the order disclosed. An entry that is not one is skipped, so
    a newer world's shape is read as far as it is understood."""
    found: list[OwnLine] = []
    for entry in payload if isinstance(payload, list) else []:
        if not isinstance(entry, dict):
            continue
        about = entry.get("about", [])
        people = (
            [each for each in about if isinstance(each, str)] if isinstance(about, list) else []
        )
        if not isinstance(about, list) or len(people) != len(about):
            continue  # Whom it is about is not understood, so nobody can tell when to say it.
        try:
            words = Wording.model_validate(entry.get("words"))
        except ValidationError:
            continue
        found.append(OwnLine(words, tuple(map(EntityId, people))))
    return tuple(found)


def of(observation: Observation) -> tuple[OwnLine, ...]:
    """The sentences the observation discloses to its observer about themself; empty when none are."""
    for entity in observation.entities:
        if entity.id == observation.observer:
            for record in entity.components:
                if record.component_type == OWN_STATE:
                    return read(record.payload)
    return ()
