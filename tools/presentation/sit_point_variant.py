"""A seeded generated variant of a world for the `--seat` gate (PR S34-f C7, AC-34f-4's generated-variant row).

AC-34f-4 asks the gate to pass on "a seeded scratch copy of Market Town whose benches and sit points are moved by a
generator, with its depiction file written by C6's tool". This tool writes that copy outside the repository:

    <out>/worlds/<world>/                      the world, its seats moved (world data only)
    <out>/presentation/mineworld-default/3D/   the 3D Presentation Pack, its sit-point depiction file rewritten

What moves, and why only that. A seat the world draws from its data moves when its data moves: a place's
`body.furnishings` are drawn by both clients from the disclosure (`ARC-307`), so moving a seat group's furnishings,
their solids and the sit points that belong to them moves the drawn seat and the disclosed points together. The
street's benches are not drawn from world data: they are baked into the street's place art from a table in
`tools/presentation/social_cafe/builders/streetscape.gd` (C6, coordinator decision 4), so a world-data move would
leave the drawn bench behind. Those benches stay; their rows are rewritten by C6's tool from the drawn art.

1. Each place with `body.furnishings` and `sit-points`: a sit point belongs to the furnishing whose solid is nearest
   (S34-c SD-c-1: a point stands on free floor beside its seat's box); a seat group is every furnishing sharing a
   `group` with such a furnishing (`ARC-332`: a table and its chairs), or the furnishing alone.
2. Each seat group, in key order, takes one translation drawn by `random.Random(seed)` uniformly from those that
   keep its solids on the floor, and is accepted only where the world's own load rules hold after the move: its
   solids overlap no other group's solid, and every point a person stands on (sit points, the doorway points, the
   people placed there) keeps `CLEARANCE_MM` from every solid and from the walls. A group with no accepted
   translation in `TRIES` draws stays where it is, reported.
3. The pack's depiction file: the rows C6's tool writes (`prop: ""`, measured from the drawn art) are removed and
   C6's tool (`sit_point_depictions.py --root <out> --write`) writes them again. The rows S34-e measured are drawing
   anchors relative to their point in place metres (format 2), so a translated seat keeps its row unchanged.

The tool names no world, place or key.

    python3 -I tools/presentation/sit_point_variant.py <world> <seed> <out-dir>

Standard library only. Prints one `moved` line per group and the depiction tool's output.
"""

from __future__ import annotations

import json
import math
import random
import re
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import sit_point_depictions as spd  # noqa: E402

ROOT = spd.ROOT
PACK_REL = Path("presentation") / "mineworld-default" / "3D"
# The `bodies` system's load rule, as the place files state it: a doorway point or a sit point is refused closer
# than a person's radius and a gap, 260 mm, to a wall or a solid (S34-b; `worlds/*/places/cafe.yaml`).
CLEARANCE_MM = 260.0
# Rejection sampling: draws per group before it is left where it is.
TRIES = 20000

Box = tuple[float, float, float, float]  # min x, min y, max x, max y (mm)
_XY = re.compile(r"(\b(?:at|min|max|here|there)\s*:\s*\{\s*x\s*:\s*)(-?\d+(?:\.\d+)?)(\s*,\s*y\s*:\s*)(-?\d+(?:\.\d+)?)")


def _box_of(s: dict[str, object]) -> Box:
    lo, hi = s["min"], s["max"]
    assert isinstance(lo, dict) and isinstance(hi, dict)
    return float(lo["x"]), float(lo["y"]), float(hi["x"]), float(hi["y"])


def _shift(b: Box, d: tuple[float, float]) -> Box:
    return b[0] + d[0], b[1] + d[1], b[2] + d[0], b[3] + d[1]


def _point_box(p: tuple[float, float], b: Box) -> float:
    """The plan distance (mm) from a point to a box; 0 inside."""
    dx = max(b[0] - p[0], 0.0, p[0] - b[2])
    dy = max(b[1] - p[1], 0.0, p[1] - b[3])
    return math.hypot(dx, dy)


def _overlap(a: Box, b: Box) -> bool:
    return a[0] < b[2] and b[0] < a[2] and a[1] < b[3] and b[1] < a[3]


