"""The neck link of a drawn body, standing, against ANSUR II (PIPELINE.md §15.3; operator report 2026-11-30).

ANSUR II's derived dimension D20 *Neck Link* is the vertical distance from the cervicale (C7) to the tragion,
standing with the head in the Frankfurt plane. Neither landmark can be found reliably on a clothed, haired,
generated mesh, so both are carried from landmarks the pipeline already fits, by ANSUR II's own mean offsets
(`neck_reference.json`, every number with its table), scaled by the body's stature over ANSUR II's mean
stature for its sex:

- the **tragion** rides with the head: `Eye Height - Tragion Height` below the eye line the body was built to
  (G-4: the sole plus `fit.gameready.eye_from_sole_m`), on the head's mid-plane;
- the **cervicale** rides with the upper trunk (C7 is a trunk landmark): `Cervicale Height - Acromial Height`
  above the authored shoulder joints (the fit's shoulder picks, the shoulder point on the front ortho; the
  mean of the two sides), then carried rigidly with the upper-chest vertices. Reading the shoulder joints in
  every frame instead counted the shoulders' drop when the clip lowers the arms as neck (scratch run,
  2026-12-01).

The authored body (the bind pose of its glTF) gives the *bind* link. The *stand* link is the same landmarks
where the client draws them over the `Stand` loop. The dump's rest frame is the bind placed in the scene and
re-rested by Godot's rest fixer, so the tragion is carried bind -> rest by the joints (a rigid fit of the
trunk's joint origins, then the turn of the Neck -> Head bone), checked against the rest frame's own head
vertices (`head_agreement_mm`), and rest -> each frame by a rigid fit of the head vertices. The cervicale is
placed by the same trunk fit (the upper chest is not re-rested) and carried rest -> each frame by a rigid fit
of the upper-chest vertices. The head's pitch from its authored pose, in the trunk's frame, is recorded too.

The same pass lists every bone whose rest direction Godot changed from the authored one (`rest_fixes_deg`):
`fix_silhouette` re-rests any bone more than its threshold off the profile's reference pose.

numpy only; Godot skins, this module decides (I-S36-3).
"""

from __future__ import annotations

import hashlib
import json
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import cast

import numpy as np
from numpy.typing import NDArray

from mwcast import glb as glb_reader
from mwcast.frames import Frames

REFERENCE = Path(__file__).resolve().parents[1] / "neck_reference.json"
Floats = NDArray[np.float64]
# Bind (CharMorph export) joint -> profile bone, for the joints whose origins the rest fixer cannot move:
# the trunk chain up to the neck's origin and the hips' children (vitruvian_bonemap.tres).
PLACEMENT = {
    "Hips": "Hips",
    "Spine": "Spine",
    "Spine1": "Chest",
    "Spine2": "UpperChest",
    "Neck": "Neck",
    "LeftUpLeg": "LeftUpperLeg",
    "RightUpLeg": "RightUpperLeg",
}
# Every mapped bone whose direction (origin -> child origin) the audit compares, with its child.
AUDITED = {
    "Spine": ("Spine", "Spine1"),
    "Chest": ("Spine1", "Spine2"),
    "UpperChest": ("Spine2", "Neck"),
    "Neck": ("Neck", "Head"),
    "LeftShoulder": ("LeftShoulder", "LeftArm"),
    "RightShoulder": ("RightShoulder", "RightArm"),
    "LeftUpperArm": ("LeftArm", "LeftForeArm"),
    "RightUpperArm": ("RightArm", "RightForeArm"),
    "LeftLowerArm": ("LeftForeArm", "LeftHand"),
    "RightLowerArm": ("RightForeArm", "RightHand"),
    "LeftUpperLeg": ("LeftUpLeg", "LeftLeg"),
    "RightUpperLeg": ("RightUpLeg", "RightLeg"),
    "LeftLowerLeg": ("LeftLeg", "LeftFoot"),
    "RightLowerLeg": ("RightLeg", "RightFoot"),
}
PROFILE_CHILD = {
    "Spine": "Chest",
    "Chest": "UpperChest",
    "UpperChest": "Neck",
    "Neck": "Head",
    "LeftShoulder": "LeftUpperArm",
    "RightShoulder": "RightUpperArm",
    "LeftUpperArm": "LeftLowerArm",
    "RightUpperArm": "RightLowerArm",
    "LeftLowerArm": "LeftHand",
    "RightLowerArm": "RightHand",
    "LeftUpperLeg": "LeftLowerLeg",
    "RightUpperLeg": "RightLowerLeg",
    "LeftLowerLeg": "LeftFoot",
    "RightLowerLeg": "RightFoot",
}
# A vertex is part of a rigid region when one bone carries this share of it (fit_bind's head fix is 1.0).
RIGID = 0.99
SLAB_M = 0.015  # half width of the mid-plane slab the tragion's depth is read in
BAND_M = 0.005  # half height of the band a landmark height is read in


