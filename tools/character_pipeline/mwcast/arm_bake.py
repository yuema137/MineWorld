"""The arm clearance, baked offline per body, per locomotion clip and per clip frame (PR S26-ac revision 5,
§9a; PR S26-ad §2: `Stand`, `Walk` and `Jog_Fwd`, each indexed by its own playback position).

The search is §4.3's, run on the drawn pose the ground probe dumped (the AnimationTree, then `Posture`, then
`GroundContact`; every Stand frame full, `pose_sheet.gd --stand-full`, and every frame of one walk and one jog
cycle, each at weight 1 and rate 1). Per arm and frame:

1. **Shoulder abduction θ.** The arm chain turned outward about the body's forward axis, through the
   `UpperArm` joint. θ is the smallest angle at which every `upper_arm` and `sleeve` query vertex is at least
   `c` outside the body core: a scan of [0, the remaining AAOS abduction] in `THETA_STEP_DEG`, then bisection
   to `THETA_TOL_DEG` inside the first interval that clears. Not assumed monotone. A vertex moves with the
   turn by its limb weight share (linear blend skinning of one rotation applied to the whole chain).
2. **Lateral wrist offset s.** When the `sleeve` and `hand` vertices are not yet clear, the wrist target moves
   along the body's lateral axis only (forward and vertical 0), solved as a two-bone chain with the elbow's
   pole held: a scan in `SHIFT_STEP_M`, then bisection to `SHIFT_TOL_M`, capped where the chain cannot reach
   or the elbow leaves the AAOS flexion range.
3. **Trunk re-check.** The chain's solve rewrites the upper arm, so step 1 runs again from that pose, then
   step 2: at most `ROUNDS` rounds.

A frame that does not clear inside the caps keeps θ = s = 0 and is `unreached`, with its residual; it is never
forced to a limit. "Clear" is G-9w's own instrument (`contact.inside(confirm_sign=True)` on `core_shell`, the
arms' query vertices of `arm_queries`, the outermost layer only): a vertex is inside when its generalized
winding number exceeds 0.5 and libigl's pseudonormal sign agrees; its signed distance is then minus its
distance to the core. `c` is the largest of the tolerance file's arm bounds (`self.limb_in_trunk`,
`self.hand_in_trunk`, `self.arm_in_thigh`; 5 mm today), so no number here is a bound. The steps and tolerances
are the frozen design's (§4.3).

G-9w judges the drawn result independently (C2); this module's own "clear" is never the verdict.
"""

from __future__ import annotations

import hashlib
import json
import math
from collections.abc import Mapping, Sequence
from dataclasses import dataclass, replace
from pathlib import Path
from typing import Any, cast

import numpy as np
from numpy.typing import NDArray

from mwcast import contact, contact_gates
from mwcast.contact import TriMesh
from mwcast.tolerances import Tolerances

Floats = NDArray[np.float64]
Ints = NDArray[np.int64]
Bools = NDArray[np.bool_]

THETA_STEP_DEG = 2.0  # §4.3.1: about 9 mm at 0.25 m from the shoulder, one 10 mm cell
THETA_TOL_DEG = 0.1  # §4.3.1
SHIFT_STEP_M = 0.010  # §4.3.2: the field's cell
SHIFT_TOL_M = 0.001  # §4.3.2
ROUNDS = 2  # §4.3.3
SCAN_CHUNK = 8  # scan steps evaluated per call to the instrument (cost only; the result is the same)
# CC-11's AAOS normal active ranges (`godot/stand_gates.gd` ROM): shoulder abduction to 180, elbow flexion
# 0-150.
ABDUCTION_MAX_DEG = 180.0
ELBOW_FLEXION_MAX_DEG = 150.0
BOUND_KEYS = ("self.limb_in_trunk", "self.hand_in_trunk", "self.arm_in_thigh")
SIDES = ("Left", "Right")
_UP = np.array([0.0, 1.0, 0.0])