class Place:
    """One place file's lines and the parts of it this tool reads and moves."""

    def __init__(self, path: Path) -> None:
        self.path = path
        self.lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
        self.floor: Box | None = None
        self.furnishings: dict[str, int] = {}  # key -> line index
        self.solids: list[tuple[int, dict[str, object]]] = []
        self.points: list[tuple[int, dict[str, object]]] = []
        self.doorways: list[tuple[float, float]] = []
        section = ""
        for i, line in enumerate(self.lines):
            s = line.strip()
            if s and not line.startswith((" ", "#")) and ":" in s:
                section = s.split(":", 1)[0]  # a top-level key
            if s.startswith("floor:"):
                self.floor = _box_of(spd._flow_value(s.split(":", 1)[1]))  # type: ignore[arg-type]
            elif s in ("furnishings:", "solids:"):
                section = s[:-1]
            elif s.startswith("- {") and section in ("furnishings", "solids", "sit-points"):
                v = spd._flow_value(s[2:])
                assert isinstance(v, dict)
                if section == "furnishings":
                    self.furnishings[str(v["key"])] = i
                elif section == "solids":
                    self.solids.append((i, v))
                else:
                    self.points.append((i, v))
            elif section == "passages" and s.startswith("here:"):
                self.doorways.append(self._block_xy(i))

    def _block_xy(self, at: int) -> tuple[float, float]:
        """A `here:` point: inline (`here: { x: 1, y: 2 }`) or as `x:` and `y:` on the lines after it."""
        inline = _XY.search(self.lines[at].replace("here:", "at:", 1))
        if inline:
            return float(inline.group(2)), float(inline.group(4))
        start = at + 1
        x = y = None
        for line in self.lines[start : start + 4]:
            s = line.strip()
            if s.startswith("x:"):
                x = float(s[2:])
            elif s.startswith("y:"):
                y = float(s[2:])
        assert x is not None and y is not None
        return x, y

    def move_line(self, i: int, d: tuple[float, float]) -> None:
        def sub(m: re.Match[str]) -> str:
            return f"{m.group(1)}{round(float(m.group(2)) + d[0])}{m.group(3)}{round(float(m.group(4)) + d[1])}"

        self.lines[i] = _XY.sub(sub, self.lines[i])

    def write(self) -> None:
        self.path.write_text("".join(self.lines), encoding="utf-8")


def _people_at(world_dir: Path, place: str) -> list[tuple[float, float]]:
    """Where the world's people start in `place` (each person file's `location`)."""
    out = []
    for f in sorted((world_dir / "people").glob("*.yaml")):
        lines = f.read_text(encoding="utf-8").splitlines()
        for i, line in enumerate(lines):
            if line.startswith("location:"):
                block = lines[i + 1 : i + 10]
                if any(b.strip() == f"place: {place}" for b in block):
                    xy = [float(b.split(":", 1)[1]) for b in block if b.strip().startswith(("x:", "y:"))]
                    if len(xy) >= 2:
                        out.append((xy[0], xy[1]))
    return out