class NeckError(Exception):
    """A landmark cannot be found, or the rest frame does not agree with the authored body. Names the body."""


@dataclass(frozen=True)
class Ansur:
    stature_mm: float
    eye_minus_tragion_mm: float
    cervicale_minus_acromion_mm: float
    neck_link_mm: float
    neck_link_sd_mm: float
    sds: float  # the gate's half width, in SD

    def band(self) -> tuple[float, float]:
        """The neck link band as a ratio to stature: (mean -/+ sds x SD) / mean stature."""
        lo = (self.neck_link_mm - self.sds * self.neck_link_sd_mm) / self.stature_mm
        hi = (self.neck_link_mm + self.sds * self.neck_link_sd_mm) / self.stature_mm
        return lo, hi


def load_reference(path: Path = REFERENCE) -> tuple[dict[str, Ansur], Mapping[str, object]]:
    doc = cast(dict[str, object], json.loads(path.read_text(encoding="utf-8")))
    sds = float(cast(float, doc["band_sd"]))  # the informational band, never a gate
    out: dict[str, Ansur] = {}
    for sex, row in cast(dict[str, dict[str, float]], doc["ansur2"]).items():
        out[sex] = Ansur(
            row["stature_mm"],
            row["eye_height_mm"] - row["tragion_height_mm"],
            row["cervicale_height_mm"] - row["acromial_height_mm"],
            row["neck_link_mm"],
            row["neck_link_sd_mm"],
            sds,
        )
    return out, doc


def read_scene(path: Path) -> glb_reader.Glb:
    """A `.glb`, or a `.gltf` with one external buffer, as the GLB reader's structure."""
    if path.suffix == ".glb":
        return glb_reader.read_glb(path)
    document = cast(dict[str, object], json.loads(path.read_text(encoding="utf-8")))
    buffers = cast(list[dict[str, str]], document["buffers"])
    return glb_reader.Glb(path, document, (path.parent / buffers[0]["uri"]).read_bytes())


def kabsch(a: Floats, b: Floats) -> tuple[Floats, Floats]:
    """The rotation r and translation t that best map the points a onto b (r @ a + t)."""
    ca, cb = a.mean(0), b.mean(0)
    u, _, vt = np.linalg.svd((a - ca).T @ (b - cb))
    d = np.sign(np.linalg.det(vt.T @ u.T))
    r = vt.T @ np.diag([1.0, 1.0, d]) @ u.T
    return r, cb - r @ ca


def arc(u: Floats, v: Floats) -> Floats:
    """The shortest-arc rotation taking direction u to direction v."""
    u, v = u / np.linalg.norm(u), v / np.linalg.norm(v)
    w, c = np.cross(u, v), float(u @ v)
    if np.linalg.norm(w) < 1e-12:
        return np.eye(3)
    k = np.array([[0, -w[2], w[1]], [w[2], 0, -w[0]], [-w[1], w[0], 0]])
    return np.eye(3) + k + k @ k / (1.0 + c)


@dataclass(frozen=True)
class Bind:
    positions: Floats
    joints: dict[str, Floats]  # by the CharMorph short name ("Spine2")
    rigid: dict[str, NDArray[np.int64]]  # bone -> vertex indices it carries alone (>= RIGID)


def read_bind(scene: Path) -> Bind:
    g = read_scene(scene)
    joints = {k.split(":")[-1]: np.array(v) for k, v in glb_reader.joint_world_positions(g).items()}
    pos = np.array(glb_reader.positions(g), dtype=np.float64)
    rigid: dict[str, list[int]] = {}
    for i, w in enumerate(glb_reader.vertex_weights(g)):
        for name, share in w.items():
            if share >= RIGID:
                rigid.setdefault(name.split(":")[-1], []).append(i)
    return Bind(pos, joints, {k: np.array(v) for k, v in rigid.items()})


def bind_landmarks(bind: Bind, eye_y: float, ref: Ansur, stature_m: float) -> dict[str, Floats]:
    """Tragion and cervicale on the authored body (glTF Y-up, +Z front, metres)."""
    s = stature_m * 1000.0 / ref.stature_mm
    p = bind.positions
    t_y = eye_y - ref.eye_minus_tragion_mm * s / 1000.0
    head = p[bind.rigid.get("Head", np.array([], dtype=np.int64))]
    band = head[(np.abs(head[:, 0]) < SLAB_M) & (np.abs(head[:, 1] - t_y) < BAND_M)]
    if len(band) < 3:
        raise NeckError(f"no head surface on the mid-plane at the tragion height {t_y:.3f} m")
    tragion = np.array([0.0, t_y, 0.5 * (band[:, 2].min() + band[:, 2].max())])
    acromion = 0.5 * (bind.joints["LeftArm"] + bind.joints["RightArm"])
    return {
        "tragion": tragion,
        "acromion": acromion,
        "rise": np.array([0.0, ref.cervicale_minus_acromion_mm * s / 1000.0, 0.0]),
    }