class BakeError(Exception):
    """The dump cannot be baked: no frame of the clip, a frame that carries the ground set only, positions
    that do not cover the clip, or no arm query."""


@dataclass(frozen=True)
class ArmFrame:
    """One arm in one Stand frame: the abduction (degrees), the lateral wrist offset (metres), whether the
    frame was reached, and the deepest query vertex left inside the core by c (mm; 0 when clear)."""

    theta_deg: float
    shift_m: float
    unreached: bool
    residual_mm: float


@dataclass(frozen=True)
class Pose:
    """What the search needs of one arm in one frame. `upper` are the `upper_arm` and `sleeve` query vertices,
    `lower` the `sleeve` and `hand` ones (indices into `positions`); `weight` is each vertex's limb weight
    share."""

    positions: Floats
    core: TriMesh
    upper: Ints
    lower: Ints
    weight: Floats
    shoulder: Floats
    elbow: Floats
    wrist: Floats
    neck: Floats
    hips: Floats
    forward: Floats  # unit, horizontal
    outward: Floats  # unit, horizontal, away from the body on this arm's side
    group: NDArray[np.str_]  # each vertex's G-9 group ("upper_arm", "sleeve", "hand", ...)


def clearance_m(tolerances: Tolerances) -> float:
    return max(tolerances.bound(key) for key in BOUND_KEYS) / 1000.0


def signed_m(core: TriMesh, points: Floats) -> Floats:
    """Per point: minus its distance to the core when G-9w calls it inside, else its distance (metres)."""
    if points.shape[0] == 0:
        return np.zeros(0, dtype=np.float64)
    found = contact.closest(core, points)
    out = found.distance_mm / 1000.0
    inside = contact.inside(core, points, confirm_sign=True)
    out[inside.indices] = -inside.depths_mm / 1000.0
    return out


def rotation(axis: Floats, degrees: float) -> Floats:
    a = axis / max(float(np.linalg.norm(axis)), 1e-12)
    t = math.radians(degrees)
    k = np.array([[0.0, -a[2], a[1]], [a[2], 0.0, -a[0]], [-a[1], a[0], 0.0]])
    return np.eye(3) + math.sin(t) * k + (1.0 - math.cos(t)) * (k @ k)


def _turn(p: Floats, w: Floats, pivot: Floats, r: Floats) -> Floats:
    """Linear blend skinning of one rotation `r` about `pivot` applied to the chain: each point moves by its
    share."""
    turned = pivot + (p - pivot) @ r.T
    return p + w[:, None] * (turned - p)


def _outward_axis(pose: Pose) -> Floats:
    """The forward axis signed so that a positive turn moves the elbow away from the body."""
    arm = pose.elbow - pose.shoulder
    probe = rotation(pose.forward, 5.0) @ arm
    return pose.forward if float(probe @ pose.outward) > float(arm @ pose.outward) else -pose.forward


def _abduction_now(pose: Pose) -> float:
    """An upper bound of the arm's current abduction: its angle from the trunk's down axis (degrees)."""
    down = pose.hips - pose.neck
    arm = pose.elbow - pose.shoulder
    cos = float(arm @ down) / max(float(np.linalg.norm(arm) * np.linalg.norm(down)), 1e-12)
    return math.degrees(math.acos(max(-1.0, min(1.0, cos))))


def _first_clear(values: Sequence[float], clears: Any) -> int | None:
    for k, v in enumerate(values):
        if clears(v):
            return k
    return None


def _bisect(lo: float, hi: float, tol: float, clears: Any) -> float:
    """`lo` does not clear, `hi` does; the smallest clearing value to within `tol`."""
    while hi - lo > tol:
        mid = 0.5 * (lo + hi)
        if clears(mid):
            hi = mid
        else:
            lo = mid
    return hi


