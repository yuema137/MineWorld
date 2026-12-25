"""CC-15, the arm-clearance table of every drawn body (`scripts/check_cast.py`; PR S26-ac revision 5, §9a; PR S26-ad
§2.2, table format 2; PIPELINE.md §15.5).

`cast.py arm-bake --write` records one table per body in `clients/3d-spike/assets/characters/arm_clearance/<id>.json`:
per locomotion clip (`Stand`, `Walk`, `Jog_Fwd`) and per clip frame, each arm's shoulder abduction and outward wrist
offset, baked from the body's own surface. The table is derived data. This check holds it to what it was derived
from:

- every body the client draws has a table, for its own id, in format 2 (format 1, the Stand-only table, is refused:
  no adapter before a stable contract exists, ENGINEERING_STANDARDS "no early compatibility debt");
- its recorded input files (the Stand and UAL recordings, `posture.gd`, `hand_pose.gd`, the tolerance file, the
  bake's code, and the body's own scene and buffers) are exactly those, and each one's content SHA-256 is today's (a
  Git LFS pointer's `oid` is its content's SHA-256, so a checkout without the LFS objects reads the same); their
  combined hash matches. A stale table fails with the file that changed: re-bake.
- it was not baked under a plant;
- every clip block is present, names its recording file, and that file's content hash is today's; it has one row per
  clip frame for each arm (Stand 395, Walk 40, Jog_Fwd 28 at 30 fps), an abduction inside AAOS's 0-180 degrees, an
  offset of at least 0 and under a metre, and no unreached frame (AC-4).

The recording's own hash (each block's `clip_sha256`, over the imported clip's keys) is the client's to check at
load, where the clip is (the client refuses a table baked from another recording). Standard library only.
"""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
from typing import cast

ROOT = Path(__file__).resolve().parent.parent
TABLES = ROOT / "clients" / "3d-spike" / "assets" / "characters" / "arm_clearance"
CLIENT = ROOT / "clients" / "3d-spike"
FORMAT = 2
STAND_LIB = "clients/3d-spike/assets/characters/stand_lib.glb"
UAL_LIB = "clients/3d-spike/assets/characters/quaternius_ual.glb"
# `mwcast/arm_bake.py` INPUTS: what every table depends on besides the body's own scene.
INPUTS = (
    STAND_LIB,
    UAL_LIB,
    "clients/3d-spike/scripts/posture.gd",
    "clients/3d-spike/scripts/hand_pose.gd",
    "tools/character_pipeline/contact_tolerances.json",
    "tools/character_pipeline/mwcast/arm_bake.py",
)
# `mwcast/arm_bake.py` CLIPS: each baked clip's recording file and its frame count at 30 fps (`human.gd`: Stand
# 13.166 s, Walk 1.333 s, Jog_Fwd 0.933 s).
CLIPS = {"Stand": (STAND_LIB, 395), "Walk": (UAL_LIB, 40), "Jog_Fwd": (UAL_LIB, 28)}
LFS_POINTER = b"version https://git-lfs.github.com/spec/v1"
ABDUCTION_MAX_DEG = 180.0
# The 2D walk sheets' sidecars (`mwcast/walk_sheets.py`), each bound to the arm table it was drawn with.
SHEETS = Path("presentation/mineworld-default/2D/art/provenance")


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


def _input_failures(t: dict[str, object], scene: str, root: Path) -> list[str]:
    want = sorted({*INPUTS, *scene_files(root, scene)})
    files = t.get("inputs")
    if not isinstance(files, dict) or sorted(cast(dict[str, str], files)) != want:
        got = sorted(cast(dict[str, str], files)) if isinstance(files, dict) else files
        return [f"inputs {got} are not {want}: re-bake (cast.py arm-bake --write)"]
    out: list[str] = []
    recorded = cast(dict[str, str], files)
    for name in want:
        path = root / name
        now = content_sha256(path) if path.is_file() else "missing"
        if now != recorded[name]:
            out.append(f"stale: {name} changed since the bake ({recorded[name][:12]} -> {now[:12]}); re-bake")
    if t.get("inputs_sha256") != combined(recorded):
        out.append("inputs_sha256 does not match the recorded inputs")
    return out


