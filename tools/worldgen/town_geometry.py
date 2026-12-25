"""Stage 2 of the town generator: every Place's file (pr-large-towns.md §5.3 step 2, §6.2 C3).

`places(plan, spec, base)` turns the plan's homes, blocks, workplaces and streets into place documents:

```text
street segment   a floor (x along the street, centred on 0: bodies' ±100 m bound), one lamp post per lot
                 boundary on each side (Market Town's posts); the doors of its lots 0.4 m in front of the façades
house, flat      a floor of its floor-areas.yaml area, its frontage the lot's buildable width (RS-1-7), its door
                 0.4 m inside the front wall; Market Town's café table and chairs at the back
landing          Market Town's Flats hall, one per floor; the stairs' doorways 2 strides apart (design §4.3)
workplace, park  the Market Town place it is `from`, whole: floor, solids, furnishings, sit points, door
station          Market Town's station hall, ticket office and platform, whole; the hall onto the main street
```

Each passage is stated once, in the file of the place that opens onto the other, and holds both ways. Nothing
here is a rule: bodies, movement and posture check the result when the world loads (`mineworld validate`).
"""

from __future__ import annotations

import copy
import heapq
import math
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import cast

import yaml

from town_data import Node, Spec, TownRefused
from town_plan import Lot, Segment, TownPlan

type Doc = dict[str, object]
type Point = tuple[int, int]
type Spot = tuple[str, Point]
"""A point in a place: a node of the walking graph."""

STAIR_FROM: Point = (2800, 3000)
"""A landing's doorway from the floor below, clear of the template's stairs (x < 2 400, y > 4 200)."""
FLAT_DOORS: tuple[Point, ...] = ((7600, 1200), (7600, 3000), (7600, 4800))
"""The flats' doorways on a landing, along its east wall, 1.8 m apart."""
PERSON_CLEAR = 600
"""How far a generated starting position keeps from a solid and the floor's edge: a body's 250 mm radius and a
350 mm gap, so bodies' placement accepts it as authored."""
DOOR_CLEAR = 1500
"""How far a starting position keeps from a doorway point: bodies' THRESHOLD_CLEAR (1.2 m) plus a margin."""
START_STEP = 700
"""The spacing of starting positions: two radii and a gap (bodies' 2 x 250 + 150 = 650) rounded up."""


def read_base(base: Path) -> dict[str, Doc]:
    """The base pack's place files, by key."""
    found: dict[str, Doc] = {}
    for path in sorted((base / "places").glob("*.yaml")):
        found[path.stem] = cast(Doc, yaml.safe_load(path.read_text(encoding="utf-8")))
    return found


def _floor(doc: Mapping[str, object]) -> tuple[Point, Point]:
    floor = cast(Node, cast(Node, doc["body"])["floor"])
    low, high = cast(Node, floor["min"]), cast(Node, floor["max"])
    return (int(cast(int, low["x"])), int(cast(int, low["y"]))), (
        int(cast(int, high["x"])),
        int(cast(int, high["y"])),
    )


def frontages(base: Mapping[str, Doc]) -> dict[str, int]:
    """Each base place's width along its front, in mm: the floor's x extent (every template faces a street on x)."""
    widths: dict[str, int] = {}
    for key, doc in base.items():
        if "body" in doc:
            (x0, _), (x1, _) = _floor(doc)
            widths[key] = x1 - x0
    return widths


def _point(p: Point) -> dict[str, int]:
    return {"x": p[0], "y": p[1]}


def _box(low: Point, high: Point, height: int, furnishing: str | None = None) -> Doc:
    box: Doc = {"min": _point(low), "max": _point(high), "height": height}
    if furnishing:
        box["furnishing"] = furnishing
    return box


@dataclass(frozen=True)
class StreetFrame:
    """A street segment's measurements, from which every lot's door is placed."""

    length: int
    width: int
    end: int
    lot: int
    inset: int

    @property
    def west(self) -> int:
        return -self.length // 2

    def door(self, lot: Lot) -> Point:
        x = self.west + self.end + lot.index * self.lot + lot.width * self.lot // 2
        y = self.width // 2 - self.inset
        return (x, y if lot.side == "north" else -y)

    def west_door(self) -> Point:
        return (self.west + self.inset, 0)

    def east_door(self) -> Point:
        return (self.west + self.length - self.inset, 0)


def _frame(spec: Spec, segment: Segment) -> StreetFrame:
    lot = spec.cited("geometry", "lot", "width_mm")
    end = spec.cited("geometry", "street", "end_mm")
    return StreetFrame(
        length=segment.lots_per_side * lot + 2 * end,
        width=spec.cited("geometry", "street", "width_mm"),
        end=end,
        lot=lot,
        inset=spec.cited("geometry", "street", "door_inset_mm"),
    )


