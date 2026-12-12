"""CC-15, the standing arm-clearance table of every drawn body (`scripts/check_cast.py`; PR S26-ac revision 5, §9a;
PIPELINE.md §15.5).

`cast.py arm-bake --write` records one table per body in `clients/3d-spike/assets/characters/arm_clearance/<id>.json`:
per Stand clip frame, each arm's shoulder abduction and outward wrist offset, baked from the body's own surface. The
table is derived data. This check holds it to what it was derived from:

- every body the client draws has a table, for its own id;
- its recorded input files (the Stand recording, `posture.gd`, `hand_pose.gd`, the tolerance file, the bake's code,
  and the body's own scene and buffers) are exactly those, and each one's content SHA-256 is today's (a Git LFS
  pointer's `oid` is its content's SHA-256, so a checkout without the LFS objects reads the same); their combined
  hash matches. A stale table fails with the file that changed: re-bake.
- it was not baked under a plant, has one row per frame for each arm, an abduction inside AAOS's 0-180 degrees, an
  offset of at least 0 and under a metre, and no unreached frame (AC-4).

The recording's own hash (`stand_clip_sha256`) is the client's to check at load, where the clip is (the client
refuses a table baked from another Stand). Standard library only.
"""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
from typing import cast

ROOT = Path(__file__).resolve().parent.parent
TABLES = ROOT / "clients" / "3d-spike" / "assets" / "characters" / "arm_clearance"
CLIENT = ROOT / "clients" / "3d-spike"
# `mwcast/arm_bake.py` INPUTS: what every table depends on besides the body's own scene.
INPUTS = (
    "clients/3d-spike/assets/characters/stand_lib.glb",
    "clients/3d-spike/scripts/posture.gd",
    "clients/3d-spike/scripts/hand_pose.gd",
    "tools/character_pipeline/contact_tolerances.json",
    "tools/character_pipeline/mwcast/arm_bake.py",
)
LFS_POINTER = b"version https://git-lfs.github.com/spec/v1"
ABDUCTION_MAX_DEG = 180.0


def content_sha256(path: Path) -> str:
    data = path.read_bytes()
    if data.startswith(LFS_POINTER):
        for line in data.decode("ascii", "replace").splitlines():
            if line.startswith("oid sha256:"):
                return line.removeprefix("oid sha256:").strip()
    return hashlib.sha256(data).hexdigest()


def scene_files(root: Path, scene: str) -> list[str]:
    rel = Path("clients/3d-spike") / scene.removeprefix("res://")
    out = [str(rel)]
    if rel.suffix == ".gltf":
        doc = json.loads((root / rel).read_text(encoding="utf-8"))
        for buf in cast(list[dict[str, object]], doc.get("buffers", [])):
            uri = str(buf.get("uri", ""))
            if uri and not uri.startswith("data:"):
                out.append(str(rel.parent / uri))
    return out


def combined(files: dict[str, str]) -> str:
    return hashlib.sha256(json.dumps(dict(sorted(files.items())), sort_keys=True).encode()).hexdigest()


