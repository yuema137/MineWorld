"""`cast.py arm-bake`: the arm-clearance tables of every body the 3D client draws, one block per locomotion
clip (PR S26-ac revision 5, §9a; PR S26-ad §2.2, table format 2; PIPELINE.md §15.5).

Per batch of bodies it runs the ground probe with the arm clearance off and every Stand frame dumped full
(`ground.run(arm_clearance="off", stand_full=True, judge=False)`; the walk and jog cycles are always dumped
full), bakes each body's dump once per clip (`arm_bake.bake`: `Stand`, `Walk`, `Jog_Fwd`), and writes one
table per body: `<out>/tables/<id>.json`, and with `--write` into
`clients/3d-spike/assets/characters/arm_clearance/`.
A table carries, per clip, the recording's hash (the client refuses a table baked from another recording), the
recording file's content hash (CC-15 checks it), one row per clip frame per arm and every unreached frame; per
body, the plant it was baked under, the body's rest hips height, its input files' content hashes and their
combined hash (`scripts/check_cast.py` verifies them). A planted run is never written to the client. Dumps are
deleted per batch (a full-Stand dump is about 0.3 GB) unless kept.

The strap grip's arm (a reference body's index `grip`) is skipped in `Stand` only: the hand lets go of the
strap by half walking pace (`Posture.grip_weight`), so it is baked in `Walk` and `Jog_Fwd` like any arm
(PR S26-ad §2.4).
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

FORMAT = 2
# Rounds of the bake on the drawn pose (§9a.2, PR S26-ac C2 finding): the first round models the arm chain's
# turn alone, but the client's skinning also carries the body's own vertices that are partly weighted to the
# arm (the flank, a fused hand-to-thigh skin), so each later round solves the remaining clearance on the pose
# drawn with the previous round's table, until a round adds nothing beyond the search's resolution. The
# increments shrink by about 4x a round (measured on all 22 bodies, 2026-12-09: round 2 up to 3.3 deg, round 3
# up to 0.9 deg).
ROUNDS = 6
ABOUT = (
    "Derived data, never edited by hand: per locomotion clip (Stand, Walk, Jog_Fwd) and per clip frame, each "
    "arm's shoulder abduction (degrees) and outward wrist offset (metres) that clear the body core by the "
    "contact tolerance (PR S26-ac revision 5, PR S26-ad; tools/character_pipeline/cast.py arm-bake). Re-bake "
    "when an input changes: scripts/check_cast.py fails a stale table, and the client refuses a table from "
    "another recording."
)

Clips = Mapping[str, Mapping[str, object]]


class ArmTableError(Exception):
    """A body could not be baked, or a planted table was asked to be written."""


def skips(body: ground.Body) -> dict[str, list[str]]:
    """Per clip, the arms the bake leaves alone: the strap grip's, in `Stand` only (module docstring)."""
    return {clip: ([body.grip] if body.grip and clip == "Stand" else []) for clip in arm_bake.CLIPS}


def table(
    repo_root: Path,
    body: ground.Body,
    row: Mapping[str, object],
    baked: Clips,
    plant_deg: float,
    clearance_mm: float,
) -> dict[str, object]:
    """The table file of one body: its identity and inputs first, then one block per clip."""
    scene = _scene(repo_root, body)
    files = arm_bake.inputs(repo_root, scene)
    clips: dict[str, object] = {}
    for clip, block in baked.items():
        source = arm_bake.CLIPS[clip][2]
        clips[clip] = {"source": source, "source_sha256": files[source], **block}
    return {
        "format": FORMAT,
        "body": body.id,
        "about": ABOUT,
        "plant_arm_adduct_deg": plant_deg,
        "hips_m": row.get("rest_hips_m"),
        "clearance_mm": clearance_mm,
        "inputs": files,
        "inputs_sha256": arm_bake.inputs_sha256(files),
        "measured_by": (
            "tools/character_pipeline/cast.py arm-bake (pose_sheet.gd --ground-only --arm-clearance off "
            f"--stand-full, mwcast/arm_bake.py, Godot {row.get('godot', '')})"
        ),
        "clips": clips,
    }