def _theta(pose: Pose, positions: Floats, c: float) -> float | None:
    axis = _outward_axis(pose)
    cap = max(0.0, ABDUCTION_MAX_DEG - _abduction_now(pose))
    pts = positions[pose.upper]
    w = pose.weight[pose.upper]

    def clears(deg: float) -> bool:
        moved = _turn(pts, w, pose.shoulder, rotation(axis, deg))
        return bool(signed_m(pose.core, moved).min() >= c) if moved.size else True

    grid = list(np.arange(0.0, cap + 1e-9, THETA_STEP_DEG))
    if not pts.size:
        return 0.0
    # the scan in chunks of steps, each chunk one call to the instrument (the same predicate per step,
    # evaluated together); it stops at the first chunk holding a step that clears
    k: int | None = None
    for start in range(0, len(grid), SCAN_CHUNK):
        chunk = grid[start : start + SCAN_CHUNK]
        stacked = np.vstack([_turn(pts, w, pose.shoulder, rotation(axis, deg)) for deg in chunk])
        lows = signed_m(pose.core, stacked).reshape(len(chunk), -1).min(axis=1)
        hits = np.flatnonzero(lows >= c)
        if hits.size:
            k = start + int(hits[0])
            break
    if k is None:
        return None
    if k == 0:
        return 0.0
    return _bisect(grid[k - 1], grid[k], THETA_TOL_DEG, clears)


def _two_bone(
    shoulder: Floats, elbow: Floats, wrist: Floats, target: Floats
) -> tuple[Floats, Floats, float] | None:
    """The elbow for a wrist at `target`, the pole held at the current elbow; with the upper arm's rotation
    and the elbow's flexion (degrees). None when the chain cannot reach."""
    a = float(np.linalg.norm(elbow - shoulder))
    b = float(np.linalg.norm(wrist - elbow))
    to = target - shoulder
    d = float(np.linalg.norm(to))
    if d >= a + b or d <= abs(a - b) or d < 1e-9:
        return None
    u = to / d
    pole = elbow - shoulder
    side = pole - u * float(pole @ u)
    n = float(np.linalg.norm(side))
    if n < 1e-9:
        return None
    side /= n
    along = (a * a - b * b + d * d) / (2.0 * d)
    new_elbow = shoulder + u * along + side * math.sqrt(max(a * a - along * along, 0.0))
    r1 = _between(elbow - shoulder, new_elbow - shoulder)
    interior = math.degrees(
        math.acos(
            max(-1.0, min(1.0, float((shoulder - new_elbow) @ (target - new_elbow)) / max(a * b, 1e-12)))
        )
    )
    return new_elbow, r1, 180.0 - interior


def _between(a: Floats, b: Floats) -> Floats:
    """The smallest rotation taking direction `a` to direction `b`."""
    ua = a / max(float(np.linalg.norm(a)), 1e-12)
    ub = b / max(float(np.linalg.norm(b)), 1e-12)
    axis = np.cross(ua, ub)
    s = float(np.linalg.norm(axis))
    cosv = float(ua @ ub)
    if s < 1e-12:
        return np.eye(3)
    return rotation(axis, math.degrees(math.atan2(s, cosv)))


def _shifted(pose: Pose, positions: Floats, elbow: Floats, wrist: Floats, shift: float) -> Floats | None:
    """The arm's vertices with the wrist moved outward by `shift` (metres), by the two-bone solve; None when
    the chain cannot reach or the elbow leaves its AAOS flexion range."""
    if shift == 0.0:
        return positions
    solved = _two_bone(pose.shoulder, elbow, wrist, wrist + pose.outward * shift)
    if solved is None:
        return None
    new_elbow, r1, flexion = solved
    if flexion < 0.0 or flexion > ELBOW_FLEXION_MAX_DEG:
        return None
    target = wrist + pose.outward * shift
    r2 = _between(r1 @ (wrist - elbow), target - new_elbow) @ r1
    out = positions.copy()
    upper = pose.group == "upper_arm"
    fore = (pose.group == "sleeve") | (pose.group == "hand")
    out[upper] = pose.shoulder + (positions[upper] - pose.shoulder) @ r1.T
    out[fore] = new_elbow + (positions[fore] - elbow) @ r2.T
    return out