def table_failures(table: object, character: str, scene: str, root: Path = ROOT) -> list[str]:
    """Every way `table` is not today's derived table of `character` (module docstring); [] when it is."""
    if not isinstance(table, dict) or table.get("format") != 1:
        return ["not a format-1 arm-clearance table"]
    t = cast(dict[str, object], table)
    out: list[str] = []
    if t.get("body") != character:
        out.append(f"the table is {t.get('body')!r}'s, not {character!r}'s")
    want = sorted({*INPUTS, *scene_files(root, scene)})
    files = t.get("inputs")
    if not isinstance(files, dict) or sorted(cast(dict[str, str], files)) != want:
        got = sorted(cast(dict[str, str], files)) if isinstance(files, dict) else files
        out.append(f"inputs {got} are not {want}: re-bake (cast.py arm-bake --write)")
    else:
        recorded = cast(dict[str, str], files)
        for name in want:
            path = root / name
            now = content_sha256(path) if path.is_file() else "missing"
            if now != recorded[name]:
                out.append(f"stale: {name} changed since the bake ({recorded[name][:12]} -> {now[:12]}); re-bake")
        if t.get("inputs_sha256") != combined(recorded):
            out.append("inputs_sha256 does not match the recorded inputs")
    if t.get("plant_arm_adduct_deg") not in (0, 0.0):
        out.append(f"baked under the adduction plant {t.get('plant_arm_adduct_deg')}: never shipped")
    frames = t.get("frames")
    arms = t.get("arms")
    if not isinstance(frames, int) or frames <= 0 or not isinstance(arms, dict) or not arms:
        return [*out, "no frames or no arm rows"]
    for side, row in cast(dict[str, dict[str, list[float]]], arms).items():
        theta, shift = row.get("theta_deg"), row.get("shift_m")
        if not isinstance(theta, list) or not isinstance(shift, list) or len(theta) != frames or len(shift) != frames:
            out.append(f"the {side} arm's rows are not one per frame ({frames})")
            continue
        if any(not isinstance(v, int | float) or v < 0.0 or v > ABDUCTION_MAX_DEG for v in theta):
            out.append(f"the {side} arm's abduction leaves AAOS's 0-{ABDUCTION_MAX_DEG:g} degrees")
        if any(not isinstance(v, int | float) or v < 0.0 or v >= 1.0 for v in shift):
            out.append(f"the {side} arm's wrist offset is negative or not under a metre")
    unreached = t.get("unreached")
    if not isinstance(unreached, list):
        out.append("no unreached list")
    elif unreached:
        out.append(f"{len(unreached)} unreached arm-frames (AC-4), first: {unreached[0]}")
    return out


def body_failures(character: str, scene: str, root: Path = ROOT) -> list[str]:
    """CC-15 for one drawn body: its table exists and is today's."""
    path = root / "clients" / "3d-spike" / "assets" / "characters" / "arm_clearance" / f"{character}.json"
    if not path.is_file():
        return [f"no arm-clearance table {path.relative_to(root)} (cast.py arm-bake --write)"]
    try:
        doc: object = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        return [f"{path.name}: not JSON: {error.msg}"]
    return [f"{path.name}: {f}" for f in table_failures(doc, character, scene, root)]


def self_test() -> list[str]:
    """The rules on a table derived from today's files for a made-up body whose scene is `posture.gd` (any file
    will do): a fresh one passes; a stale input, an edited combined hash, a planted bake, a short row, an
    abduction past AAOS and an unreached frame each fail by name."""
    scene = "res://scripts/posture.gd"
    files = {n: content_sha256(ROOT / n) for n in sorted({*INPUTS, *scene_files(ROOT, scene)})}
    good: dict[str, object] = {
        "format": 1,
        "body": "test-body",
        "inputs": files,
        "inputs_sha256": combined(files),
        "plant_arm_adduct_deg": 0.0,
        "frames": 3,
        "arms": {"Right": {"theta_deg": [12.0, 12.5, 13.0], "shift_m": [0.0, 0.0, 0.004]}},
        "unreached": [],
    }
    problems: list[str] = []
    if table_failures(good, "test-body", scene):
        problems.append(f"a fresh table should pass: {table_failures(good, 'test-body', scene)}")
    stale_files = {**files, INPUTS[0]: "0" * 64}
    cases: list[tuple[str, dict[str, object], str]] = [
        ("stale input", {"inputs": stale_files, "inputs_sha256": combined(stale_files)}, "stale: " + INPUTS[0]),
        ("edited combined hash", {"inputs_sha256": "0" * 64}, "inputs_sha256 does not match"),
        ("planted", {"plant_arm_adduct_deg": -20.0}, "adduction plant"),
        ("short row", {"arms": {"Right": {"theta_deg": [1.0], "shift_m": [0.0]}}}, "not one per frame"),
        ("past AAOS", {"arms": {"Right": {"theta_deg": [1.0, 2.0, 181.0], "shift_m": [0, 0, 0]}}}, "AAOS"),
        ("unreached", {"unreached": ["Right clip frame 7: 12.0 mm"]}, "unreached arm-frames"),
        ("another body", {"body": "someone-else"}, "not 'test-body'"),
    ]
    for label, change, word in cases:
        found = table_failures({**good, **change}, "test-body", scene)
        if not any(word in f for f in found):
            problems.append(f"a {label} table should fail naming {word!r}: {found}")
    return problems
