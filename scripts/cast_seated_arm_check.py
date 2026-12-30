"""CC-16, how every drawn body holds its arms beside a taken seat (`scripts/check_cast.py`; #1159).

`cast.py seated-arms --write` records one table per body in `clients/3d-spike/assets/characters/seated_arms/<id>.json`
and the pairs of bodies that still meet in `seated_arms_pairs.json` beside it. Both are derived data. This check holds
them to what they were derived from and to what was agreed:

- every body the client draws has a table, for its own id, whose recorded input files are today's (a Git LFS pointer's
  `oid` is its content's SHA-256); a stale table fails with the file that changed: bake again;
- a hand that lies on the leg touches it: at most TOUCHES_MM of air between its surface and the body's;
- each arm has a place for its hand, reaches no further to the side brought in than recorded, and its course over
  sitting down and getting up changes at most RATE_DEG_PER_S and stays within 0..1;
- the pairs were measured over exactly the bodies that have a table, and the ones that still meet are the ones in
  KNOWN_PAIRS, no deeper than written there. A new pair, or a deeper one, is a fault to repair; one that no longer meets
  is taken out of the list.

Standard library only.
"""

from __future__ import annotations

import itertools
import json
from pathlib import Path
from typing import Any, cast

from cast_arm_check import ROOT, content_sha256, scene_files

CHARACTERS = Path("clients/3d-spike/assets/characters")
FORMAT = 1
RATE_DEG_PER_S = 30.0  # `clients/3d-spike/scripts/seated_arms.gd` TURN_DEG_PER_S
SEATS_APART_M = 0.60
SIDES = ("Left", "Right")
TOUCHES_MM = 12.0  # `mwcast/seated_arms.py` LIES_WITHIN_M
INPUTS = (
    "clients/3d-spike/assets/characters/sit_chair_lib.glb",
    "clients/3d-spike/assets/characters/sit_stool_lib.glb",
    "tools/character_pipeline/contact_tolerances.json",
    "tools/character_pipeline/mwcast/seated_arms.py",
    "tools/character_pipeline/mwcast/seated_dump.py",
)
# Two neighbours whose bodies still meet with both arms brought in, by name (the one on the right first, the one on
# their left hand second), and how deep, millimetres (#1159). Each is known, measured and open; none may be added here
# to make a table pass.
# Measured 2026-12-30: (sits on the right, sits on their left), mm deep. All are light touches of the forearms (#1159).
KNOWN_PAIRS: dict[tuple[str, str], float] = {
    ("hugo-marchetti", "nils-aaltonen"): 20.6,
    ("finn-halvorsen", "nils-aaltonen"): 18.2,
    ("wes-calloway", "nils-aaltonen"): 14.5,
    ("nils-aaltonen", "hana-sato"): 11.3,
    ("wes-calloway", "finn-halvorsen"): 10.5,
    ("nils-aaltonen", "finn-halvorsen"): 9.8,
    ("nils-aaltonen", "hugo-marchetti"): 9.7,
    ("hana-sato", "nils-aaltonen"): 8.6,
}
DEEPER_MM = 1.0  # what the bake's own search steps may move a known depth


def _course_failures(side: str, row: dict[str, Any], fps: float) -> list[str]:
    out: list[str] = []
    step = RATE_DEG_PER_S / fps / float(row["correction_deg"])
    for phase in ("down", "up"):
        course = cast(list[float], row[phase])
        if any(v < 0.0 or v > 1.0 for v in course):
            out.append(f"{side}: the {phase} course leaves 0..1")
        jump = max((abs(b - a) for a, b in itertools.pairwise(course)), default=0.0)
        if jump > step * 1.02 + 1e-3:
            fastest = jump * fps * float(row["correction_deg"])
            out.append(f"{side}: the {phase} course turns the arm {fastest:.0f} degrees a second, over {RATE_DEG_PER_S:.0f}")
    return out


def table_failures(table: object, character: str, scene: str, root: Path = ROOT) -> list[str]:
    """Every way `table` is not today's table of `character` (module docstring)."""
    if not isinstance(table, dict) or cast(dict[str, Any], table).get("format") != FORMAT:
        return [f"not a format-{FORMAT} seated-arms table (bake it: cast.py seated-arms --write)"]
    t = cast(dict[str, Any], table)
    out = [] if t.get("body") == character else [f"the table is {t.get('body')!r}'s, not {character!r}'s"]
    files = cast(dict[str, str], t.get("inputs") or {})
    want = sorted({*INPUTS, *scene_files(root, scene)})
    if sorted(files) != want:
        out.append(f"its inputs are not {want}: bake it again (cast.py seated-arms --write)")
    for name in sorted(set(files) & set(want)):
        now = content_sha256(root / name) if (root / name).is_file() else "missing"
        if now != files[name]:
            out.append(f"stale: {name} changed since the bake; bake it again (cast.py seated-arms --write)")
    arms = cast(dict[str, dict[str, Any]], t.get("arms") or {})
    for side in SIDES:
        if side not in arms:
            out.append(f"no {side} arm")
            continue
        row = arms[side]
        reach = cast(list[float], row["reach_m"])
        if row["kind"] not in ("leg", "free"):
            out.append(f"{side}: the hand lies on {row['kind']!r}")
        if row["kind"] == "leg" and float(row["hand_gap_mm"]) > TOUCHES_MM:
            out.append(f"{side}: the hand hangs {row['hand_gap_mm']:.0f} mm off the leg")
        if reach[-1] > reach[0]:
            out.append(f"{side}: brought in, the arm reaches {reach[-1]:.3f} m to the side, recorded {reach[0]:.3f}")
        out += _course_failures(side, row, float(t["fps"]))
    return out


