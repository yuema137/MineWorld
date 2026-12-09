"""The ground contact probe over every body the 3D client draws (PIPELINE.md §15.1).

Stages one scratch Godot project that holds the client's body code, clips, the protagonist and every
committed cast body at its own `res://` path (never importing in `clients/3d-spike`), runs
`godot/pose_sheet.gd --ground-only --dump-frames` headless at a fixed frame rate, and reads back, per body,
Godot's diagnosis and the dump of every frame it skinned: rest, the `Stand` loop, and every frame of one
`Walk` and one `Jog_Fwd` cycle. Python decides (S36-P2): G-4w per foot and frame, G-9w per full rest, stand,
walk and jog frame (`mwcast/gait.py`; rest and stand judged, walk and jog recorded, PR S36-CC10), every bound
from `contact_tolerances.json`. `--write` records each block in the
body's manifest (`character.yaml`) or, for the reference body, in the client's resource index, where
`scripts/check_cast.py` (CC-9) re-judges every body from the recorded numbers and the tolerance file's hash.

numpy and libigl are imported inside `measure`, not at the top: `cast.py`'s stdlib-only subcommands import
this module too.
"""

from __future__ import annotations

import importlib.util
import json
import shutil
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from mwcast import pose_sheet
from mwcast.tolerances import Tolerances

PACK_CAST = Path("presentation/mineworld-default/3D/characters/cast")
CLIENT_CAST = Path("assets/characters/cast")
INDEX = CLIENT_CAST / "index.json"
TOLERANCES = "tools/character_pipeline/contact_tolerances.json"
# The fields of a ground block that are recorded; the rest of the probe's output is diagnosis.
RECORDED = (
    "rest_mm",
    "stand",
    "walk",
    "jog",
    "worst_sink_mm",
    "worst_float_mm",
    "feet",
    "shin_sink_mm",
    "arms",
    "arms_asset",
    "ground_contact_lift_mm",
    "gates",
    "pass",
    "tolerances_sha256",
    "neck",
)
# The numbers both Godot's diagnosis and the dump give; they agree within 0.1 mm (S36-P2 commit 1).
AGREE = (
    ("rest_mm",),
    ("stand", "min_mm"),
    ("stand", "max_mm"),
    ("walk", "min_mm"),
    ("walk", "frame_low_max_mm"),
    ("jog", "min_mm"),
)
CLIPS = ("stand", "walk", "jog")
# The one command that reproduces the recorded blocks (PIPELINE.md §15.1; issue #704): the repository's uv
# environment holds the contact libraries G-9w judges with (`pyproject.toml` dev group, DEP-142).
COMMAND = "uv run --locked python tools/character_pipeline/cast.py ground --out <dir>"
# module -> distribution: what `measure` imports to judge (numpy for G-4w, libigl for G-9w).
NEEDED = {"numpy": "numpy", "igl": "libigl"}
# What says the Stand loop played (filters, not bounds; PR #738 review, measured through the real probe):
# - some bone's pose changed at least this much over the loop from its first frame (a frozen body reads about
#   0; the turn from the global rest cannot tell, an unanimated body reads 71° from it). Measured on the
#   100STYLE `Neutral` idle (2026-12-06): animated 4.66-4.87°, frozen 0.06°. A change of Stand clip must
#   re-measure both before this value is kept, since a stiller idle could read under it;
STAND_CHANGE_DEG = 1.0
# - the Stand clip's playback advanced at least this share of the clip, forward steps only (an animated body
#   reads 1.000 of it, a frozen tree 0.0);
STAND_ADVANCE_SHARE = 0.9
# - and no run of frames longer than this went without advancing (a clip that plays, then stops).
STAND_STALL_S = 1.0
# A probe log line that means the scratch project did not build the client as the client builds it: a
# script that did not parse or load, or a call into one that did not. The numbers it dumps describe a
# broken build (issue #704: every body unanimated and unlifted), so the run is refused, not judged.
# AC-11's slack over the worse end of the cross-fade: the recorded readings' own rounding (0.1 mm).
BLEND_SLACK_MM = 0.1
BROKEN_BUILD = (
    "SCRIPT ERROR:",
    "Failed to load script",
    "Failed loading resource",
    "Resource file not found",
    "Cannot open file",
)