def move_seats(world_dir: Path, rng: random.Random) -> list[str]:
    """Move every seat group of every furnished place with sit points (module docstring, items 1-2)."""
    report: list[str] = []
    for path in sorted((world_dir / "places").glob("*.yaml")):
        place = Place(path)
        if not place.furnishings or not place.points or place.floor is None:
            continue
        floor = place.floor
        owned = [(i, s) for i, s in place.solids if "furnishing" in s]
        group_of = {str(s["furnishing"]): str(s.get("group", s["furnishing"])) for _, s in owned}
        # item 1: each sit point's seat is the furnishing whose solid is nearest
        point_group: dict[int, str] = {}
        for i, p in place.points:
            at = p["at"]
            assert isinstance(at, dict)
            xy = (float(at["x"]), float(at["y"]))
            nearest = min(owned, key=lambda o: _point_box(xy, _box_of(o[1])))
            point_group[i] = group_of[str(nearest[1]["furnishing"])]
        groups = sorted(set(point_group.values()))
        boxes: dict[int, Box] = {i: _box_of(s) for i, s in place.solids}
        solid_group = {i: group_of.get(str(s.get("furnishing", "")), "") for i, s in place.solids}
        points = {i: (float(p["at"]["x"]), float(p["at"]["y"])) for i, p in place.points}  # type: ignore[index]
        fixed_people = place.doorways + _people_at(world_dir, path.stem)
        for g in groups:
            mine = [i for i in boxes if solid_group[i] == g]
            my_points = [i for i in points if point_group[i] == g]
            others = [boxes[i] for i in boxes if solid_group[i] != g]
            standing = [points[i] for i in points if point_group[i] != g] + fixed_people
            lo_x = min(boxes[i][0] for i in mine)
            lo_y = min(boxes[i][1] for i in mine)
            hi_x = max(boxes[i][2] for i in mine)
            hi_y = max(boxes[i][3] for i in mine)
            chosen: tuple[float, float] | None = None
            for _ in range(TRIES):
                d = (rng.uniform(floor[0] - lo_x, floor[2] - hi_x), rng.uniform(floor[1] - lo_y, floor[3] - hi_y))
                moved = [_shift(boxes[i], d) for i in mine]
                if any(_overlap(m, o) for m in moved for o in others):
                    continue
                if any(_point_box(p, m) < CLEARANCE_MM for p in standing for m in moved):
                    continue
                mp = [(points[i][0] + d[0], points[i][1] + d[1]) for i in my_points]
                inner = (floor[0] + CLEARANCE_MM, floor[1] + CLEARANCE_MM, floor[2] - CLEARANCE_MM,
                         floor[3] - CLEARANCE_MM)
                if any(_point_box(p, inner) > 0 for p in mp):
                    continue
                if any(_point_box(p, b) < CLEARANCE_MM for p in mp for b in others + moved):
                    continue
                chosen = (round(d[0]), round(d[1]))
                break
            if chosen is None:
                report.append(f"stayed  {path.stem} {g}: no translation in {TRIES} draws keeps the load rules")
                continue
            for i in mine:
                boxes[i] = _shift(boxes[i], chosen)
                place.move_line(i, chosen)
            for i in my_points:
                points[i] = (points[i][0] + chosen[0], points[i][1] + chosen[1])
                place.move_line(i, chosen)
            for key, grp in group_of.items():
                if grp == g:
                    place.move_line(place.furnishings[key], chosen)
            keys = ",".join(str(p["key"]) for i, p in place.points if i in my_points)
            report.append(f"moved   {path.stem} {g} by ({chosen[0]}, {chosen[1]}) mm with {keys}")
        place.write()
    return report


def generate(world: str, seed: int, out: Path) -> int:
    if out.resolve().is_relative_to(ROOT):
        print(f"{out}: inside the repository; a variant is a scratch copy outside it")
        return 2
    if out.exists():
        shutil.rmtree(out)
    world_dir = out / "worlds" / world
    shutil.copytree(ROOT / "worlds" / world, world_dir)
    shutil.copytree(ROOT / PACK_REL, out / PACK_REL)
    for line in move_seats(world_dir, random.Random(seed)):
        print(line)
    # item 3: the rows C6's tool writes are written again by it, into the copy
    dep = out / PACK_REL / "sit_points" / f"{world}.yaml"
    doc = json.loads(dep.read_text(encoding="utf-8"))
    rows = doc["points"]
    kept = [r for r in rows if r.get("prop") != ""]
    doc["points"] = kept
    dep.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
    print(f"depictions: kept {len(kept)} measured rows, removed {len(rows) - len(kept)} for C6's tool")
    # C6's tool, on the copy. Its exit is 1 when a disclosed point has no drawn seat (a place with no drawn bench,
    # A-17), as on the repository's own world; the gate, not this tool, judges the result.
    saved = spd.ROOT, spd.PACK
    try:
        return spd.main([world, "--root", str(out), "--write"])
    finally:
        spd.ROOT, spd.PACK = saved


def main(argv: list[str]) -> int:
    if len(argv) != 3 or not argv[1].isdigit():
        print(__doc__)
        return 2
    return generate(argv[0], int(argv[1]), Path(argv[2]).resolve())


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
