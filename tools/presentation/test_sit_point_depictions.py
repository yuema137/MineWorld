"""Tests of `sit_point_depictions.py`'s measurement (PR S34-f C6): a seat found behind its point across slat gaps,
heights read above the drawn ground, a moved bench followed (the generated variant), and no row where nothing is
drawn. pytest-compatible; also runs as `python3 -I tools/presentation/test_sit_point_depictions.py`.
"""

from __future__ import annotations

import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import sit_point_depictions as spd  # noqa: E402

Tri = tuple[tuple[float, float, float], ...]


def _box(lo: tuple[float, float, float], hi: tuple[float, float, float]) -> list[Tri]:
    """The 12 triangles of an axis-aligned box (east, north, up)."""
    (x0, y0, z0), (x1, y1, z1) = lo, hi
    c = [(x, y, z) for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)]
    faces = [(0, 1, 3, 2), (4, 5, 7, 6), (0, 1, 5, 4), (2, 3, 7, 6), (0, 2, 6, 4), (1, 3, 7, 5)]
    out: list[Tri] = []
    for a, b, d, e in faces:
        out += [(c[a], c[b], c[d]), (c[a], c[d], c[e])]
    return out


def _bench(e: float, n: float, ground: float, seat: float, slats: int = 3) -> list[Tri]:
    """A bench whose 0.42 m deep seat runs north from n + 0.28 (its front), in `slats` slats 12 mm apart, on a
    pavement at `ground`, with a back behind it."""
    tris = _box((e - 5.0, n - 5.0, ground - 0.1), (e + 5.0, n + 5.0, ground))  # the pavement
    width = (0.42 - 0.012 * (slats - 1)) / slats
    for k in range(slats):
        front = n + 0.28 + k * (width + 0.012)
        tris += _box((e - 0.95, front, ground + seat - 0.035), (e + 0.95, front + width, ground + seat))
    tris += _box((e - 0.95, n + 0.72, ground + seat + 0.10), (e + 0.95, n + 0.745, ground + seat + 0.40))
    return tris


def _point(e: float, n: float) -> dict[str, object]:
    # facing 180000: south, so the seat is behind the point, to the north
    return {"tags": ["street"], "key": "bench.1", "group": "bench", "at": (e, n), "facing": 180000.0}


def test_seat_found_across_slat_gaps_above_the_drawn_ground() -> None:
    row = spd.measure(_point(0.0, 0.0), _bench(0.0, 0.0, ground=0.14, seat=0.45))
    assert row is not None
    assert abs(float(row["seat_height_m"]) - 0.45) < 0.001
    # the anchor is the seat's middle, 0.28 + 0.21 m behind the point, not the first slat's
    assert abs(row["seat_displacement_m"]["north"] - 0.49) < 0.011  # type: ignore[index]
    assert abs(row["seat_displacement_m"]["east"]) < 1e-9  # type: ignore[index]


def test_generated_variant_moved_benches_are_followed() -> None:
    rng = random.Random(34)
    for _ in range(5):
        e, n, ground, seat = rng.uniform(-20, 20), rng.uniform(-20, 20), rng.uniform(0.0, 0.18), rng.uniform(0.42, 0.47)
        row = spd.measure(_point(e, n), _bench(e, n, ground, seat))
        assert row is not None
        assert abs(float(row["seat_height_m"]) - seat) < 0.001
        assert abs(row["seat_displacement_m"]["north"] - 0.49) < 0.011  # type: ignore[index]


def test_no_drawn_seat_gives_no_row() -> None:
    pavement = _box((-5.0, -5.0, -0.1), (5.0, 5.0, 0.0))
    assert spd.measure(_point(0.0, 0.0), pavement) is None


if __name__ == "__main__":
    for name, fn in sorted(globals().items()):
        if name.startswith("test_") and callable(fn):
            fn()
            print(f"PASS {name}")