def pair_failures(doc: object, bodies: list[str], known: dict[tuple[str, str], float]) -> list[str]:
    """Every way the measured pairs are not the known ones."""
    if not isinstance(doc, dict):
        return ["no measured pairs (cast.py seated-arms --write)"]
    d = cast(dict[str, Any], doc)
    out: list[str] = []
    if d.get("seats_apart_m") != SEATS_APART_M:
        out.append(f"measured {d.get('seats_apart_m')} m apart, not {SEATS_APART_M}")
    if sorted(d.get("bodies") or []) != sorted(bodies):
        out.append("the pairs were not measured over today's bodies: bake them all again")
    met = {(p["right"], p["left"]): float(p["depth_mm"]) for p in cast(list[dict[str, Any]], d.get("pairs") or [])}
    for pair, depth in met.items():
        name = f"{pair[0]} and {pair[1]} on their left"
        if pair not in known:
            out.append(f"{name} reach {depth} mm into each other: a new pair, repair it")
        elif depth > known[pair] + DEEPER_MM:
            out.append(f"{name} reach {depth} mm into each other, known are {known[pair]}")
    for pair in known:
        if pair not in met:
            out.append(f"{pair[0]} and {pair[1]} no longer meet: take them out of KNOWN_PAIRS")
    return out


def _load(path: Path) -> object:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return None


def body_failures(character: str, scene: str, root: Path = ROOT) -> list[str]:
    path = root / CHARACTERS / "seated_arms" / f"{character}.json"
    return [f"{path.name}: {f}" for f in table_failures(_load(path), character, scene, root)]


def pairs_failures(root: Path = ROOT) -> list[str]:
    bodies = [p.stem for p in (root / CHARACTERS / "seated_arms").glob("*.json")]
    return pair_failures(_load(root / CHARACTERS / "seated_arms_pairs.json"), bodies, KNOWN_PAIRS)


def self_test() -> list[str]:
    """A fresh made-up table and pair list pass, and each planted fault fails by name."""
    scene = "res://scripts/posture.gd"
    files = {n: content_sha256(ROOT / n) for n in sorted({*INPUTS, *scene_files(ROOT, scene)})}
    row: dict[str, Any] = {"kind": "leg", "hand_gap_mm": 4.0, "correction_deg": 30.0, "reach_m": [0.35, 0.28], "down": [0.0, 0.1, 0.2],
                           "up": [0.2, 0.1, 0.0]}
    good: dict[str, Any] = {"format": FORMAT, "body": "b", "fps": 10.0, "inputs": files,
                            "arms": {"Left": row, "Right": row}}
    problems = [f"a fresh table should pass: {f}" for f in table_failures(good, "b", scene)]
    cases: list[tuple[str, dict[str, Any], str]] = [
        ("stale", {"inputs": {**files, INPUTS[0]: "0" * 64}}, "stale: " + INPUTS[0]),
        ("another body's", {"body": "c"}, "not 'b'"),
        ("one-armed", {"arms": {"Left": row}}, "no Right arm"),
        ("jerky", {"arms": {"Left": {**row, "down": [0.0, 0.5, 0.6]}, "Right": row}}, "150 degrees a second"),
        ("hanging", {"arms": {"Left": {**row, "hand_gap_mm": 30.0}, "Right": row}}, "hangs 30 mm off the leg"),
        ("wider", {"arms": {"Left": {**row, "reach_m": [0.3, 0.4]}, "Right": row}}, "brought in, the arm reaches 0.400"),
        ("past the end", {"arms": {"Left": {**row, "up": [1.1, 1.0]}, "Right": row}}, "leaves 0..1"),
    ]
    for label, change, word in cases:
        if not any(word in f for f in table_failures({**good, **change}, "b", scene)):
            problems.append(f"a {label} table should fail naming {word!r}")
    pairs: dict[str, Any] = {"seats_apart_m": SEATS_APART_M, "bodies": ["a", "b"],
                             "pairs": [{"right": "a", "left": "b", "depth_mm": 9.0}]}
    if pair_failures(pairs, ["a", "b"], {("a", "b"): 9.0}):
        problems.append("the known pair should pass")
    for known, bodies, word in (
        ({}, ["a", "b"], "a new pair"),
        ({("a", "b"): 5.0}, ["a", "b"], "known are 5.0"),
        ({("a", "b"): 9.0, ("b", "a"): 7.0}, ["a", "b"], "no longer meet"),
        ({("a", "b"): 9.0}, ["a", "b", "c"], "not measured over today's bodies"),
    ):
        if not any(word in f for f in pair_failures(pairs, bodies, known)):
            problems.append(f"the pairs should fail naming {word!r}")
    return problems
