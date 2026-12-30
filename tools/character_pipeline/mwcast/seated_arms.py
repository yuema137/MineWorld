"""`cast.py seated-arms`: how each body holds its arms beside a taken seat (#1159; the client plays it in
`clients/3d-spike/scripts/seated_arms.gd`).

The seats of a bench are 600 mm apart and the recorded sitting people hold their elbows up to 400 mm out, so
neighbours reach into each other. Per arm this finds one place for the hand on the thigh and one turn of the
elbow inward, from the body's own surface:

1. **The hand.** From where the recording has it, up to 20 cm forward and 16 cm inward, the hand comes down
   until it lies on something with the leg under it. A hand that finds no such place (an apron, a round belly)
   gets the nearest free one the shoulder's turn leads to (`kind` "free").
2. **The elbow** turns about the line from shoulder to wrist, inward, up to the first contact with the
   person's own body. "Contact" is the no-clipping gate's own bound (`arm_bake.clearance_m`, 5 mm), or the
   depth the recording already has there.
3. Of all these the one that moves the arm least is kept, among those that reach no further to the side than
   `ENOUGH_M`: beside the broadest body that still leaves room. Where none does, the narrowest one is.

The hand's place and turn are stored against the thigh bone, so the hand follows the leg on every seat height
and while the body goes down and rises. For each moment of sitting down and getting up the table says how much
of the movement the person's own body allows then, as one course that changes at most `RATE_DEG_PER_S`.

`pairs` then sets every body beside every other, `SEATS_APART_M` apart, both arms brought in, and names each
pair that still meets. The client brings an arm in no further than the two people need, by the `reach_m` row.
"""

from __future__ import annotations

import json
import math
from collections.abc import Mapping, Sequence
from concurrent.futures import ProcessPoolExecutor
from dataclasses import dataclass
from pathlib import Path

import numpy as np

from mwcast import arm_bake, arm_tables, contact, ground, pose_sheet
from mwcast.arm_bake import Floats, Ints
from mwcast.contact import TriMesh
from mwcast.seated_dump import SIDES, Moment, Move, Sitter, read
from mwcast.tolerances import Tolerances

FORMAT = 1
TABLES = Path("clients/3d-spike/assets/characters/seated_arms")
PAIRS = Path("clients/3d-spike/assets/characters/seated_arms_pairs.json")
PROBE = "res://tools/seated_dump.gd"
PROBE_TIMEOUT_S = 3600
SEAT_M = 0.45  # the benches' seat height in the shipped worlds (0.447 to 0.453 m)
SEATS_APART_M = 0.60  # from seat to seat on every bench of the shipped worlds
RATE_DEG_PER_S = 30.0  # `seated_arms.gd` TURN_DEG_PER_S
# the standing bake's own solve, so that both bakes and the client move an arm the same way
_two_bone = arm_bake._two_bone  # pyright: ignore[reportPrivateUsage]
_between = arm_bake._between  # pyright: ignore[reportPrivateUsage]
_scene = arm_tables._scene  # pyright: ignore[reportPrivateUsage]
FORWARD_M = (0.0, 0.04, 0.08, 0.12, 0.16, 0.20)
INWARD_M = (0.0, 0.02, 0.04, 0.06, 0.08, 0.10, 0.12, 0.14, 0.16)
# the recorded hands are held up to 173 mm above the leg
DOWN_M = np.arange(0.12, -0.241, -0.01)
LIFT_M = (0.0, 0.004, 0.008)  # in the fine search: raised until no finger is too deep
SHOULDER_DEG = range(0, 41, 4)
ELBOW_DEG = range(0, 91, 10)
LIES_WITHIN_M = 0.012  # a hand this near to what is under it lies on it
LEG_UNDER_M = 0.05  # five centimetres lower, most of a hand that lies on a leg is inside it
WRIST_MAX_DEG = 60.0  # the wrist's bend the pose may ask for; AAOS gives 70 to 80
# The broadest bodies of the cast reach 314 mm with their arms in: 600 mm less that and 10 mm of air
ENOUGH_M = 0.275
AS_NARROW_M = 0.002  # where no place is narrow enough, one this near to the narrowest is as good
ARM_LONGEST = 0.998  # `ArmReach.LONGEST`
SHARES = tuple(k / 10 for k in range(11))
AGAIN = 4  # so many of the coarse search's best places are looked at again; more while none of them holds
ARM_QUERIES, HAND_QUERIES = 260, 120  # vertices looked at in the search
INPUTS = (
    "clients/3d-spike/assets/characters/sit_chair_lib.glb",
    "clients/3d-spike/assets/characters/sit_stool_lib.glb",
    "tools/character_pipeline/contact_tolerances.json",
    "tools/character_pipeline/mwcast/seated_arms.py",
    "tools/character_pipeline/mwcast/seated_dump.py",
)
ABOUT = (
    "Derived data, never edited by hand: how this body holds its arms beside a taken seat (#1159; "
    "tools/character_pipeline/cast.py seated-arms --write). scripts/check_cast.py fails a stale table."
)


