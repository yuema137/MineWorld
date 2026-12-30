#!/usr/bin/env python3
"""The cast binding of a 3D Presentation Pack is structurally valid (`docs/DECISIONS.md` `ARC-92`).

`characters/cast.yaml` says which character draws each person a client is told about (`ARC-91`,
`ARC-92`). Godot reads it with its built-in JSON parser, so it is written in YAML's JSON-compatible
subset (`DEP-16`). A file that only looks valid draws everybody as nobody, and nothing else reads it
until S26-c2, so this checker holds its structure now: the keys, their types and the shape of every
id. S26-c1 adds CC-7 (every character the binding names has its directory `cast/<id>/` beside the file)
and CC-8 (a `cast/<id>/character.yaml` manifest, where one exists, has the fields the 3D client builds a
body from, and its scene is a file of the 3D client; `pr-s26c1-cast-client.md` §3 D-1).

Usage:

    python3 scripts/check_cast.py [FILE ...]     default: presentation/mineworld-default/3D/characters/cast.yaml
    python3 scripts/check_cast.py --self-test

Each failure prints `<file>: <rule>: <detail>`. Exit 1 if any file fails, else each file prints one line
and the exit is 0. The rules `CC-1` to `CC-6` are specified in `pr-s26a-appearance.md` §5.7, `CC-7` and `CC-8` above.
"""

from __future__ import annotations

import hashlib
import json
import re
import sys
from pathlib import Path
from typing import cast

import cast_arm_check
import cast_neck_check
import cast_seated_arm_check

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = (
    ROOT / "presentation" / "mineworld-default" / "3D" / "characters" / "cast.yaml"
)
SHAPE = re.compile(r"[a-z0-9-]{1,48}")
TOP_KEYS = {"format", "looks", "extras", "default"}
# Optional top-level keys: `casts` (CC-12, S33-g).
OPTIONAL_KEYS = {"casts"}
VALID = '{"format": 1, "looks": {}, "extras": [], "default": "vera-lindgren"}'


class DuplicateKey(Exception):
    def __init__(self, key: str) -> None:
        super().__init__(key)
        self.key = key


def _objects_without_duplicates(pairs: list[tuple[str, object]]) -> dict[str, object]:
    result: dict[str, object] = {}
    for key, value in pairs:
        if key in result:
            raise DuplicateKey(key)
        result[key] = value
    return result


def _is_id(value: object) -> bool:
    return isinstance(value, str) and SHAPE.fullmatch(value) is not None


def check_text(text: str) -> tuple[list[tuple[str, str]], dict[str, object] | None]:
    """The failures in `text` as `(rule, detail)`, and the parsed object when it parsed."""
    try:
        data = json.loads(text, object_pairs_hook=_objects_without_duplicates)
    except DuplicateKey as error:
        return [("CC-1", f"the key {error.key!r} appears twice")], None
    except json.JSONDecodeError as error:
        return [
            (
                "CC-1",
                f"not JSON: {error.msg} at line {error.lineno} column {error.colno}",
            )
        ], None
    if not isinstance(data, dict):
        return [("CC-2", "the top level is not an object")], None

    failures: list[tuple[str, str]] = []
    for key in sorted(set(data) - TOP_KEYS - OPTIONAL_KEYS):
        failures.append(("CC-2", f"unknown top-level key {key!r}"))
    for key in sorted(TOP_KEYS - set(data)):
        failures.append(("CC-2", f"missing top-level key {key!r}"))

    if "format" in data:
        fmt = data["format"]
        if not (isinstance(fmt, int) and not isinstance(fmt, bool) and fmt == 1):
            failures.append(("CC-3", f"format is {fmt!r}, not the integer 1"))

    if "looks" in data:
        looks = data["looks"]
        if not isinstance(looks, dict):
            failures.append(("CC-4", "looks is not an object"))
        else:
            for key, value in looks.items():
                if not SHAPE.fullmatch(key):
                    failures.append(
                        ("CC-4", f"look key {key!r} is not 1 to 48 of a-z, 0-9 and -")
                    )
                if not _is_id(value):
                    failures.append(
                        ("CC-4", f"look {key!r} names {value!r}, not a character id")
                    )

    if "extras" in data:
        extras = data["extras"]
        if not isinstance(extras, list):
            failures.append(("CC-5", "extras is not an array"))
        else:
            listed: set[str] = set()
            for entry in extras:
                if not _is_id(entry):
                    failures.append(("CC-5", f"extra {entry!r} is not a character id"))
                elif entry in listed:
                    failures.append(("CC-5", f"extra {entry!r} is listed twice"))
                else:
                    listed.add(entry)

    if "default" in data and not _is_id(data["default"]):
        failures.append(("CC-6", f"default is {data['default']!r}, not a character id"))
    if "casts" in data:
        failures += casts_failures(data["casts"], data.get("looks"))
    return failures, data


def casts_failures(casts: object, looks: object) -> list[tuple[str, str]]:
    """CC-12 (S33-g, `ARC-173`'s PR; PRESENTATION.md §2): `casts` is optional; when present it maps a world key
    to the look keys its own people wear. Every entry is a look this pack binds, and no look is in two worlds'
    casts, so a depiction that takes its extras from another world's cast never draws one of its own people as
    an extra (S33-g AC-g-3)."""
    if not isinstance(casts, dict):
        return [("CC-12", "casts is not an object")]
    bound = set(cast(dict[str, object], looks)) if isinstance(looks, dict) else set()
    failures: list[tuple[str, str]] = []
    owner: dict[str, str] = {}
    for world, entries in cast(dict[str, object], casts).items():
        if not SHAPE.fullmatch(world):
            failures.append(("CC-12", f"cast key {world!r} is not a world key"))
        if not isinstance(entries, list):
            failures.append(("CC-12", f"cast {world!r} is not an array"))
            continue
        for look in cast(list[object], entries):
            if not isinstance(look, str) or look not in bound:
                failures.append(
                    ("CC-12", f"cast {world!r} lists {look!r}, a look this pack does not bind")
                )
            elif look in owner:
                failures.append(
                    ("CC-12", f"look {look!r} is in the casts of both {owner[look]!r} and {world!r}")
                )
            else:
                owner[look] = world
    return failures


CLIENT_3D = ROOT / "clients" / "3d-spike"
MANIFEST_NUMBERS = ("stature_m", "authored_height_m")


def _number(value: object) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool) and value > 0


def manifest_failures(manifest: object, character: str) -> list[str]:
    """CC-8: a `character.yaml` (step-26 §4.5, `ARC-93`) has what the 3D client builds a body from."""
    if not isinstance(manifest, dict):
        return ["not a JSON object"]
    m = cast(dict[str, object], manifest)
    failures: list[str] = []
    if m.get("format") != 1:
        failures.append("format is not 1")
    if m.get("id") != character:
        failures.append(f"id is {m.get('id')!r}, not {character!r}")
    scene = m.get("scene")
    if not isinstance(scene, str) or not scene.startswith("res://"):
        failures.append("scene is not a res:// path")
    elif not (CLIENT_3D / scene.removeprefix("res://")).is_file():
        failures.append(f"scene {scene} is not a file of the 3D client")
    if not isinstance(m.get("material"), str) or not m.get("material"):
        failures.append("material is missing")
    for field in MANIFEST_NUMBERS:
        if not _number(m.get(field)):
            failures.append(f"{field} is missing or not a positive number")
    clips = m.get("clips")
    if not isinstance(clips, dict):
        failures.append("clips is missing")
    else:
        for field in ("walk_mps", "jog_mps"):
            if not _number(cast(dict[str, object], clips).get(field)):
                failures.append(f"clips.{field} is missing or not a positive number")
    return failures


INDEX_3D = CLIENT_3D / "assets" / "characters" / "cast" / "index.json"
# The contact tolerances (S36-P1/P2, I-S36-2): CC-9 takes its bounds from the file, never from a literal, and
# refuses a block measured under a file with another hash.
TOLERANCES = ROOT / "tools" / "character_pipeline" / "contact_tolerances.json"


