"""The arm tables' record path beside the ground probe (PR S26-ac §4.5, §9a.3; PIPELINE.md §15.5).

- `add_asset_reading`: the same probe with the arm clearance off, recorded as `arms_asset` (never
  judged); the drawn and asset-only dumps compared frame by frame (`arm_drawn.compare`: AC-2's forward
  escape, AC-5's idle and jitter), recorded as `arms_drawn`; and each arm's cross-fade judged (AC-11).
- `blend_failures`: AC-11 on the recorded numbers. `cast.py ground` calls it raw, like every gate it
  runs; `scripts/check_cast.py` CC-10 calls it on the committed blocks with `ground_findings.json`,
  which can excuse a reading up to its recorded value (operator ruling 2026-12-09, Grace's right arm).

The rule reads the recorded `arms` blocks only; nothing here needs numpy, so the checker imports it.
"""

from __future__ import annotations

import json
from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import TYPE_CHECKING, cast

if TYPE_CHECKING:
    from mwcast.ground import Body, Plants

BLEND_SLACK_MM = 0.1  # AC-11 (operator 2026-12-09): the correction may not deepen a fade by more than this
# G-9w records every arm reading rounded to 0.1 mm (`gait._r`), so AC-11 compares at that precision: each
# difference is rounded to 0.1 mm before it meets a slack, and a float sum (0.7 + 0.1 < 0.8) never decides.
PRECISION_DP = 1
# A finding is stale only once its reading is clear of it by more than one recorded step (0.1 mm). A raw
# depth at a rounding edge reads one step either way from run to run (Grace's right arm: raw 41.950 mm,
# recorded 41.9 or 42.0; PR S26-ac §10, condition C2-1), and the finding must not flip between excused and
# stale on that.
STALE_STEP_MM = 0.1
FINDING_SLACK_MM = 0.1  # a recorded finding excuses its reading up to its value + this (CC-9/CC-10's slack)
BLEND_ENDS = ("stand", "walk")
KINDS = ("limb_mm", "hand_mm")
TABLES = Path("clients/3d-spike/assets/characters/arm_clearance")


def _mm(block: object, *path: str) -> float | None:
    value = block
    for key in path:
        value = cast(Mapping[str, object], value).get(key) if isinstance(value, Mapping) else None
    return float(value) if isinstance(value, int | float) and not isinstance(value, bool) else None


class PrecisionError(ValueError):
    """A reading reached AC-11 at more than the recorded 0.1 mm precision."""


def _recorded(path: str, name: str, value: float) -> float:
    """`value` unchanged if it is already at the recorded 0.1 mm; otherwise refuse loudly. Rounding each
    difference to 0.1 mm is only sound on inputs at that precision: on raw depths, round(diff, 1) <= 0.1
    would let up to 0.149 mm through."""
    if value != round(value, PRECISION_DP):
        raise PrecisionError(
            f"{path}: {name} {value!r} mm is not at the recorded 0.1 mm; "
            "AC-11 compares recorded readings only"
        )
    return value


