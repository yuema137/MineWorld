"""Fill a world's sit-point depiction file from world data and the drawn place art (PR S34-f C6, SD-34f-6).

S34-e (#544) wrote the café rows of `presentation/mineworld-default/3D/sit_points/<world>.yaml` (format 2: per
disclosed sit point, the drawing anchor as `seat_displacement_m` {east, north} from the point, in place metres, and
`seat_height_m`), measured from the furniture meshes. A disclosed point the file does not depict (the street benches
of Social Café and Market Town: drawn by the street's own place art, not by a furnishing) is drawn standing and fails
the `--seat` gate's item 1. This tool adds the missing rows, measured the same way the gate measures the drawn seat:

1. The world's places (`worlds/<world>/places/*.yaml`): each `sit-points` entry (key, at, facing, group) and the
   place's tags.
2. The world's 3D depiction (`presentation/mineworld-default/3D/depictions/<world>.yaml`): the frame origin and each
   placed model (asset id, anchor `at_mm`, `yaw_deg`), as `DepictionModels._anchor` places it
   (`to_scene(at_mm)`, turned by `yaw_deg`; entrance-glued models are not used here).
3. Each placed model's GLB (`assets/places/<asset>/<format.model>`), read with the standard library: every
   triangle, in the scene frame.
4. For a point not yet depicted: vertical rays from above, every `STEP_M` along the point's facing line behind the
   point (the seat lies behind its point, Q-S34c-2 for benches) out to `REACH_M`, each taking the highest triangle
   between `LOWEST_SEAT_M` and `TOP_M` above the floor at the point -- the gate's own window
   (`slice_probe_seat.gd` LOWEST_SEAT, WINDOW over the ADA bench height) -- the seat is the first run of hits
   whose heights stay within `SEAT_MM` (G-13's bound) of the run's first hit; a gap between slats narrower than
   `MARGIN_M` (the gate's item-2 margin) does not end the run. The floor is the drawn ground under the point (the
   highest surface below `LOWEST_SEAT_M` there). The drawing anchor is the run's middle, the seat height the run's
   median above that floor. A point with no such run is reported and gets no row.

Every number is world data, the depiction, the drawn mesh, or a bound the gate already uses; the tool names no
world, place, key or model. Rows already in the file are kept unchanged (S34-e's measured anchors).

    python3 -I tools/presentation/sit_point_depictions.py <world> [--write] [--root DIR]

Without `--write` it prints the rows it would add. Standard library only.
"""

from __future__ import annotations

import json
import math
import statistics
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PACK = ROOT / "presentation" / "mineworld-default" / "3D"
# The gate's window (`slice_probe_seat.gd`): a surface lower than LOWEST_SEAT is the floor or a stretcher, not a
# seat; the highest seat looked for is the ADA bench seat height (0.43-0.48 m, ADA 2010 §903.5, as `lakeside.yaml`
# cites) plus the gate's WINDOW (0.15 m) -- above that it is a backrest or a table.
LOWEST_SEAT_M = 0.2
TOP_M = 0.48 + 0.15
# G-13's bound (S26 §6.1), the tolerance file's `seat.contact` (one source, PR S34-f §15 session 14): one seat
# surface stays within it.
TOLERANCES = Path(__file__).resolve().parents[2] / "tools" / "character_pipeline" / "contact_tolerances.json"
SEAT_MM = float(json.loads(TOLERANCES.read_text(encoding="utf-8"))["regions"]["seat.contact"]["bound_mm"])
# The sampling of the facing line, and how far behind the point a seat is looked for: a sit point stands on free
# floor in front of its seat (S34-c SD-c-1: 260 mm in front of a bench's box), and no seat is deeper than this.
STEP_M = 0.01
REACH_M = 1.5
# The gate's item-2 margin (`slice_probe_seat.gd` MARGIN_M): a gap in the run this wide cannot lie under one pelvis.
MARGIN_M = 0.10


def _read_json(path: Path) -> dict[str, object]:
    return json.loads(path.read_text(encoding="utf-8"))


def _read_yaml_json(path: Path) -> dict[str, object]:
    """The pack's `.yaml` files are JSON documents."""
    return _read_json(path)


# ---- the world ---------------------------------------------------------------------------------------------------


def _flow_value(text: str) -> object:
    """A tiny reader for the world files' flow mappings (`{ key: a, at: { x: 1, y: 2 }, facing: 3 }`)."""
    out = text.strip()
    for ch in "{},:":
        out = out.replace(ch, f" {ch} ")
    tokens = out.split()
    pos = 0

    def value() -> object:
        nonlocal pos
        tok = tokens[pos]
        if tok == "{":
            pos += 1
            obj: dict[str, object] = {}
            while tokens[pos] != "}":
                key = tokens[pos]
                pos += 2  # key, ':'
                obj[key] = value()
                if tokens[pos] == ",":
                    pos += 1
            pos += 1
            return obj
        pos += 1
        try:
            return int(tok)
        except ValueError:
            try:
                return float(tok)
            except ValueError:
                return tok.strip("\"'")

    return value()


