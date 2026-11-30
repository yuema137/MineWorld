"""My partly eaten food, as `inventory` discloses it to me (`docs/DECISIONS.md` ARC-375; FE-d design §3.5).

In a world where food is eaten by the portion, a kind bigger than one meal is eaten over several eats, and
`inventory` discloses `opened-units { opened: [{ item, left, of }] }` beside my `holdings`: per kind, how many
portions of my opened unit remain and how many it had. An agent reads those two numbers; it computes no
portion, kcal or meal size. A record that is missing or malformed reads as nothing, and never changes a count.
"""

from __future__ import annotations

from typing import Annotated

from mineworld_sdk.wire.ids import EntityId, JsonValue
from pydantic import BaseModel, ConfigDict, Field, ValidationError

PORTIONS_MAX = 100_000
"""The most portions `inventory` divides a unit into (`MAX_PORTIONS`)."""


class OpenedLine(BaseModel):
    """One unit of this kind I have started: `left` of its `of` portions remain."""

    # The same strict, frozen, closed configuration as every `AgentModel` (models.py), stated here so this
    # module does not import models.py, which imports it.
    model_config = ConfigDict(
        strict=True, frozen=True, extra="forbid", use_attribute_docstrings=True
    )

    left: Annotated[int, Field(ge=1, le=PORTIONS_MAX)]
    """Portions of the opened unit still to eat; it is one of the count."""
    of: Annotated[int, Field(ge=2, le=PORTIONS_MAX)]
    """Portions the unit had."""


def opened(record: dict[str, JsonValue] | None) -> dict[EntityId, OpenedLine]:
    """Item → my opened unit of it, from my `opened-units` record; empty when there is none or it does not
    read. An entry whose numbers do not read, or whose `left` is not below `of`, is left out."""
    entries = None if record is None else record.get("opened")
    if not isinstance(entries, list):
        return {}
    found: dict[EntityId, OpenedLine] = {}
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        item = entry.get("item")
        entity = item.get("entity") if isinstance(item, dict) else None
        left, of = entry.get("left"), entry.get("of")
        if not isinstance(entity, str) or not all(
            isinstance(value, int) and not isinstance(value, bool) for value in (left, of)
        ):
            continue
        try:
            line = OpenedLine.model_validate({"left": left, "of": of})
        except ValidationError:
            continue
        if line.left < line.of:
            found[EntityId(entity)] = line
    return found
