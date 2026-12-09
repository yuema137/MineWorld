"""`cast.py arm-bake`: the standing arm-clearance tables of every body the 3D client draws (PR S26-ac revision
5, §9a; PIPELINE.md §15.5).

Per batch of bodies it runs the ground probe with the arm clearance off and every Stand frame dumped full
(`ground.run(arm_clearance="off", stand_full=True, judge=False)`), bakes each body's dump (`arm_bake.bake`),
and writes one table per body: `<out>/tables/<id>.json`, and with `--write` into
`clients/3d-spike/assets/characters/arm_clearance/`. A table carries the recording's hash (the client refuses
a table baked from another Stand), the plant it was baked under, the body's rest hips height, its input files'
content hashes and their combined hash (`scripts/check_cast.py` verifies them), and every unreached frame. A
planted run is never written to the client. Dumps are deleted per batch (a full-Stand dump is about 0.3 GB)
unless kept.
"""

from __future__ import annotations

import json
import shutil
from collections.abc import Callable, Mapping, Sequence
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
from typing import cast

from mwcast import arm_bake, ground
from mwcast.tolerances import Tolerances

FORMAT = 1
ABOUT = (
    "Derived data, never edited by hand: per Stand clip frame, each arm's shoulder abduction (degrees) "
    "and outward wrist offset (metres) that clear the body core by the contact tolerance (PR S26-ac "
    "revision 5; tools/character_pipeline/cast.py arm-bake). Re-bake when an input changes: "
    "scripts/check_cast.py fails a stale table, and the client refuses a table from another Stand recording."
)


class ArmTableError(Exception):
    """A body could not be baked, or a planted table was asked to be written."""


def table(
    repo_root: Path,
    body: ground.Body,
    row: Mapping[str, object],
    baked: Mapping[str, object],
    plant_deg: float,
) -> dict[str, object]:
    """The table file of one body: its identity and inputs first, then the baked rows."""
    clip = cast(Mapping[str, object], row["stand_clip"])
    scene = _scene(repo_root, body)
    files = arm_bake.inputs(repo_root, scene)
    return {
        "format": FORMAT,
        "body": body.id,
        "about": ABOUT,
        "stand_clip_sha256": clip["sha256"],
        "plant_arm_adduct_deg": plant_deg,
        "hips_m": row.get("rest_hips_m"),
        "inputs": files,
        "inputs_sha256": arm_bake.inputs_sha256(files),
        "measured_by": (
            "tools/character_pipeline/cast.py arm-bake (pose_sheet.gd --ground-only --arm-clearance off "
            f"--stand-full, mwcast/arm_bake.py, Godot {row.get('godot', '')})"
        ),
        **baked,
    }


def _bake_one(
    body: str, dump: str, stand_clip: Mapping[str, object], skip: Sequence[str], tol: Tolerances
) -> dict[str, object]:
    """One body's bake in a worker process (module docstring)."""
    from mwcast.frames import read

    return arm_bake.bake(read(Path(dump)), stand_clip, skip, tol, progress=_progress(body))


def _progress(body: str) -> Callable[[int, Mapping[str, arm_bake.ArmFrame]], None]:
    """A line every 50 dumped frames: where the bake is and the last frame's angles."""

    def show(k: int, solved: Mapping[str, arm_bake.ArmFrame]) -> None:
        if k % 50 == 0:
            angles = ", ".join(f"{side} {a.theta_deg:.1f}°" for side, a in solved.items())
            print(f"arm-bake: {body}: frame {k}: {angles}", flush=True)

    return show


def _scene(repo_root: Path, body: ground.Body) -> str:
    if body.manifest is not None:
        return str(json.loads(body.manifest.read_text())["scene"])
    index = json.loads((repo_root / "clients/3d-spike" / ground.INDEX).read_text())
    return str(index["characters"][body.id]["scene"])


def summary(tables: Sequence[Mapping[str, object]]) -> str:
    """One line per body and arm: θ min / mean / max, the largest offset, and the unreached count."""
    lines = [f"{'body':<18}{'arm':<7}{'θ min':>7}{'mean':>7}{'max':>7}{'s max mm':>10}{'unreached':>11}"]
    for t in tables:
        arms = cast(Mapping[str, Mapping[str, list[float]]], t["arms"])
        unreached = cast(list[str], t["unreached"])
        for side, rows in arms.items():
            th = rows["theta_deg"]
            lines.append(
                f"{t['body']!s:<18}{side:<7}{min(th):>7.1f}{sum(th) / len(th):>7.1f}{max(th):>7.1f}"
                f"{max(rows['shift_m']) * 1000:>10.1f}{sum(1 for u in unreached if u.startswith(side)):>11}"
            )
    return "\n".join(lines)


def run(
    repo_root: Path,
    out: Path,
    chosen: Sequence[ground.Body],
    environ: Mapping[str, str],
    *,
    batch: int = 2,
    plant_deg: float = 0.0,
    write: bool = False,
    keep_dumps: bool = False,
) -> list[dict[str, object]]:
    """Bake every chosen body, `batch` bodies per probe run (module docstring)."""

    if write and plant_deg:
        raise ArmTableError(f"a planted bake (adduction {plant_deg} degrees) is never written to the client")
    tol = Tolerances.load(repo_root / ground.TOLERANCES)
    (out / "tables").mkdir(parents=True, exist_ok=True)
    plants = ground.Plants(arm_adduct_deg=plant_deg)
    tables: list[dict[str, object]] = []
    for start in range(0, len(chosen), max(1, batch)):
        group = list(chosen[start : start + max(1, batch)])
        run_dir = out / f"probe-{start // max(1, batch):02d}"
        report = ground.run(
            repo_root,
            run_dir,
            group,
            environ,
            plants=plants,
            keep_dumps=True,
            tolerances=tol,
            arm_clearance="off",
            stand_full=True,
            judge=False,
        )
        rows = {str(r["id"]): r for r in cast(list[dict[str, object]], report["bodies"])}
        # the batch's bodies are baked in parallel, one process each (the probe's dumps are independent)
        jobs: list[tuple[ground.Body, dict[str, object], Path, list[str]]] = []
        for body in group:
            row = {**rows[body.id], "godot": report.get("godot", "")}
            dump = run_dir / "dumps" / f"{body.id}.mwcf"
            skip = [body.grip] if body.grip else []
            print(f"arm-bake: {body.id}: baking {dump.name} (skipping {skip or 'no arm'})", flush=True)
            jobs.append((body, row, dump, skip))
        with ProcessPoolExecutor(max_workers=max(1, len(jobs))) as pool:
            futures = [
                pool.submit(
                    _bake_one, body.id, str(dump), cast(Mapping[str, object], row["stand_clip"]), skip, tol
                )
                for body, row, dump, skip in jobs
            ]
            for (body, row, dump, _skip), future in zip(jobs, futures, strict=True):
                t = table(repo_root, body, row, future.result(), plant_deg)
                (out / "tables" / f"{body.id}.json").write_text(json.dumps(t, indent=1) + "\n")
                tables.append(t)
                if not keep_dumps:
                    dump.unlink(missing_ok=True)
        if not keep_dumps:
            shutil.rmtree(run_dir / ".project", ignore_errors=True)
    if write:
        dest = repo_root / arm_bake.TABLES
        dest.mkdir(parents=True, exist_ok=True)
        for t in tables:
            shutil.copy2(out / "tables" / f"{t['body']}.json", dest / f"{t['body']}.json")
    return tables