def world_points(world: str) -> list[dict[str, object]]:
    """Every disclosed sit point of the world: {place, tags, key, group, at (m), facing (millidegrees)}."""
    out: list[dict[str, object]] = []
    for place in sorted((ROOT / "worlds" / world / "places").glob("*.yaml")):
        lines = place.read_text(encoding="utf-8").splitlines()
        tags: list[str] = []
        in_points = False
        in_tags = False
        for line in lines:
            if line.startswith("tags:"):
                inline = line.split(":", 1)[1].strip().strip("[]")
                tags = [t.strip().strip("\"'") for t in inline.split(",") if t.strip()]
                in_tags = not tags
                continue
            if in_tags:
                if line.startswith("  - "):
                    tags.append(line[4:].split("#")[0].strip().strip("\"'"))
                    continue
                in_tags = False
            if line.startswith("sit-points:"):
                in_points = True
                continue
            if in_points:
                s = line.strip()
                if s.startswith("- {"):
                    p = _flow_value(s[2:])
                    assert isinstance(p, dict)
                    at = p["at"]
                    assert isinstance(at, dict)
                    out.append({"place": place.stem, "tags": tags, "key": p["key"], "group": p.get("group", ""),
                                "at": (float(at["x"]) / 1000.0, float(at["y"]) / 1000.0),
                                "facing": float(p["facing"])})
                elif s and not s.startswith("#"):
                    in_points = False
    return out


# ---- the drawn place art ------------------------------------------------------------------------------------------


Triangle = tuple[tuple[float, float, float], tuple[float, float, float], tuple[float, float, float]]
Matrix = list[list[float]]

_library_cache: dict[Path, list[Triangle]] = {}


def _gltf_doc(path: Path) -> tuple[dict[str, object], bytes]:
    """A glTF's JSON and its one binary buffer: a GLB's BIN chunk, or a `.gltf`'s external `.bin`."""
    data = path.read_bytes()
    if data[:4] != b"glTF":
        doc = json.loads(data)
        buffers = doc.get("buffers", [])
        return doc, (path.parent / buffers[0]["uri"]).read_bytes() if buffers else b""
    off = 12
    doc = {}
    binary = b""
    while off < len(data):
        size, kind = struct.unpack_from("<II", data, off)
        chunk = data[off + 8 : off + 8 + size]
        if kind == 0x4E4F534A:
            doc = json.loads(chunk)
        elif kind == 0x004E4942:
            binary = chunk
        off += 8 + size
    return doc, binary


def _transform(m: Matrix, tri: Triangle) -> Triangle:
    return tuple(  # type: ignore[return-value]
        tuple(m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3] for i in range(3)) for p in tri
    )