def _shift(pose: Pose, positions: Floats, elbow: Floats, wrist: Floats, c: float) -> float | None:
    reach = float(np.linalg.norm(elbow - pose.shoulder) + np.linalg.norm(wrist - elbow))

    def clears(s: float) -> bool:
        moved = _shifted(pose, positions, elbow, wrist, s)
        if moved is None:
            return False
        return bool(signed_m(pose.core, moved[pose.lower]).min() >= c) if pose.lower.size else True

    grid = list(np.arange(0.0, reach + 1e-9, SHIFT_STEP_M))
    k = _first_clear(grid, clears)
    if k is None:
        return None
    if k == 0:
        return 0.0
    return _bisect(grid[k - 1], grid[k], SHIFT_TOL_M, clears)


def _clear(pose: Pose, positions: Floats, idx: Ints, c: float) -> bool:
    return not idx.size or bool(signed_m(pose.core, positions[idx]).min() >= c)


def solve(pose: Pose, c: float) -> ArmFrame:
    """§4.3's search for one arm in one frame (module docstring)."""
    theta = 0.0
    shift = 0.0
    state = pose
    axis = _outward_axis(pose)
    for _round in range(ROUNDS):
        extra = _theta(state, state.positions, c)
        if extra is None:
            break
        theta += extra
        r = rotation(axis, extra)
        state = replace(
            state,
            positions=_turn(state.positions, pose.weight, pose.shoulder, r),
            elbow=pose.shoulder + r @ (state.elbow - pose.shoulder),
            wrist=pose.shoulder + r @ (state.wrist - pose.shoulder),
        )
        if _clear(state, state.positions, pose.lower, c):
            return ArmFrame(round(theta, 3), round(shift, 4), False, 0.0)
        s = _shift(state, state.positions, state.elbow, state.wrist, c)
        if s is None:
            break
        solved = _two_bone(pose.shoulder, state.elbow, state.wrist, state.wrist + pose.outward * s)
        moved = _shifted(state, state.positions, state.elbow, state.wrist, s)
        if solved is None or moved is None:
            break
        shift += s
        state = replace(state, positions=moved, elbow=solved[0], wrist=state.wrist + pose.outward * s)
        if _clear(state, moved, pose.upper, c) and _clear(state, moved, pose.lower, c):
            return ArmFrame(round(theta, 3), round(shift, 4), False, 0.0)
        # the chain's solve rewrote the upper arm: abduct again from the solved pose (at most ROUNDS rounds)
    both = np.concatenate([pose.upper, pose.lower])
    residual = float(max(0.0, c - float(signed_m(pose.core, pose.positions[both]).min()))) * 1000.0
    return ArmFrame(0.0, 0.0, True, round(residual, 1))


def poses(
    positions: Floats,
    faces: Ints,
    dominant: Sequence[str],
    trunk_share: Floats,
    limb_share: Floats,
    keep: Bools,
    joints: Mapping[str, Sequence[float]],
    forward_xz: Sequence[float],
    skip: Sequence[str] = (),
) -> dict[str, Pose]:
    """Each arm's `Pose` in one full frame (joints keyed by humanoid name; `skip` names the sides left alone,
    the strap grip's)."""
    skin = contact_gates.Skinning(positions, tuple(dominant), trunk_share, limb_share)
    core = TriMesh(positions, contact_gates.core_shell(skin, faces))
    at = {k: np.asarray(v, dtype=np.float64) for k, v in joints.items()}
    queries = {k: v[keep[v]] for k, v in contact_gates.arm_queries(skin, joints_as_tuples(at)).items()}
    forward = np.array([float(forward_xz[0]), 0.0, float(forward_xz[1])])
    forward /= max(float(np.linalg.norm(forward)), 1e-12)
    left = np.cross(_UP, forward)
    group = np.array([contact_gates.bone_group(b) for b in dominant])
    out: dict[str, Pose] = {}
    for side in SIDES:
        if side in skip:
            continue
        empty = np.zeros(0, dtype=np.int64)
        upper = np.concatenate(
            [queries.get(f"{side} upper_arm", empty), queries.get(f"{side} sleeve", empty)]
        )
        lower = np.concatenate([queries.get(f"{side} sleeve", empty), queries.get(f"{side} hand", empty)])
        if upper.size + lower.size == 0:
            raise BakeError(f"no {side} arm query vertex")
        out[side] = Pose(
            positions,
            core,
            upper.astype(np.int64),
            lower.astype(np.int64),
            limb_share,
            at[f"{side}UpperArm"],
            at[f"{side}LowerArm"],
            at[f"{side}Hand"],
            at["Neck"],
            at["Hips"],
            forward,
            left if side == "Left" else -left,
            group,
        )
    return out


