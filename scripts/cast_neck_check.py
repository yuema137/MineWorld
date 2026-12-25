"""CC-13, the neck of every drawn body (`scripts/check_cast.py`; PIPELINE.md §15.3).

Two readings, each with its bound outside the body being judged:

- **CC-13a, the runtime change of the neck link** (operator ruling 2026-12-05, option 2 of step-26 F-S26-14;
  `cast.py ground --write` records the body's `ground.neck` block, `mwcast/neck.py`): over every full `Stand`
  frame, the standing neck link minus the bind (authored) link stays within `runtime_gate_sd` x ANSUR II D20's SD,
  scaled by the body's stature over the mean stature of its sex. Both links come from the same estimator, so its
  anchor's bias cancels; recomputed here from `stand_mm` and `bind_mm`, never from the block's own verdict. The
  absolute band (the ratio to stature against D20's mean +/- `band_sd` SD) is informational only and
  estimator-limited (PIPELINE.md §15.3, Validation): the block keeps it (`band_ratio`), CC-13 never gates it.
- **CC-13b, the Neck -> Head bone** of the committed scene, read from its inverse bind matrices: its forward tilt is
  CharMorph's (the rig source, `vitruvian.glb`) within `TILT_TOL_DEG`. Godot's rest fixer straightens a neck bone
  tilted past 15 deg, so a tilt past CharMorph's tips the head back in every clip by about as much (Wes Calloway:
  39.2 deg, the head 18-22 deg chin up and the neck link 16-20 mm longer than authored).

A finding in `neck_reference.json` (`findings`) excuses a reading while it stays at its recorded value (within the
slack); a finding whose reading passes is stale and fails. Standard library only.
"""

from __future__ import annotations

import hashlib
import json
import math
import os
import struct
from pathlib import Path
from typing import cast

ROOT = Path(__file__).resolve().parent.parent
REFERENCE = ROOT / "tools" / "character_pipeline" / "neck_reference.json"
TEMPLATE = (
    ROOT
    / "clients"
    / "3d-spike"
    / "assets"
    / "characters"
    / "vitruvian"
    / "vitruvian.glb"
)
# The fit copies CharMorph's neck direction (fit_bind.py); the protagonist's accepted rig (D+, `meshy_d.glb`) is
# 0.7 deg off it, so the bound admits that much and no more.
TILT_TOL_DEG = 1.0
SLACK = {"neck.tilt_deg": 0.1, "neck.stand_change_mm": 0.5}


def _document(path: Path) -> tuple[dict[str, object], bytes]:
    data = path.read_bytes()
    if data[:4] == b"glTF":
        length = struct.unpack_from("<I", data, 12)[0]
        doc = json.loads(data[20 : 20 + length])
        offset = 20 + length
        binary = (
            data[offset + 8 : offset + 8 + struct.unpack_from("<I", data, offset)[0]]
            if offset < len(data)
            else b""
        )
        return cast(dict[str, object], doc), binary
    doc = cast(dict[str, object], json.loads(data))
    uri = cast(list[dict[str, str]], doc["buffers"])[0]["uri"]
    return doc, (path.parent / uri).read_bytes()


def _invert(m: list[list[float]]) -> list[list[float]]:
    a = [row[:] + [1.0 if i == j else 0.0 for j in range(4)] for i, row in enumerate(m)]
    for c in range(4):
        p = max(range(c, 4), key=lambda r: abs(a[r][c]))
        a[c], a[p] = a[p], a[c]
        d = a[c][c]
        a[c] = [v / d for v in a[c]]
        for r in range(4):
            if r != c:
                f = a[r][c]
                a[r] = [a[r][k] - f * a[c][k] for k in range(8)]
    return [row[4:] for row in a]


def joints(path: Path) -> dict[str, tuple[float, float, float]]:
    """Each joint's bind position (glTF Y-up), by its name after the last ':'."""
    doc, binary = _document(path)
    skin = cast(list[dict[str, object]], doc["skins"])[0]
    acc = cast(list[dict[str, int]], doc["accessors"])[
        cast(int, skin["inverseBindMatrices"])
    ]
    view = cast(list[dict[str, int]], doc["bufferViews"])[acc["bufferView"]]
    base = view.get("byteOffset", 0) + acc.get("byteOffset", 0)
    nodes = cast(list[dict[str, object]], doc["nodes"])
    out: dict[str, tuple[float, float, float]] = {}
    for k, node in enumerate(cast(list[int], skin["joints"])):
        flat = struct.unpack_from("<16f", binary, base + 64 * k)
        w = _invert([[flat[c * 4 + r] for c in range(4)] for r in range(4)])
        out[str(nodes[node]["name"]).split(":")[-1]] = (w[0][3], w[1][3], w[2][3])
    return out


