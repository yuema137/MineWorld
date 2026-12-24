"""The arm tables' record path beside the ground probe (PR S26-ac §4.5, §9a.3; PR S26-ad §2.5; PIPELINE.md
§15.5).

- `transition_failures`: the transition rule (PR S26-ad §2.5, R1). Both ends of every sampled transition are
  baked (the Stand <-> Walk cross-fade, the Walk <-> Jog switch), so every transition frame is a drawn frame
  and is judged at G-9w's own bound for its region key (`self.limb_in_trunk`, `self.arm_in_thigh`,
  `self.hand_in_trunk`, 5 mm): per arm, on the recorded `arms.blend` and `arms.switch` blocks, without the
  strap grip's arm on the cross-fade (its grip fades there). S26-ac's form (+ 0.1 mm over the worse end and
  the asset-only fade) was for a transition with an uncorrected end; after this PR the only such one, #608's
  stand-up end, is not sampled (S26-ac §9a.4). `cast.py ground` judges it raw (`ground.run`);
  `scripts/check_cast.py` CC-10 judges it on the committed blocks with `ground_findings.json`, which can
  excuse a reading up to its recorded value + 0.1 mm.
- `switch_window_failures`: the switch dump covers the rate limiter's settle time (PR S26-ad §2.5, R2).
- `add_asset_reading`: the same probe with the arm clearance off, recorded as `arms_asset` (never judged); the
  drawn and asset-only dumps compared frame by frame per clip (`arm_drawn.compare`: AC-2's forward escape,
  AC-5's idle and jitter clauses, on the Stand loop and the walk and jog cycles) and over the transitions
  (`arm_drawn.transition_identity`, AC-5(a) at weights below 1), recorded as `arms_drawn`.

The transition rule reads the recorded `arms` blocks only; nothing here needs numpy, so the checker imports
it.
"""

from __future__ import annotations

import json
import math
from collections.abc import Callable, Mapping, Sequence
from pathlib import Path
from typing import TYPE_CHECKING, cast

if TYPE_CHECKING:
    from mwcast.ground import Body, Plants

# G-9w records every arm reading rounded to 0.1 mm (`gait._r`), so the rule compares at that precision: each
# difference is rounded to 0.1 mm before it is judged, and a float sum never decides.
PRECISION_DP = 1
# A finding is stale only once its reading is clear of it by more than one recorded step (0.1 mm). A raw depth
# at a rounding edge reads one step either way from run to run (PR S26-ac §10, condition C2-1), and the
# finding must not flip between excused and stale on that.
STALE_STEP_MM = 0.1
FINDING_SLACK_MM = 0.1  # a recorded finding excuses its reading up to its value + this (CC-9/CC-10's slack)
# The sampled transitions; the strap grip's arm is skipped on the first (`skip_blend`), judged on the second.
TRANSITIONS = ("blend", "switch")
KINDS = ("limb", "hand")
DEFAULT_KEYS = {"limb": "self.limb_in_trunk", "hand": "self.hand_in_trunk"}  # a 0.0 reading names no face
TABLES = Path("clients/3d-spike/assets/characters/arm_clearance")
FPS = 30.0


def _get(block: object, *path: str) -> object:
    value = block
    for key in path:
        value = cast(Mapping[str, object], value).get(key) if isinstance(value, Mapping) else None
    return value


def _mm(block: object, *path: str) -> float | None:
    value = _get(block, *path)
    return float(value) if isinstance(value, int | float) and not isinstance(value, bool) else None


class PrecisionError(ValueError):
    """A reading reached the transition rule at more than the recorded 0.1 mm precision."""


def _recorded(path: str, name: str, value: float) -> float:
    """`value` unchanged if it is already at the recorded 0.1 mm; otherwise refuse loudly. Rounding each
    difference to 0.1 mm is only sound on inputs at that precision: on raw depths, round(diff, 1) <= 0 would
    let up to 0.049 mm through."""
    if value != round(value, PRECISION_DP):
        raise PrecisionError(
            f"{path}: {name} {value!r} mm is not at the recorded 0.1 mm; the transition rule "
            "compares recorded readings only"
        )
    return value