def clip_failures(clip: str, block: object, root: Path = ROOT) -> list[str]:
    """Every way one clip block is not today's: its recording file and that file's hash, one row per clip frame
    per arm, AAOS, the offset's range, no unreached frame."""
    source, frames = CLIPS[clip]
    if not isinstance(block, dict):
        return [f"{clip}: no clip block"]
    b = cast(dict[str, object], block)
    out: list[str] = []
    if b.get("source") != source:
        out.append(f"{clip}: the recording is {b.get('source')!r}, not {source!r}")
    else:
        path = root / source
        now = content_sha256(path) if path.is_file() else "missing"
        recorded = b.get("source_sha256")
        if now != recorded:
            out.append(f"{clip}: stale clip hash: {source} is {now[:12]}, baked from {str(recorded)[:12]}; re-bake")
    if not isinstance(b.get("clip_sha256"), str) or len(str(b.get("clip_sha256"))) != 64:
        out.append(f"{clip}: no clip_sha256 for the client to check")
    arms = b.get("arms")
    if b.get("frames") != frames or not isinstance(arms, dict):
        return [*out, f"{clip}: {b.get('frames')} frames, not the clip's {frames}, or no arm rows"]
    for side, row in cast(dict[str, dict[str, list[float]]], arms).items():
        theta, shift = row.get("theta_deg"), row.get("shift_m")
        if not isinstance(theta, list) or not isinstance(shift, list) or len(theta) != frames or len(shift) != frames:
            out.append(f"{clip}: the {side} arm's rows are not one per frame ({frames})")
            continue
        if any(not isinstance(v, int | float) or v < 0.0 or v > ABDUCTION_MAX_DEG for v in theta):
            out.append(f"{clip}: the {side} arm's abduction leaves AAOS's 0-{ABDUCTION_MAX_DEG:g} degrees")
        if any(not isinstance(v, int | float) or v < 0.0 or v >= 1.0 for v in shift):
            out.append(f"{clip}: the {side} arm's wrist offset is negative or not under a metre")
    unreached = b.get("unreached")
    if not isinstance(unreached, list):
        out.append(f"{clip}: no unreached list")
    elif unreached:
        out.append(f"{clip}: {len(unreached)} unreached arm-frames (AC-4), first: {unreached[0]}")
    return out


def table_failures(table: object, character: str, scene: str, root: Path = ROOT) -> list[str]:
    """Every way `table` is not today's derived table of `character` (module docstring); [] when it is."""
    if not isinstance(table, dict) or table.get("format") != FORMAT:
        return [f"not a format-{FORMAT} arm-clearance table (one block per clip; re-bake: cast.py arm-bake --write)"]
    t = cast(dict[str, object], table)
    out: list[str] = []
    if t.get("body") != character:
        out.append(f"the table is {t.get('body')!r}'s, not {character!r}'s")
    out += _input_failures(t, scene, root)
    if t.get("plant_arm_adduct_deg") not in (0, 0.0):
        out.append(f"baked under the adduction plant {t.get('plant_arm_adduct_deg')}: never shipped")
    clips = t.get("clips")
    if not isinstance(clips, dict):
        return [*out, "no clip blocks"]
    for clip in CLIPS:
        out += clip_failures(clip, cast(dict[str, object], clips).get(clip), root)
    extra = sorted(set(cast(dict[str, object], clips)) - set(CLIPS))
    if extra:
        out.append(f"clip blocks {extra} are not baked clips")
    return out