class Bounds:
    """The tolerance file's bounds CC-9 reads, and its SHA-256 (the one a recorded block names)."""

    def __init__(self, data: bytes) -> None:
        regions = cast(
            dict[str, dict[str, object]], json.loads(data.decode("utf-8"))["regions"]
        )
        self.sha256 = hashlib.sha256(data).hexdigest()
        self._mm = {
            key: float(cast(float, entry["bound_mm"])) for key, entry in regions.items()
        }

    @staticmethod
    def load(path: Path = TOLERANCES) -> Bounds:
        return Bounds(path.read_bytes())

    def __getitem__(self, key: str) -> float:
        return self._mm[key]


def _mm(block: dict[str, object], *path: str) -> float | None:
    value: object = block
    for key in path:
        if not isinstance(value, dict):
            return None
        value = cast(dict[str, object], value).get(key)
    return (
        float(value)
        if isinstance(value, (int, float)) and not isinstance(value, bool)
        else None
    )


# The recorded ground findings (S36-P2 §5 AC-4): a reading that fails G-4w or G-9w on a shipped body for a reason
# this PR cannot fix (a clip or a pose; the fix is owed by the lane named), with its measured value. A finding holds
# only while the reading stays within FINDING_SLACK_MM of it; deeper is a new failure, and a finding whose reading
# now passes is stale and fails until it is removed. `cast.py ground --write` never writes this file.
FINDINGS = ROOT / "tools" / "character_pipeline" / "ground_findings.json"
FINDING_SLACK_MM = 0.1


def load_findings(path: Path = FINDINGS) -> dict[str, dict[str, float]]:
    """Body id -> reading path ("feet.right.stand.planted_float_mm") -> recorded mm."""
    if not path.is_file():
        return {}
    document = cast(dict[str, object], json.loads(path.read_text(encoding="utf-8")))
    bodies = cast(dict[str, list[dict[str, object]]], document.get("findings", {}))
    return {
        body: {str(f["reading"]): float(cast(float, f["mm"])) for f in rows}
        for body, rows in bodies.items()
    }


def ground_failures(
    ground: object,
    bounds: Bounds | None = None,
    findings: dict[str, float] | None = None,
) -> list[str]:
    """CC-9: a body carries a ground measurement (`cast.py ground`, PIPELINE.md §15.1), measured under the current
    tolerance file (its SHA-256), within its bounds; recomputed from the recorded numbers, never taken from the
    block's own verdict. `findings` (reading path -> recorded mm) excuses a reading up to its recorded value.

    G-4w: the lowest skinned vertex at rest, over the Stand loop and every frame of one Walk and one Jog cycle,
    and each foot's lowest point in each clip, at most `floor.sink.foot` below the floor; the shins at most
    `floor.sink.shin`; each foot, where planted, at most `floor.float.planted` above it; the Stand loop's and
    each walk frame's lowest point, and each foot's lowest point in the Jog, at most `floor.float.walk_frame`.
    G-9w's arm readings are CC-10's (`arm_failures`); their findings (`arms.…`) are left to it."""
    if not isinstance(ground, dict):
        return [
            "no ground measurement (run `tools/character_pipeline/cast.py ground --write`)"
        ]
    b = bounds or Bounds.load()
    g = cast(dict[str, object], ground)
    if g.get("tolerances_sha256") != b.sha256:
        return [
            "ground: measured under other bounds; re-run `tools/character_pipeline/cast.py ground --write`"
        ]
    # (reading path, value or None, how far over the bound it may go (+) or under (-), bound, key)
    checks: list[tuple[str, float | None, int, float, str]] = []
    for path in ("rest_mm", "stand.min_mm", "walk.min_mm", "jog.min_mm"):
        checks.append(
            (
                path,
                _mm(g, *path.split(".")),
                -1,
                b["floor.sink.foot"],
                "floor.sink.foot",
            )
        )
    for path in ("stand.max_mm", "walk.frame_low_max_mm"):
        checks.append(
            (
                path,
                _mm(g, *path.split(".")),
                1,
                b["floor.float.walk_frame"],
                "floor.float.walk_frame",
            )
        )
    jog = g.get("jog")
    feet_low = (
        cast(dict[str, object], jog).get("foot_contact_mm")
        if isinstance(jog, dict)
        else None
    )
    for i, side in enumerate(("left", "right")):
        value = (
            cast(list[object], feet_low)[i]
            if isinstance(feet_low, list) and len(cast(list[object], feet_low)) == 2
            else None
        )
        checks.append(
            (
                f"jog.foot_contact_mm.{side}",
                float(value) if isinstance(value, (int, float)) else None,
                1,
                b["floor.float.walk_frame"],
                "floor.float.walk_frame",
            )
        )
        for clip in ("stand", "walk", "jog"):
            base = f"feet.{side}.{clip}"
            checks.append(
                (
                    f"{base}.sink_mm",
                    _mm(g, "feet", side, clip, "sink_mm"),
                    -1,
                    b["floor.sink.foot"],
                    "floor.sink.foot",
                )
            )
            # a clip in which the foot is never planted (share 0) has no planted float to judge
            if _mm(g, "feet", side, clip, "planted_share") != 0.0:
                checks.append(
                    (
                        f"{base}.planted_float_mm",
                        _mm(g, "feet", side, clip, "planted_float_mm"),
                        1,
                        b["floor.float.planted"],
                        "floor.float.planted",
                    )
                )
    shin = g.get("shin_sink_mm", "missing")
    if shin is not None:
        checks.append(
            (
                "shin_sink_mm",
                float(shin) if isinstance(shin, (int, float)) else None,
                -1,
                b["floor.sink.shin"],
                "floor.sink.shin",
            )
        )
    known = {k: v for k, v in (findings or {}).items() if not k.startswith("arms.")}
    failures: list[str] = []
    for path, value, sign, bound, key in checks:
        if value is None:
            failures.append(f"ground.{path}: no measurement")
            continue
        over = value > bound if sign > 0 else value < -bound
        recorded = known.pop(path, None)
        if not over:
            if recorded is not None:
                failures.append(
                    f"ground.{path}: stale finding ({recorded} mm recorded, now {value} mm within {key}); "
                    "remove it from ground_findings.json"
                )
            continue
        if recorded is not None and abs(value) <= abs(recorded) + FINDING_SLACK_MM:
            continue
        what = "above" if sign > 0 else "below"
        failures.append(
            f"ground.{path}: {value} mm ({what} the {key} bound of {bound:g} mm)"
        )
    for path in sorted(known):
        failures.append(
            f"ground.{path}: a finding names a reading the block does not have"
        )
    return failures


# CC-10 (PR S36-CC10): the clips whose G-9w arm readings are judged, and those recorded only. Walk and jog are
# judged since PR S26-ad (#794), which lifted Q-S36P2-2's "recorded" for arms; nothing is recorded only. Which clips
# are judged is policy, not a second rule. The transitions (the cross-fade and the switch) are judged per arm by
# the transition rule (`mwcast.arm_record.transition_failures`).
ARMS_JUDGED = ("rest", "stand", "walk", "jog")
ARMS_RECORDED: tuple[str, ...] = ()


