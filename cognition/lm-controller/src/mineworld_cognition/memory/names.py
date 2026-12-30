"""`NameBook`: the display names this seat knows, and the generic labels it uses otherwise (P4-5).

A rendered line never shows an entity id. A person with no known name is `someone`, a place with no
known label `somewhere`. Names are learned from perceived `named` facts (by ingestion, through the
`named` renderer) and from observations (by P6, `NameBook.learn`); `learn` is the only write path.

A place is named when its world names it (ARC-363): its own `display-name`, to whoever stands in it, and the
`door-names` entry over a doorway, to whoever stands beside it — the same observers who see its tags. A place
the world names nowhere is labelled by `tag_label`, its tags joined in their disclosed order (`cafe/public`),
until a name replaces it (D-P6-43). No tag is singled out, so no world's vocabulary is built in.
"""

from __future__ import annotations

import json
import re
from collections.abc import Iterable, Mapping
from dataclasses import dataclass
from types import MappingProxyType

from mineworld_sdk.wire.ids import EntityId, EventId

from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.records import event_key

SOMEONE = "someone"
SOMEWHERE = "somewhere"
UNIT_META = "unit:"
"""The prefix of a seat's `meta` rows that hold a disclosed unit's format (`ARC-396`): `unit:<id>` → JSON."""
KIND_META = "kind:"
"""The prefix of a seat's `meta` rows that hold what a kind of thing is called: `kind:<id>` → its name. Kept apart
from `names`, which are the names of people and places: "Bread" is nobody this seat could name in its prose."""
MAX_NAME_LENGTH = 60
TAG_SEPARATOR = "/"
_SPACE = re.compile(r"\s+")


def one_line(text: str) -> str:
    """World text on one line: every run of whitespace, newlines included, becomes one space."""
    return _SPACE.sub(" ", text).strip()


def tag_label(tags: Iterable[str]) -> str | None:
    """A place's label from its disclosed tags, in their order: `cafe/public`. `None` without a tag."""
    words = [one_line(tag) for tag in tags]
    label = TAG_SEPARATOR.join(word for word in words if word)
    return label or None


def place_kind(tags: Iterable[str]) -> str | None:
    """`tag_label`, no longer than a name is kept: what a place without a name is called, and what stands beside a name."""
    label = tag_label(tags)
    return None if label is None else label[:MAX_NAME_LENGTH]


@dataclass(frozen=True)
class Unit:
    """How a disclosed unit is written (`ARC-396`): `value ÷ 10^scale`, after `symbol`. The reader never learns
    what the unit measures."""

    symbol: str
    scale: int


class NameBook:
    """A seat's names, read from its view and written through it — and the formats of the units owners disclosed to
    it, which a worded fact's amounts are written in."""

    def __init__(
        self,
        store: SeatView,
        names: dict[EntityId, str],
        units: dict[str, Unit] | None = None,
        kinds: dict[EntityId, str] | None = None,
    ) -> None:
        self._store = store
        self._names = names
        self._units = {} if units is None else units
        self._kinds = {} if kinds is None else kinds

    @staticmethod
    def load(store: SeatView) -> NameBook:
        rows: list[tuple[str, str]] = store.connection.execute(
            "SELECT entity, name FROM names WHERE seat = ?", (store.seat_id,)
        ).fetchall()
        unit_rows: list[tuple[str, str]] = store.connection.execute(
            "SELECT key, value FROM meta WHERE seat = ? AND key LIKE ?",
            (store.seat_id, UNIT_META + "%"),
        ).fetchall()
        units: dict[str, Unit] = {}
        for key, value in unit_rows:
            decoded = json.loads(value)
            symbol, scale = decoded.get("symbol"), decoded.get("scale")
            if isinstance(symbol, str) and isinstance(scale, int):
                units[key.removeprefix(UNIT_META)] = Unit(symbol, scale)
        kind_rows: list[tuple[str, str]] = store.connection.execute(
            "SELECT key, value FROM meta WHERE seat = ? AND key LIKE ?",
            (store.seat_id, KIND_META + "%"),
        ).fetchall()
        kinds = {EntityId(key.removeprefix(KIND_META)): name for key, name in kind_rows}
        return NameBook(store, {EntityId(entity): name for entity, name in rows}, units, kinds)

    def learn_unit(self, unit: str, symbol: str, scale: int) -> None:
        """Teaches a disclosed unit's format (an owner's `units` record), kept with the seat's names."""
        known = Unit(one_line(symbol), scale)
        if not unit or self._units.get(unit) == known or not 0 <= scale <= 9:
            return
        self._units[unit] = known
        self._store.set_meta(
            UNIT_META + unit, json.dumps({"symbol": known.symbol, "scale": known.scale})
        )

    def unit(self, unit: str) -> Unit | None:
        return self._units.get(unit)

    def learn_kind(self, kind: EntityId, name: str) -> None:
        """Teaches what a kind of thing is called (an `item-catalogue` this seat perceived), kept like a unit: a
        remembered line is written long after the shop with its catalogue is out of sight."""
        clean = one_line(name)[:MAX_NAME_LENGTH]
        if not clean or self._kinds.get(kind) == clean:
            return
        self._kinds[kind] = clean
        self._store.set_meta(KIND_META + kind, clean)

    def kind(self, kind: EntityId) -> str | None:
        return self._kinds.get(kind)

    def item(self, item: EntityId, shown: Mapping[EntityId, str] | None = None) -> str | None:
        """What a kind of thing is called: by the catalogue in sight (`shown`), else as I remember it from one I saw,
        else a name of its own; `None` when I never learned it. The one order for whoever says an item's name."""
        in_sight = None if shown is None else shown.get(item)
        return in_sight or self.kind(item) or self.name(item)

    def learn(self, entity: EntityId, name: str, source: EventId | None = None) -> None:
        """Teaches a name; `source` is the perceived fact that disclosed it, if one did."""
        clean = one_line(name)[:MAX_NAME_LENGTH]
        if not clean or self._names.get(entity) == clean:
            return
        self._names[entity] = clean
        self._store.connection.execute(
            "INSERT INTO names (seat, entity, name, source_key) VALUES (?, ?, ?, ?) "
            "ON CONFLICT (seat, entity) DO UPDATE SET name = excluded.name, "
            "source_key = excluded.source_key",
            (self._store.seat_id, entity, clean, None if source is None else event_key(source)),
        )

    def name(self, entity: EntityId) -> str | None:
        return self._names.get(entity)

    def known(self) -> Mapping[EntityId, str]:
        """Every name this seat knows, read-only (the prose name check reads them, pr-s28b §5.4)."""
        return MappingProxyType(self._names)

    def person(self, entity: EntityId) -> str:
        return self._names.get(entity, SOMEONE)

    def place(self, entity: EntityId | None) -> str:
        return SOMEWHERE if entity is None else self._names.get(entity, SOMEWHERE)

    def people(self, entities: Iterable[EntityId], *, most: int = 3) -> str:
        """`Bob Achterberg, Carol Mensah and others`: up to `most` known names in the given order; any
        unknown or further person is folded into `someone` or `others`, never into an id."""
        shown: list[str] = []
        rest = 0
        for entity in entities:
            known = self._names.get(entity)
            if known is not None and len(shown) < most and known not in shown:
                shown.append(known)
            else:
                rest += 1
        if not shown:
            return "" if rest == 0 else SOMEONE if rest == 1 else "others"
        if rest == 0:
            return ", ".join(shown)
        return ", ".join(shown) + (" and someone else" if rest == 1 else " and others")