def _bones(frames: Frames, frame_index: int) -> dict[str, Floats]:
    return {k: np.array(v) for k, v in frames.joints(frames.frames[frame_index]).items()}


def rest_fixes(bind: Bind, frames: Frames, r: Floats) -> dict[str, float]:
    """Degrees between each audited bone's authored direction (placed by r) and its rest-frame direction."""
    rest = _bones(frames, _rest_index(frames))
    out: dict[str, float] = {}
    for bone, (a, b) in AUDITED.items():
        child = PROFILE_CHILD[bone]
        if bone not in rest or child not in rest or a not in bind.joints or b not in bind.joints:
            continue
        u = r @ (bind.joints[b] - bind.joints[a])
        v = rest[child] - rest[bone]
        cosang = float(u @ v / (np.linalg.norm(u) * np.linalg.norm(v)))
        out[bone] = round(float(np.degrees(np.arccos(np.clip(cosang, -1.0, 1.0)))), 1)
    return out


def _rest_index(frames: Frames) -> int:
    for i, f in enumerate(frames.frames):
        if f.tag == "rest:0":
            return i
    raise NeckError(f"{frames.path}: no rest:0 frame")


def measure(frames: Frames, bind: Bind, eye_y: float, ref: Ansur, stature_m: float) -> dict[str, object]:
    """The neck block: the bind and stand links (mm, ratio to stature), the ANSUR II band, the rest fixes."""
    marks = bind_landmarks(bind, eye_y, ref, stature_m)
    ri = _rest_index(frames)
    rest = _bones(frames, ri)
    names = [k for k in PLACEMENT if k in bind.joints and PLACEMENT[k] in rest]
    r, t = kabsch(np.array([bind.joints[k] for k in names]), np.array([rest[PLACEMENT[k]] for k in names]))
    # the head: placed, then turned with the Neck -> Head bone about the neck's origin
    neck_b, head_b = bind.joints["Neck"], bind.joints["Head"]
    turn = arc(r @ (head_b - neck_b), rest["Head"] - rest["Neck"])
    neck_r = r @ neck_b + t

    def head_to_rest(x: Floats) -> Floats:
        return (x - neck_b) @ r.T @ turn.T + neck_r

    dom = np.array(frames.dominant())
    p0 = frames.full_positions(frames.frames[ri])
    head_r = np.where(dom == "Head")[0]
    if len(head_r) < 50:
        raise NeckError(f"{frames.path}: {len(head_r)} head vertices in the dump")
    # agreement: the authored head, carried to the rest frame, against the rest frame's own head vertices
    carried = head_to_rest(bind.positions[bind.rigid["Head"]])
    sample = p0[head_r[:: max(1, len(head_r) // 400)]]
    gap = np.sqrt(
        ((sample[:, None, :] - carried[None, :: max(1, len(carried) // 4000), :]) ** 2).sum(-1)
    ).min(1)
    tragion0 = head_to_rest(marks["tragion"][None, :])[0]
    cervicale0 = r @ (marks["acromion"] + marks["rise"]) + t
    upper_r = np.where(dom == "UpperChest")[0]
    if len(upper_r) < 50:
        raise NeckError(f"{frames.path}: {len(upper_r)} upper-chest vertices in the dump")
    s = stature_m * 1000.0
    bind_mm = float(marks["tragion"][1] - marks["acromion"][1] - marks["rise"][1]) * 1000.0
    rest_mm = float(tragion0[1] - cervicale0[1]) * 1000.0
    stand: list[float] = []
    pitch: list[float] = []
    chest_r = np.where(np.isin(dom, ["UpperChest", "Chest"]))[0]
    up, fwd = r @ np.array([0.0, 1.0, 0.0]), r @ np.array([0.0, 0.0, 1.0])
    for f in frames.frames:
        if not (f.tag.startswith("stand:") and f.full):
            continue
        p = frames.full_positions(f)
        rh, th = kabsch(p0[head_r], p[head_r])
        ru, tu = kabsch(p0[upper_r], p[upper_r])
        stand.append(float(((rh @ tragion0 + th)[1] - (ru @ cervicale0 + tu)[1]) * 1000.0))
        # the head's turn from the authored pose, in the trunk's frame: + is chin up (the crown going back)
        rc, _ = kabsch(p0[chest_r], p[chest_r])
        u = rc.T @ rh @ turn @ up
        pitch.append(float(np.degrees(np.arctan2(-(u @ fwd), u @ up))))
    if not stand:
        raise NeckError(f"{frames.path}: no full Stand frame")
    lo, hi = ref.band()
    worst = max(stand, key=lambda v: abs(v / s - 0.5 * (lo + hi)))
    return {
        "bind_mm": round(bind_mm, 1),
        "rest_mm": round(rest_mm, 1),
        "stand_mm": [round(min(stand), 1), round(max(stand), 1)],
        # CC-13a's reading (operator ruling 2026-12-05): the runtime change from the authored link
        "stand_change_mm": [round(min(stand) - bind_mm, 1), round(max(stand) - bind_mm, 1)],
        "stand_ratio": [round(min(stand) / s, 4), round(max(stand) / s, 4)],
        "bind_ratio": round(bind_mm / s, 4),
        "worst_ratio": round(worst / s, 4),
        "band_ratio": [round(lo, 4), round(hi, 4)],
        "stature_m": stature_m,
        "head_pitch_deg": [round(min(pitch), 1), round(max(pitch), 1)],
        "head_agreement_mm": round(float(np.median(gap)) * 1000.0, 1),
        "rest_fixes_deg": rest_fixes(bind, frames, r),
        "frames": len(stand),
    }


CLIENT = Path("clients/3d-spike")
PACK_CAST = Path("presentation/mineworld-default/3D/characters/cast")


@dataclass(frozen=True)
class BodyInputs:
    scene: Path
    sex: str
    stature_m: float
    eye_y: float  # the eye line the body was built to: the sole plus fit.gameready.eye_from_sole_m


def body_inputs(repo_root: Path, character: str, reference: Mapping[str, object] | None = None) -> BodyInputs:
    """The scene, sex, stature and eye line of a drawn body, from its pack files (and, for a reference body,
    the client's index entry and `neck_reference.json`)."""
    pack = repo_root / PACK_CAST / character
    fit = cast(dict[str, object], json.loads((pack / "fit.yaml").read_text(encoding="utf-8")))
    game = cast(dict[str, float], fit["gameready"])
    index = cast(
        dict[str, dict[str, object]],
        json.loads((repo_root / CLIENT / "assets/characters/cast/index.json").read_text(encoding="utf-8"))[
            "characters"
        ],
    )
    entry = index.get(character, {})
    if entry.get("body") == "reference":
        scene = repo_root / CLIENT / str(entry["scene"]).removeprefix("res://")
    else:
        scene = repo_root / CLIENT / "assets/characters/cast" / character / f"{character}.gltf"
    brief = pack / "brief.yaml"
    sex = ""
    if brief.is_file():
        for line in brief.read_text(encoding="utf-8").splitlines():
            if line.startswith("sex:"):
                sex = line.split(":", 1)[1].strip()
    if not sex:
        doc = reference if reference is not None else load_reference()[1]
        known = cast(dict[str, dict[str, str]], doc.get("sex_without_brief", {}))
        if character not in known:
            raise NeckError(f"{character}: no sex in brief.yaml or neck_reference.json")
        sex = known[character]["sex"]
    return BodyInputs(
        scene, sex, float(cast(float, fit["stature_m"])), game["sole_z_m"] + game["eye_from_sole_m"]
    )


def scene_binary(scene: Path) -> Path:
    """The file that holds a scene's inverse bind matrices: a `.glb` itself, or a `.gltf`'s first buffer."""
    if scene.suffix == ".glb":
        return scene
    document = cast(dict[str, object], json.loads(scene.read_text(encoding="utf-8")))
    return scene.parent / cast(list[dict[str, str]], document["buffers"])[0]["uri"]


def measure_body(repo_root: Path, character: str, frames: Frames) -> dict[str, object]:
    """The neck block of one body. It also records the scene's Neck -> Head tilt and the SHA-256 of the file
    the tilt was read from, so CC-13b can check the record in a checkout without Git LFS, where the cast's
    `.bin` is a pointer that names the same SHA-256 (`oid sha256:`)."""
    refs, doc = load_reference()
    inputs = body_inputs(repo_root, character, doc)
    bind = read_bind(inputs.scene)
    block = measure(frames, bind, inputs.eye_y, refs[inputs.sex], inputs.stature_m)
    n, h = bind.joints["Neck"], bind.joints["Head"]
    block["tilt_deg"] = round(float(np.degrees(np.arctan2(h[2] - n[2], h[1] - n[1]))), 1)
    block["scene_sha256"] = hashlib.sha256(scene_binary(inputs.scene).read_bytes()).hexdigest()
    block["sex"] = inputs.sex
    block["reference"] = "tools/character_pipeline/neck_reference.json"
    return block