def arm_failures(
    ground: object,
    bounds: Bounds | None = None,
    findings: dict[str, float] | None = None,
    skip: tuple[str, ...] = (),
) -> list[str]:
    """CC-10: G-9w's arm readings (`ground.arms`, PIPELINE.md §15.1), measured under the current tolerance file,
    are within the bound of their recorded key in every judged clip (rest, stand): per clip, the worst limb and
    the worst hand reading (each arm vertex inside the body core by winding number and pseudonormal sign, its
    depth against its closest face's region key).
    `findings` (`arms.<clip>.<kind>_mm` -> recorded mm) excuses a reading up to its recorded value + 0.1 mm; a
    finding whose reading now passes is stale and fails. Recomputed from the numbers, never the block's verdict.
    The transition rule (PR S26-ad §2.5, `mwcast.arm_record.transition_failures`) is re-judged on the recorded
    cross-fade and switch (`arms.blend`, `arms.switch`), per arm at its region key's bound, without the arms in
    `skip` on the cross-fade (a reference body's strap grip); its findings are `arms.<transition>.<Side>.<kind>_mm`."""
    if not isinstance(ground, dict):
        return ["no ground measurement (run `tools/character_pipeline/cast.py ground --write`)"]
    b = bounds or Bounds.load()
    g = cast(dict[str, object], ground)
    if g.get("tolerances_sha256") != b.sha256:
        return ["ground.arms: measured under other bounds; re-run `tools/character_pipeline/cast.py ground --write`"]
    arms = g.get("arms")
    if not isinstance(arms, dict):
        return ["ground.arms: no measurement"]
    known = {k: v for k, v in (findings or {}).items() if k.startswith("arms.")}
    failures: list[str] = []
    for clip in (*ARMS_JUDGED, *ARMS_RECORDED):
        entry = cast(dict[str, object], arms).get(clip)
        keys = cast(dict[str, object], entry).get("keys") if isinstance(entry, dict) else None
        for kind in ("limb", "hand"):
            path = f"arms.{clip}.{kind}_mm"
            value = _mm(g, "arms", clip, f"{kind}_mm")
            if value is None:
                failures.append(f"ground.{path}: no measurement")
                continue
            if clip not in ARMS_JUDGED:
                continue
            key = cast(dict[str, object], keys).get(kind) if isinstance(keys, dict) else None
            recorded = known.pop(path, None)
            if value == 0.0 and not key:
                key = "self.hand_in_trunk" if kind == "hand" else "self.limb_in_trunk"
            if not isinstance(key, str):
                failures.append(f"ground.arms.{clip}.keys.{kind}: no bound key")
                continue
            try:
                bound = b[key]
            except KeyError:
                failures.append(f"ground.arms.{clip}.keys.{kind}: {key!r} is not a key of the tolerance file")
                continue
            if value <= bound:
                if recorded is not None:
                    failures.append(
                        f"ground.{path}: stale finding ({recorded} mm recorded, now {value} mm within {key}); "
                        "remove it from ground_findings.json"
                    )
                continue
            if recorded is not None and value <= recorded + FINDING_SLACK_MM:
                continue
            failures.append(f"ground.{path}: {value} mm inside the body (the {key} bound of {bound:g} mm)")
    moving = {k: known.pop(k) for k in [k for k in known if k.split(".")[1] in TRANSITIONS]}

    def bound_of(key: str) -> float:
        return b[key]

    failures += [
        f"ground.{f}" if f.startswith("arms.") else f
        for f in transition_failures(cast(dict[str, object], arms), bound_of, skip, moving)
    ]
    for path in sorted(known):
        failures.append(f"ground.{path}: a finding names a reading the block does not have")
    return failures


# PR S26-c-pose part E (PIPELINE.md §15.2): the bounds the probe's `stand_gates` block is re-checked against. AAOS
# normal active ranges (Greene & Heckman, The Clinical Measurement of Joint Motion, AAOS 1994; elbow and forearm
# agree with Zwerus et al. 2017), degrees from the clinical zero.
ROM_DEG = {
    "shoulder_flexion": (-60.0, 180.0),
    "shoulder_abduction": (-50.0, 180.0),
    "shoulder_rotation": (-90.0, 70.0),
    "elbow_flexion": (0.0, 150.0),
    "forearm_pronation": (-80.0, 80.0),
    "wrist_flexion": (-70.0, 80.0),
    "wrist_deviation": (-30.0, 20.0),
}
# The forearm-rotation gate (operator ruling 2026-10-19, replacing the palm-direction gate): no supination, and
# pronation from the thumb-forward neutral within the relaxed band (0-60 deg) inside AAOS's 0-80 (ROM_DEG).
PRONATION_RELAXED = (0.0, 60.0)


def stand_failures(gates: object) -> list[str]:
    """CC-11: every gated arm (both, except the side a reference body's strap grip holds) keeps, on every frame of
    the Stand loop, its joint angles inside the AAOS normal ranges and its forearm rotation inside the relaxed band
    (no supination; pronation from the thumb-forward neutral at most 60 deg; operator ruling 2026-10-19). The palm
    angle and the reach are recorded and must be present, but are not bounds until the 22-body table sets them
    (the same ruling). Arm-body contact is CC-10's (`arm_failures`). Recomputed from the recorded numbers, never from the block's own verdict."""
    if not isinstance(gates, dict):
        return [
            "no stand_gates block (run `tools/character_pipeline/cast.py ground --write`)"
        ]
    sides = cast(dict[str, object], gates).get("sides")
    if not isinstance(sides, dict):
        return ["stand_gates.sides is missing"]
    failures: list[str] = []
    for side in ("Left", "Right"):
        s = cast(dict[str, object], sides).get(side)
        if not isinstance(s, dict):
            failures.append(f"stand_gates.sides.{side} is missing")
            continue
        g = cast(dict[str, object], s)
        if not g.get("gated", False):
            continue
        for key in ("palm_deg", "thumb_ahead_mm", "reach_mm"):
            if not isinstance(g.get(key), (int, float)):
                failures.append(f"CC-11 {side} {key}: no measurement")
        rom = g.get("rom_deg")
        for joint, (lo, hi) in ROM_DEG.items():
            span = (
                cast(dict[str, object], rom).get(joint)
                if isinstance(rom, dict)
                else None
            )
            if not (isinstance(span, list) and len(cast(list[object], span)) == 2):
                failures.append(f"CC-11 {side} {joint}: no measurement")
                continue
            a, b = cast(list[float], span)
            if a < lo or b > hi:
                failures.append(
                    f"CC-11 {side} {joint} {a}..{b} deg outside {lo}..{hi} (AAOS)"
                )
        pron = (
            cast(dict[str, object], rom).get("forearm_pronation")
            if isinstance(rom, dict)
            else None
        )
        if isinstance(pron, list) and len(cast(list[object], pron)) == 2:
            a, b = cast(list[float], pron)
            lo, hi = PRONATION_RELAXED
            if a < lo or b > hi:
                failures.append(
                    f"CC-11 {side} forearm rotation {a}..{b} deg outside the relaxed band {lo}..{hi} "
                    "(no supination; pronation from the thumb-forward neutral)"
                )
    return failures


# PR S34-f C3 (SD-34f-3, I-34f-8): the bounds the probe's `sit_gates` block is re-checked against and the rule that
# accepts a recorded `cut`, imported from `tools/character_pipeline/mwcast/sit_gates.py` (ROM_DEG, where each range's
# source stands: AAOS normal values, Greene & Heckman 1994; CDC's Soucie et al. 2011 where stricter; `is_cut`), so
# each exists in one place (red-team review of #608, 2026-11-30). That module is standard library only. G-13's seat
# contact bound and the recorded clips beside them.
sys.path.insert(0, str(ROOT / "tools" / "character_pipeline"))
from mwcast.sit_gates import ROM_DEG as SIT_ROM_DEG  # noqa: E402
from mwcast.sit_gates import GIRDLE as SIT_GIRDLE  # noqa: E402
from mwcast.sit_gates import PLACED as SIT_PLACED  # noqa: E402
from mwcast.sit_gates import CLAV_ZERO as SIT_CLAV_ZERO  # noqa: E402
from mwcast.sit_gates import clips_sha256, is_cut, set_for  # noqa: E402
from mwcast.arm_record import TRANSITIONS, transition_failures  # noqa: E402

# G-13's bound: `seat_contact` of the client's ranges file (SIT_RANGES), the one source (PR S34-f §15 session 14,
# R2 option (b)); `sit_ranges_failures` refuses the file without it.
SIT_CLIPS = ("SitDown", "SitIdle", "StandUp")
SIT_CLIPS_SHA256 = clips_sha256(ROOT)
# The 3D client's copy of the same table, which it reads to cut a seat for a body (PR S34-f §5.4): it must equal
# SIT_ROM_DEG row for row (`sit_ranges_failures`).
SIT_RANGES = ROOT / "clients/3d-spike/assets/characters/sit_joint_ranges.json"


