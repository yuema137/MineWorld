"""The town's places: doors on floors and clear of solids, streets within bodies' bounds, every home inside the
pedestrian shed (pr-large-towns.md §6.2 C3). The world's own checks run in test_town_real.py."""

from __future__ import annotations

from typing import cast

import pytest

from conftest import REPOSITORY
from town_data import TownRefused, load_spec, load_tables
from town_geometry import (
    WALK_MAX_MM,
    Doc,
    check_walks,
    door_points,
    frontages,
    places,
    read_base,
    walk_lengths,
)
from town_plan import TownPlan, plan

SPEC = REPOSITORY / "worlds" / "_specs" / "larkfield.yaml"
BASE = read_base(REPOSITORY / "worlds" / "market-town")
TABLES = load_tables()
RADIUS = 250


def _town(residents: int) -> tuple[TownPlan, dict[str, Doc]]:
    spec = load_spec(SPEC)
    town = plan(spec, TABLES, residents, 1, frontages(BASE))
    return town, places(town, spec, BASE)


def _floor(doc: Doc) -> tuple[int, int, int, int]:
    floor = cast(dict[str, dict[str, int]], cast(dict[str, object], doc["body"])["floor"])
    return floor["min"]["x"], floor["min"]["y"], floor["max"]["x"], floor["max"]["y"]


@pytest.mark.parametrize("residents", [30, 100])
def test_every_door_point_stands_on_its_floor_clear_of_every_solid(residents: int) -> None:
    _, docs = _town(residents)
    doors = door_points(docs)
    for key, doc in docs.items():
        x0, y0, x1, y1 = _floor(doc)
        solids = cast(
            list[dict[str, dict[str, int]]],
            cast(dict[str, object], doc["body"]).get("solids") or [],
        )
        for (x, y), to in doors[key]:
            assert to in docs, (key, to)
            assert x0 + RADIUS <= x <= x1 - RADIUS and y0 + RADIUS <= y <= y1 - RADIUS, (key, x, y)
            for solid in solids:
                inside_x = solid["min"]["x"] - RADIUS < x < solid["max"]["x"] + RADIUS
                inside_y = solid["min"]["y"] - RADIUS < y < solid["max"]["y"] + RADIUS
                assert not (inside_x and inside_y), (key, x, y, solid)


@pytest.mark.parametrize("residents", [30, 100])
def test_streets_keep_within_bodies_bounds(residents: int) -> None:
    _, docs = _town(residents)
    for key, doc in docs.items():
        x0, y0, x1, y1 = _floor(doc)
        assert all(abs(v) <= 100_000 for v in (x0, y0, x1, y1)), key
        if "street" in cast(list[str], doc["tags"]):
            assert x1 - x0 <= 190_000, key
            assert len(cast(list[object], cast(dict[str, object], doc["body"])["solids"])) <= 56, (
                key
            )


@pytest.mark.parametrize("residents", [30, 100])
def test_every_place_is_reached_from_the_main_street_and_every_home_within_the_shed(
    residents: int,
) -> None:
    _, docs = _town(residents)
    walks = walk_lengths(docs, "main-street")
    assert set(walks) == set(docs) - {"main-street"}
    homes = [key for key, doc in docs.items() if "residential" in cast(list[str], doc["tags"])]
    assert max(walks[h] for h in homes) <= WALK_MAX_MM


def test_a_home_door_beyond_the_shed_is_refused() -> None:
    town, docs = _town(30)
    house = next(h.key for h in town.homes if h.block is None)
    passage = cast(list[dict[str, dict[str, int]]], docs[house]["passages"])[0]
    passage["there"]["x"] = 599_000  # its door 600 m down its street (M-8)
    with pytest.raises(TownRefused, match="over the shed"):
        check_walks(town, docs)


def test_a_house_is_a_lot_wide_less_its_setbacks_and_its_floor_area_from_recs() -> None:
    town, docs = _town(30)
    house = next(h for h in town.homes if h.structure == "detached")
    x0, y0, x1, y1 = _floor(docs[house.key])
    assert x1 - x0 == 15240 - 2 * 1219  # RS-1-7: 50 ft lot, 4 ft side setbacks
    assert abs((x1 - x0) * (y1 - y0) - house.area_mm2) < x1 - x0  # RECS 2024: 2 006.5 sq ft