class GroundError(Exception):
    """A body cannot be staged, Godot is missing, the run wrote no measurement, the probe's build broke,
    or the contact libraries are missing."""


def require_judge() -> None:
    """Refuse before Godot runs when the interpreter cannot judge: without libigl every G-9w frame
    "cannot look", and the arms block comes back empty (issue #704)."""
    missing = [dist for module, dist in NEEDED.items() if importlib.util.find_spec(module) is None]
    if missing:
        raise GroundError(
            f"this interpreter lacks {', '.join(missing)}, which the gates judge with; run `{COMMAND}` "
            "from the repository root (PIPELINE.md §15.1)"
        )


def broken_build(log: str) -> list[str]:
    """The probe log's lines that mean the scratch project's scripts did not build (`BROKEN_BUILD`)."""
    return [line.strip() for line in log.splitlines() if any(mark in line for mark in BROKEN_BUILD)]


def import_errors(log: str) -> list[str]:
    """The import log's `ERROR:` lines: an asset the scratch project could not import."""
    return [line.strip() for line in log.splitlines() if "ERROR:" in line]


def unmeasured(report: Mapping[str, object], chosen: Sequence[Body]) -> list[str]:
    """The positive check, whatever Godot printed: every body asked for has a row with numeric rest and Stand
    readings, and its Stand loop played. "Played" is the probe's own `stand_motion` (`pose_sheet.gd`): the
    Stand clip's position could be read (`Human.stand_clip_position`, which follows the client's tree layout),
    some bone's pose changed at least `STAND_CHANGE_DEG` over the loop, the clip advanced at least
    `STAND_ADVANCE_SHARE` of its length in forward steps, and it never stalled longer than `STAND_STALL_S`.
    The lowest point alone cannot say: a body standing still on the floor reads the same at rest and through
    the loop (hugo-marchetti: 0.0 mm for all three), and so does a body the probe never animated (issue #704).
    One line per failing body."""
    rows = {str(r.get("id")): r for r in cast(list[dict[str, object]], report.get("bodies", []))}
    problems: list[str] = []
    for body in chosen:
        row = rows.get(body.id)
        if row is None:
            problems.append(f"{body.id}: no row in the probe's result")
            continue
        rest, low, high = _at(row, ("rest_mm",)), _at(row, ("stand", "min_mm")), _at(row, ("stand", "max_mm"))
        if rest is None or low is None or high is None:
            problems.append(f"{body.id}: no rest or Stand reading in the probe's result")
            continue
        motion = row.get("stand_motion")
        readable = _get(motion, "position_readable")
        change = _at(row, ("stand_motion", "loop_change_deg"))
        advanced = _at(row, ("stand_motion", "clip_advanced_s"))
        length = _at(row, ("stand_motion", "clip_length_s"))
        stall = _at(row, ("stand_motion", "longest_stall_s"))
        if readable is False:
            problems.append(
                f"{body.id}: no Stand position: the probe could not read the Stand clip's playback position "
                "(Human.stand_clip_position returned no number; does it follow the client's tree layout?)"
            )
        elif readable is not True or None in (change, advanced, length, stall):
            problems.append(f"{body.id}: no Stand motion reading in the probe's result")
        else:
            change_v, advanced_v = cast(float, change), cast(float, advanced)
            length_v, stall_v = cast(float, length), cast(float, stall)
            if (
                change_v < STAND_CHANGE_DEG
                or advanced_v < STAND_ADVANCE_SHARE * length_v
                or stall_v > STAND_STALL_S
            ):
                problems.append(
                    f"{body.id}: the Stand loop did not play (the pose changed at most {change_v}° over the "
                    f"loop, the clip advanced {advanced_v} s of {length_v} s, longest stall {stall_v} s): "
                    "the body was never animated"
                )
    return problems


@dataclass(frozen=True)
class Body:
    id: str
    manifest: Path | None  # None: the reference body (the client's index names it)
    grip: str = ""  # the side a reference body's strap grip holds (its index entry's `grip`), not gated