def sit_seat_mm() -> float:
    """G-13's bound from SIT_RANGES (`seat_contact.bound_mm`); -1 when missing (then every seat row fails)."""
    doc = json.loads(SIT_RANGES.read_text(encoding="utf-8"))
    seat = doc.get("seat_contact") if isinstance(doc, dict) else None
    return float(seat["bound_mm"]) if isinstance(seat, dict) and "bound_mm" in seat else -1.0


def sit_ranges_failures(doc: object) -> list[str]:
    """CC-14: the client's `sit_joint_ranges.json` holds exactly SIT_ROM_DEG's rows, each with a source."""
    if not isinstance(doc, dict) or cast(dict[str, object], doc).get("format") != 1:
        return [f"CC-14 {SIT_RANGES.name}: not format 1"]
    rows = cast(dict[str, object], doc).get("ranges_deg")
    if not isinstance(rows, dict):
        return [f"CC-14 {SIT_RANGES.name}: no ranges_deg"]
    r = cast(dict[str, object], rows)
    failures: list[str] = []
    seat = cast(dict[str, object], doc).get("seat_contact")
    if not (isinstance(seat, dict) and isinstance(seat.get("bound_mm"), (int, float)) and seat.get("source")):
        failures.append(f"CC-14 {SIT_RANGES.name}: no seat_contact bound with a source (G-13)")
    if set(r) != set(SIT_ROM_DEG):
        failures.append(f"CC-14 {SIT_RANGES.name}: joints {sorted(r)} differ from {sorted(SIT_ROM_DEG)}")
    for joint, (lo, hi) in SIT_ROM_DEG.items():
        row = r.get(joint)
        if not isinstance(row, dict):
            continue
        d = cast(dict[str, object], row)
        if d.get("min") != lo or d.get("max") != hi or not d.get("source"):
            failures.append(f"CC-14 {SIT_RANGES.name} {joint}: {d.get('min')}..{d.get('max')} is not {lo}..{hi} "
                            "with a source")
    return failures
# The cross-fade out of the standing loop (the first frames of `SitDown`, recorded apart as `SitDown.xfade`): judged
# by the standing loop's own rows only, the ground row here (operator ruling 2026-11-29; PR S34-f §5.3;
# `mwcast/sit_gates.py` XFADE). Only those frames.
SIT_XFADE = "SitDown.xfade"
# The sets whose take rests the feet on the floor while seated (the client's `Human.SIT_FEET_ON_FLOOR`): both, by the
# takes' forward kinematics (PR S34-f §15 session 5: 114_05's seated ankles 0.056-0.062 m, 13_03's 0.052-0.061 m).
SIT_FEET_ON_FLOOR = ("chair", "stool")


def sit_failures(gates: object, bounds: Bounds | None = None) -> list[str]:
    """CC-14: on every frame of the recorded sitting clips, at every recorded seat, with the fit applied, every
    lower-body joint angle inside SIT_ROM_DEG, no foot under the floor by more than `floor.sink.foot` of the
    tolerance file (measured under that file's hash, on the clip files of today: `clips_sha256`), and the seated loop's
    lowest seat vertex within G-13's, the ranges file's `seat_contact`, of the seat. Recomputed from the recorded extremes, never from the block's own verdict."""
    if not isinstance(gates, dict):
        return ["no sit_gates block (run `tools/character_pipeline/cast.py sit-gates --write`)"]
    g = cast(dict[str, object], gates)
    b = bounds or Bounds.load()
    if g.get("tolerances_sha256") != b.sha256:
        return ["CC-14 sit_gates: measured under another tolerance file (re-run cast.py sit-gates --write)"]
    if g.get("clips_sha256") != SIT_CLIPS_SHA256:
        return ["CC-14 sit_gates: measured on other clip files than today's (re-run cast.py sit-gates --write)"]
    sink = b["floor.sink.foot"]
    seats = g.get("seats")
    if not isinstance(seats, list) or not seats:
        return ["CC-14 sit_gates.seats is missing"]
    failures: list[str] = []
    # the clavicle rows' zero, the body's own standing loop (coordinator decision (B) of 2026-12-01, PR S34-f §5.3)
    zero = g.get(SIT_CLAV_ZERO)
    if not (isinstance(zero, dict) and all(isinstance(zero.get(s), (int, float)) for s in ("left", "right"))):
        failures.append(f"CC-14 sit_gates.{SIT_CLAV_ZERO}: no measurement (the standing loop's clavicles)")
    for seat in cast(list[object], seats):
        if not isinstance(seat, dict):
            failures.append("CC-14 sit_gates: a seat is not an object")
            continue
        s = cast(dict[str, object], seat)
        # the set the seat takes, re-judged from the takes' seat heights measured on the body (their reaches;
        # SD-34f-2's rule, coordinator decision 2 of 2026-12-01; `sit_gates.set_for`)
        chosen = set_for(s)
        if chosen is None or s.get("set") != chosen:
            failures.append(
                f"CC-14 seat {s.get('height_m')}: recorded set {s.get('set')}, but the takes' seat heights "
                f"(reach_m {s.get('reach_m')}, sets_by_take {s.get('sets_by_take')}) choose {chosen}"
            )
        if s.get("cut"):
            # a seat where the played clips would bend the hip past its range is `cut` for the body (PR S34-f §5.4,
            # coordinator decision (iii) of 2026-11-30): taken in one frame, no clip measured. Re-judged from the
            # recorded numbers by `sit_gates.is_cut`: the recorded flexion must pass SIT_ROM_DEG's hip flexion end, or
            # (D-s4-1, 2026-11-30) the recorded reach on the set the seat takes must lie below the seat.
            flex, height = s.get("seat_flexion_deg"), s.get("height_m")
            failures += _sit_placed(s)
            if is_cut(s):
                continue
            if s.get("unreached"):
                failures.append(f"CC-14 seat {height}: recorded cut by reach, but its set reaches it ({s.get('reach_m')})")
            else:
                failures.append(
                    f"CC-14 seat {height}: recorded cut, but the hip flexion {flex} is not past "
                    f"{SIT_ROM_DEG['hip_flexion'][1]}"
                )
            continue
        label = f"seat {s.get('height_m')}/{s.get('depth_m')}/{s.get('set')}"
        clips = s.get("clips")
        fade = cast(dict[str, object], clips).get(SIT_XFADE) if isinstance(clips, dict) else None
        if isinstance(fade, dict) and cast(dict[str, object], fade).get("frames"):
            failures += _sit_ground(label, SIT_XFADE, cast(dict[str, object], fade), sink)
        for clip in SIT_CLIPS:
            c = cast(dict[str, object], clips).get(clip) if isinstance(clips, dict) else None
            if not isinstance(c, dict) or not cast(dict[str, object], c).get("frames"):
                failures.append(f"CC-14 {label} {clip}: no frames")
                continue
            cd = cast(dict[str, object], c)
            for joint, (lo, hi) in SIT_ROM_DEG.items():
                keys = [joint] if joint == "spine_flexion" else [f"left_{joint}", f"right_{joint}"]
                for key in keys:
                    span = cd.get(key)
                    if not (isinstance(span, list) and len(cast(list[object], span)) == 4):
                        failures.append(f"CC-14 {label} {clip} {key}: no measurement")
                        continue
                    v = cast(list[float], span)
                    if v[0] < lo or v[2] > hi:
                        failures.append(
                            f"CC-14 {label} {clip} {key} {v[0]}..{v[2]} deg (frames {v[1]:.0f}, {v[3]:.0f}) "
                            f"outside {lo}..{hi}"
                        )
            failures += _sit_ground(label, clip, cd, sink)
            if clip == "SitIdle" and s.get("set") in SIT_FEET_ON_FLOOR:
                failures += _sit_feet_float(label, cd, b["floor.float.planted"])
                span = cd.get("seat_contact_mm")
                if not (isinstance(span, list) and len(cast(list[object], span)) == 4):
                    failures.append(f"CC-14 {label} SitIdle seat contact: no measurement")
                else:
                    v = cast(list[float], span)
                    if max(abs(v[0]), abs(v[2])) > sit_seat_mm():
                        failures.append(
                            f"CC-14 {label} SitIdle seat contact {v[0]}..{v[2]} mm outside +-{sit_seat_mm()} (G-13)"
                        )
    return failures


