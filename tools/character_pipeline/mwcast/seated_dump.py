"""One body sitting down, seated and getting up, read from the dump of `clients/3d-spike/tools/seated_dump.gd`
and skinned at every moment, for `mwcast/seated_arms.py` (#1159). It measures nothing."""

from __future__ import annotations

import json
from collections.abc import Mapping, Sequence
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, cast

import numpy as np

from mwcast.arm_bake import Bools, Floats, Ints
from mwcast.contact import TriMesh

SIDES = ("Left", "Right")


class DumpError(Exception):
    """The dump is incomplete."""


@dataclass(frozen=True)
class Move:
    """A rigid movement: the point p goes to `turn @ p + shift`. `turn` may carry a bone's scale."""

    turn: Floats
    shift: Floats

    def then(self, first: Move) -> Move:
        """This movement after `first`."""
        return Move(self.turn @ first.turn, self.turn @ first.shift + self.shift)

    def back(self) -> Move:
        inverse = np.linalg.inv(self.turn)
        return Move(inverse, -inverse @ self.shift)


@dataclass(frozen=True)
class Moment:
    """One dumped moment of one body: the clip, its time, every bone's pose and the skinned surface."""

    phase: str
    at: float
    bones: Mapping[str, Move]
    points: Floats


@dataclass(frozen=True)
class Sitter:
    """One body's dump. `parts` holds, per side, each vertex's share of the upper arm, lower arm and hand."""

    id: str
    seat_set: str
    cut: bool
    fps: float
    faces: Ints
    parts: Mapping[str, tuple[Floats, Floats, Floats]]
    own: Bools  # the faces of the body without its arms
    moments: Sequence[Moment]

    def core(self, moment: Moment) -> TriMesh:
        return TriMesh(moment.points, self.faces[self.own])

    def seated(self) -> Moment:
        return next(m for m in self.moments if m.phase == "idle")


def _part(bone: str, side: str) -> int:
    """0, 1, 2 for a bone of the upper arm, the lower arm, the hand and its fingers on `side`; else -1."""
    if not bone.startswith(side):
        return -1
    rest = bone.removeprefix(side)
    if rest in ("UpperArm", "LowerArm"):
        return ("UpperArm", "LowerArm").index(rest)
    fingers = ("Hand", "Thumb", "Index", "Middle", "Ring", "Little")
    return 2 if rest.startswith(fingers) else -1


@dataclass
class _Skin:
    points: list[Floats] = field(default_factory=list[Floats])
    slots: list[Ints] = field(default_factory=list[Ints])
    weights: list[Floats] = field(default_factory=list[Floats])
    faces: list[Ints] = field(default_factory=list[Ints])
    bones: list[int] = field(default_factory=list[int])
    binds: list[Move] = field(default_factory=list[Move])


def _read_skin(surfaces: Sequence[Mapping[str, Any]], raw: bytes) -> tuple[_Skin, int]:
    skin = _Skin()
    at = first = 0

    def take(kind: str, count: int) -> Any:
        nonlocal at
        out = np.frombuffer(raw, kind, count, at)
        at += count * 4
        return out

    for s in surfaces:
        n, per = int(s["vertices"]), int(s["per"])
        skin.points.append(take("<f4", n * 3).reshape(-1, 3).astype(np.float64))
        slots = take("<i4", n * per).reshape(n, per).astype(np.int64) + len(skin.bones)
        weights = take("<f4", n * per).reshape(n, per).astype(np.float64)
        pad = ((0, 0), (0, 8 - per))
        skin.slots.append(np.pad(slots, pad))
        skin.weights.append(np.pad(weights, pad))
        # Godot winds its front faces clockwise; the contact library wants them the other way
        skin.faces.append(
            take("<i4", int(s["indices"])).reshape(-1, 3)[:, [0, 2, 1]].astype(np.int64) + first
        )
        first += n
        for slot in s["slots"]:
            bind = np.array(slot["bind"], dtype=np.float64)
            skin.bones.append(int(slot["bone"]))
            skin.binds.append(Move(bind[:3].T, bind[3]))
    return skin, at


def read(dump: Path, body: str) -> Sitter:
    """One body of the dump `tools/seated_dump.gd` wrote, skinned at every moment."""
    doc = cast(dict[str, Any], json.loads((dump / f"{body}.json").read_text()))
    raw = (dump / f"{body}.bin").read_bytes()
    skin, at = _read_skin(doc["surfaces"], raw)
    points, weights = np.concatenate(skin.points), np.concatenate(skin.weights)
    slots = np.concatenate(skin.slots)
    faces = np.concatenate(skin.faces)
    names = cast(list[str], doc["bones"])
    part = {side: np.array([_part(names[b], side) for b in skin.bones]) for side in SIDES}
    parts = {
        side: cast(
            tuple[Floats, Floats, Floats],
            tuple((weights * (part[side][slots] == k)).sum(axis=1) for k in range(3)),
        )
        for side in SIDES
    }
    arm = np.stack([parts[side][k] for side in SIDES for k in range(3)]).sum(axis=0)
    moments: list[Moment] = []
    for m in doc["moments"]:
        poses = np.frombuffer(raw, "<f4", len(names) * 12, at).reshape(-1, 4, 3).astype(np.float64)
        at += len(names) * 48
        bones = [Move(p[:3].T, p[3]) for p in poses]
        drawn = [bones[b].then(bind) for b, bind in zip(skin.bones, skin.binds, strict=True)]
        turns, shifts = np.array([d.turn for d in drawn]), np.array([d.shift for d in drawn])
        moved = np.zeros_like(points)
        for k in range(slots.shape[1]):
            by = np.einsum("nij,nj->ni", turns[slots[:, k]], points) + shifts[slots[:, k]]
            moved += weights[:, k : k + 1] * by
        moments.append(Moment(m["phase"], float(m["at"]), dict(zip(names, bones, strict=True)), moved))
    if at != len(raw) or not any(m.phase == "idle" for m in moments):
        raise DumpError(f"{body}: the dump is incomplete")
    own = (arm[faces] < 0.05).all(axis=1)
    return Sitter(body, doc["set"], bool(doc["cut"]), float(doc["fps"]), faces, parts, own, moments)