@dataclass(frozen=True)
class Plants:
    """The generated variants of S36-P2 commit 4 (`pose_sheet.gd --plant-*`). A planted run is never
    recorded."""

    sole_offset_m: float = 0.0
    stance_lift_m: float = 0.0
    arm_adduct_deg: float = 0.0  # PR S36-CC10: both upper arms turned toward the body

    @property
    def any(self) -> bool:
        return self.sole_offset_m != 0.0 or self.stance_lift_m != 0.0 or self.arm_adduct_deg != 0.0

    def args(self) -> list[str]:
        out: list[str] = []
        if self.sole_offset_m:
            out += ["--plant-sole-offset", repr(self.sole_offset_m)]
        if self.stance_lift_m:
            out += ["--plant-stance-lift", repr(self.stance_lift_m)]
        if self.arm_adduct_deg:
            out += ["--plant-arm-adduct", repr(self.arm_adduct_deg)]
        return out


def bodies(repo_root: Path) -> list[Body]:
    """Every body the client draws: the index's reference bodies, then each manifest in the default pack."""
    found: list[Body] = []
    index = json.loads((repo_root / pose_sheet.CLIENT / INDEX).read_text())
    for character, entry in sorted(cast(dict[str, dict[str, object]], index["characters"]).items()):
        if entry.get("body") == "reference":
            found.append(Body(character, None, str(entry.get("grip") or "")))
    for manifest in sorted((repo_root / PACK_CAST).glob("*/character.yaml")):
        found.append(Body(manifest.parent.name, manifest))
    return found


def stage(repo_root: Path, project: Path, chosen: Sequence[Body]) -> None:
    """The scratch project: the pose sheet's client files, plus each cast body's directory at its own path."""
    project.mkdir(parents=True, exist_ok=True)
    client = repo_root / pose_sheet.CLIENT
    for rel in pose_sheet.COPIED:
        _copy(client / rel, project / rel)
    for body in chosen:
        if body.manifest is not None:
            scene = str(json.loads(body.manifest.read_text())["scene"]).removeprefix("res://")
            _copy(client / Path(scene).parent, project / Path(scene).parent)
    for imp in project.rglob("*.import"):
        imp.write_text(pose_sheet.clean_import(imp.read_text()))
    shutil.copy2(repo_root / "tools/character_pipeline/godot/pose_sheet.gd", project / "pose_sheet.gd")
    shutil.copy2(repo_root / "tools/character_pipeline/godot/stand_gates.gd", project / "stand_gates.gd")
    (project / "project.godot").write_text(pose_sheet.PROJECT_GODOT)