def _sit_placed(s: dict[str, object]) -> list[str]:
    """CC-14's shoulder girdle row on a `cut` seat (PR S34-f session "shoulders"): the game draws the body placed
    seated there, so every frame of that seated loop (`SitIdle.placed`) keeps GIRDLE's rows inside SIT_ROM_DEG."""
    label = f"seat {s.get('height_m')}/{s.get('depth_m')} cut"
    clips = s.get("clips")
    c = cast(dict[str, object], clips).get(SIT_PLACED) if isinstance(clips, dict) else None
    if not isinstance(c, dict) or not cast(dict[str, object], c).get("frames"):
        return [f"CC-14 {label} {SIT_PLACED}: no frames"]
    failures: list[str] = []
    for joint in SIT_GIRDLE:
        lo, hi = SIT_ROM_DEG[joint]
        for key in (f"left_{joint}", f"right_{joint}"):
            span = cast(dict[str, object], c).get(key)
            if not (isinstance(span, list) and len(cast(list[object], span)) == 4):
                failures.append(f"CC-14 {label} {SIT_PLACED} {key}: no measurement")
                continue
            v = cast(list[float], span)
            if v[0] < lo or v[2] > hi:
                failures.append(
                    f"CC-14 {label} {SIT_PLACED} {key} {v[0]}..{v[2]} deg (frames {v[1]:.0f}, {v[3]:.0f}) "
                    f"outside {lo}..{hi}"
                )
    return failures


def _sit_feet_float(label: str, cd: dict[str, object], float_mm: float) -> list[str]:
    """CC-14's seated-feet row (PR S34-f, session 4): seated and still, each planted foot rests on the floor -- its
    lowest support point no higher than `floor.float.planted` over it on any frame of the seated loop."""
    failures: list[str] = []
    for side in ("left", "right"):
        span = cd.get(f"{side}_foot_mm")
        if isinstance(span, list) and len(cast(list[object], span)) == 4 and cast(list[float], span)[2] > float_mm:
            failures.append(
                f"CC-14 {label} SitIdle {side} foot {cast(list[float], span)[2]} mm over the floor "
                f"beyond floor.float.planted {float_mm} mm"
            )
    return failures


def _sit_ground(label: str, clip: str, cd: dict[str, object], sink: float) -> list[str]:
    """CC-14's ground row: each foot's lowest support point no deeper than `floor.sink.foot`."""
    failures: list[str] = []
    for side in ("left", "right"):
        span = cd.get(f"{side}_foot_mm")
        if not (isinstance(span, list) and len(cast(list[object], span)) == 4):
            failures.append(f"CC-14 {label} {clip} {side} foot: no measurement")
        elif cast(list[float], span)[0] < -sink:
            failures.append(
                f"CC-14 {label} {clip} {side} foot {cast(list[float], span)[0]} mm under the floor "
                f"beyond floor.sink.foot {sink} mm"
            )
    return failures


def reference_failures() -> list[tuple[str, str]]:
    """CC-9 for the bodies the 3D client's index draws itself (the protagonist): the measurement is there."""
    if not INDEX_3D.is_file():
        return []
    index = json.loads(INDEX_3D.read_text(encoding="utf-8"))
    failures: list[tuple[str, str]] = []
    ranges = json.loads(SIT_RANGES.read_text(encoding="utf-8")) if SIT_RANGES.is_file() else None
    for detail in sit_ranges_failures(ranges):
        failures.append(("CC-14", detail))
    for character, entry in sorted(
        cast(dict[str, dict[str, object]], index.get("characters", {})).items()
    ):
        if entry.get("body") == "reference":
            for detail in ground_failures(
                entry.get("ground"), None, load_findings().get(character)
            ):
                failures.append(("CC-9", f"{INDEX_3D}: {character}: {detail}"))
            grip = str(entry.get("grip") or "")
            for detail in arm_failures(
                entry.get("ground"), None, load_findings().get(character), (grip,) if grip else ()
            ):
                failures.append(("CC-10", f"{INDEX_3D}: {character}: {detail}"))
            for detail in stand_failures(entry.get("stand_gates")):
                failures.append(
                    (
                        detail.split(" ")[0] if detail.startswith("CC-") else "CC-11",
                        f"{INDEX_3D}: {character}: {detail}",
                    )
                )
            for detail in sit_failures(entry.get("sit_gates")):
                failures.append(("CC-14", f"{INDEX_3D}: {character}: {detail}"))
            pack_dir = DEFAULT.parent / "cast" / character
            for detail in cast_neck_check.body_failures(pack_dir, character, entry.get("ground"), str(entry.get("scene"))):
                failures.append(("CC-13", f"{INDEX_3D}: {character}: {detail}"))
            for detail in cast_arm_check.body_failures(character, str(entry.get("scene"))):
                failures.append(("CC-15", f"{INDEX_3D}: {character}: {detail}"))
            for detail in cast_seated_arm_check.body_failures(character, str(entry.get("scene"))):
                failures.append(("CC-16", f"{INDEX_3D}: {character}: {detail}"))
    return failures


def character_failures(path: Path, data: dict[str, object]) -> list[tuple[str, str]]:
    """CC-7: every character the binding names has its directory beside the file; CC-8: its manifest, where
    it has one, is well formed (a character without one is drawn by the client's own index or as the town
    figure, PRESENTATION.md §3)."""
    named: set[str] = set(cast(dict[str, str], data["looks"]).values())
    named |= set(cast(list[str], data["extras"]))
    named.add(cast(str, data["default"]))
    failures: list[tuple[str, str]] = []
    for character in sorted(named):
        directory = path.parent / "cast" / character
        if not directory.is_dir():
            failures.append(
                ("CC-7", f"character {character!r} has no directory {directory}")
            )
            continue
        manifest = directory / "character.yaml"
        if manifest.is_file():
            try:
                parsed: object = json.loads(manifest.read_text(encoding="utf-8"))
            except json.JSONDecodeError as error:
                failures.append(("CC-8", f"{manifest}: not JSON: {error.msg}"))
                continue
            for detail in manifest_failures(parsed, character):
                failures.append(("CC-8", f"{manifest}: {detail}"))
            if isinstance(parsed, dict):
                for detail in ground_failures(
                    cast(dict[str, object], parsed).get("ground"),
                    None,
                    load_findings().get(character),
                ):
                    failures.append(("CC-9", f"{manifest}: {detail}"))
                for detail in arm_failures(
                    cast(dict[str, object], parsed).get("ground"),
                    None,
                    load_findings().get(character),
                ):
                    failures.append(("CC-10", f"{manifest}: {detail}"))
                for detail in stand_failures(cast(dict[str, object], parsed).get("stand_gates")):
                    rule = detail.split(" ")[0] if detail.startswith("CC-") else "CC-11"
                    failures.append((rule, f"{manifest}: {detail}"))
                for detail in sit_failures(cast(dict[str, object], parsed).get("sit_gates")):
                    failures.append(("CC-14", f"{manifest}: {detail}"))
                for detail in cast_neck_check.body_failures(
                    directory, character, cast(dict[str, object], parsed).get("ground")
                ):
                    failures.append(("CC-13", f"{manifest}: {detail}"))
                for detail in cast_arm_check.body_failures(
                    character, str(cast(dict[str, object], parsed).get("scene"))
                ):
                    failures.append(("CC-15", f"{manifest}: {detail}"))
                for detail in cast_seated_arm_check.body_failures(
                    character, str(cast(dict[str, object], parsed).get("scene"))
                ):
                    failures.append(("CC-16", f"{manifest}: {detail}"))
    failures += [("CC-16", detail) for detail in cast_seated_arm_check.pairs_failures()]
    return failures + reference_failures()