def tilt_deg(path: Path) -> float:
    """The Neck -> Head bone's forward tilt from vertical (+Z is the body's front), degrees."""
    j = joints(path)
    n, h = j["Neck"], j["Head"]
    return math.degrees(math.atan2(h[2] - n[2], h[1] - n[1]))


LFS_POINTER = b"version https://git-lfs.github.com/spec/"
# Bodies whose `.bin` must be real bytes (comma-separated ids): `scripts/ci_cast_lfs.py` sets it for the bodies it
# pulled, so a pull that left a pointer fails here instead of falling back to the recorded tilt.
REAL_BYTES_ENV = "MINEWORLD_CC13_REAL_BYTES"


def required_real() -> set[str]:
    return {b for b in os.environ.get(REAL_BYTES_ENV, "").split(",") if b}


def _binary_path(scene: Path) -> Path:
    if scene.suffix == ".glb":
        return scene
    doc = cast(dict[str, object], json.loads(scene.read_text(encoding="utf-8")))
    return scene.parent / cast(list[dict[str, str]], doc["buffers"])[0]["uri"]


def lfs_oid(path: Path) -> str | None:
    """The SHA-256 a Git LFS pointer file names, or None when the file holds its real bytes."""
    head = path.read_bytes()[:200]
    if not head.startswith(LFS_POINTER):
        return None
    for line in head.decode("utf-8", "replace").splitlines():
        if line.startswith("oid sha256:"):
            return line.split(":", 1)[1].strip()
    raise ValueError(f"{path}: a Git LFS pointer without an oid")


def scene_tilt(
    scene: Path, block: dict[str, object], character: str = ""
) -> tuple[float | None, list[str]]:
    """The scene's Neck -> Head tilt for CC-13b, and any failure. With the real bytes it is read here and must
    match the block's record; in a checkout without Git LFS (CI `fast`) the `.bin` is a pointer, so the tilt is the
    block's record, accepted only when the pointer names the SHA-256 the record was measured on."""
    recorded_tilt, recorded_sha = block.get("tilt_deg"), block.get("scene_sha256")
    if not isinstance(recorded_tilt, (int, float)) or not isinstance(recorded_sha, str):
        return None, [
            "CC-13 the neck block has no tilt_deg/scene_sha256 (re-run `cast.py ground --write`)"
        ]
    binary = _binary_path(scene)
    oid = lfs_oid(binary)
    if oid is not None and character in required_real():
        return None, [
            f"CC-13 {binary.name} is still a Git LFS pointer where its real bytes were required ({REAL_BYTES_ENV})"
        ]
    if oid is not None:
        if oid != recorded_sha:
            why = (
                f"CC-13 {binary.name} is an LFS pointer to {oid[:12]}, the neck block was measured on "
                f"{recorded_sha[:12]}: re-run `cast.py ground --write`"
            )
            return None, [why]
        return float(recorded_tilt), []
    actual = hashlib.sha256(binary.read_bytes()).hexdigest()
    try:
        t = round(tilt_deg(scene), 1)
    except (struct.error, KeyError, IndexError) as error:
        return None, [f"CC-13 cannot read the joints of {scene.name}: {error}"]
    failures = []
    if actual != recorded_sha:
        failures.append(
            f"CC-13 the neck block was measured on another {binary.name} ({recorded_sha[:12]}, now {actual[:12]})"
        )
    if abs(t - float(recorded_tilt)) > SLACK["neck.tilt_deg"]:
        failures.append(
            f"CC-13 the recorded tilt {recorded_tilt} deg is not the scene's {t} deg"
        )
    return t, failures


def load() -> dict[str, object]:
    return cast(dict[str, object], json.loads(REFERENCE.read_text(encoding="utf-8")))


def change_bound_mm(reference: dict[str, object], sex: str, stature_m: float) -> float:
    """CC-13a's bound: `runtime_gate_sd` x D20's SD, scaled by stature over ANSUR II's mean stature (mm)."""
    row = cast(dict[str, dict[str, float]], reference["ansur2"])[sex]
    k = float(cast(float, reference["runtime_gate_sd"]))
    return k * row["neck_link_sd_mm"] * stature_m * 1000.0 / row["stature_mm"]


def _finding(
    reference: dict[str, object], character: str, reading: str
) -> float | None:
    rows = cast(dict[str, list[dict[str, object]]], reference.get("findings", {})).get(
        character, []
    )
    for row in rows:
        if row.get("reading") == reading:
            return float(cast(float, row["value"]))
    return None