def _bake_round(
    repo_root: Path,
    run_dir: Path,
    group: Sequence[ground.Body],
    report: Mapping[str, object],
    tol: Tolerances,
    plant_deg: float,
    keep_dumps: bool,
) -> dict[str, dict[str, object]]:
    """One round: every body of the batch baked from its dump in parallel, one process per body (its three
    clips in turn)."""
    rows = {str(r["id"]): r for r in cast(list[dict[str, object]], report["bodies"])}
    jobs: list[tuple[ground.Body, dict[str, object], Path]] = []
    for body in group:
        row = {**rows[body.id], "godot": report.get("godot", "")}
        dump = run_dir / "dumps" / f"{body.id}.mwcf"
        print(f"arm-bake: {body.id}: baking {dump.name} (skipping {skips(body)})", flush=True)
        jobs.append((body, row, dump))
    out: dict[str, dict[str, object]] = {}
    c_mm = round(arm_bake.clearance_m(tol) * 1000.0, 3)
    with ProcessPoolExecutor(max_workers=max(1, len(jobs))) as pool:
        futures = [
            pool.submit(_bake_one, body.id, str(dump), _clip_blocks(row), skips(body), tol)
            for body, row, dump in jobs
        ]
        for (body, row, dump), future in zip(jobs, futures, strict=True):
            out[body.id] = table(repo_root, body, row, future.result(), plant_deg, c_mm)
            if not keep_dumps:
                dump.unlink(missing_ok=True)
    if not keep_dumps:
        shutil.rmtree(run_dir / ".project", ignore_errors=True)
    return out


def _clip_blocks(row: Mapping[str, object]) -> dict[str, Mapping[str, object]]:
    """The ground row's block for every baked clip (`stand_clip`, `walk_clip`, `jog_clip`)."""
    out: dict[str, Mapping[str, object]] = {}
    for clip, (_tag, key, _source) in arm_bake.CLIPS.items():
        block = row.get(key)
        if not isinstance(block, Mapping):
            raise ArmTableError(f"{row.get('id')}: the probe reported no {key} (is pose_sheet.gd current?)")
        out[clip] = cast(Mapping[str, object], block)
    return out


def _clips(t: Mapping[str, object]) -> Clips:
    return cast(Clips, t["clips"])


def _adds(t: Mapping[str, object]) -> bool:
    """Whether a round's table adds a correction beyond the search's own resolution (`THETA_TOL_DEG`,
    `SHIFT_TOL_M`; a frame the round finds just short of clear by less than that is settled), or reports an
    unreached frame, in any clip."""
    for block in _clips(t).values():
        arms = cast(Mapping[str, Mapping[str, list[float]]], block["arms"])
        if any(v > arm_bake.THETA_TOL_DEG for rows in arms.values() for v in rows["theta_deg"]):
            return True
        if any(v > arm_bake.SHIFT_TOL_M for rows in arms.values() for v in rows["shift_m"]):
            return True
        if cast(list[str], block["unreached"]):
            return True
    return False


def _combined(base: Mapping[str, object], added: Mapping[str, object]) -> dict[str, object]:
    """A later round's table on top of the earlier one, clip by clip: the abduction about the same axis
    through the same shoulder, and the lateral offset along the same axis, add frame by frame. The later
    round's unreached frames are the ones that remain."""
    clips: dict[str, object] = {}
    for clip, block in _clips(added).items():
        arms_a = cast(Mapping[str, Mapping[str, list[float]]], _clips(base)[clip]["arms"])
        arms_b = cast(Mapping[str, Mapping[str, list[float]]], block["arms"])
        arms = {
            side: {
                key: [round(x + y, 4) for x, y in zip(arms_a[side][key], arms_b[side][key], strict=True)]
                for key in ("theta_deg", "shift_m")
            }
            for side in arms_a
        }
        clips[clip] = {**block, "arms": arms}
    return {**added, "clips": clips}


def _bake_one(
    body: str,
    dump: str,
    blocks: Mapping[str, Mapping[str, object]],
    skip: Mapping[str, Sequence[str]],
    tol: Tolerances,
) -> dict[str, dict[str, object]]:
    """One body's bake in a worker process, every clip (module docstring)."""
    from mwcast.frames import read

    frames = read(Path(dump))
    return {
        clip: arm_bake.bake(frames, blocks[clip], skip[clip], tol, progress=_progress(body, clip), tag=tag)
        for clip, (tag, _key, _source) in arm_bake.CLIPS.items()
    }


def _progress(body: str, clip: str) -> Callable[[int, Mapping[str, arm_bake.ArmFrame]], None]:
    """A line every 50 dumped frames: where the bake is and the last frame's angles."""

    def show(k: int, solved: Mapping[str, arm_bake.ArmFrame]) -> None:
        if k % 50 == 0:
            angles = ", ".join(f"{side} {a.theta_deg:.1f}°" for side, a in solved.items())
            print(f"arm-bake: {body}: {clip} frame {k}: {angles}", flush=True)

    return show


def _scene(repo_root: Path, body: ground.Body) -> str:
    if body.manifest is not None:
        return str(json.loads(body.manifest.read_text())["scene"])
    index = json.loads((repo_root / "clients/3d-spike" / ground.INDEX).read_text())
    return str(index["characters"][body.id]["scene"])