def joints_as_tuples(at: Mapping[str, Floats]) -> dict[str, tuple[float, float, float]]:
    return {k: (float(v[0]), float(v[1]), float(v[2])) for k, v in at.items()}


# --- the bake over one body's dump, and its table
# --------------------------------------------------------------

TABLES = Path("clients/3d-spike/assets/characters/arm_clearance")
STAND_LIB = "clients/3d-spike/assets/characters/stand_lib.glb"
UAL_LIB = "clients/3d-spike/assets/characters/quaternius_ual.glb"
# The baked locomotion clips (PR S26-ad §2.2): the client's clip name -> the probe's dump tag, the ground
# row's clip block, the recording's file. `Stand` is the 100STYLE idle (DEP-146); `Walk` and `Jog_Fwd` are the
# UAL library's, the blend space's other two points (`human.gd` `_build_tree`).
CLIPS = {
    "Stand": ("stand", "stand_clip", STAND_LIB),
    "Walk": ("walk", "walk_clip", UAL_LIB),
    "Jog_Fwd": ("jog", "jog_clip", UAL_LIB),
}
# The files whose content the table depends on, besides the body's own scene and buffers (§9a.2's input hash):
# the recordings, the layers that pose the arms before the table applies (`Posture`, the hands), the bounds,
# this search.
INPUTS = (
    STAND_LIB,
    UAL_LIB,
    "clients/3d-spike/scripts/posture.gd",
    "clients/3d-spike/scripts/hand_pose.gd",
    "tools/character_pipeline/contact_tolerances.json",
    "tools/character_pipeline/mwcast/arm_bake.py",
)
LFS_POINTER = b"version https://git-lfs.github.com/spec/v1"


def content_sha256(path: Path) -> str:
    """The SHA-256 of a file's content; for a Git LFS pointer, the content's (its `oid`), so a checkout with
    and one without the LFS objects agree (`scripts/check_cast.py` reads it the same way)."""
    data = path.read_bytes()
    if data.startswith(LFS_POINTER):
        for line in data.decode("ascii", "replace").splitlines():
            if line.startswith("oid sha256:"):
                return line.removeprefix("oid sha256:").strip()
    return hashlib.sha256(data).hexdigest()


def scene_files(repo_root: Path, scene: str) -> list[str]:
    """The body's scene (a `res://` path under the 3D client) and, for a `.gltf`, the buffers it names."""
    rel = Path("clients/3d-spike") / scene.removeprefix("res://")
    out = [str(rel)]
    if rel.suffix == ".gltf":
        doc = json.loads((repo_root / rel).read_text())
        for buf in cast(list[dict[str, object]], doc.get("buffers", [])):
            uri = str(buf.get("uri", ""))
            if uri and not uri.startswith("data:"):
                out.append(str(rel.parent / uri))
    return out


def inputs(repo_root: Path, scene: str) -> dict[str, str]:
    """Each input file (repository-relative) and its content SHA-256, sorted."""
    files = sorted({*INPUTS, *scene_files(repo_root, scene)})
    return {f: content_sha256(repo_root / f) for f in files}