def _judge(
    failures: list[str],
    reference: dict[str, object],
    character: str,
    reading: str,
    value: float,
    ok: bool,
    why: str,
) -> None:
    excused = _finding(reference, character, reading)
    if excused is None:
        if not ok:
            failures.append(f"CC-13 {why}")
    elif ok:
        failures.append(
            f"CC-13 {reading} {value} passes: the finding in neck_reference.json is stale, remove it"
        )
    elif abs(value - excused) > SLACK[reading]:
        failures.append(f"CC-13 {why} (recorded finding {excused}; it moved)")


def neck_failures(
    character: str,
    block: object,
    sex: str,
    stature_m: float,
    scene: Path,
    reference: dict[str, object] | None = None,
    template_tilt: float | None = None,
) -> list[str]:
    """CC-13a on the recorded block and CC-13b on the committed scene."""
    reference = reference if reference is not None else load()
    failures: list[str] = []
    template = template_tilt if template_tilt is not None else tilt_deg(TEMPLATE)
    if not isinstance(block, dict):
        return failures + [
            "CC-13 no ground.neck block (run `tools/character_pipeline/cast.py ground --write`)"
        ]
    b = cast(dict[str, object], block)
    if "cannot_look" in b:
        return failures + [f"CC-13 the neck could not be measured: {b['cannot_look']}"]
    if not scene.is_file():
        failures.append(f"CC-13 no scene {scene}")
    else:
        t, why = scene_tilt(scene, b, character)
        failures += why
        if t is not None:
            _judge(
                failures,
                reference,
                character,
                "neck.tilt_deg",
                t,
                abs(t - template) <= TILT_TOL_DEG,
                f"Neck -> Head tilt {t} deg, CharMorph's is {template:.1f} +/- {TILT_TOL_DEG} (re-fit with fit_bind.py)",
            )
    if b.get("sex") != sex or b.get("stature_m") != stature_m:
        failures.append(
            f"CC-13 the block was measured as {b.get('sex')} {b.get('stature_m')} m, the body is {sex} {stature_m} m"
        )
    stand, bind = b.get("stand_mm"), b.get("bind_mm")
    if not (
        isinstance(stand, list) and len(cast(list[object], stand)) == 2
    ) or not isinstance(bind, (int, float)):
        return failures + ["CC-13 neck.stand_mm or neck.bind_mm is missing"]
    a, z = (float(v) - float(bind) for v in cast(list[float], stand))
    worst = round(a if abs(a) > abs(z) else z, 1)
    bound = change_bound_mm(reference, sex, stature_m)
    _judge(
        failures,
        reference,
        character,
        "neck.stand_change_mm",
        worst,
        abs(worst) <= bound,
        f"standing neck link moves {a:+.1f}..{z:+.1f} mm from the authored one, beyond +/- {bound:.1f} mm "
        f"({reference['runtime_gate_sd']} x ANSUR II D20 SD at {stature_m} m, {sex})",
    )
    return failures


def self_test() -> list[str]:
    """Problems with the rule itself; empty when it holds."""
    problems: list[str] = []
    ref = {
        "runtime_gate_sd": 1,
        "ansur2": {
            "male": {
                "stature_mm": 1756.2,
                "neck_link_mm": 107.8,
                "neck_link_sd_mm": 12.7,
            }
        },
        "findings": {"x": [{"reading": "neck.stand_change_mm", "value": 18.0}]},
    }
    # bound at 1.8 m: 12.7 x 1800 / 1756.2 = 13.0 mm
    good = {
        "sex": "male",
        "stature_m": 1.8,
        "bind_mm": 110.0,
        "stand_mm": [105.0, 112.0],
    }
    nowhere = Path("/nonexistent.gltf")

    def run(character: str, block: object) -> list[str]:
        return [
            f
            for f in neck_failures(character, block, "male", 1.8, nowhere, ref, 20.7)
            if "no scene" not in f
        ]

    if run("a", good):
        problems.append(f"a runtime change inside the bound failed: {run('a', good)}")
    # Synthetic: a 15-20 mm lift, the smallest the first (shoulder-joint) estimator read for Wes Calloway before the
    # neck fix (+15.3..+20.0 mm); this estimator reads his real lift as +36.9..+41.0 mm (PIPELINE.md §15.3)
    lifted = {**good, "bind_mm": 110.9, "stand_mm": [126.2, 130.9]}
    if not run("a", lifted):
        problems.append(
            "a neck lifted 15-20 mm by the runtime (Wes before the fix) passed"
        )
    if not run("a", {**good, "stand_mm": [94.0, 108.0]}):
        problems.append("a neck shortened 16 mm by the runtime passed")
    if run("a", {**good, "bind_mm": 160.0, "stand_mm": [158.0, 161.0]}):
        problems.append(
            "an absolute link above the informational band failed the runtime gate"
        )
    long_neck = {**good, "stand_mm": [127.0, 128.0]}
    if run("x", long_neck):
        problems.append(
            f"a recorded finding did not excuse its reading: {run('x', long_neck)}"
        )
    if not run("x", {**good, "stand_mm": [127.0, 131.0]}):
        problems.append("a finding excused a reading that moved")
    if not run("x", good):
        problems.append("a stale finding (the reading passes) passed")
    if not run("a", None) or not run("a", {"cannot_look": "no dump"}):
        problems.append("a body without a measurement passed")
    if not run("a", {**good, "sex": "female"}):
        problems.append("a block measured for another sex passed")
    problems += _pointer_self_test(ref, good)
    return problems