def blend_failures(
    arms: Mapping[str, object],
    asset: Mapping[str, object] | None,
    skip: Sequence[str] = (),
    findings: Mapping[str, float] | None = None,
) -> list[str]:
    """AC-11 (PR S26-ac §9a.3, revised by the operator 2026-12-09): over the cross-fade out of Stand and back,
    each arm's reading (limb, hand) is no deeper than the larger of the worse of its two drawn ends (the drawn
    Stand and the walk) and the asset-only fade, + 0.1 mm. So the correction never makes a fade worse than the
    uncorrected fade, nor worse than either end. Judged per arm (`sides`), without the arms in `skip` (the
    strap grip, excluded as from AC-1). A dump without the cross-fade, or a run without the asset-only
    reading, is not judged by it.

    `findings` (`arms.blend.<Side>.<kind>_mm` -> recorded mm) excuses a failing reading up to its
    recorded value + 0.1 mm. A finding whose reading passes and sits more than one recorded step (0.1 mm)
    below it is stale and fails, as does one naming an arm the block does not judge."""
    excused = {k: v for k, v in (findings or {}).items() if k.startswith("arms.blend.")}
    sides = _mm_sides(arms)
    out: list[str] = []
    if sides is None or asset is None:
        return [f"{path}: a finding names a reading the block does not have" for path in sorted(excused)]
    for side in sorted(sides):
        if side in skip:
            continue
        for kind in KINDS:
            path = f"arms.blend.{side}.{kind}"
            recorded = excused.pop(path, None)
            depth = _mm(arms, "blend", "sides", side, kind)
            ends = [_mm(arms, clip, "sides", side, kind) for clip in BLEND_ENDS]
            fade = _mm(asset, "blend", "sides", side, kind)
            if depth is None or fade is None or any(e is None for e in ends):
                if recorded is not None:
                    out.append(f"{path}: a finding names a reading the block does not have")
                continue
            depth = _recorded(path, "the cross-fade", depth)
            fade = _recorded(path, "the asset-only fade", fade)
            ends = [
                _recorded(path, f"the {c} end", cast(float, e)) for c, e in zip(BLEND_ENDS, ends, strict=True)
            ]
            if recorded is not None:
                recorded = _recorded(path, "the finding", recorded)
            allowed = max(*ends, fade)
            if round(depth - allowed, PRECISION_DP) <= BLEND_SLACK_MM:
                if recorded is not None and round(recorded - depth, PRECISION_DP) > STALE_STEP_MM:
                    out.append(
                        f"{path}: stale finding ({recorded} mm recorded, now {depth} mm within AC-11's "
                        f"{allowed} mm); remove it from ground_findings.json"
                    )
                continue
            if recorded is not None and round(depth - recorded, PRECISION_DP) <= FINDING_SLACK_MM:
                continue
            out.append(
                f"AC-11 blend {side} {kind}: {depth} mm, deeper than both the worse drawn end and the "
                f"asset-only fade ({allowed} mm)"
            )
    out += [f"{path}: a finding names a reading the block does not have" for path in sorted(excused)]
    return out


def _mm_sides(arms: Mapping[str, object]) -> Mapping[str, object] | None:
    blend = arms.get("blend")
    sides = cast(Mapping[str, object], blend).get("sides") if isinstance(blend, Mapping) else None
    return cast(Mapping[str, object], sides) if isinstance(sides, Mapping) else None


def arm_rate(repo_root: Path) -> float:
    """`max_arm_deg_per_s`, resolved by reference as the client resolves it (`arm_clearance.json`)."""
    assets = repo_root / "clients/3d-spike/assets/characters"
    ref = json.loads((assets / "arm_clearance.json").read_text())["tunables"]["max_arm_deg_per_s"][
        "reference"
    ]
    source = json.loads((assets / str(ref["file"]).removeprefix("res://assets/characters/")).read_text())
    return float(source["tunables"][str(ref["key"])]["value"])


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
    frame by frame (`arm_drawn.compare`), recorded as `arms_drawn`, and each arm's cross-fade is judged
    (`blend_failures`); a failure fails the body. Both dumps are deleted afterwards unless `keep_dumps`."""
    from mwcast import arm_drawn, ground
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
            positions = cast(list[float], cast(dict[str, object], row["stand_clip"])["positions_s"])
            reports = arm_drawn.compare(
                read(on), read(off), json.loads(table_path.read_text())["clips"]["Stand"], positions, rate
            )
            row["arms_drawn"] = {
                r.side: {k: v for k, v in r.__dict__.items() if k != "side"} for r in reports
            }
            failed = [f for r in reports for f in r.failures]
            grip = next((b.grip for b in chosen if b.id == str(row["id"]) and b.grip), "")
            failed += blend_failures(
                cast(Mapping[str, object], row.get("arms", {})),
                cast(Mapping[str, object], found.get("arms")) if found is not None else None,
                [grip] if grip else [],
            )
            if failed:
                row["reasons"] = [*cast(list[str], row.get("reasons", [])), *failed]
                row["pass"] = False
        if not keep_dumps:
            on.unlink(missing_ok=True)
            off.unlink(missing_ok=True)