def self_test() -> int:
    cases: list[tuple[str, str | None]] = [
        (VALID, None),
        ("not json {", "CC-1"),
        (
            '{"format": 1, "format": 1, "looks": {}, "extras": [], "default": "a"}',
            "CC-1",
        ),
        (
            '{"format": 1, "looks": {}, "extras": [], "default": "a", "colour": "red"}',
            "CC-2",
        ),
        ('{"format": 1, "looks": {}, "extras": []}', "CC-2"),
        ('{"format": 2, "looks": {}, "extras": [], "default": "a"}', "CC-3"),
        ('{"format": true, "looks": {}, "extras": [], "default": "a"}', "CC-3"),
        (
            '{"format": 1, "looks": {"Alice": "a"}, "extras": [], "default": "a"}',
            "CC-4",
        ),
        (
            '{"format": 1, "looks": {"alice": "alice moreau"}, "extras": [], "default": "a"}',
            "CC-4",
        ),
        ('{"format": 1, "looks": {}, "extras": ["a", "a"], "default": "a"}', "CC-5"),
        ('{"format": 1, "looks": {}, "extras": "a", "default": "a"}', "CC-5"),
        ('{"format": 1, "looks": {}, "extras": [], "default": null}', "CC-6"),
        (
            '{"format": 1, "looks": {"a": "a", "b": "b"}, "extras": [], "default": "a",'
            ' "casts": {"w-1": ["a"], "w-2": ["b"]}}',
            None,
        ),
        (
            '{"format": 1, "looks": {"a": "a"}, "extras": [], "default": "a",'
            ' "casts": {"w-1": ["a"], "w-2": ["a"]}}',
            "CC-12",
        ),
        (
            '{"format": 1, "looks": {"a": "a"}, "extras": [], "default": "a",'
            ' "casts": {"w-1": ["z"]}}',
            "CC-12",
        ),
        ('{"format": 1, "looks": {}, "extras": [], "default": "a", "casts": []}', "CC-12"),
    ]
    for number, (text, expected) in enumerate(cases, start=1):
        failures, _ = check_text(text)
        rules = {rule for rule, _ in failures}
        if expected is None and failures:
            print(f"self-test: case {number} should pass: {failures}")
            return 1
        if expected is not None and expected not in rules:
            print(
                f"self-test: case {number} should fail {expected}, got {sorted(rules) or 'nothing'}"
            )
            return 1
    # CC-8 (X-14's shape): a manifest without its stature is refused by name; the shipped shape passes.
    good = {
        "format": 1,
        "id": "alice-moreau",
        "scene": "res://assets/characters/cast/alice-moreau/alice-moreau.gltf",
        "material": "MW_Cast",
        "stature_m": 1.61,
        "authored_height_m": 1.61,
        "clips": {"walk_mps": 1.016, "jog_mps": 2.573},
    }
    if manifest_failures(good, "alice-moreau"):
        print(
            f"self-test: the shipped manifest shape should pass: {manifest_failures(good, 'alice-moreau')}"
        )
        return 1
    missing = {k: v for k, v in good.items() if k != "stature_m"}
    if not any("stature_m" in f for f in manifest_failures(missing, "alice-moreau")):
        print("self-test: a manifest without stature_m should fail naming it")
        return 1
    # CC-9: a passing ground block passes; a body sinking 12 mm in the walk, one floating 30 mm standing, a planted
    # foot floating 12 mm, a block measured under other bounds, and one with no measurement are refused by name,
    # whatever their own `pass` says.
    bounds = Bounds.load()
    foot = {"sink_mm": -0.5, "planted_float_mm": 1.0, "planted_share": 0.45}
    ground: dict[str, object] = {
        "rest_mm": 0.0,
        "stand": {"min_mm": -0.2, "max_mm": -0.2},
        "walk": {"min_mm": -0.8, "frame_low_max_mm": 0.0},
        "jog": {"min_mm": -0.8, "foot_contact_mm": [-0.7, -0.1]},
        "feet": {
            side: {
                "stand": dict(foot, planted_share=1.0),
                "walk": dict(foot),
                "jog": dict(foot),
            }
            for side in ("left", "right")
        },
        "shin_sink_mm": 3.0,
        "arms": {
            clip: {
                "limb_mm": 0.0,
                "hand_mm": 1.2,
                "keys": {"limb": "self.limb_in_trunk", "hand": "self.arm_in_thigh"},
            }
            for clip in ("rest", "stand", "walk", "jog")
        }
        | {
            clip: {
                "limb_mm": 0.0,
                "hand_mm": 0.0,
                "sides": {s: {"limb_mm": 0.0, "hand_mm": 0.0} for s in ("Left", "Right")},
            }
            for clip in ("blend", "switch")
        },
        "tolerances_sha256": bounds.sha256,
        "pass": True,
    }
    if ground_failures(ground, bounds):
        print(
            f"self-test: a passing ground block should pass: {ground_failures(ground, bounds)}"
        )
        return 1
    sunk = json.loads(json.dumps(ground))
    sunk["walk"]["min_mm"] = -12.0
    floating = json.loads(json.dumps(ground))
    floating["stand"]["max_mm"] = 30.0
    hovering = json.loads(json.dumps(ground))
    hovering["feet"]["right"]["walk"]["planted_float_mm"] = 12.0
    stale = json.loads(json.dumps(ground))
    stale["tolerances_sha256"] = "0" * 64
    for label, bad, word in (
        ("sunk", sunk, "ground.walk"),
        ("floating", floating, "ground.stand"),
        ("planted-float", hovering, "feet.right.walk.planted_float_mm: 12.0 mm"),
        ("stale-bounds", stale, "measured under other bounds"),
    ):
        if not any(word in f for f in ground_failures(bad, bounds)):
            print(
                f"self-test: a {label} ground block should fail naming {word}: {ground_failures(bad, bounds)}"
            )
            return 1
    # a recorded finding excuses its reading up to the recorded value; deeper, or stale, fails
    reading = "feet.right.walk.planted_float_mm"
    if (
        ground_failures(hovering, bounds, {reading: 12.0})
        or not ground_failures(hovering, bounds, {reading: 11.0})
        or not any(
            "stale finding" in f
            for f in ground_failures(ground, bounds, {reading: 12.0})
        )
    ):
        print(
            "self-test: a finding should excuse 12 mm, not 11, and go stale once the reading passes"
        )
        return 1
    # CC-10: the passing block passes; a standing hand 7 mm over its bound fails naming its key, and so does the same
    # depth in the walk (judged since PR S26-ad); a missing jog reading and a block under other bounds fail; a finding
    # excuses its reading up to + 0.1 mm, not 0.2 mm over it, and goes stale once the reading passes.
    if arm_failures(ground, bounds):
        print(f"self-test: a passing arms block should pass: {arm_failures(ground, bounds)}")
        return 1
    standing = json.loads(json.dumps(ground))
    standing["arms"]["stand"]["hand_mm"] = bounds["self.arm_in_thigh"] + 7.0
    walking = json.loads(json.dumps(ground))
    walking["arms"]["walk"]["hand_mm"] = bounds["self.arm_in_thigh"] + 7.0
    unrecorded = json.loads(json.dumps(ground))
    del unrecorded["arms"]["jog"]["limb_mm"]
    over = f"ground.arms.stand.hand_mm: {bounds['self.arm_in_thigh'] + 7.0} mm inside the body (the self.arm_in_thigh"
    finding = "arms.stand.hand_mm"
    deep = bounds["self.arm_in_thigh"] + 7.0
    if (
        not any(f.startswith(over) for f in arm_failures(standing, bounds))
        or not any(f.startswith("ground.arms.walk.hand_mm:") for f in arm_failures(walking, bounds))
        or not any("arms.jog.limb_mm: no measurement" in f for f in arm_failures(unrecorded, bounds))
        or not any("measured under other bounds" in f for f in arm_failures(stale, bounds))
        or arm_failures(standing, bounds, {finding: deep})
        or not arm_failures(standing, bounds, {finding: deep - 0.2})
        or not any("stale finding" in f for f in arm_failures(ground, bounds, {finding: deep}))
        or ground_failures(standing, bounds, {finding: deep})
    ):
        print("self-test: CC-10 should judge rest, stand, walk and jog, and honour findings exactly")
        return 1
    # CC-10 / the transition rule (PR S26-ad §2.5): a 40 mm cross-fade between clear ends fails at the 5 mm bound
    # (S26-ac's asset-only term would have passed it); its finding at the exact value excuses it, a 0.2 mm growth
    # past the finding fails, the strap arm is skipped on the cross-fade but not on the switch, a lagging 6 mm switch
    # frame fails, a missing switch block fails, and a finding on a transition that passes is stale.
    def sides(right: float) -> dict[str, object]:
        return {"sides": {"Left": {"limb_mm": 0.0, "hand_mm": 0.0}, "Right": {"limb_mm": right, "hand_mm": 0.0}}}

    fading = json.loads(json.dumps(ground))
    fading["arms"]["blend"] = sides(40.0)
    fading["arms_asset"] = {"blend": sides(41.8)}
    grown = json.loads(json.dumps(fading))
    grown["arms"]["blend"] = sides(40.2)
    clear = json.loads(json.dumps(fading))
    clear["arms"]["blend"] = sides(4.9)
    lagging = json.loads(json.dumps(ground))
    lagging["arms"]["switch"] = sides(6.0)
    unswitched = json.loads(json.dumps(ground))
    del unswitched["arms"]["switch"]
    blend_finding = {"arms.blend.Right.limb_mm": 40.0}
    if (
        not any(f.startswith("transition blend Right limb_mm: 40.0 mm") for f in arm_failures(fading, bounds))
        or arm_failures(fading, bounds, blend_finding)
        or not arm_failures(grown, bounds, blend_finding)
        or arm_failures(fading, bounds, None, ("Right",))
        or not any("stale finding" in f for f in arm_failures(clear, bounds, blend_finding))
        or not any(f.startswith("transition switch Right limb_mm") for f in arm_failures(lagging, bounds, None, ("Right",)))
        or not any("arms.switch: no measurement" in f for f in arm_failures(unswitched, bounds))
    ):
        print("self-test: CC-10 should judge the transitions per arm at 5 mm and honour their findings exactly")
        return 1
    # CC-11: a passing stand block passes; a supinated forearm, one pronated past the relaxed band and one twisted
    # past AAOS's range each fail by name; palm and reach are recorded only (a 150 deg palm passes), but a missing
    # measurement fails; an ungated (strap) side is left alone; no block fails.
    side_ok = {
        "gated": True,
        "palm_deg": 40.0,
        "thumb_ahead_mm": 8.0,
        "reach_mm": 20.0,
        "rom_deg": {
            k: [max(lo, 0.0), max(lo, 0.0) + 1.0] for k, (lo, _hi) in ROM_DEG.items()
        },
    }
    good_gates = {"sides": {"Left": side_ok, "Right": side_ok}}
    if stand_failures(good_gates):
        print(f"self-test: a passing stand block should pass: {stand_failures(good_gates)}")
        return 1
    rom = side_ok["rom_deg"]
    for label, change, word in (
        (
            "supinated",
            {"rom_deg": {**rom, "forearm_pronation": [-5.0, 20.0]}},
            "relaxed band",
        ),
        (
            "over-pronated",
            {"rom_deg": {**rom, "forearm_pronation": [10.0, 70.0]}},
            "relaxed band",
        ),
        (
            "over-twisted",
            {"rom_deg": {**rom, "forearm_pronation": [-120.0, 0.0]}},
            "forearm_pronation",
        ),
        ("unmeasured palm", {"palm_deg": None}, "palm_deg"),
    ):
        bad = {"sides": {"Left": {**side_ok, **change}, "Right": side_ok}}
        if not any(word in f for f in stand_failures(bad)):
            print(f"self-test: a {label} arm should fail naming {word}: {stand_failures(bad)}")
            return 1
    recorded_only = {
        "sides": {
            "Left": {**side_ok, "palm_deg": 150.0, "reach_mm": 90.0},
            "Right": side_ok,
        }
    }
    if stand_failures(recorded_only):
        print("self-test: palm and reach are recorded only until the 22-body table sets their bounds")
        return 1
    strap = {
        "sides": {
            "Left": {**side_ok, "gated": False, "palm_deg": 90.0},
            "Right": side_ok,
        }
    }
    if stand_failures(strap) or not stand_failures(None):
        print(
            "self-test: an ungated strap side should be left alone, and a missing block should fail"
        )
        return 1
    if not ground_failures(None):
        print("self-test: a manifest without a ground block should fail")
        return 1
    arm_problems = cast_arm_check.self_test()
    if arm_problems:
        print("self-test: CC-15: " + "; ".join(arm_problems))
        return 1
    seated_problems = cast_seated_arm_check.self_test()
    if seated_problems:
        print("self-test: CC-16: " + "; ".join(seated_problems))
        return 1
    # CC-14 (PR S34-f C3): a passing sitting block, then one miss of each kind, each named. TAKES: the two takes'
    # seat heights as measured on a body, their reaches (their midpoint 0.655 m: a 0.45 m seat takes the chair set)
    TAKES = {"chair": 0.52, "stool": 0.79}
    ORDER = ["chair", "stool"]

    def sit_clip(idle: bool) -> dict[str, object]:
        clip: dict[str, object] = {"frames": 30, "spine_flexion": [0.0, 1, 30.0, 2]}
        for side in ("left", "right"):
            for joint in SIT_ROM_DEG:
                if joint in SIT_GIRDLE:
                    clip[f"{side}_{joint}"] = [-1.0, 1, 2.0, 2]
                elif joint != "spine_flexion":
                    clip[f"{side}_{joint}"] = [1.0, 1, 10.0, 2]
            # a transition lifts a foot; seated and still, the feet rest on the floor
            clip[f"{side}_foot_mm"] = [-1.0, 3, 2.0 if idle else 40.0, 4]
        if idle:
            clip["seat_contact_mm"] = [-5.0, 1, 5.0, 2]
        return clip

    def sit_block(**change: list[float]) -> dict[str, object]:
        clips = {c: sit_clip(c == "SitIdle") for c in SIT_CLIPS}
        for key, value in change.items():
            idle = key == "seat_contact_mm" or key.startswith("idle_")
            clips["SitIdle" if idle else "SitDown"][key.removeprefix("idle_")] = value
        return {
            "tolerances_sha256": bounds.sha256,
            "clips_sha256": SIT_CLIPS_SHA256,
            SIT_CLAV_ZERO: {"left": -9.72, "right": -7.88},
            "seats": [{"height_m": 0.45, "depth_m": 0.45, "set": "chair", "reach_m": TAKES, "sets_by_take": ORDER, "clips": clips}],
        }

    if sit_failures(sit_block(), bounds):
        print(f"self-test: a passing sit block should pass: {sit_failures(sit_block(), bounds)}")
        return 1
    sit_misses = (
        ("knee past full extension", {"left_knee_flexion": [-20.0, 45, 90.0, 2]}, "left_knee_flexion"),
        ("ankle past dorsiflexion", {"right_ankle_dorsiflexion": [0.0, 1, 18.0, 9]}, "right_ankle_dorsiflexion"),
        ("foot through the floor", {"left_foot_mm": [-9.0, 7, 40.0, 4]}, "left foot"),
        ("seat off by 25 mm", {"seat_contact_mm": [-5.0, 1, 25.0, 2]}, "seat contact"),
        ("seated foot hanging 36 mm", {"idle_left_foot_mm": [36.1, 6, 42.4, 23]}, "floor.float.planted"),
        ("seated shrug", {"idle_left_clavicle_elevation": [-1.0, 1, 22.0, 7]}, "SitIdle left_clavicle_elevation"),
    )
    for label, change, word in sit_misses:
        if not any(word in f for f in sit_failures(sit_block(**change), bounds)):
            print(f"self-test: a sit block with a {label} should fail naming {word}")
            return 1
    # the cross-fade out of the standing loop: judged by the ground row only, so a straight standing knee passes
    # there and a sunk foot still fails; the same knee in `SitDown` itself still fails
    fade_ok = sit_block()
    fade_clip = sit_clip(False)
    fade_clip["left_knee_flexion"] = [-1.5, 0, 2.0, 4]
    cast(dict[str, object], cast(list[dict[str, object]], fade_ok["seats"])[0]["clips"])[SIT_XFADE] = fade_clip
    fade_sunk = sit_block()
    sunk_clip = {**fade_clip, "right_foot_mm": [-9.0, 2, 40.0, 4]}
    cast(dict[str, object], cast(list[dict[str, object]], fade_sunk["seats"])[0]["clips"])[SIT_XFADE] = sunk_clip
    if sit_failures(fade_ok, bounds) or not any(
        SIT_XFADE in f and "right foot" in f for f in sit_failures(fade_sunk, bounds)
    ):
        print("self-test: the cross-fade record should pass a straight knee and fail a sunk foot")
        return 1
    # a `cut` seat (the played clips pass the hip's range): passes with the recorded flexion past the range's end,
    # fails when it is not past it
    # a cut seat is drawn placed seated: its seated loop's shoulder girdle record (`SitIdle.placed`) goes with it
    def placed(top: float = 2.0) -> dict[str, object]:
        rows = {f"{s}_{j}": [-1.0, 1, top, 3] for s in ("left", "right") for j in SIT_GIRDLE}
        return {SIT_PLACED: {"frames": 15, **rows}}

    cut_ok = sit_block()
    cast(list[object], cut_ok["seats"]).append(
        {"height_m": 0.42, "depth_m": 0.5, "cut": True, "seat_flexion_deg": 120.8, "set": "chair", "reach_m": TAKES,
         "sets_by_take": ORDER, "clips": placed()}
    )
    cut_bad = sit_block()
    cast(list[object], cut_bad["seats"]).append(
        {"height_m": 0.46, "depth_m": 0.5, "cut": True, "seat_flexion_deg": 118.0, "set": "chair", "reach_m": TAKES,
         "sets_by_take": ORDER, "clips": placed()}
    )
    reach_ok = sit_block()
    cast(list[object], reach_ok["seats"]).append(
        # the seat takes the chair set (below the two reaches' midpoint); the stool set reaching it does not count
        # (SD-34f-2's rule, decision 2 of 2026-12-01)
        {"height_m": 0.45, "depth_m": 0.5, "cut": True, "unreached": True, "reach_m": {"chair": 0.41, "stool": 0.52},
         "set": "chair", "sets_by_take": ORDER, "clips": placed()}
    )
    reach_bad = sit_block()
    cast(list[object], reach_bad["seats"]).append(
        {"height_m": 0.45, "depth_m": 0.5, "cut": True, "unreached": True, "reach_m": {"chair": 0.46, "stool": 0.48},
         "set": "chair", "sets_by_take": ORDER, "clips": placed()}
    )
    placed_shrug = sit_block()
    cast(list[object], placed_shrug["seats"]).append(
        {"height_m": 0.42, "depth_m": 0.5, "cut": True, "seat_flexion_deg": 120.8, "set": "chair", "reach_m": TAKES,
         "sets_by_take": ORDER, "clips": placed(24.0)}
    )
    placed_none = sit_block()
    cast(list[object], placed_none["seats"]).append(
        {"height_m": 0.42, "depth_m": 0.5, "cut": True, "seat_flexion_deg": 120.8, "set": "chair", "reach_m": TAKES,
         "sets_by_take": ORDER}
    )
    if not any(f"{SIT_PLACED} left_clavicle_elevation" in f for f in sit_failures(placed_shrug, bounds)) or not any(
        f"{SIT_PLACED}: no frames" in f for f in sit_failures(placed_none, bounds)
    ):
        print("self-test: a cut seat's placed seated loop should fail a shrug, and a missing record should fail")
        return 1
    if sit_failures(reach_ok, bounds) or not any("cut by reach" in f for f in sit_failures(reach_bad, bounds)):
        print("self-test: a seat cut by reach should pass only while its set's reach is below it")
        return 1
    # the recorded set must be the one the takes' seat heights choose: a stool set below their midpoint fails
    wrong_set = sit_block()
    cast(dict[str, object], cast(list[object], wrong_set["seats"])[0])["set"] = "stool"
    if not any("choose chair" in f for f in sit_failures(wrong_set, bounds)):
        print("self-test: a recorded set the takes' seat heights do not choose should fail")
        return 1
    if sit_failures(cut_ok, bounds) or not any("recorded cut" in f for f in sit_failures(cut_bad, bounds)):
        print("self-test: a cut seat past the hip's range should pass, and one inside it should fail")
        return 1
    # the client's copy of the ranges (`sit_joint_ranges.json`) must equal SIT_ROM_DEG: a changed row fails
    changed = json.loads(SIT_RANGES.read_text())
    changed["ranges_deg"]["hip_flexion"]["max"] = 130.4
    if sit_ranges_failures(json.loads(SIT_RANGES.read_text())) or not sit_ranges_failures(changed):
        print("self-test: the client's ranges should equal SIT_ROM_DEG, and a changed row should fail")
        return 1
    # the clavicle rows are read from the body's standing loop: a block without that zero fails
    no_zero = sit_block()
    del no_zero[SIT_CLAV_ZERO]
    if not any(SIT_CLAV_ZERO in f for f in sit_failures(no_zero, bounds)):
        print(f"self-test: a sit block without {SIT_CLAV_ZERO} should fail")
        return 1
    stale_sit = {**sit_block(), "tolerances_sha256": "0" * 64}
    other_clips = {**sit_block(), "clips_sha256": {**SIT_CLIPS_SHA256, "sit_stool_lib.glb": "0" * 64}}
    other_side = {**sit_block(), "clips_sha256": {**SIT_CLIPS_SHA256, "sit_stool_lib.json": "0" * 64}}
    no_clips = sit_block()
    del no_clips["clips_sha256"]
    if (
        not sit_failures(stale_sit, bounds)
        or not sit_failures(None, bounds)
        or not all(any("clip files" in f for f in sit_failures(b, bounds)) for b in (other_clips, other_side, no_clips))
    ):
        print("self-test: a sit block under other bounds, of other clip files or of none, or a missing one, should fail")
        return 1
    neck_problems = cast_neck_check.self_test()
    if neck_problems:
        print("self-test: CC-13: " + "; ".join(neck_problems))
        return 1
    print(f"self-test: {len(cases) + 76} cases, all as expected")
    return 0


def main(argv: list[str]) -> int:
    if argv == ["--self-test"]:
        return self_test()
    files = [Path(arg) for arg in argv] or [DEFAULT]
    status = 0
    for path in files:
        try:
            text = path.read_text(encoding="utf-8")
        except OSError as error:
            print(f"{path}: read: {error}")
            status = 1
            continue
        failures, data = check_text(text)
        if not failures and data is not None:
            failures = character_failures(path, data)
        if failures or data is None:
            status = 1
            for rule, detail in failures:
                print(f"{path}: {rule}: {detail}")
            continue
        looks, extras = data["looks"], data["extras"]
        print(
            f"{path}: format 1, {len(looks)} looks, {len(extras)} extras, "
            f"default {data['default']}: valid"
        )
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