def _pointer_self_test(ref: dict[str, object], good: dict[str, object]) -> list[str]:
    """CC-13b in a checkout without Git LFS: the `.bin` is a pointer, so the record decides, and only for the
    SHA-256 the pointer names; a pointer is never read as joints."""
    import tempfile

    problems: list[str] = []
    oid = "ab" * 32
    with tempfile.TemporaryDirectory() as tmp:
        scene = Path(tmp) / "x.gltf"
        scene.write_text(json.dumps({"buffers": [{"uri": "x.bin"}]}), encoding="utf-8")
        (Path(tmp) / "x.bin").write_text(
            f"version https://git-lfs.github.com/spec/v1\noid sha256:{oid}\nsize 3716012\n",
            encoding="utf-8",
        )

        def run(block: dict[str, object]) -> list[str]:
            return neck_failures("a", block, "male", 1.8, scene, ref, 20.7)

        if run({**good, "tilt_deg": 20.7, "scene_sha256": oid}):
            problems.append(
                f"a pointer naming the recorded scene failed: {run({**good, 'tilt_deg': 20.7, 'scene_sha256': oid})}"
            )
        if not run({**good, "tilt_deg": 39.2, "scene_sha256": oid}):
            problems.append("a recorded tilt off CharMorph's passed behind a pointer")
        # The bound itself, TILT_TOL_DEG = 1.0 about the template's 20.7 deg: every re-fitted body reads exactly
        # 20.7, so the cast does not exercise it (#787 review mutant: 1.0 -> 10.0 survived). 0.5 off passes, 1.5 fails.
        for off in (-0.5, 0.5):
            if run({**good, "tilt_deg": round(20.7 + off, 1), "scene_sha256": oid}):
                problems.append(
                    f"a tilt {off:+} deg from CharMorph's (within 1.0) failed"
                )
        for off in (-1.5, 1.5):
            if not run({**good, "tilt_deg": round(20.7 + off, 1), "scene_sha256": oid}):
                problems.append(
                    f"a tilt {off:+} deg from CharMorph's (outside 1.0) passed"
                )
        if not run({**good, "tilt_deg": 20.7, "scene_sha256": "cd" * 32}):
            problems.append("a pointer to another scene passed on a stale record")
        if not run(dict(good)):
            problems.append(
                "a block without tilt_deg/scene_sha256 passed behind a pointer"
            )
        os.environ[REAL_BYTES_ENV] = "a"
        try:
            if not run({**good, "tilt_deg": 20.7, "scene_sha256": oid}):
                problems.append(
                    "a pointer passed for a body whose real bytes were required"
                )
        finally:
            del os.environ[REAL_BYTES_ENV]
    return problems


CLIENT = ROOT / "clients" / "3d-spike"


def body_failures(
    pack_dir: Path, character: str, ground: object, scene_res: str | None = None
) -> list[str]:
    """CC-13 for one drawn body: its sex from `brief.yaml` (or `neck_reference.json` for a body without one), its
    stature from `fit.yaml`, its scene from the cast directory (or the index entry's `res://` path)."""
    reference = load()
    sex = ""
    brief = pack_dir / "brief.yaml"
    if brief.is_file():
        for line in brief.read_text(encoding="utf-8").splitlines():
            if line.startswith("sex:"):
                sex = line.split(":", 1)[1].strip()
    if not sex:
        known = cast(dict[str, dict[str, str]], reference.get("sex_without_brief", {}))
        sex = known.get(character, {}).get("sex", "")
    if not sex:
        return [
            f"CC-13 no sex for {character} (brief.yaml or neck_reference.json sex_without_brief)"
        ]
    fit = cast(
        dict[str, object],
        json.loads((pack_dir / "fit.yaml").read_text(encoding="utf-8")),
    )
    scene = (
        CLIENT / scene_res.removeprefix("res://")
        if scene_res
        else CLIENT / "assets" / "characters" / "cast" / character / f"{character}.gltf"
    )
    block = (
        cast(dict[str, object], ground).get("neck")
        if isinstance(ground, dict)
        else None
    )
    return neck_failures(
        character, block, sex, float(cast(float, fit["stature_m"])), scene, reference
    )