def _street(spec: Spec, segment: Segment, frame: StreetFrame, name: str) -> Doc:
    if frame.length > spec.cited("geometry", "street", "segment_max_mm"):
        raise TownRefused(
            f"street {segment.key}", f"is {frame.length} mm long, over the segment maximum"
        )
    lamp = spec.cited("geometry", "street", "lamp_mm")
    height = spec.cited("geometry", "street", "lamp_height_mm")
    inset = spec.cited("geometry", "street", "lamp_inset_mm")
    solids: list[Doc] = []
    for side in (1, -1):
        y = side * (frame.width // 2 - inset)
        for k in range(segment.lots_per_side + 1):
            x = frame.west + frame.end + k * frame.lot
            solids.append(
                _box((x - lamp // 2, y - lamp // 2), (x + lamp // 2, y + lamp // 2), height)
            )
    if len(solids) > spec.cited("geometry", "street", "solids_max"):
        raise TownRefused(f"street {segment.key}", f"{len(solids)} solids, over the maximum")
    half = frame.width // 2
    kind = "the main street" if segment.kind == "main" else "a residential street"
    return {
        "name": name,
        "tags": ["street", "public", "outdoor"],
        "note": f"Part of {kind}: pavement and road, lamp posts at every lot boundary.",
        "body": {
            "floor": {
                "min": _point((frame.west, -half)),
                "max": _point((frame.west + frame.length, half)),
            },
            "solids": solids,
        },
    }


def _furnish(spec: Spec, base: Mapping[str, Doc], at: Point) -> tuple[list[Doc], list[Doc]]:
    """The spec's furnishing group from its template, moved so the group's first piece stands at `at`."""
    reference = cast(Node, spec.get("home_furnishings"))
    template = cast(Node, base[str(reference["template"])]["body"])
    group = str(reference["group"])
    solids = [
        cast(Doc, s)
        for s in cast(list[object], template["solids"])
        if cast(Node, s).get("group") == group
    ]
    keys = {str(s["furnishing"]) for s in solids}
    pieces = [
        cast(Doc, f)
        for f in cast(list[object], template["furnishings"])
        if cast(Node, f)["key"] in keys
    ]
    anchor = cast(Node, pieces[0]["at"])
    dx, dy = at[0] - int(cast(int, anchor["x"])), at[1] - int(cast(int, anchor["y"]))

    def moved(p: Node) -> dict[str, int]:
        return {"x": int(cast(int, p["x"])) + dx, "y": int(cast(int, p["y"])) + dy}

    furnishings: list[Doc] = [{**piece, "at": moved(cast(Node, piece["at"]))} for piece in pieces]
    moved_solids: list[Doc] = [
        {**s, "min": moved(cast(Node, s["min"])), "max": moved(cast(Node, s["max"]))}
        for s in solids
    ]
    return furnishings, moved_solids


def _home(spec: Spec, base: Mapping[str, Doc], width: int, area: int, name: str, note: str) -> Doc:
    depth = max(1, round(area / width))
    furnishings, solids = _furnish(spec, base, (width // 2, depth - 2000))
    return {
        "name": name,
        "tags": ["home", "residential"],
        "note": note,
        "body": {
            "floor": {"min": _point((0, 0)), "max": _point((width, depth))},
            "furnishings": furnishings,
            "solids": solids,
        },
    }


def _template(
    base: Mapping[str, Doc], key: str, name: str, tags: list[str], note: str | None
) -> Doc:
    if key not in base:
        raise TownRefused(f"template {key}", "is not a place of the base pack")
    doc = copy.deepcopy(base[key])
    out: Doc = {"name": name, "tags": tags}
    out["note"] = note if note is not None else doc.get("note")
    for section in ("passages", "body", "sit-points"):
        if section in doc:
            out[section] = doc[section]
    return out


def _template_door(doc: Doc) -> Point:
    passages = cast(list[Node], doc.get("passages") or [])
    if len(passages) != 1:
        raise TownRefused(
            "template", f"has {len(passages)} passages; a template place has its one front door"
        )
    here = cast(Node, passages[0]["here"])
    return int(cast(int, here["x"])), int(cast(int, here["y"]))


def _passage(to: str, here: Point, there: Point) -> Doc:
    return {"to": to, "here": _point(here), "there": _point(there)}


def _address(segment_name: str, lot: Lot) -> str:
    number = 100 + 4 * lot.index + (0 if lot.side == "north" else 1) * 2 + 1
    return f"{number} {segment_name}"


def places(plan: TownPlan, spec: Spec, base: Mapping[str, Doc]) -> dict[str, Doc]:
    """Every place file of the town, by key, in a stable order."""
    streets = cast(Node, spec.get("streets"))
    residential_names = [str(n) for n in cast(list[object], streets["residential"])]
    frames = {s.key: _frame(spec, s) for s in plan.segments}
    lots = {lot.occupant: lot for lot in plan.lots}
    mains = [s for s in plan.segments if s.kind == "main"]
    residential = [s for s in plan.segments if s.kind == "residential"]
    if len(residential) > len(residential_names):
        raise TownRefused(
            "spec: streets.residential",
            f"names {len(residential_names)}; {len(residential)} needed",
        )
    segment_names = {s.key: str(streets["main"]) for s in mains}
    segment_names |= {s.key: residential_names[i] for i, s in enumerate(residential)}
    docs: dict[str, Doc] = {}

    for i, segment in enumerate(mains):
        docs[segment.key] = _street(spec, segment, frames[segment.key], segment_names[segment.key])
        if i:
            previous = mains[i - 1]
            docs[segment.key]["passages"] = [
                _passage(
                    previous.key, frames[segment.key].west_door(), frames[previous.key].east_door()
                )
            ]
    for segment in residential:
        doc = _street(spec, segment, frames[segment.key], segment_names[segment.key])
        junction = lots[segment.key]
        doc["passages"] = [
            _passage(
                junction.segment,
                frames[segment.key].west_door(),
                frames[junction.segment].door(junction),
            )
        ]
        docs[segment.key] = doc

    def street_door(occupant: str) -> tuple[str, Point]:
        lot = lots[occupant]
        return lot.segment, frames[lot.segment].door(lot)

    lot_mm = spec.cited("geometry", "lot", "width_mm")
    setback = spec.cited("geometry", "lot", "side_setback_mm")
    inset = spec.cited("geometry", "street", "door_inset_mm")
    house_width = lot_mm - 2 * setback
    for home in plan.homes:
        if home.block is not None:
            continue
        segment, there = street_door(home.key)
        address = _address(segment_names[segment], lots[home.key])
        kind = "A detached house" if home.structure == "detached" else "A townhouse"
        doc = _home(
            spec, base, house_width, home.area_mm2, address, f"{kind} on {segment_names[segment]}."
        )
        doc["passages"] = [_passage(segment, (house_width // 2, inset), there)]
        docs[home.key] = doc

    stair = spec.cited("geometry", "flats", "stair_mm")
    stair_to = (STAIR_FROM[0] + stair, STAIR_FROM[1])
    landing_template = str(
        cast(Node, cast(Node, spec.get("geometry"))["flats"])["landing_template"]
    )
    for block in plan.blocks:
        segment, there = street_door(f"{block.key}-0")
        address = _address(segment_names[segment], lots[f"{block.key}-0"])
        for floor, flats in enumerate(block.flats):
            key = f"{block.key}-{floor}"
            label = "ground floor" if floor == 0 else f"floor {floor + 1}"
            doc = _template(base, landing_template, f"{address}, {label}", ["landing"], None)
            doc["note"] = f"The stair landing of a walk-up block of flats, {label}."
            if floor == 0:
                doc["passages"] = [_passage(segment, _template_door(doc), there)]
            else:
                doc["passages"] = [_passage(f"{block.key}-{floor - 1}", STAIR_FROM, stair_to)]
            docs[key] = doc
            for k, flat in enumerate(flats):
                home = next(h for h in plan.homes if h.key == flat)
                side = math.isqrt(home.area_mm2)
                name = f"{address} #{floor + 1}{chr(ord('A') + k)}"
                flat_doc = _home(
                    spec, base, side, home.area_mm2, name, "A flat in a walk-up block."
                )
                flat_doc["passages"] = [_passage(key, (side // 2, inset), FLAT_DOORS[k])]
                docs[flat] = flat_doc

    for workplace in plan.workplaces:
        if workplace.station:
            continue
        doc = _template(base, workplace.template, workplace.name, list(workplace.tags), None)
        segment, there = street_door(workplace.key)
        doc["passages"] = [_passage(segment, _template_door(doc), there)]
        docs[workplace.key] = doc

    station = cast(Node, spec.get("station"))
    hall = str(station["hall"])
    for key in cast(list[str], station["places"]):
        tags = [str(t) for t in cast(list[object], base.get(key, {}).get("tags", []))]
        doc = _template(base, key, "", tags, None)
        doc["name"] = copy.deepcopy(
            base[key]["name"]
        )  # the station keeps Market Town's names and forms
        if key == hall:
            first = mains[0]
            doc["passages"] = [
                _passage(first.key, _template_door(doc), frames[first.key].west_door())
            ]
        docs[key] = doc
    return dict(sorted(docs.items()))


def door_points(docs: Mapping[str, Doc]) -> dict[str, list[tuple[Point, str]]]:
    """Every place's doorway points and where each leads, from both ends of every passage."""
    doors: dict[str, list[tuple[Point, str]]] = {key: [] for key in docs}
    for key, doc in docs.items():
        for raw in cast(list[Node], doc.get("passages") or []):
            to = str(raw["to"])
            here, there = cast(Node, raw["here"]), cast(Node, raw["there"])
            doors[key].append(((int(cast(int, here["x"])), int(cast(int, here["y"]))), to))
            doors.setdefault(to, []).append(
                ((int(cast(int, there["x"])), int(cast(int, there["y"]))), key)
            )
    return doors


def start_points(doc: Doc, doors: list[tuple[Point, str]], count: int) -> list[Point]:
    """`count` starting positions in the place, on a lattice clear of its edges, solids and doorways."""
    (x0, y0), (x1, y1) = _floor(doc)
    boxes = [
        (cast(Node, cast(Node, s)["min"]), cast(Node, cast(Node, s)["max"]))
        for s in cast(list[object], cast(Node, doc["body"]).get("solids") or [])
    ]

    def clear(x: int, y: int) -> bool:
        for low, high in boxes:
            if (
                int(cast(int, low["x"])) - PERSON_CLEAR
                < x
                < int(cast(int, high["x"])) + PERSON_CLEAR
                and int(cast(int, low["y"])) - PERSON_CLEAR
                < y
                < int(cast(int, high["y"])) + PERSON_CLEAR
            ):
                return False
        return all(math.dist((x, y), door) >= DOOR_CLEAR for door, _ in doors)

    found = [
        (x, y)
        for y in range(y0 + PERSON_CLEAR, y1 - PERSON_CLEAR + 1, START_STEP)
        for x in range(x0 + PERSON_CLEAR, x1 - PERSON_CLEAR + 1, START_STEP)
        if clear(x, y)
    ]
    if len(found) < count:
        raise TownRefused("start positions", f"{len(found)} free points for {count} people")
    stride = max(1, len(found) // count)
    return [found[i * stride] for i in range(count)]


def walk_lengths(docs: Mapping[str, Doc], origin: str) -> dict[str, int]:
    """The shortest walk, in mm, from the centre of `origin` to each place's first doorway: straight lines between
    the doorway points of each place, as the report's estimate (design §4.3 longest walk; M-8)."""
    inside: dict[str, set[Point]] = {key: set() for key in docs}
    across: dict[Spot, list[Spot]] = {}
    for key, doc in docs.items():
        for raw in cast(list[Node], doc.get("passages") or []):
            to = str(raw["to"])
            here, there = cast(Node, raw["here"]), cast(Node, raw["there"])
            a: Spot = (key, (int(cast(int, here["x"])), int(cast(int, here["y"]))))
            b: Spot = (to, (int(cast(int, there["x"])), int(cast(int, there["y"]))))
            inside[a[0]].add(a[1])
            inside.setdefault(b[0], set()).add(b[1])
            across.setdefault(a, []).append(b)
            across.setdefault(b, []).append(a)
    (ox0, oy0), (ox1, oy1) = _floor(docs[origin])
    start: Spot = (origin, ((ox0 + ox1) // 2, (oy0 + oy1) // 2))
    best: dict[Spot, float] = {start: 0.0}
    queue: list[tuple[float, Spot]] = [(0.0, start)]
    reached: dict[str, int] = {}
    while queue:
        cost, node = heapq.heappop(queue)
        if cost > best.get(node, math.inf):
            continue
        place, point = node
        if place != origin:
            reached[place] = min(reached.get(place, round(cost)), round(cost))
        steps = [((place, door), math.dist(point, door)) for door in sorted(inside[place])]
        steps += [(other, 0.0) for other in across.get(node, [])]
        for nxt, length in steps:
            if cost + length < best.get(nxt, math.inf):
                best[nxt] = cost + length
                heapq.heappush(queue, (cost + length, nxt))
    return reached


WALK_MAX_MM = 400_000
"""The pedestrian shed's radius (design §4.3: Perry 1929; CNU SmartCode §3.3): no home farther from the main street."""


def check_walks(plan: TownPlan, docs: Mapping[str, Doc]) -> None:
    """Refuse a town with a home farther than the pedestrian shed from the main street's centre (M-8)."""
    walks = walk_lengths(docs, next(s.key for s in plan.segments if s.kind == "main"))
    for home in plan.homes:
        if home.key not in walks:
            raise TownRefused(f"home {home.key}", "no passage leads to it from the main street")
        if walks[home.key] > WALK_MAX_MM:
            raise TownRefused(
                f"home {home.key}", f"{walks[home.key]} mm from the main street, over the shed"
            )