def _glb_triangles(path: Path, library: dict[str, Path] | None = None) -> list[Triangle]:
    """Every triangle of a glTF (float positions; u8/u16/u32 indices or none), in the file's root frame. `library`:
    a place asset's node recipes (`node_<hash>_<n>` -> the client library model the depiction draws there,
    `DepictionModels._replace`), whose triangles are drawn at that node."""
    doc, binary = _gltf_doc(path)
    accessors = doc["accessors"]
    views = doc["bufferViews"]
    assert isinstance(accessors, list) and isinstance(views, list)

    def read(index: int) -> list[tuple[float, ...]]:
        a = accessors[index]
        v = views[a["bufferView"]]
        comps = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
        fmt = {5126: "f", 5125: "I", 5123: "H", 5121: "B"}[a["componentType"]]
        width = struct.calcsize(fmt)
        stride = v.get("byteStride", width * comps)
        base = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        return [struct.unpack_from(f"<{comps}{fmt}", binary, base + i * stride) for i in range(a["count"])]

    def local(node: dict[str, object]) -> list[list[float]]:
        if "matrix" in node:
            m = node["matrix"]
            assert isinstance(m, list)
            return [[float(m[c * 4 + r]) for c in range(4)] for r in range(4)]
        t = node.get("translation", [0.0, 0.0, 0.0])
        q = node.get("rotation", [0.0, 0.0, 0.0, 1.0])
        s = node.get("scale", [1.0, 1.0, 1.0])
        assert isinstance(t, list) and isinstance(q, list) and isinstance(s, list)
        x, y, z, w = (float(c) for c in q)
        r = [
            [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
            [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
            [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
        ]
        return [[r[i][0] * s[0], r[i][1] * s[1], r[i][2] * s[2], float(t[i])] for i in range(3)] + [[0, 0, 0, 1]]

    def mul(a: list[list[float]], b: list[list[float]]) -> list[list[float]]:
        return [[sum(a[i][k] * b[k][j] for k in range(4)) for j in range(4)] for i in range(4)]

    nodes = doc.get("nodes", [])
    meshes = doc.get("meshes", [])
    assert isinstance(nodes, list) and isinstance(meshes, list)
    tris: list[Triangle] = []

    def walk(index: int, parent: list[list[float]]) -> None:
        node = nodes[index]
        m = mul(parent, local(node))
        parts = str(node.get("name", "")).split("_")
        if library is not None and len(parts) >= 3 and parts[0] == "node" and parts[1] in library:
            lib = library[parts[1]]
            if lib not in _library_cache:
                _library_cache[lib] = _glb_triangles(lib)
            tris.extend(_transform(m, t) for t in _library_cache[lib])
        if "mesh" in node:
            for prim in meshes[node["mesh"]]["primitives"]:
                if prim.get("mode", 4) != 4:
                    continue
                pos = read(prim["attributes"]["POSITION"])
                world = [
                    tuple(m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3] for i in range(3)) for p in pos
                ]
                idx = [i[0] for i in read(prim["indices"])] if "indices" in prim else list(range(len(world)))
                for k in range(0, len(idx) - 2, 3):
                    tris.append((world[idx[k]], world[idx[k + 1]], world[idx[k + 2]]))  # type: ignore[arg-type]
        for c in node.get("children", []):
            walk(c, m)

    identity = [[1.0 if i == j else 0.0 for j in range(4)] for i in range(4)]
    scenes = doc.get("scenes", [])
    assert isinstance(scenes, list)
    for root in scenes[doc.get("scene", 0)]["nodes"]:
        walk(root, identity)
    return tris


CLIENT = ROOT / "clients" / "3d-spike"


def _asset_model(asset: str) -> tuple[Path, dict[str, Path]] | None:
    """A place asset's model file and its node recipes that draw a client library model (`format.rules`'s
    `nodes`: hash -> `library`, a path in the 3D client's project)."""
    for manifest in (PACK / "assets").rglob("asset.yaml"):
        doc = _read_yaml_json(manifest)
        if doc.get("id") != asset:
            continue
        fmt = doc.get("format")
        if not (isinstance(fmt, dict) and isinstance(fmt.get("model"), str)):
            return None
        library: dict[str, Path] = {}
        rules = PACK / str(fmt.get("rules", ""))
        if fmt.get("rules") and rules.is_file():
            nodes = _read_yaml_json(rules).get("nodes", {})
            assert isinstance(nodes, dict)
            for key, recipe in nodes.items():
                lib = recipe.get("library") if isinstance(recipe, dict) else None
                if isinstance(lib, str) and lib.endswith((".gltf", ".glb")) and (CLIENT / lib).is_file():
                    library[str(key)] = CLIENT / lib
        return manifest.parent / str(fmt["model"]), library
    return None


def place_triangles(world: str) -> list[tuple[tuple[float, float], ...]]:
    """Every triangle of the depiction's anchored models, as ((east, north, up) m in the place frame) triples."""
    dep = _read_yaml_json(PACK / "depictions" / f"{world}.yaml")
    frame = dep["frame"]
    assert isinstance(frame, dict)
    ox, oy, oz = (float(c) for c in frame["origin_m"])
    out: list[tuple[tuple[float, float], ...]] = []
    for model in dep.get("models", []):  # type: ignore[union-attr]
        anchor = model.get("anchor", {})
        if "at_mm" not in anchor:
            continue  # glued to an entrance (`at_doorway`): not street-level art
        found = _asset_model(str(model["asset"]))
        if found is None or not found[0].is_file():
            continue
        path, library = found
        # `DepictionModels._anchor`: the asset's origin on to_scene(at_mm) (frame origin + (x, 0, -y) m), turned
        # about +y by yaw_deg; the scene's own (x, -z) are the place frame's (east, north) less the origin
        ax = ox + float(anchor["at_mm"][0]) / 1000.0
        az = oz - float(anchor["at_mm"][1]) / 1000.0
        yaw = math.radians(float(anchor.get("yaw_deg", 0.0)))
        c, s = math.cos(yaw), math.sin(yaw)
        for tri in _glb_triangles(path, library):
            pts = []
            for x, y, z in tri:
                sx = ax + c * x + s * z
                sz = az - s * x + c * z
                pts.append((sx - ox, -(sz - oz), y + oy))
            out.append(tuple(pts))  # type: ignore[arg-type]
    return out


def _height_at(tris: list[tuple[tuple[float, float], ...]], e: float, n: float, lo: float, hi: float) -> float | None:
    """The highest triangle over the plan point (e, n) between lo and hi (up, m); None for none."""
    best: float | None = None
    for a, b, c in tris:
        if (min(a[0], b[0], c[0]) > e or max(a[0], b[0], c[0]) < e or min(a[1], b[1], c[1]) > n
                or max(a[1], b[1], c[1]) < n):
            continue
        d = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
        if abs(d) < 1e-12:
            continue  # vertical in plan
        u = ((e - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (n - a[1])) / d
        v = ((b[0] - a[0]) * (n - a[1]) - (e - a[0]) * (b[1] - a[1])) / d
        if u < 0 or v < 0 or u + v > 1:
            continue
        h = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2])
        if lo <= h <= hi and (best is None or h > best):
            best = h
    return best


def measure(point: dict[str, object], tris: list[tuple[tuple[float, float], ...]]) -> dict[str, object] | None:
    """The drawing anchor and seat height of one point (module docstring, item 4), or None."""
    e0, n0 = point["at"]  # type: ignore[misc]
    # facing: millidegrees clockwise from north (a compass bearing: Social Café's `table-1.1` faces its chair due
    # east at 81 406); the seat lies behind the point
    f = math.radians(float(point["facing"]) / 1000.0)  # type: ignore[arg-type]
    back = (-math.sin(f), -math.cos(f))
    # the triangles whose plan bounds come within REACH_M of the point (a pavement's few large triangles included)
    near = [t for t in tris if min(v[0] for v in t) - REACH_M <= e0 <= max(v[0] for v in t) + REACH_M
            and min(v[1] for v in t) - REACH_M <= n0 <= max(v[1] for v in t) + REACH_M]
    # the drawn ground under the point: the highest surface there below LOWEST_SEAT_M over the place frame's y 0 (a
    # pavement's kerb up-stand); a sit point stands on free floor (S34-c SD-c-1)
    ground = _height_at(near, e0, n0, -1.0, LOWEST_SEAT_M)
    floor = 0.0 if ground is None else ground
    run: list[tuple[float, float]] = []
    steps = int(round(REACH_M / STEP_M))
    for k in range(1, steps + 1):
        d = k * STEP_M
        h = _height_at(near, e0 + back[0] * d, n0 + back[1] * d, floor + LOWEST_SEAT_M, floor + TOP_M)
        if h is None:
            if run and d - run[-1][0] > MARGIN_M:
                break
            continue
        if run and abs(h - run[0][1]) * 1000.0 > SEAT_MM:
            break
        run.append((d, h))
    if not run:
        return None
    mid = (run[0][0] + run[-1][0]) / 2.0
    height = statistics.median(h for _, h in run)
    return {
        "tags": point["tags"],
        "point": point["key"],
        "group": point["group"],
        "prop": "",
        "seat_height_m": round(height - floor, 6),
        "seat_displacement_m": {"east": round(back[0] * mid, 6), "north": round(back[1] * mid, 6)},
    }


def fill(world: str, write: bool) -> int:
    path = PACK / "sit_points" / f"{world}.yaml"
    doc = _read_yaml_json(path)
    if doc.get("format") != 2:
        print(f"{path}: not format 2; this tool fills format-2 files only")
        return 2
    rows = doc["points"]
    assert isinstance(rows, list)
    have = {str(r["point"]) for r in rows}
    missing = [p for p in world_points(world) if p["key"] not in have]
    if not missing:
        print(f"{world}: every disclosed point is depicted ({len(rows)} rows)")
        return 0
    tris = place_triangles(world)
    added, failed = [], []
    for p in missing:
        row = measure(p, tris)
        if row is None:
            failed.append(p["key"])
            print(f"NO SEAT {world} {p['place']} {p['key']}: no drawn seat behind the point")
        else:
            added.append(row)
            print(f"row     {world} {p['place']} {json.dumps(row)}")
    if write and added:
        doc["points"] = rows + added
        path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
        print(f"wrote {len(added)} rows to {path}")
    return 1 if failed else 0


def main(argv: list[str]) -> int:
    """`--root DIR`: read the world and the pack from a tree laid out as the repository (`worlds/<world>`,
    `presentation/mineworld-default/3D`) -- a generated variant's scratch copy (`sit_point_variant.py`); the 3D
    client's library models are still read from this repository."""
    global ROOT, PACK
    if not argv or argv[0].startswith("-"):
        print(__doc__)
        return 2
    if "--root" in argv[1:]:
        at = argv.index("--root", 1)
        if at + 1 >= len(argv):
            print("--root needs a directory")
            return 2
        ROOT = Path(argv[at + 1]).resolve()
        PACK = ROOT / "presentation" / "mineworld-default" / "3D"
    return fill(argv[0], "--write" in argv[1:])


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
