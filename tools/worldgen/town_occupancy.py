"""A stair landing's occupancy, stated by the generator (LT-a design DEV-a-8, ruled option A, 2026-12-13).

`bodies` derives `occupancy: ibc` from a place's role tag (`systems/bodies/src/occupancy.rs`), and IBC 2021
Table 1004.5 has no row for a stair landing, so `ibc` would give a landing no limit, and its floor would have to
hold everyone who can reach it (`ARC-340`). Only the generator knows that each of Larkfield's landings belongs to a
walk-up block of flats. Under the code's gross-area rule a building's circulation counts in its use's area, so the
landing is residential floor area: this module states its limit with the Residential row and the same floor cap
`bodies` applies to a derived load (`ARC-394`, DEV-a-7), and writes it as a stated number. `bodies`' tag table is
unchanged.

```text
code        max(1, ⌊floor area / 200 ft²⌋)          IBC 2021 Table 1004.5, Residential, 200 ft² gross; read
                                                     2026-12-13 from WAC 51-54A-1004 (Washington's adopted
                                                     text of the 2021 IBC), as bodies' own table is
floor       ⌊(capacity - 1) / 4⌋ + 1                 ARC-340's rule over the 650 mm grid anchored a radius
                                                     (250 mm) inside the floor's south-west corner, a point
                                                     counting when it keeps a radius from the floor's edge and
                                                     from every solid — the count of bodies' `Room::capacity`
limit       min(code, floor)
```

Integers only; 1 ft² is exactly 9 290 304 / 100 mm².
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence

RESIDENTIAL_FT2 = 200
"""IBC 2021 Table 1004.5, Residential: 200 ft² gross per occupant."""
MM2_PER_FT2_TIMES_100 = 9_290_304
GRID_MM = 650
"""bodies' `CAPACITY_GRID`."""
RADIUS_MM = 250
"""bodies' `PERSON_RADIUS`."""

Rect = tuple[int, int, int, int]


def _rect(node: Mapping[str, Mapping[str, int]]) -> Rect:
    return (
        int(node["min"]["x"]),
        int(node["min"]["y"]),
        int(node["max"]["x"]),
        int(node["max"]["y"]),
    )


def _distance2(rect: Rect, x: int, y: int) -> int:
    x0, y0, x1, y1 = rect
    dx = x0 - x if x < x0 else x - x1 if x > x1 else 0
    dy = y0 - y if y < y0 else y - y1 if y > y1 else 0
    return dx * dx + dy * dy


def capacity(floor: Rect, solids: Sequence[Rect]) -> int:
    """The points of the 650 mm grid where a person fits: bodies' `Room::capacity`."""
    x0, y0 = floor[0] + RADIUS_MM, floor[1] + RADIUS_MM
    x1, y1 = floor[2] - RADIUS_MM, floor[3] - RADIUS_MM
    if x1 < x0 or y1 < y0:
        return 0
    reach = RADIUS_MM * RADIUS_MM
    count = 0
    for y in range(y0, y1 + 1, GRID_MM):
        for x in range(x0, x1 + 1, GRID_MM):
            if all(_distance2(solid, x, y) >= reach for solid in solids):
                count += 1
    return count


def landing_limit(body: Mapping[str, object]) -> int:
    """A landing's stated occupancy: the Residential row over its floor, capped at what the floor holds."""
    floor = _rect(body["floor"])  # type: ignore[arg-type]
    solids = [_rect(solid) for solid in body.get("solids", []) or []]  # type: ignore[union-attr]
    area_mm2 = (floor[2] - floor[0]) * (floor[3] - floor[1])
    code = max(1, area_mm2 * 100 // (RESIDENTIAL_FT2 * MM2_PER_FT2_TIMES_100))
    holds = max(capacity(floor, solids) - 1, 0) // 4 + 1
    return min(code, holds)