class SeatedArmsError(Exception):
    """Godot wrote no dump, or an arm finds no place at all."""


def angle_deg(turn: Floats) -> float:
    return math.degrees(math.acos(max(-1.0, min(1.0, (float(np.trace(turn)) - 1.0) / 2.0))))


def _pure(turn: Floats) -> Floats:
    """The rotation in a matrix that may also carry a scale."""
    u, _, v = np.linalg.svd(turn)
    return u @ v


def _share(turn: Floats, share: float) -> Floats:
    """The first `share` of a rotation, about its own axis (a slerp from none of it)."""
    a = angle_deg(turn)
    if a < 1e-3:
        return np.eye(3)
    axis = np.array([turn[2, 1] - turn[1, 2], turn[0, 2] - turn[2, 0], turn[1, 0] - turn[0, 1]])
    return arm_bake.rotation(axis, a * share)


# --- one arm ------------------------------------------------------------------------------------------


@dataclass(frozen=True)
class Solved:
    upper: Floats
    lower: Floats
    hand: Floats
    elbow: Floats
    wrist: Floats
    flexion_deg: float


class Arm:
    """One arm at one moment. `solve` is `ArmReach.place` with the client's weight applied."""

    def __init__(self, sitter: Sitter, moment: Moment, side: str) -> None:
        self.points = moment.points
        self.parts = sitter.parts[side]
        self.shoulder, self.elbow, self.wrist = (
            moment.bones[side + b].shift for b in ("UpperArm", "LowerArm", "Hand")
        )
        self.leg, self.hand = moment.bones[side + "UpperLeg"], moment.bones[side + "Hand"]
        self.out = math.copysign(1.0, float(self.shoulder[0]))
        whole = self.parts[0] + self.parts[1] + self.parts[2]
        self.whole = np.flatnonzero(whole > 1e-6)
        self.wide = np.flatnonzero(whole > 0.5)
        # not the sleeve in the armpit, which touches the body in every pose
        far = np.linalg.norm(self.points - self.shoulder, axis=1) > 0.4 * np.linalg.norm(
            self.elbow - self.shoulder
        )
        self.skin = np.flatnonzero((whole > 0.5) & far)
        self.look = _thin(self.skin, ARM_QUERIES)
        self.palm = _thin(np.flatnonzero(self.parts[2] > 0.5), HAND_QUERIES)

    def solve(self, hand: Move, elbow_deg: float, share: float) -> Solved | None:
        """`hand` is where the recorded hand goes at share 1."""
        target = self.wrist + share * (hand.turn @ self.wrist + hand.shift - self.wrist)
        longest = ARM_LONGEST * float(
            np.linalg.norm(self.elbow - self.shoulder) + np.linalg.norm(self.wrist - self.elbow)
        )
        reach = target - self.shoulder
        target = self.shoulder + reach * min(1.0, longest / max(float(np.linalg.norm(reach)), 1e-9))
        bent = _two_bone(self.shoulder, self.elbow, self.wrist, target)
        if bent is None:
            return None
        line = target - self.shoulder
        arm = bent[0] - self.shoulder
        inward = -self.out * (arm_bake.rotation(line, 5.0) @ arm - arm)[0] > 0.0
        elbow = self.shoulder + arm_bake.rotation(line, (1.0 if inward else -1.0) * elbow_deg * share) @ arm
        upper = _between(self.elbow - self.shoulder, elbow - self.shoulder)
        lower = _between(upper @ (self.wrist - self.elbow), target - elbow) @ upper
        return Solved(upper, lower, _share(_pure(hand.turn), share), elbow, target, bent[2])

    def drawn(self, s: Solved, vertices: Ints) -> Floats:
        """These vertices with the arm moved: each by its share of the upper arm, lower arm and hand."""
        p = self.points[vertices]
        out = p.copy()
        for part, turn, pivot, to in (
            (self.parts[0], s.upper, self.shoulder, self.shoulder),
            (self.parts[1], s.lower, self.elbow, s.elbow),
            (self.parts[2], s.hand, self.wrist, s.wrist),
        ):
            out += part[vertices, None] * ((p - pivot) @ turn.T + to - p)
        return out

    def reach_m(self, points: Floats) -> float:
        return float((self.out * points[:, 0]).max())