def transition_failures(
    arms: Mapping[str, object],
    bound: Callable[[str], float],
    skip_blend: Sequence[str] = (),
    findings: Mapping[str, float] | None = None,
) -> list[str]:
    """The transition rule (module docstring): per transition, arm and kind, the recorded reading
    (`arms.<transition>.sides.<Side>.<kind>_mm`) is at most `bound(<kind>_key)`. A transition missing from the
    block fails ("no measurement"). `findings` (`arms.<transition>.<Side>.<kind>_mm` -> recorded mm) excuses a
    failing reading up to its recorded value + 0.1 mm; a finding whose reading passes and sits more than one
    recorded step (0.1 mm) below it is stale and fails, as does one naming an arm the block does not judge."""
    excused = {
        k: v for k, v in (findings or {}).items() if k.split(".")[1:2] and k.split(".")[1] in TRANSITIONS
    }
    out: list[str] = []
    for clip in TRANSITIONS:
        sides = _get(arms, clip, "sides")
        if not isinstance(sides, Mapping) or not sides:
            out.append(f"arms.{clip}: no measurement (re-run cast.py ground)")
            continue
        per_side = cast(Mapping[str, object], sides)
        skip = skip_blend if clip == "blend" else ()
        for side in sorted(per_side):
            if side in skip:
                continue
            for kind in KINDS:
                path = f"arms.{clip}.{side}.{kind}_mm"
                recorded = excused.pop(path, None)
                depth = _mm(per_side, side, f"{kind}_mm")
                if depth is None:
                    out.append(f"{path}: no measurement")
                    continue
                depth = _recorded(path, "the reading", depth)
                if recorded is not None:
                    recorded = _recorded(path, "the finding", recorded)
                key = str(_get(per_side, side, f"{kind}_key") or DEFAULT_KEYS[kind])
                try:
                    allowed = bound(key)
                except KeyError:
                    out.append(f"{path}: {key!r} is not a key of the tolerance file")
                    continue
                if round(depth - allowed, PRECISION_DP) <= 0.0:
                    if recorded is not None and round(recorded - depth, PRECISION_DP) > STALE_STEP_MM:
                        out.append(
                            f"{path}: stale finding ({recorded} mm recorded, now {depth} mm within {key}'s "
                            f"{allowed:g} mm); remove it from ground_findings.json"
                        )
                    continue
                if recorded is not None and round(depth - recorded, PRECISION_DP) <= FINDING_SLACK_MM:
                    continue
                out.append(
                    f"transition {clip} {side} {kind}_mm: {depth} mm inside the body (the {key} bound of "
                    f"{allowed:g} mm)"
                )
    out += [f"{path}: a finding names a reading the block does not have" for path in sorted(excused)]
    return out


def switch_window_failures(
    switch: Mapping[str, object] | None, table: Mapping[str, object], max_deg_per_s: float
) -> list[str]:
    """The switch dump covers the rate limiter's settle time (PR S26-ad §2.5, R2): every step is dumped for at
    least as many frames as the limiter needs to reach any target the table can ask for from 0 (the largest θ
    of any clip over `max_deg_per_s`, in frames, + 1), so no lagging frame is left unjudged."""
    if not isinstance(switch, Mapping):
        return ["switch: no switch dump (is pose_sheet.gd current?)"]
    clips = cast(Mapping[str, Mapping[str, object]], table.get("clips", {}))
    rows = [
        r
        for block in clips.values()
        for r in cast(Mapping[str, Mapping[str, list[float]]], block["arms"]).values()
    ]
    top = max((max(r["theta_deg"]) for r in rows), default=0.0)
    need = int(math.ceil(top / max(max_deg_per_s, 1e-6) * FPS)) + 1
    window = int(cast(int, switch.get("window", 0)))
    if window < need:
        return [
            f"switch: each step is dumped for {window} frames, under the {need} the rate limiter "
            f"needs to settle from 0 to {top:.1f} deg at {max_deg_per_s:g} deg/s"
        ]
    return []


