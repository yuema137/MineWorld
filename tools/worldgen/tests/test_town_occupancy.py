"""A stair landing's stated occupancy (LT-a DEV-a-8; `town_occupancy.py`), by hand: the residential gross row
over the floor, capped at what bodies' grid rule says the floor holds."""

from __future__ import annotations

from town_occupancy import capacity, landing_limit


def _body(x: int, y: int, solids: list[tuple[int, int, int, int]]) -> dict[str, object]:
    return {
        "floor": {"min": {"x": 0, "y": 0}, "max": {"x": x, "y": y}},
        "solids": [
            {"min": {"x": a, "y": b}, "max": {"x": c, "y": d}, "height": 3000}
            for a, b, c, d in solids
        ],
    }


def test_a_bare_landing_takes_the_residential_row() -> None:
    # 6 x 8 m = 48 m²; 200 ft² = 18.58 m²: 2.58 → 2. The grid: (⌊5 500 / 650⌋ + 1) x (⌊7 500 / 650⌋ + 1) =
    # 9 x 12 = 108 points → ⌊107 / 4⌋ + 1 = 27 people: the code's 2 is the smaller.
    assert capacity((0, 0, 6000, 8000), []) == 108
    assert landing_limit(_body(6000, 8000, [])) == 2


def test_a_landing_whose_floor_holds_fewer_is_capped() -> None:
    # A stair block over y 0-7 300 leaves points only at y ≥ 7 550 and ≤ 7 750; the grid rows are 250 +
    # 650 k, and 7 400 < 7 550 < 8 050: none fits. ⌊max(0 - 1, 0) / 4⌋ + 1 = 1, under the code's 2.
    body = _body(6000, 8000, [(0, 0, 6000, 7300)])
    assert capacity((0, 0, 6000, 8000), [(0, 0, 6000, 7300)]) == 0
    assert landing_limit(body) == 1


def test_a_small_landing_is_at_least_one() -> None:
    # 2 x 3 m = 6 m², under one occupant's 18.58 m²: max(1, 0) = 1.
    assert landing_limit(_body(2000, 3000, [])) == 1