def _copy(src: Path, dst: Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    if src.is_dir():
        shutil.copytree(src, dst, dirs_exist_ok=True)
    else:
        shutil.copy2(src, dst)


def run(
    repo_root: Path,
    out: Path,
    chosen: Sequence[Body],
    environ: Mapping[str, str],
    dump_pose: bool = False,
    plants: Plants | None = None,
    keep_dumps: bool = False,
    tolerances: Tolerances | None = None,
    arm_clearance: str = "on",
    stand_full: bool = False,
    judge: bool = True,
    tables: Path | None = None,
) -> dict[str, object]:
    """Run the probe and judge every body from its dump. Each dump is deleted once read, unless kept.

    `arm_clearance` "on" draws each body with its baked arm table (the pose the gate judges); "off" draws the
    asset alone (the asset-only reading, and the arm bake's first input). `stand_full` dumps every Stand frame
    with every vertex (the arm bake's input). With `judge` False the dumps are kept unjudged for the caller
    (the bake). `tables`, when given, replaces the client's arm tables in the scratch project (the bake's
    later
    rounds, drawn with the previous round's tables)."""
    if arm_clearance not in ("on", "off"):
        raise GroundError(f"--arm-clearance is on or off, not {arm_clearance!r}")
    plants = plants or Plants()
    require_judge()
    godot = pose_sheet.find_godot(environ)
    project = out / ".project"
    stage(repo_root, project, chosen)
    if tables is not None:
        # the arm bake's later rounds draw each body with the previous round's tables, not the committed ones
        target = project / "assets/characters/arm_clearance"
        target.mkdir(parents=True, exist_ok=True)
        for table in sorted(tables.glob("*.json")):
            shutil.copy2(table, target / table.name)
    out.mkdir(parents=True, exist_ok=True)
    dumps = out / "dumps"
    if dumps.exists():
        shutil.rmtree(dumps)
    listing = [
        {"id": b.id, "reference": True, "grip": b.grip}
        if b.manifest is None
        else {"id": b.id, "manifest": str(b.manifest.resolve())}
        for b in chosen
    ]
    (out / "bodies.json").write_text(json.dumps(listing, indent=2) + "\n")
    result = out / "ground.json"
    result.unlink(missing_ok=True)
    pose_sheet.run_logged(
        [godot, "--headless", "--path", str(project), "--import"],
        out / "import.log",
        pose_sheet.IMPORT_TIMEOUT_S,
    )
    probe = [
        godot,
        "--headless",
        "--path",
        str(project),
        "--fixed-fps",
        "30",
        "--script",
        "res://pose_sheet.gd",
        "--",
        "--ground-only",
        "--bodies",
        str((out / "bodies.json").resolve()),
        "--out",
        str(out.resolve()),
        "--dump-frames",
        str(dumps.resolve()),
        *plants.args(),
        "--arm-clearance",
        arm_clearance,
        *(["--stand-full"] if stand_full else []),
    ]
    if dump_pose:
        (out / "poses").mkdir(parents=True, exist_ok=True)
        probe += ["--dump-pose", str((out / "poses").resolve())]
    pose_sheet.run_logged(probe, out / "probe.log", pose_sheet.RENDER_TIMEOUT_S * 6)
    imported = import_errors((out / "import.log").read_text(errors="replace"))
    if imported:
        raise GroundError(
            f"the scratch project did not import ({len(imported)} lines, first: {imported[0]}); "
            f"see {out / 'import.log'}"
        )
    broken = broken_build((out / "probe.log").read_text(errors="replace"))
    if broken:
        raise GroundError(
            f"the probe's scratch project did not build ({len(broken)} lines, first: {broken[0]}): a script "
            "error in the client or probe code, or a file the client loads missing from pose_sheet.COPIED; "
            f"see {out / 'probe.log'}"
        )
    if not result.exists():
        raise GroundError(f"Godot wrote no {result}; see {out / 'probe.log'}")
    report = cast(dict[str, object], json.loads(result.read_text()))
    problems = unmeasured(report, chosen)
    if problems:
        raise GroundError(f"the probe did not measure every body: {'; '.join(problems)}")
    report["arm_clearance"] = arm_clearance
    if arm_clearance == "on" and not plants.arm_adduct_deg:
        # the gate forces the clearance on (§4.5): a body drawn without its table (none, or refused as stale)
        # is not the pose the client draws
        missing = [
            f"{r['id']}: {_get(r.get('stand_clip'), 'arm_clearance') or 'not reported'}"
            for r in cast(list[dict[str, object]], report["bodies"])
            if _get(r.get("stand_clip"), "arm_clearance") != "applied"
        ]
        if missing:
            raise GroundError(
                "--arm-clearance on, but these bodies were drawn without their arm table (re-bake: cast.py "
                f"arm-bake --write; see probe.log): {'; '.join(missing)}"
            )
    if not judge:
        return report
    tol = tolerances or Tolerances.load(repo_root / TOLERANCES)
    for row in cast(list[dict[str, object]], report["bodies"]):
        dump = dumps / f"{row['id']}.mwcf"
        measure(row, dump, tol)
        measure_neck(repo_root, row, dump)
        if not keep_dumps:
            dump.unlink(missing_ok=True)
    return report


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
    frame by frame (`arm_drawn.compare`: AC-2's forward escape and AC-5's idle and jitter), recorded as
    `arms_drawn`, and each arm's cross-fade is judged against both (AC-11, `blend_failures`); a failure fails
    the body. Both dumps are deleted afterwards unless `keep_dumps`."""
    from mwcast import arm_drawn
    from mwcast.frames import read

    asset = run(
        repo_root, out / "asset", chosen, environ, plants=plants, arm_clearance="off", keep_dumps=True
    )
    rows = {str(r["id"]): r for r in cast(list[dict[str, object]], asset["bodies"])}
    rate = _arm_rate(repo_root)
    for row in cast(list[dict[str, object]], report["bodies"]):
        found = rows.get(str(row["id"]))
        row["arms_asset"] = found.get("arms") if found is not None else None
        on, off = out / "dumps" / f"{row['id']}.mwcf", out / "asset" / "dumps" / f"{row['id']}.mwcf"
        table_path = repo_root / "clients/3d-spike/assets/characters/arm_clearance" / f"{row['id']}.json"
        if on.is_file() and off.is_file() and table_path.is_file():
            positions = cast(list[float], cast(dict[str, object], row["stand_clip"])["positions_s"])
            reports = arm_drawn.compare(
                read(on), read(off), json.loads(table_path.read_text()), positions, rate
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


def _arm_rate(repo_root: Path) -> float:
    """`max_arm_deg_per_s`, resolved by reference as the client resolves it (`arm_clearance.json`)."""
    assets = repo_root / "clients/3d-spike/assets/characters"
    ref = json.loads((assets / "arm_clearance.json").read_text())["tunables"]["max_arm_deg_per_s"][
        "reference"
    ]
    source = json.loads((assets / str(ref["file"]).removeprefix("res://assets/characters/")).read_text())
    return float(source["tunables"][str(ref["key"])]["value"])


def measure(row: dict[str, object], dump: Path, tolerances: Tolerances) -> None:
    """Judge one body from its dump, in place: Godot's numbers stay as diagnosis (`probe`), the dump's replace
    them, and the gates, the per-foot readings and the agreement between the two are added. A missing or
    unreadable dump fails both gates "cannot look" (I-S36-4)."""
    from mwcast import gait
    from mwcast.contact import ContactUnavailable
    from mwcast.frames import FramesError, read

    probe = {key: row.get(key) for key in ("rest_mm", *CLIPS)}
    row["probe"] = probe
    row["tolerances_sha256"] = tolerances.sha256
    row["ground_contact_lift_mm"] = {
        clip: cast(dict[str, object], probe[clip]).get("lift_mm")
        for clip in CLIPS
        if isinstance(probe.get(clip), dict)
    }
    try:
        frames = read(dump)
    except (OSError, FramesError) as exc:
        why = f"cannot look: no readable dump ({exc})"
        row["gates"] = {"G-4w": "FAIL", "G-9w": "FAIL"}
        row["reasons"] = [why]
        row["pass"] = False
        return
    ground = gait.gate_g4w(frames, tolerances)
    arm_reason = ""
    try:
        arms = gait.gate_g9w(frames, tolerances)
    except ContactUnavailable as exc:
        arms = None
        arm_reason = f"G-9w cannot look: {exc}"
    for key, value in ground.block.items():
        if key in CLIPS and isinstance(probe.get(key), dict):
            row[key] = {**cast(dict[str, object], probe[key]), **cast(dict[str, object], value)}
        else:
            row[key] = value
    reasons = list(ground.result.reasons)
    if arms is None:
        reasons.append(arm_reason)
        g9w = "FAIL"
    else:
        row.update(arms.block)
        reasons += list(arms.result.reasons)
        g9w = arms.result.verdict.value
    row["gates"] = {"G-4w": ground.result.verdict.value, "G-9w": g9w}
    row["looked_at"] = list(ground.result.looked_at) + ([] if arms is None else list(arms.result.looked_at))
    row["reasons"] = reasons
    row["pass"] = ground.result.verdict.value == "PASS" and g9w == "PASS"
    row["probe_agreement_mm"] = agreement(probe, row)


def blend_failures(
    arms: Mapping[str, object], asset: Mapping[str, object] | None, skip: Sequence[str] = ()
) -> list[str]:
    """AC-11 (PR S26-ac §9a.3, revised by the operator 2026-12-09): over the cross-fade out of Stand and back,
    each arm's reading (limb, hand) is no deeper than the larger of the worse of its two drawn ends (the drawn
    Stand and the walk) and the asset-only fade, + 0.1 mm. So the correction never makes a fade worse than the
    uncorrected fade, nor worse than either end. Judged per arm (`sides`), without the arms in `skip` (the
    strap grip, excluded as from AC-1). A dump without the cross-fade, or a run without the asset-only
    reading, is not judged by it."""
    blend = _get(_get(arms, "blend"), "sides")
    if not isinstance(blend, Mapping) or asset is None:
        return []
    out: list[str] = []
    for side in sorted(cast(Mapping[str, object], blend)):
        if side in skip:
            continue
        for kind in ("limb_mm", "hand_mm"):
            depth = _at(arms, ("blend", "sides", side, kind))
            ends = [_at(arms, (clip, "sides", side, kind)) for clip in ("stand", "walk")]
            fade = _at(asset, ("blend", "sides", side, kind))
            if depth is None or fade is None or any(e is None for e in ends):
                continue
            allowed = max(*cast(list[float], ends), fade)
            if depth > allowed + BLEND_SLACK_MM:
                out.append(
                    f"AC-11 blend {side} {kind}: {depth} mm, deeper than both the worse drawn end and the "
                    f"asset-only fade ({allowed} mm)"
                )
    return out


def measure_neck(repo_root: Path, row: dict[str, object], dump: Path) -> None:
    """The neck block (`mwcast/neck.py`, PIPELINE.md §15.3): the standing neck link against ANSUR II D20, the
    head's pitch from the authored pose and the bones Godot's rest fixer turned. A body that cannot be
    measured records why, and CC-13 fails it."""
    from mwcast import neck
    from mwcast.frames import FramesError, read

    try:
        row["neck"] = neck.measure_body(repo_root, str(row["id"]), read(dump))
    except (OSError, FramesError, neck.NeckError, KeyError) as exc:
        row["neck"] = {"cannot_look": str(exc)}


def _get(node: object, key: str) -> object:
    return cast(Mapping[str, object], node).get(key) if isinstance(node, Mapping) else None


def _at(block: Mapping[str, object], path: Sequence[str]) -> float | None:
    value: object = block
    for key in path:
        value = _get(value, key)
    return float(value) if isinstance(value, int | float) and not isinstance(value, bool) else None


def agreement(probe: Mapping[str, object], row: Mapping[str, object]) -> float | None:
    """The largest difference, mm, between Godot's reading and the dump's on the numbers both give."""
    gaps: list[float] = []
    for path in AGREE:
        a, b = _at(probe, path), _at(row, path)
        if a is not None and b is not None:
            gaps.append(abs(a - b))
    jog_a = probe.get("jog")
    jog_b = row.get("jog")
    if isinstance(jog_a, dict) and isinstance(jog_b, dict):
        fa = cast(dict[str, object], jog_a).get("foot_contact_mm")
        fb = cast(dict[str, object], jog_b).get("foot_contact_mm")
        if isinstance(fa, list) and isinstance(fb, list):
            pairs = zip(cast(list[float], fa), cast(list[float], fb), strict=False)
            gaps += [abs(float(x) - float(y)) for x, y in pairs]
    return round(max(gaps), 2) if gaps else None


def _foot(row: Mapping[str, object], side: str, clip: str) -> str:
    value = _at(row, ("feet", side, clip, "planted_float_mm"))
    return f"{value:>6.1f}" if value is not None else f"{'—':>6}"


def table(report: Mapping[str, object]) -> str:
    """One line per body, millimetres: rest; Stand lowest/highest; Walk and Jog lowest; each foot's highest
    planted reading in the walk and the jog; the gates; Godot-vs-dump agreement."""
    lines = [
        f"{'body':<18}{'rest':>7}{'st lo':>7}{'st hi':>7}{'wk lo':>7}{'wk fl':>7}{'jg lo':>7}"
        f"{'wk pL':>7}{'wk pR':>7}{'jg pL':>7}{'jg pR':>7}{'st arm':>7}{'st hnd':>7}{'agree':>7}  G-4w  G-9w"
    ]
    for row in cast(list[dict[str, object]], report["bodies"]):
        gates = cast(dict[str, str], row.get("gates", {}))

        def num(*path: str, r: Mapping[str, object] = row) -> str:
            value = _at(r, path)
            return f"{value:>7.1f}" if value is not None else f"{'—':>7}"

        lines.append(
            f"{row['id']!s:<18}{num('rest_mm')}{num('stand', 'min_mm')}{num('stand', 'max_mm')}"
            f"{num('walk', 'min_mm')}{num('walk', 'frame_low_max_mm')}{num('jog', 'min_mm')}"
            f" {_foot(row, 'left', 'walk')} {_foot(row, 'right', 'walk')} {_foot(row, 'left', 'jog')}"
            f" {_foot(row, 'right', 'jog')}{num('arms', 'stand', 'limb_mm')}{num('arms', 'stand', 'hand_mm')}"
            f"{num('probe_agreement_mm')}  {gates.get('G-4w', '—'):<5} {gates.get('G-9w', '—')}"
        )
    return "\n".join(lines)


def reasons(report: Mapping[str, object]) -> list[str]:
    """Every failing body's reasons, prefixed with its id."""
    out: list[str] = []
    for row in cast(list[dict[str, object]], report["bodies"]):
        for reason in cast(list[str], row.get("reasons", [])):
            out.append(f"{row['id']}: {reason}")
    return out


