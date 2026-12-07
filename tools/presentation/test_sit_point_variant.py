"""Tests of `sit_point_variant.py` (PR S34-f C7, AC-34f-4's generated variant): a seat group and its sit points move
together and keep the world's load rules, the same seed gives the same copy, another seed another, and the rows C6's
tool writes come back equal for art that did not move. pytest-compatible; also runs as
`python3 -I tools/presentation/test_sit_point_variant.py`. Writes only under a temporary directory.
"""

from __future__ import annotations

import json
import random
import shutil
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import sit_point_variant as spv  # noqa: E402

PLACE = """\
tags:
  - cafe

passages:
  - to: street
    here:
      x: 1000
      y: 400
    there:
      x: 0
      y: 2800

body:
  floor: { min: { x: 0, y: 0 }, max: { x: 8000, y: 8000 } }
  furnishings:
    - { key: t, kind: table.round, at: { x: 4000, y: 4000 }, facing: 0 }
    - { key: t.c, kind: chair.dining, at: { x: 3300, y: 4000 }, facing: 90000 }
    - { key: s, kind: stool.bar, at: { x: 6000, y: 1500 }, facing: 0 }
  solids:
    # the room's shell
    - { min: { x: 0, y: 7000 }, max: { x: 8000, y: 8000 }, height: 1000 }
    - { min: { x: 3600, y: 3600 }, max: { x: 4400, y: 4400 }, height: 716, furnishing: t, group: g }
    - { min: { x: 3050, y: 3750 }, max: { x: 3550, y: 4250 }, height: 975, furnishing: t.c, group: g }
    - { min: { x: 5780, y: 1280 }, max: { x: 6220, y: 1720 }, height: 751, furnishing: s }

sit-points:
  - { key: t.1, group: t, at: { x: 2790, y: 4000 }, facing: 90000 }
  - { key: s.1, group: s, at: { x: 6000, y: 1980 }, facing: 180000 }
"""

PERSON = """\
location:
  place: cafe
  position:
    x: 6000
    y: 6000
"""


def _world(root: Path) -> Path:
    w = root / "w"
    (w / "places").mkdir(parents=True)
    (w / "people").mkdir()
    (w / "places" / "cafe.yaml").write_text(PLACE, encoding="utf-8")
    (w / "people" / "p.yaml").write_text(PERSON, encoding="utf-8")
    return w


def _parsed(w: Path) -> spv.Place:
    return spv.Place(w / "places" / "cafe.yaml")


def test_groups_move_with_their_points_and_keep_the_load_rules() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        w = _world(Path(tmp))
        before = _parsed(w)
        report = spv.move_seats(w, random.Random(7))
        after = _parsed(w)
        assert sum(r.startswith("moved") for r in report) == 2, report
        floor = after.floor
        assert floor is not None
        boxes = {str(s.get("furnishing", "")): spv._box_of(s) for _, s in after.solids}
        old = {str(s.get("furnishing", "")): spv._box_of(s) for _, s in before.solids}
        pts = {str(p["key"]): (float(p["at"]["x"]), float(p["at"]["y"])) for _, p in after.points}  # type: ignore[index]
        old_pts = {str(p["key"]): (float(p["at"]["x"]), float(p["at"]["y"])) for _, p in before.points}  # type: ignore[index]
        # one translation per group: the table, its chair and the chair's point move together
        d = (boxes["t"][0] - old["t"][0], boxes["t"][1] - old["t"][1])
        assert d != (0.0, 0.0)
        assert (boxes["t.c"][0] - old["t.c"][0], boxes["t.c"][1] - old["t.c"][1]) == d
        assert (pts["t.1"][0] - old_pts["t.1"][0], pts["t.1"][1] - old_pts["t.1"][1]) == d
        # the furnishing lines follow their solids
        assert "at: { x: %d, y: %d }" % (4000 + d[0], 4000 + d[1]) in (w / "places" / "cafe.yaml").read_text()
        # the load rules: on the floor, groups clear of each other and of the shell, points clear of every solid
        for b in boxes.values():
            assert floor[0] <= b[0] and b[2] <= floor[2] and floor[1] <= b[1] and b[3] <= floor[3]
        assert not spv._overlap(boxes["s"], boxes["t"]) and not spv._overlap(boxes["s"], boxes["t.c"])
        assert not spv._overlap(boxes[""], boxes["t"]) and not spv._overlap(boxes[""], boxes["s"])
        for p in list(pts.values()) + [(1000.0, 400.0), (6000.0, 6000.0)]:
            for k, b in boxes.items():
                assert spv._point_box(p, b) >= spv.CLEARANCE_MM - 1.0, (p, k)


def test_same_seed_same_copy_other_seed_other_copy() -> None:
    texts = []
    for seed in (3, 3, 4):
        with tempfile.TemporaryDirectory() as tmp:
            w = _world(Path(tmp))
            spv.move_seats(w, random.Random(seed))
            texts.append((w / "places" / "cafe.yaml").read_text(encoding="utf-8"))
    assert texts[0] == texts[1]
    assert texts[0] != texts[2]


def test_the_variant_of_a_real_world_rewrites_c6_rows_equal() -> None:
    """The whole tool on the repository's Market Town: the copy lands outside the repository, the café's seats
    move, and C6's tool writes again exactly the street rows the repository holds (that art did not move)."""
    world = "market-town"
    out = Path(tempfile.mkdtemp(prefix="s34f-variant-test-"))
    try:
        spv.generate(world, 11, out / "v")
        rel = spv.PACK_REL / "sit_points" / f"{world}.yaml"
        assert json.loads((out / "v" / rel).read_text()) == json.loads((spv.ROOT / rel).read_text())
        moved = (out / "v" / "worlds" / world / "places" / "cafe.yaml").read_text()
        assert moved != (spv.ROOT / "worlds" / world / "places" / "cafe.yaml").read_text()
        assert spv.generate(world, 11, spv.ROOT / "scratch-inside") == 2
        assert not (spv.ROOT / "scratch-inside").exists()
    finally:
        shutil.rmtree(out, ignore_errors=True)


if __name__ == "__main__":
    for name, fn in sorted(globals().items()):
        if name.startswith("test_") and callable(fn):
            fn()
            print(f"PASS {name}")