def _thin(vertices: Ints, to: int) -> Ints:
    return vertices[:: max(1, len(vertices) // to)]


@dataclass(frozen=True)
class Place:
    """The hand's way from the recorded pose (metres), the elbow's turn, the reach it leaves, its kind, and
    how far it turns the arm (degrees, the most of the upper arm, the lower arm and the elbow's turn)."""

    move: Floats
    elbow_deg: float
    reach_m: float
    kind: str
    turned_deg: float


def best_first(places: Sequence[Place]) -> list[Place]:
    """Those that are narrow enough, `ENOUGH_M`, by how little they turn the arm; then the others by reach.
    Where none is narrow enough, one within `AS_NARROW_M` of the narrowest counts as enough."""
    enough = max(ENOUGH_M, min((p.reach_m for p in places), default=0.0) + AS_NARROW_M)
    return sorted(places, key=lambda p: (0, p.turned_deg) if p.reach_m <= enough else (1, p.reach_m))


def turned_deg(s: Solved, elbow_deg: float) -> float:
    return max(angle_deg(s.upper), angle_deg(s.lower), elbow_deg)


def floor_m(arm: Arm, core: TriMesh, c: float, look: Ints) -> Floats:
    """How deep each of these vertices may be: `c`, or what the recording already has."""
    return np.minimum(-c, arm_bake.signed_m(core, arm.points[look]))


def tried(
    arm: Arm, core: TriMesh, c: float, move: Floats, kind: str, elbows: Sequence[int], look: Ints
) -> list[Place]:
    """Every one of these elbow turns with the hand moved so that the arm can take, judged on `look`."""
    solved = [(deg, arm.solve(Move(np.eye(3), move), deg, 1.0)) for deg in elbows]
    most = arm_bake.ELBOW_FLEXION_MAX_DEG
    able = [
        (deg, s)
        for deg, s in solved
        if s is not None and angle_deg(s.lower) < WRIST_MAX_DEG and s.flexion_deg <= most
    ]
    if not able:
        return []
    floor = floor_m(arm, core, c, look) - 1e-4
    at = arm_bake.signed_m(core, np.vstack([arm.drawn(s, look) for _, s in able])).reshape(len(able), -1)
    return [
        Place(move, float(deg), arm.reach_m(arm.drawn(s, arm.wide)), kind, turned_deg(s, float(deg)))
        for (deg, s), clear in zip(able, (at >= floor).all(axis=1), strict=True)
        if clear
    ]


def find_place(arm: Arm, core: TriMesh, c: float) -> Place | None:
    """The search of the module docstring, at the seated moment: a coarse one on a sample of the arm, then the
    best places again in fine elbow steps on the whole arm."""
    places: list[Place] = []
    for forward in FORWARD_M:
        for inward in INWARD_M:
            aside = np.array([-arm.out * inward, 0.0, forward])
            stacked = np.vstack([arm.points[arm.palm] + aside + (0.0, up, 0.0) for up in DOWN_M])
            low = arm_bake.signed_m(core, stacked).reshape(len(DOWN_M), -1).min(axis=1)
            for k in range(1, len(DOWN_M)):
                if low[k] < -c <= low[k - 1] <= LIES_WITHIN_M:
                    move = aside + (0.0, float(DOWN_M[k - 1]), 0.0)
                    under = arm_bake.signed_m(core, arm.points[arm.palm] + move - (0.0, LEG_UNDER_M, 0.0))
                    if float((under < 0.0).mean()) >= 0.5:
                        places += tried(arm, core, c, move, "leg", ELBOW_DEG, arm.look)
    for kind in ("leg", "free"):
        if kind == "free":
            places = []
            for deg in SHOULDER_DEG:
                turn = arm_bake.rotation(np.array([0.0, 0.0, 1.0]), -arm.out * deg)
                move = turn @ (arm.wrist - arm.shoulder) + arm.shoulder - arm.wrist
                places += tried(arm, core, c, move, "free", ELBOW_DEG, arm.look)
        fine: list[Place] = []
        for n, p in enumerate(best_first(places)):
            if n >= AGAIN and fine:
                break
            near = [int(p.elbow_deg) + d for d in range(-10, 11, 2) if p.elbow_deg + d >= 0]
            for lift in LIFT_M if kind == "leg" else (0.0,):
                fine += tried(arm, core, c, p.move + (0.0, lift, 0.0), kind, near, arm.skin)
        if fine:
            return best_first(fine)[0]
    return None


# --- the course over the movement ---------------------------------------------------------------------


def course(free: Sequence[float], times: Sequence[float], per_s: float, outward: bool) -> list[float]:
    """The largest course under `free` that changes at most `per_s` a second and is one movement: it begins at
    0 after the last moment that allows nothing (sitting down), or ends at 0 at the first (`outward`)."""
    if not free:
        return []
    values, at = list(free), list(times)
    if outward:
        values, at = values[::-1], [at[-1] - t for t in at[::-1]]
    blocked = max((k + 1 for k, v in enumerate(values) if v <= 0.0), default=0)
    values = [0.0] * blocked + values[blocked:]
    out = [
        min(per_s * (t - at[0]), *(v + per_s * abs(t - u) for v, u in zip(values, at, strict=True)))
        for t in at
    ]
    return [round(v, 4) for v in (out[::-1] if outward else out)]


def _evenly(times: Sequence[float], values: Sequence[float], fps: float) -> list[float]:
    """The course as evenly spaced values from the clip's start, `fps` a second."""
    grid = np.arange(0.0, times[-1] + 0.5 / fps, 1.0 / fps)
    return [round(float(v), 4) for v in np.interp(grid, times, values)]


def solve_arm(sitter: Sitter, side: str, c: float) -> tuple[dict[str, object], dict[int, Floats]]:
    """One arm's table row, and its vertices' displacement at every moment at the course's share."""
    rest = sitter.seated()
    cores = [sitter.core(m) for m in sitter.moments]
    arms = [Arm(sitter, m, side) for m in sitter.moments]
    seated = sitter.moments.index(rest)
    place = find_place(arms[seated], cores[seated], c)
    if place is None:
        raise SeatedArmsError(f"{sitter.id}: the {side} arm finds no place")
    there = Move(np.eye(3), place.move).then(arms[seated].hand)
    held = arms[seated].leg.back().then(there)
    hands = [a.leg.then(held).then(a.hand.back()) for a in arms]
    largest = max(place.turned_deg, 1.0)
    shares = [1.0] * len(arms)
    row: dict[str, list[float]] = {}
    for phase in ("down", "up"):
        ks = [k for k, m in enumerate(sitter.moments) if m.phase == phase]
        free = [_allowed(arms[k], cores[k], hands[k], place.elbow_deg, c) for k in ks]
        times = [sitter.moments[k].at for k in ks]
        values = course(free, times, RATE_DEG_PER_S / largest, phase == "up")
        for k, v in zip(ks, values, strict=True):
            shares[k] = v
        row[phase] = _evenly(times, values, sitter.fps) if ks else [0.0, 0.0]
    moved: dict[int, Floats] = {}
    for k, (a, hand) in enumerate(zip(arms, hands, strict=True)):
        s = a.solve(hand, place.elbow_deg, shares[k])
        moved[k] = np.zeros_like(a.points)
        if s is not None:
            moved[k][a.whole] = a.drawn(s, a.whole) - a.points[a.whole]
    reach: list[float] = []
    for share in SHARES:
        s = arms[seated].solve(hands[seated], place.elbow_deg, share)
        assert s is not None
        reach.append(round(arms[seated].reach_m(arms[seated].drawn(s, arms[seated].wide)), 4))
    whole = arms[seated].solve(hands[seated], place.elbow_deg, 1.0)
    assert whole is not None
    lies = float(arm_bake.signed_m(cores[seated], arms[seated].drawn(whole, arms[seated].palm)).min())
    return {
        "kind": place.kind,
        "hand_gap_mm": round(lies * 1000.0, 1),
        "place_m": [round(float(v), 5) for v in held.shift],
        "turn_xyzw": _quaternion(_pure(held.turn)),
        "elbow_deg": place.elbow_deg,
        "correction_deg": round(largest, 1),
        "reach_m": reach,
        **row,
    }, moved


def _allowed(arm: Arm, core: TriMesh, hand: Move, elbow_deg: float, c: float) -> float:
    """The largest share at which the arm is no deeper in the person's own body than `floor_m` allows."""
    floor = floor_m(arm, core, c, arm.look) - 1e-3
    for share in (1.0, 0.8, 0.6, 0.4, 0.2):
        s = arm.solve(hand, elbow_deg, share)
        if s is not None and (arm_bake.signed_m(core, arm.drawn(s, arm.look)) >= floor).all():
            return share
    return 0.0


def _quaternion(turn: Floats) -> list[float]:
    """A rotation as x, y, z, w: the largest eigenvector of Bar-Itzhack's symmetric matrix."""
    t = turn
    k = np.zeros((4, 4))
    k[:3, :3] = t + t.T - float(np.trace(t)) * np.eye(3)
    k[3, :3] = k[:3, 3] = (t[2, 1] - t[1, 2], t[0, 2] - t[2, 0], t[1, 0] - t[0, 1])
    k[3, 3] = float(np.trace(t))
    values, vectors = np.linalg.eigh(k)
    q = vectors[:, int(np.argmax(values))]
    return [round(float(v), 6) for v in (q if q[3] >= 0.0 else -q)]


# --- the bodies and the pairs -------------------------------------------------------------------------


def _bake(dump: str, body: str, c: float, posed: str) -> dict[str, object]:
    sitter = read(Path(dump), body)
    rows: dict[str, dict[str, object]] = {}
    seated = sitter.moments.index(sitter.seated())
    points = sitter.seated().points.copy()
    for side in SIDES:
        rows[side], moved = solve_arm(sitter, side, c)
        points += moved[seated]
    np.savez(Path(posed) / f"{body}.npz", points=points, faces=sitter.faces)
    kinds = ", ".join(f"{side} {rows[side]['kind']}" for side in SIDES)
    print(f"seated-arms: {body}: {kinds}", flush=True)
    return {"set": sitter.seat_set, "cut": sitter.cut, "fps": sitter.fps, "arms": rows}


def depth_mm(a: tuple[Floats, Ints], b: tuple[Floats, Ints]) -> float:
    """How deep two bodies are in each other, the deeper of the two ways."""
    low = np.maximum(a[0].min(axis=0), b[0].min(axis=0)) - 1e-3
    high = np.minimum(a[0].max(axis=0), b[0].max(axis=0)) + 1e-3
    if (low >= high).any():
        return 0.0
    deepest = 0.0
    for (points, _), (other, faces) in ((a, b), (b, a)):
        near = points[((points > low) & (points < high)).all(axis=1)]
        if len(near):
            found = contact.inside(TriMesh(other, faces), near, confirm_sign=True)
            deepest = max(deepest, float(found.depths_mm.max(initial=0.0)))
    return deepest


def _pair(posed: str, right: str, left: str) -> tuple[str, str, float]:
    def load(body: str, aside: float) -> tuple[Floats, Ints]:
        with np.load(Path(posed) / f"{body}.npz") as z:
            return z["points"] + np.array([aside, 0.0, 0.0]), z["faces"]

    return right, left, depth_mm(load(right, 0.0), load(left, SEATS_APART_M))


def pairs(posed: Path, bodies: Sequence[str], bound_mm: float, workers: int) -> list[dict[str, object]]:
    """Every ordered pair deeper than `bound_mm`; `left` sits on `right`'s left hand."""
    every = [(a, b) for a in bodies for b in bodies if a != b]
    with ProcessPoolExecutor(max_workers=workers) as pool:
        found = pool.map(_pair, [str(posed)] * len(every), *zip(*every, strict=True), chunksize=8)
        deep = [(a, b, d) for a, b, d in found if d > bound_mm]
    return [{"right": a, "left": b, "depth_mm": round(d, 1)} for a, b, d in sorted(deep, key=lambda x: -x[2])]


def inputs(repo_root: Path, scene: str) -> dict[str, str]:
    files = sorted({*INPUTS, *arm_bake.scene_files(repo_root, scene)})
    return {f: arm_bake.content_sha256(repo_root / f) for f in files}


def dump(repo_root: Path, out: Path, chosen: Sequence[ground.Body], environ: Mapping[str, str]) -> Path:
    """Run `tools/seated_dump.gd` in the client project over the chosen bodies."""
    godot = pose_sheet.find_godot(environ)
    project = repo_root / pose_sheet.CLIENT
    to = out / "dump"
    to.mkdir(parents=True, exist_ok=True)
    listing: list[dict[str, object]] = [
        {"id": b.id, "manifest": str(b.manifest.resolve())} if b.manifest else {"id": b.id, "reference": True}
        for b in chosen
    ]
    (out / "bodies.json").write_text(json.dumps(listing, indent=2) + "\n", encoding="utf-8")
    at = [godot, "--headless", "--path", str(project)]
    pose_sheet.run_logged([*at, "--import"], out / "import.log", PROBE_TIMEOUT_S)
    command = [
        *at,
        "--fixed-fps",
        "30",
        "--script",
        PROBE,
        "--",
        "--bodies",
        str((out / "bodies.json").resolve()),
    ]
    command += ["--out", str(to.resolve()), "--seat", str(SEAT_M)]
    pose_sheet.run_logged(command, out / "probe.log", PROBE_TIMEOUT_S)
    missing = [b.id for b in chosen if not (to / f"{b.id}.json").is_file()]
    if missing:
        raise SeatedArmsError(f"Godot wrote no dump of {', '.join(missing)}; see {out / 'probe.log'}")
    return to


def run(
    repo_root: Path,
    out: Path,
    chosen: Sequence[ground.Body],
    environ: Mapping[str, str],
    *,
    workers: int = 4,
    write: bool = False,
    from_dump: Path | None = None,
) -> list[dict[str, object]]:
    """Bake every chosen body and measure every pair of them; `write` puts both into the client."""
    c = arm_bake.clearance_m(Tolerances.load(repo_root / ground.TOLERANCES))
    dumped = from_dump or dump(repo_root, out, chosen, environ)
    posed, tables = out / "posed", out / "tables"
    posed.mkdir(parents=True, exist_ok=True)
    tables.mkdir(parents=True, exist_ok=True)
    ids = [b.id for b in chosen]
    with ProcessPoolExecutor(max_workers=workers) as pool:
        baked = list(pool.map(_bake, [str(dumped)] * len(ids), ids, [c] * len(ids), [str(posed)] * len(ids)))
    for body, row in zip(chosen, baked, strict=True):
        files = inputs(repo_root, _scene(repo_root, body))
        table = {"format": FORMAT, "body": body.id, "about": ABOUT, "seat_m": SEAT_M, "inputs": files, **row}
        (tables / f"{body.id}.json").write_text(json.dumps(table, indent=1) + "\n")
    met = pairs(posed, ids, c * 1000.0, workers)
    doc = {"about": ABOUT, "seats_apart_m": SEATS_APART_M, "bodies": ids, "pairs": met}
    (out / "pairs.json").write_text(json.dumps(doc, indent=1) + "\n")
    if write:
        target = repo_root / TABLES
        target.mkdir(parents=True, exist_ok=True)
        for body in ids:
            (target / f"{body}.json").write_bytes((tables / f"{body}.json").read_bytes())
        (repo_root / PAIRS).write_bytes((out / "pairs.json").read_bytes())
    return met
