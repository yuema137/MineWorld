"""How long a disclosed way probably takes, at the walker's own speed (`ARC-281`, `ARC-282`, `ARC-391`).

The movement pack discloses to a person, about themself, a `ways` record: for each place they can reach,
the doorways the way crosses, its length in millimetres — a lower bound (`pr-le-leave-early.md` §0.3) — and
the place's tags, what kind of place it is (never who is there or what it has in stock; `ARC-281`),
and a `gait` record, how fast they walk. A walk takes world time: the world strides it once a world second,
at most the walker's speed (`ARC-391`), the same in every host and at every time scale:

    strides(way)  = ceil(length / speed_mm_s) + doors + 1          one per doorway, one for the second
                                                                   between walk-to and the first stride
    estimate(way) = strides(way) * 1 s                             a stride is one world second

The same arithmetic exists in Rust (`mineworld_rule_controller::commute::estimate`); both are checked
against one literal table (`cognition/rule-controller/tests/estimate-table.json`). This module only
reads facts and multiplies: it holds no departure rule and decides nothing (I-LE2-1).
"""

from __future__ import annotations

from dataclasses import dataclass

from mineworld_sdk.wire.contract import Observation, PerceivedEntity
from mineworld_sdk.wire.ids import EntityId, JsonValue

__all__ = [
    "GAIT",
    "WALKING_SPEED_MM_S",
    "WAYS",
    "Way",
    "estimate",
    "minutes",
    "of",
    "read",
    "speed",
    "strides",
]

WAYS = "ways"
"""The component type movement discloses the ways under."""

GAIT = "gait"
"""The component type movement discloses a person's own walking speed under (`ARC-391`)."""

WALKING_SPEED_MM_S = 1_340
"""movement's default walking speed, millimetres per world second (Weidmann 1993): a world that configures
none, and a person without a `gait`, walk at it."""


@dataclass(frozen=True, slots=True)
class Way:
    """The way to one place, as movement discloses it."""

    place: EntityId
    doors: int
    length_mm: int
    tags: tuple[str, ...] = ()
    """The place's tags, as the world says them; empty when it has none or the record says none."""


def strides(way: Way, speed_mm_s: int = WALKING_SPEED_MM_S) -> int:
    """The strides a way takes at `speed_mm_s`: one per `speed_mm_s` millimetres of its length, rounded up,
    one per doorway, and one for the second between `walk-to` and the first stride."""
    length = max(way.length_mm, 0)
    stride = max(speed_mm_s, 1)
    return -(-length // stride) + way.doors + 1


def estimate(way: Way, speed_mm_s: int = WALKING_SPEED_MM_S) -> int:
    """How long a way probably takes, in world seconds: a stride is one world second (`ARC-391`)."""
    return strides(way, speed_mm_s)


def speed(observation: Observation) -> int:
    """How fast the observer walks, as movement tells them (`gait`); the default when it does not."""
    me: PerceivedEntity | None = next(
        (entity for entity in observation.entities if entity.id == observation.observer), None
    )
    for record in [] if me is None else me.components:
        if record.component_type == GAIT and isinstance(record.payload, dict):
            value = _int(record.payload.get("speed_mm_s"))
            if value is not None and value > 0:
                return value
    return WALKING_SPEED_MM_S


def minutes(seconds: int) -> int:
    """World seconds as whole minutes, rounded up: "about N minutes"."""
    return -(-max(seconds, 0) // 60)


def read(payload: JsonValue) -> tuple[Way, ...]:
    """The ways of a disclosed `ways` payload, in the order disclosed. An entry that is not one is skipped,
    so a newer pack's shape is read as far as it is understood."""
    found: list[Way] = []
    for entry in payload if isinstance(payload, list) else []:
        if not isinstance(entry, dict):
            continue
        place, doors, length = (
            entry.get("place"),
            _int(entry.get("doors")),
            _int(entry.get("length")),
        )
        entity = place.get("entity") if isinstance(place, dict) else None
        if not isinstance(entity, str) or doors is None or length is None:
            continue
        tags = entry.get("tags")
        found.append(
            Way(
                place=EntityId(entity),
                doors=doors,
                length_mm=length,
                tags=tuple(tag for tag in tags if isinstance(tag, str))
                if isinstance(tags, list)
                else (),
            )
        )
    return tuple(found)


def of(observation: Observation) -> tuple[Way, ...]:
    """The ways the observation discloses to its observer about themself; empty when none are."""
    me: PerceivedEntity | None = next(
        (entity for entity in observation.entities if entity.id == observation.observer), None
    )
    if me is None:
        return ()
    for record in me.components:
        if record.component_type == WAYS:
            return read(record.payload)
    return ()


def _int(value: JsonValue) -> int | None:
    return value if isinstance(value, int) and not isinstance(value, bool) else None