def arm_rate(repo_root: Path) -> float:
    """`max_arm_deg_per_s`, resolved by reference as the client resolves it (`arm_clearance.json`)."""
    assets = repo_root / "clients/3d-spike/assets/characters"
    ref = json.loads((assets / "arm_clearance.json").read_text())["tunables"]["max_arm_deg_per_s"][
        "reference"
    ]
    source = json.loads((assets / str(ref["file"]).removeprefix("res://assets/characters/")).read_text())
    return float(source["tunables"][str(ref["key"])]["value"])


CLIP_TAGS = (("Stand", "stand", "stand_clip"), ("Walk", "walk", "walk_clip"), ("Jog_Fwd", "jog", "jog_clip"))


def drawn_failures(
    row: dict[str, object], on: object, off: object, table: Mapping[str, object], rate: float
) -> list[str]:
    """AC-2 and AC-5 per clip (the Stand loop, the walk and jog cycles) and AC-5(a) over the transitions, for
    one body's drawn and asset-only dumps; recorded in the row as `arms_drawn`. Returns the failures."""
    from mwcast import arm_drawn

    clips = cast(Mapping[str, Mapping[str, object]], table["clips"])
    drawn: dict[str, object] = {}
    failed: list[str] = []
    for clip, tag, key in CLIP_TAGS:
        positions = cast(list[float], cast(dict[str, object], row[key])["positions_s"])
        reports = arm_drawn.compare(on, off, clips[clip], positions, rate, tag=tag)
        drawn[tag] = {r.side: {k: v for k, v in r.__dict__.items() if k != "side"} for r in reports}
        failed += [f"{tag}: {f}" for r in reports for f in r.failures]
    tracks = {
        "blend": cast(list[Mapping[str, object]], cast(dict[str, object], row["blend_track"])["track"]),
        "switch": cast(list[Mapping[str, object]], cast(dict[str, object], row["switch"])["track"]),
    }
    identity = arm_drawn.transition_identity(on, off, clips, tracks, rate)
    drawn["transitions"] = {r.side: {k: v for k, v in r.__dict__.items() if k != "side"} for r in identity}
    failed += [f for r in identity for f in r.failures]
    failed += switch_window_failures(cast(Mapping[str, object], row.get("switch")), table, rate)
    row["arms_drawn"] = drawn
    return failed


def add_asset_reading(
    repo_root: Path,
    out: Path,
    chosen: Sequence[Body],
    environ: Mapping[str, str],
    report: Mapping[str, object],
    plants: Plants | None = None,
    keep_dumps: bool = False,
) -> None:
    """The asset-only reading beside the drawn one (PR S26-ac §4.5, Q-ac-1): the same probe with the arm
    clearance off, into `<out>/asset`; each body's G-9w arms block from it is recorded as `arms_asset`, never
    judged. The drawn run's dumps (`<out>/dumps`, kept by the caller) and the asset run's are then compared
    (`drawn_failures`); a failure fails the body. Both dumps are deleted afterwards unless `keep_dumps`."""
    from mwcast import ground
    from mwcast.frames import read

    asset = ground.run(
        repo_root, out / "asset", chosen, environ, plants=plants, arm_clearance="off", keep_dumps=True
    )
    rows = {str(r["id"]): r for r in cast(list[dict[str, object]], asset["bodies"])}
    rate = arm_rate(repo_root)
    for row in cast(list[dict[str, object]], report["bodies"]):
        found = rows.get(str(row["id"]))
        row["arms_asset"] = found.get("arms") if found is not None else None
        on, off = out / "dumps" / f"{row['id']}.mwcf", out / "asset" / "dumps" / f"{row['id']}.mwcf"
        table_path = repo_root / TABLES / f"{row['id']}.json"
        if on.is_file() and off.is_file() and table_path.is_file():
            failed = drawn_failures(row, read(on), read(off), json.loads(table_path.read_text()), rate)
            if failed:
                row["reasons"] = [*cast(list[str], row.get("reasons", [])), *failed]
                row["pass"] = False
        if not keep_dumps:
            on.unlink(missing_ok=True)
            off.unlink(missing_ok=True)