def inputs_sha256(files: Mapping[str, str]) -> str:
    return hashlib.sha256(json.dumps(dict(sorted(files.items())), sort_keys=True).encode()).hexdigest()


def clip_rows(positions_s: Sequence[float], length_s: float, fps: float) -> list[int]:
    """Per clip frame i (i / fps seconds into the clip, cyclic), the dumped frame whose recorded playback
    position is nearest; refuses a dump that leaves a clip frame further than half a frame from every dumped
    one. The positions are the clip's own (`Human.clip_position`), so the rows follow the clip, never the
    order the frames were dumped in."""
    n = int(round(length_s * fps))
    span = length_s * fps
    at = np.mod(np.asarray(positions_s, dtype=np.float64) * fps, span)
    nearest: list[int] = []
    for i in range(n):
        gap = np.abs(at - i)
        gap = np.minimum(gap, span - gap)
        k = int(np.argmin(gap))
        if float(gap[k]) > 0.5 + 1e-6:
            raise BakeError(f"no dumped frame within half a frame of clip frame {i}")
        nearest.append(k)
    return nearest


def bake(
    frames: Any,
    clip_block: Mapping[str, object],
    skip: Sequence[str],
    tolerances: Tolerances,
    progress: Any = None,
    tag: str = "stand",
) -> dict[str, object]:
    """Every dumped frame of one clip (`tag`: "stand", "walk" or "jog") of one body, solved per arm, indexed
    by the clip's own frame (`clip_rows`). `clip_block` is the ground row's block for the clip (`stand_clip`,
    `walk_clip`, `jog_clip`: the recording's hash, fps, length and the dumped frames' positions). Refuses a
    dump whose frames of the clip do not all carry every vertex, or that does not cover the clip."""
    from mwcast import gait

    dumped = frames.clip(tag)
    if not dumped or not all(f.full for f in dumped):
        raise BakeError(
            f"the dump's {tag} frames do not all carry every vertex (run the probe with --stand-full)"
        )
    fps = float(cast(float, clip_block["fps"]))
    length = float(cast(float, clip_block["length_s"]))
    positions = [float(p) for p in cast(list[float], clip_block["positions_s"])]
    if len(positions) != len(dumped):
        raise BakeError(f"{len(positions)} clip positions for {len(dumped)} {tag} frames")
    try:
        nearest = clip_rows(positions, length, fps)
    except BakeError as exc:
        raise BakeError(f"{tag}: {exc}") from None
    c = clearance_m(tolerances)
    keep = gait.outermost(frames)
    dominant = [contact_gates.humanoid(b) for b in frames.dominant()]
    trunk = frames.labels["trunk"].astype(np.float64)
    limb = frames.labels["limb"].astype(np.float64)
    solved: dict[int, dict[str, ArmFrame]] = {}
    for k in sorted(set(nearest)):
        frame = dumped[k]
        joints = {contact_gates.humanoid(name): p for name, p in frames.joints(frame).items()}
        arms = poses(frame.positions, frames.faces, dominant, trunk, limb, keep, joints, frame.fwd, skip)
        solved[k] = {side: solve(pose, c) for side, pose in arms.items()}
        if progress is not None:
            progress(k, solved[k])
    sides = [s for s in SIDES if s not in skip]
    unreached = [
        f"{side} clip frame {i} (dump {dumped[k].tag}): {solved[k][side].residual_mm} mm"
        for i, k in enumerate(nearest)
        for side in sides
        if solved[k][side].unreached
    ]
    return {
        "clip_sha256": clip_block["sha256"],
        "frames": len(nearest),
        "fps": fps,
        "arms": {
            side: {
                "theta_deg": [solved[k][side].theta_deg for k in nearest],
                "shift_m": [solved[k][side].shift_m for k in nearest],
            }
            for side in sides
        },
        "skip": list(skip),
        "unreached": unreached,
    }
