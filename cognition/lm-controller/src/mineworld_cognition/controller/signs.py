"""The signs of the shops I can read now: at the shop I am in and at the shops whose doorway is here (`ARC-420`).

`economy` discloses every shop's sign to everybody, with the sentence it says, in a world whose shops have signs. A person
reads a sign where it hangs, so the page shows no other. What the shop has is not on it.
"""

from __future__ import annotations

from collections.abc import Collection

from mineworld_sdk.wire.contract import Wording
from mineworld_sdk.wire.ids import EntityId, JsonValue
from pydantic import ValidationError

from mineworld_cognition.memory.names import NameBook, one_line
from mineworld_cognition.memory.render import worded

__all__ = ["SHOPS", "read"]

SHOPS = "shop-stock"
"""The component type `economy` discloses every shop's sign under, to a person about themself."""


def read(payload: JsonValue, at: Collection[EntityId], names: NameBook) -> tuple[str, ...]:
    """One line for each sign that hangs at a place in `at`, in the order disclosed. An entry that is not a shop with a
    sign is skipped, so a newer world's shape is read as far as it is understood."""
    shops = payload.get("shops") if isinstance(payload, dict) else None
    lines: list[str] = []
    for shop in shops if isinstance(shops, list) else []:
        if not isinstance(shop, dict):
            continue
        place, sign = shop.get("place"), shop.get("sign")
        entity = place.get("entity") if isinstance(place, dict) else None
        if not isinstance(entity, str) or EntityId(entity) not in at or not isinstance(sign, dict):
            continue
        try:
            says = Wording.model_validate(sign.get("wording"))
        except ValidationError:
            continue
        name = names.place(EntityId(entity))
        lines.append(f"The sign of {name} says: {one_line(worded.read(says, names).text)}")
    return tuple(lines)