def recorded(row: Mapping[str, object], godot: str) -> dict[str, object]:
    block: dict[str, object] = {key: row[key] for key in RECORDED if key in row}
    block["tolerances"] = TOLERANCES
    block["measured_by"] = (
        "tools/character_pipeline/cast.py ground (pose_sheet.gd --ground-only --dump-frames, "
        f"mwcast/gait.py, Godot {godot})"
    )
    return block


def write(
    repo_root: Path, report: Mapping[str, object], chosen: Sequence[Body], keys: Sequence[str] | None = None
) -> list[Path]:
    """Record each body's ground block: in its manifest, or in the index entry of a reference body. A planted
    run is refused: its numbers describe a generated variant, not the body. With `keys`, only those keys of
    the existing ground block are replaced (a new reading recorded without re-recording the others)."""
    plants = report.get("plants")
    if isinstance(plants, dict) and any(float(v) != 0.0 for v in cast(dict[str, float], plants).values()):
        raise GroundError(f"a planted run ({plants}) is never recorded")
    godot = str(report["godot"])
    rows = {str(r["id"]): r for r in cast(list[dict[str, object]], report["bodies"])}
    written: list[Path] = []
    index_path = repo_root / pose_sheet.CLIENT / INDEX
    index = json.loads(index_path.read_text())
    for body in chosen:
        row = rows.get(body.id)
        if row is None:
            continue
        target = (
            index["characters"][body.id] if body.manifest is None else json.loads(body.manifest.read_text())
        )
        if keys:
            fresh = recorded(row, godot)
            for key in keys:
                if key not in RECORDED:
                    raise GroundError(f"{key!r} is not a recorded ground key")
                if key in fresh:
                    target.setdefault("ground", {})[key] = fresh[key]
        else:
            target["ground"] = recorded(row, godot)
            target["stand_gates"] = gates_block(row, godot)
        if body.manifest is None:
            continue
        manifest = target
        body.manifest.write_text(json.dumps(manifest, indent=2) + "\n")
        written.append(body.manifest)
    index_path.write_text(json.dumps(index, indent=2) + "\n")
    written.append(index_path)
    return written


def gates_block(row: Mapping[str, object], godot: str) -> dict[str, object]:
    """A body's `stand_gates` (PIPELINE.md §15.2): the worst palm, reach and joint angles over
    every frame of the Stand loop, the misses and the verdict, as the probe measured them."""
    block = dict(cast(Mapping[str, object], row.get("stand_gates", {})))
    block["measured_by"] = (
        f"tools/character_pipeline/cast.py ground (stand_gates.gd on every Stand frame, Godot {godot})"
    )
    return block