def sheet_failures(character: str, table_sha256: str, root: Path = ROOT) -> list[str]:
    """The 2D walk sheet was drawn with today's table (PR S26-ad red-team N1): its sidecar's
    `render.arm_table_sha256` is the committed table's content SHA-256, so a re-bake whose sheets were not re-rendered
    (`cast.py ground --dump-pose`, then `cast.py walk-sheets --write`) fails here."""
    path = SHEETS / f"cast_{character}_walk.json"
    if not (root / path).is_file():
        return [f"no 2D walk sheet sidecar {path} (cast.py walk-sheets --write)"]
    try:
        doc: object = json.loads((root / path).read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        return [f"{path.name}: not JSON: {error.msg}"]
    got = _sheet_table(doc)
    if got != table_sha256:
        return [
            f"{path.name}: the walk sheet was drawn with arm table {str(got)[:12]}, not today's {table_sha256[:12]}; "
            "re-render it (cast.py ground --dump-pose, then cast.py walk-sheets --write)"
        ]
    return []


def _sheet_table(doc: object) -> object:
    render = cast(dict[str, object], doc).get("render") if isinstance(doc, dict) else None
    return cast(dict[str, object], render).get("arm_table_sha256") if isinstance(render, dict) else None


def body_failures(character: str, scene: str, root: Path = ROOT) -> list[str]:
    """CC-15 for one drawn body: its table exists and is today's, and its 2D walk sheet was drawn with it."""
    path = root / "clients" / "3d-spike" / "assets" / "characters" / "arm_clearance" / f"{character}.json"
    if not path.is_file():
        return [f"no arm-clearance table {path.relative_to(root)} (cast.py arm-bake --write)"]
    try:
        doc: object = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        return [f"{path.name}: not JSON: {error.msg}"]
    return drawn_failures(path.name, doc, content_sha256(path), character, scene, root)


def drawn_failures(
    name: str, doc: object, table_sha256: str, character: str, scene: str, root: Path = ROOT
) -> list[str]:
    """The table `doc` (file `name`, content hash `table_sha256`) is today's derived table of `character`, and the
    body's 2D walk sheet was drawn with it."""
    out = [f"{name}: {f}" for f in table_failures(doc, character, scene, root)]
    return out + sheet_failures(character, table_sha256, root)


def _good_block(clip: str) -> dict[str, object]:
    source, frames = CLIPS[clip]
    return {
        "source": source,
        "source_sha256": content_sha256(ROOT / source),
        "clip_sha256": "a" * 64,
        "frames": frames,
        "arms": {"Right": {"theta_deg": [12.0] * frames, "shift_m": [0.0] * (frames - 1) + [0.004]}},
        "skip": [],
        "unreached": [],
    }


def self_test() -> list[str]:
    """The rules on a table derived from today's files for a made-up body whose scene is `posture.gd` (any file
    will do): a fresh one passes; format 1, a stale input, an edited combined hash, a planted bake, a missing clip
    block, a stale clip hash, a short Walk row, a Jog row one too many, an abduction past AAOS and an unreached
    frame each fail by name."""
    scene = "res://scripts/posture.gd"
    files = {n: content_sha256(ROOT / n) for n in sorted({*INPUTS, *scene_files(ROOT, scene)})}
    clips = {clip: _good_block(clip) for clip in CLIPS}
    good: dict[str, object] = {
        "format": FORMAT,
        "body": "test-body",
        "inputs": files,
        "inputs_sha256": combined(files),
        "plant_arm_adduct_deg": 0.0,
        "clips": clips,
    }
    problems: list[str] = []
    if table_failures(good, "test-body", scene):
        problems.append(f"a fresh table should pass: {table_failures(good, 'test-body', scene)}")

    def with_clip(clip: str, **change: object) -> dict[str, object]:
        return {"clips": {**clips, clip: {**clips[clip], **change}}}

    stale_files = {**files, INPUTS[0]: "0" * 64}
    walk_rows = {"Right": {"theta_deg": [1.0] * 39, "shift_m": [0.0] * 39}}
    jog_rows = {"Right": {"theta_deg": [1.0] * 29, "shift_m": [0.0] * 29}}
    cases: list[tuple[str, dict[str, object], str]] = [
        ("format-1", {"format": 1}, "not a format-2"),
        ("stale input", {"inputs": stale_files, "inputs_sha256": combined(stale_files)}, "stale: " + INPUTS[0]),
        ("edited combined hash", {"inputs_sha256": "0" * 64}, "inputs_sha256 does not match"),
        ("planted", {"plant_arm_adduct_deg": -20.0}, "adduction plant"),
        ("missing Walk block", {"clips": {k: v for k, v in clips.items() if k != "Walk"}}, "Walk: no clip block"),
        ("stale Jog_Fwd clip hash", with_clip("Jog_Fwd", source_sha256="0" * 64), "Jog_Fwd: stale clip hash"),
        ("short Walk row", with_clip("Walk", arms=walk_rows), "Walk: the Right arm's rows are not one per frame"),
        ("Jog row one too many", with_clip("Jog_Fwd", arms=jog_rows), "Jog_Fwd: the Right arm's rows"),
        ("Walk frames off by one", with_clip("Walk", frames=41), "Walk: 41 frames"),
        ("past AAOS", with_clip("Stand", arms={"Right": {"theta_deg": [181.0] * 395, "shift_m": [0.0] * 395}}), "AAOS"),
        ("unreached", with_clip("Walk", unreached=["Right clip frame 7: 12.0 mm"]), "Walk: 1 unreached arm-frames"),
        ("another body", {"body": "someone-else"}, "not 'test-body'"),
    ]
    for label, change, word in cases:
        found = table_failures({**good, **change}, "test-body", scene)
        if not any(word in f for f in found):
            problems.append(f"a {label} table should fail naming {word!r}: {found}")
    # N1: a walk sheet drawn with another table than today's fails; one drawn with it, and one with no sidecar, as named
    sheet = {"render": {"arm_table_sha256": "a" * 64}}
    if _sheet_table(sheet) != "a" * 64 or _sheet_table({"render": {}}) is not None:
        problems.append("a walk sheet sidecar's arm_table_sha256 should be read from render")
    if not any("no 2D walk sheet sidecar" in f for f in sheet_failures("no-such-body", "a" * 64)):
        problems.append("a body without a walk sheet sidecar should fail")
    grace = TABLES / "grace-liu.json"
    grace_doc: object = json.loads(grace.read_text(encoding="utf-8"))
    grace_scene = "res://assets/characters/cast/grace-liu/grace-liu.gltf"
    if not any("not today's" in f for f in drawn_failures(grace.name, grace_doc, "0" * 64, "grace-liu", grace_scene)):
        problems.append("a re-baked table whose walk sheet was not re-rendered should fail")
    return problems