def unreached(t: Mapping[str, object]) -> list[str]:
    """Every unreached arm-frame of a table, named by its clip."""
    return [f"{clip}: {u}" for clip, block in _clips(t).items() for u in cast(list[str], block["unreached"])]


def summary(tables: Sequence[Mapping[str, object]]) -> str:
    """One line per body, clip and arm: θ min / mean / max, the largest offset, and the unreached count."""
    lines = [
        f"{'body':<18}{'clip':<9}{'arm':<7}{'θ min':>7}{'mean':>7}{'max':>7}{'s max mm':>10}{'unreached':>11}"
    ]
    for t in tables:
        for clip, block in _clips(t).items():
            arms = cast(Mapping[str, Mapping[str, list[float]]], block["arms"])
            missed = cast(list[str], block["unreached"])
            for side, rows in arms.items():
                th = rows["theta_deg"]
                lines.append(
                    f"{t['body']!s:<18}{clip:<9}{side:<7}{min(th):>7.1f}{sum(th) / len(th):>7.1f}"
                    f"{max(th):>7.1f}{max(rows['shift_m']) * 1000:>10.1f}"
                    f"{sum(1 for u in missed if u.startswith(side)):>11}"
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
    from_tables: Path | None = None,
) -> list[dict[str, object]]:
    """Bake every chosen body, `batch` bodies per probe run, in rounds (module docstring): round 1 on the
    asset as drawn, each later round on the pose drawn with the previous round's tables, until a round adds
    nothing in any clip."""
    if write and plant_deg:
        raise ArmTableError(f"a planted bake (adduction {plant_deg} degrees) is never written to the client")
    tol = Tolerances.load(repo_root / ground.TOLERANCES)
    (out / "tables").mkdir(parents=True, exist_ok=True)
    plants = ground.Plants(arm_adduct_deg=plant_deg)
    tables: list[dict[str, object]] = []
    for start in range(0, len(chosen), max(1, batch)):
        group = list(chosen[start : start + max(1, batch)])
        current: dict[str, dict[str, object]] = {}
        first = 1
        if from_tables is not None:
            # resume: the given tables are round 1's (a finished bake's), and the rounds go on from them
            current = {b.id: json.loads((from_tables / f"{b.id}.json").read_text()) for b in group}
            for t in current.values():  # a resumed bake's "not settled" note is the rounds', not a frame's
                for block in _clips(t).values():
                    notes = cast(list[str], block["unreached"])
                    notes[:] = [u for u in notes if not u.startswith("not settled")]
            seed = out / f"tables-{start // max(1, batch):02d}-r1"
            seed.mkdir(parents=True, exist_ok=True)
            for body_id, t in current.items():
                (seed / f"{body_id}.json").write_text(json.dumps(t, indent=1) + "\n")
            first = 2
        for round_ in range(first, ROUNDS + 1):
            run_dir = out / f"probe-{start // max(1, batch):02d}-r{round_}"
            previous = out / f"tables-{start // max(1, batch):02d}-r{round_ - 1}"
            report = ground.run(
                repo_root,
                run_dir,
                group,
                environ,
                plants=plants,
                keep_dumps=True,
                tolerances=tol,
                arm_clearance="off" if round_ == 1 else "on",
                stand_full=True,
                judge=False,
                tables=None if round_ == 1 else previous,
            )
            added = _bake_round(repo_root, run_dir, group, report, tol, plant_deg, keep_dumps)
            current = added if round_ == 1 else {b.id: _combined(current[b.id], added[b.id]) for b in group}
            done = all(not _adds(added[b.id]) for b in group)
            print(f"arm-bake: round {round_}: {'nothing added' if done else 'added corrections'}", flush=True)
            if done:
                break
            here = out / f"tables-{start // max(1, batch):02d}-r{round_}"
            here.mkdir(parents=True, exist_ok=True)
            for body_id, t in current.items():
                (here / f"{body_id}.json").write_text(json.dumps(t, indent=1) + "\n")
        else:
            for t in current.values():
                for block in _clips(t).values():
                    cast(list[str], block["unreached"]).append(f"not settled after {ROUNDS} rounds")
        for body in group:
            t = current[body.id]
            (out / "tables" / f"{body.id}.json").write_text(json.dumps(t, indent=1) + "\n")
            tables.append(t)
    if write:
        dest = repo_root / arm_bake.TABLES
        dest.mkdir(parents=True, exist_ok=True)
        for t in tables:
            shutil.copy2(out / "tables" / f"{t['body']}.json", dest / f"{t['body']}.json")
    return tables
