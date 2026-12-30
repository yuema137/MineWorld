"""The sitting-clip gates over every body the 3D client draws (PR S34-f C3, SD-34f-3; AC-34f-6, I-34f-5,
I-34f-8).

`clients/3d-spike/tools/sit_gates.gd` sits every body down, holds the seated loop and stands it up again with
the recorded CMU clips and the fit of SD-34f-2 applied (`Human.sit_on(height, True, depth)`), at each seat
given, with the runtime foot grounding on, and records per body, seat and clip the extreme of every measure
over every frame: the lower body's joint angles, each foot's lowest support point against the floor, and, in
the seated loop, the lowest seat vertex against the seat. This module judges those records:

- **ROM** (I-34f-8): every joint angle inside the range of `ROM_DEG`, each with its source beside it;
- **ground** (step-26 §15.1): no foot's lowest support point below the floor by more than `floor.sink.foot` of
  the tolerance file (never a literal; I-S36-2);
- **G-13** (I-34f-5): in the seated loop, the lowest seat vertex within `seat_contact_mm()` of the seat
  surface (`sit_joint_ranges.json` `seat_contact`, the one source).

`--write` records each body's block (`sit_gates`) in its manifest, or in the index entry of a reference body,
where `scripts/check_cast.py` (CC-14) re-judges it from the recorded numbers. A planted run is never recorded.

Standard library only.
"""

from __future__ import annotations

import hashlib
import json
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from mwcast import ground, pose_sheet
from mwcast.tolerances import Tolerances

PROBE = "res://tools/sit_gates.gd"
IMPORT_TIMEOUT_S = 3600
PROBE_TIMEOUT_S = 3600
CLIPS = ("SitDown", "SitIdle", "StandUp")
# The recorded libraries the bodies are measured on, with the sidecars they are fitted by. A block
# names their hashes, so a clip built anew cannot keep the numbers of the one before it (#1058;
# `check_cast.py` CC-14). The client's fitting code is not among them.
CLIP_FILES = (
    "sit_chair_lib.glb",
    "sit_chair_lib.json",
    "sit_stool_lib.glb",
    "sit_stool_lib.json",
)
SIDES = ("left", "right")

# The normal ranges, degrees from the clinical zero, (lowest, highest): extension, adduction, plantarflexion
# or external rotation negative. AAOS normal values (Greene & Heckman, *The Clinical Measurement of Joint
# Motion*, AAOS 1994), read from the AAOS table of Hendriks et al., Plast Reconstr Surg Glob Open 8(6), 2020,
# Supplementary Digital Content 1 (hip extension 20, flexion 120, abduction 40, adduction 20; knee extension
# 0, flexion 135; ankle plantarflexion 50, dorsiflexion 20). Where CDC's reference values (Soucie et al.,
# Haemophilia 17(3):500-507, 2011; CDC Joint Range of Motion Study table, the lower of the women's and men's
# means at 20-44 years) are stricter, theirs apply: hip extension 17.4 (men; AAOS 20) and ankle dorsiflexion
# 12.7 (men; AAOS 20). CDC's knee flexion 137.7, knee extension 1.0, hip flexion 130.4 and plantarflexion 54.6
# are not stricter. Hip rotation and trunk flexion are not in either table: AAOS's hip internal and external
# rotation 45 each and thoracolumbar flexion 80 / extension 25 (AAOS, *Joint Motion: Method of Measuring and
# Recording*, 1965) were read second-hand only; their status is inconclusive until the primary text is read
# (PR S34-f §15).
ROM_DEG: dict[str, tuple[float, float]] = {
    "hip_flexion": (-17.4, 120.0),
    "hip_abduction": (-20.0, 40.0),
    "hip_rotation": (-45.0, 45.0),
    "knee_flexion": (0.0, 135.0),
    "ankle_dorsiflexion": (-50.0, 12.7),
    "spine_flexion": (-25.0, 80.0),
    "clavicle_elevation": (-5.3, 6.0),
}
# The shoulder girdle (PR S34-f session "shoulders", operator report 2026-11-30 "some characters shrug their
# shoulders when seated"): the clavicle's elevation from the body's relaxed standing rest, which is the
# body's own standing loop (coordinator decision (B) of 2026-12-01, PR S34-f §5.3): `sit_gates.gd` records
# the loop's mean `JointAngles.clavicle_elevation` per body (`clavicle_zero_deg`, CLAV_ZERO) and every
# clavicle row less it; a body without that zero fails. Bounds by the coordinator's decision of 2026-12-01.
# Depression -5.3:
# Hallaceli H, Cimbiz A, Cavlak U, Gunal I, "Ranges of scapular elevation and depression in healthy male
# subjects", Joint Dis Rel Surg 2006;17(2):85-88, Table I, Fig. 1 -- 907 seated men aged 19-30, active
# movement, a goniometer along the jugular-notch-to-anterior-acromion line; Table I gives absolute positions:
# rest R 9.48 +- 4.37 deg / L 10.71 deg, depression R 4.16 +- 4.47 deg / L 5.38 deg; -5.3 deg is the mean
# maximum active depression relative to relaxed rest, derived by subtraction (not stated in the paper).
# Elevation 6:
# Ludewig PM et al., J Bone Joint Surg Am 2009;91(2):378-389 -- Table I gives a rest of 5.9 +- 1 deg; the
# text's "about 6 deg rise" is "from 11 to 17 deg" in Fig. 5-A, which starts at 11 deg, not at rest, so
# measured from rest the rise may be larger; the per-angle data is in the online appendix, not read.
# GIRDLE's rows are also judged on a `cut` seat's placed seated loop (PLACED), which the game draws.
GIRDLE = ("clavicle_elevation",)
PLACED = "SitIdle.placed"
CLAV_ZERO = "clavicle_zero_deg"


def zero_failures(body: str, row: Mapping[str, object]) -> list[Failure]:
    """GIRDLE's zero: the body's standing-loop clavicle elevation, both sides, must be recorded."""
    z = row.get(CLAV_ZERO)
    if isinstance(z, dict) and all(
        isinstance(cast(Mapping[str, object], z).get(s), (int, float)) for s in SIDES
    ):
        return []
    return [
        Failure(body, "-", "Stand", f"{CLAV_ZERO}: no measurement", 0.0, -1, "the standing loop's clavicles")
    ]


# G-13, the seat contact (step-26 §6.1; `pose_sheet.gd` SEAT_MM): the lowest seat vertex within this of the
# seat.
# G-13's bound (step-26 §6.1): `seat_contact` of the client's ranges file, the one source every reader takes
# it from (PR S34-f §15 session 14, R2 option (b)).
RANGES_FILE = Path(__file__).resolve().parents[3] / "clients/3d-spike/assets/characters/sit_joint_ranges.json"


def seat_contact_mm() -> float:
    return float(json.loads(RANGES_FILE.read_text(encoding="utf-8"))["seat_contact"]["bound_mm"])


SINK = "floor.sink.foot"
# The seated-feet row (PR S34-f session 4): seated and still on a set whose take rests the feet on the floor
# (the client's `Human.SIT_FEET_ON_FLOOR`), no planted foot higher over it than this region's bound.
FLOAT = "floor.float.planted"
# Both takes rest the feet on the floor (PR S34-f §15 session 5: 13_03's seated ankles 0.052-0.061 m).
FEET_ON_FLOOR = ("chair", "stool")
# The frames of `SitDown` drawn while the engine's cross-fade out of the standing loop still runs (the
# probe's `SitDown.xfade` record; `sit_gates.gd` `XFADE`) blend the standing loop with the take. By the
# operator's ruling of 2026-11-29 (PR S34-f §5.3, §15; PIPELINE.md §15.4) they are judged by the standing
# loop's own gate rows: the ground row of step-26 §15.1 here (§15.2's arm rows are measured on the `Stand`
# loop itself by `stand_gates.gd`), and not by ROM_DEG or G-13. Explicitly and only those frames: every other
# frame of `SitDown` is in the `SitDown` record.
XFADE = "SitDown.xfade"


class SitGatesError(Exception):
    """The probe wrote nothing, or its file is malformed."""


@dataclass(frozen=True)
class Failure:
    body: str
    seat: str
    clip: str
    what: str
    value: float
    frame: int
    bound: str

    def line(self) -> str:
        return (
            f"FAIL {self.body} seat {self.seat} {self.clip} frame {self.frame}: "
            f"{self.what} {self.value:+.1f} outside {self.bound}"
        )


def _span(clip: Mapping[str, object], key: str) -> list[float] | None:
    value = clip.get(key)
    if isinstance(value, list) and len(cast(list[object], value)) == 4:
        return [float(cast(float, v)) for v in cast(list[object], value)]
    return None


def seat_label(seat: Mapping[str, object]) -> str:
    height = float(cast(float, seat["height_m"]))
    depth = float(cast(float, seat["depth_m"]))
    return f"{height:.3f}m/{depth:.3f}m/{seat.get('set', 'cut')}"


def is_cut(seat: Mapping[str, object]) -> bool:
    """A seat is `cut` for a body where the recorded clips, played onto it with the fit applied, would bend
    the body's hip past the cited range (the client's `Human.seat_cut`, measured by the client before it
    sits; coordinator decision (iii) of 2026-11-30, the reading of the operator's h3 ruling, PR S34-f §5.4,
    §15): the game takes it in one frame and plays no clip through it, so nothing else is measured. It counts
    neither as a pass nor as a miss, and only while the recorded flexion passes `ROM_DEG["hip_flexion"]`'s
    end."""
    if not seat.get("cut"):
        return False
    if seat.get("unreached"):
        return unreached(seat)
    flex = seat.get("seat_flexion_deg")
    return isinstance(flex, (int, float)) and float(flex) > ROM_DEG["hip_flexion"][1]


def set_for(seat: Mapping[str, object]) -> str | None:
    """The set a seat takes (SD-34f-2's rule, restored by coordinator decision 2 of 2026-12-01; the client's
    `HumanSeat.set_for_surface`): of the sets in order of their take's own seat height (`sets_by_take`,
    by the takes' recorded seated hips heights), a higher one only at or above the midpoint of its and the
    next lower one's seat heights measured on this body -- their reaches (`reach_m`: the seat each take's
    seated pose sits on with its soles on the floor). Where that set's reach is below the seat, the feet hang
    whatever the set, and it is the lowest take (#1169). None when the record lacks either."""
    reach = seat.get("reach_m")
    order = seat.get("sets_by_take")
    if not isinstance(reach, Mapping) or not isinstance(order, list) or not order:
        return None
    r = cast(Mapping[str, object], reach)
    kinds = [str(k) for k in cast(list[object], order)]
    values: list[float] = []
    for kind in kinds:
        value = r.get(kind)
        if not isinstance(value, (int, float)) or float(value) < 0.0:
            return None
        values.append(float(value))
    height = float(cast(float, seat["height_m"]))
    chosen = kinds[0]
    for i in range(1, len(kinds)):
        if height >= (values[i - 1] + values[i]) * 0.5:
            chosen = kinds[i]
    return kinds[0] if values[kinds.index(chosen)] < height else chosen


def unreached(seat: Mapping[str, object]) -> bool:
    """Also `cut` (coordinator decision D-s4-1, 2026-11-30; the client's `Human.seat_unreached`): the
    body's reach (`reach_m`: the seat height from which the take's seated pose, on this body, just stands
    the soles on the floor) on the set the seat takes (`set_for`, decision 2 of 2026-12-01) is below the
    seat -- its legs do not reach the floor from that take. Re-judged from the recorded reaches; a record
    without them is not cut."""
    reach = seat.get("reach_m")
    chosen = set_for(seat)
    if not isinstance(reach, Mapping) or chosen is None:
        return False
    height = float(cast(float, seat["height_m"]))
    r = cast(Mapping[str, object], reach).get(chosen)
    return isinstance(r, (int, float)) and 0.0 <= float(r) < height


@dataclass(frozen=True)
class Cut:
    body: str
    height_m: float
    flexion_deg: float

    def line(self) -> str:
        if self.flexion_deg != self.flexion_deg:  # NaN: cut because the legs do not reach
            return f"CUT {self.body} seat {self.height_m:.3f} m: the legs do not reach the floor from its set"
        return (
            f"CUT {self.body} seat {self.height_m:.3f} m: the played clips bend the hip to "
            f"{self.flexion_deg:.1f} deg (range ends at {ROM_DEG['hip_flexion'][1]:.1f})"
        )


def cuts(report: Mapping[str, object]) -> list[Cut]:
    """Every cut body/seat pair of a run, named."""
    return [
        Cut(
            str(row["id"]),
            float(cast(float, s["height_m"])),
            float(cast(float, s.get("seat_flexion_deg", "nan"))),
        )
        for row in cast(list[dict[str, object]], report["bodies"])
        for s in cast(list[dict[str, object]], row["seats"])
        if is_cut(s)
    ]


def tally(report: Mapping[str, object], found: Sequence[Failure]) -> tuple[int, int, int]:
    """(passes, cut, misses) over the body/seat pairs of a run: a pair misses when any of its rows does."""
    missed = {(f.body, f.seat) for f in found}
    passes = cut = 0
    for row in cast(list[dict[str, object]], report["bodies"]):
        for s in cast(list[dict[str, object]], row["seats"]):
            if is_cut(s):
                cut += 1
            elif (str(row["id"]), seat_label(s)) not in missed:
                passes += 1
    return passes, cut, len(missed)


def failures(
    body: str,
    seats: Sequence[Mapping[str, object]],
    sink_mm: float,
    float_mm: float,
    seat_mm: float,
) -> list[Failure]:
    """Every miss of one body: each recorded extreme against its bound. A measure that is missing fails. A
    `cut` seat is skipped (`is_cut`); a seat recorded cut whose flexion does not pass the range is a miss."""
    out: list[Failure] = []
    for seat in seats:
        label = seat_label(seat)
        if seat.get("cut"):
            if not is_cut(seat):
                if seat.get("unreached"):
                    why = "its set's reach below the seat"
                    out.append(Failure(body, label, "-", "recorded cut, reach", 0.0, -1, why))
                    continue
                flex = float(cast(float, seat.get("seat_flexion_deg", 0.0)))
                bound = f"above {ROM_DEG['hip_flexion'][1]} (ROM_DEG)"
                out.append(Failure(body, label, "-", "recorded cut, hip flexion", flex, -1, bound))
            out += _placed(body, label, seat)
            continue
        clips = cast(Mapping[str, Mapping[str, object]], seat.get("clips", {}))
        for clip in CLIPS:
            c = clips.get(clip)
            if c is None or int(cast(int, c.get("frames", 0))) <= 0:
                out.append(Failure(body, label, clip, "no frames", 0.0, -1, "a measured clip"))
                continue
            for joint, (lo, hi) in ROM_DEG.items():
                keys = ["spine_flexion"] if joint == "spine_flexion" else [f"{s}_{joint}" for s in SIDES]
                for key in keys:
                    span = _span(c, key)
                    if span is None:
                        out.append(Failure(body, label, clip, f"{key}: no measurement", 0.0, -1, "a reading"))
                        continue
                    bound = f"{lo}..{hi} deg (ROM_DEG, mwcast/sit_gates.py)"
                    if span[0] < lo:
                        out.append(Failure(body, label, clip, key, span[0], int(span[1]), bound))
                    if span[2] > hi:
                        out.append(Failure(body, label, clip, key, span[2], int(span[3]), bound))
            out += _ground(body, label, clip, c, sink_mm)
            if clip == "SitIdle" and seat.get("set") in FEET_ON_FLOOR:
                for side in SIDES:
                    span = _span(c, f"{side}_foot_mm")
                    if span is not None and span[2] > float_mm:
                        bound = f"+{float_mm} mm ({FLOAT})"
                        out.append(
                            Failure(
                                body,
                                label,
                                clip,
                                f"{side} foot over the floor (mm)",
                                span[2],
                                int(span[3]),
                                bound,
                            )
                        )
            if clip == "SitIdle":
                span = _span(c, "seat_contact_mm")
                if span is None:
                    out.append(
                        Failure(body, label, clip, "seat contact: no measurement", 0.0, -1, "a reading")
                    )
                else:
                    for value, frame in ((span[0], span[1]), (span[2], span[3])):
                        if abs(value) > seat_mm:
                            out.append(
                                Failure(
                                    body,
                                    label,
                                    clip,
                                    "seat contact (mm)",
                                    value,
                                    int(frame),
                                    f"+-{seat_mm} mm (G-13)",
                                )
                            )
        # the cross-fade out of the standing loop: the standing loop's own rows, and only those (XFADE)
        fade = clips.get(XFADE)
        if fade is not None and int(cast(int, fade.get("frames", 0))) > 0:
            out += _ground(body, label, XFADE, fade, sink_mm)
    return out


def _placed(body: str, label: str, seat: Mapping[str, object]) -> list[Failure]:
    """A `cut` seat's placed seated loop (drawn by the game in one frame, no clip played through it):
    GIRDLE's rows on every frame of it. A missing record fails."""
    clips = cast(Mapping[str, Mapping[str, object]], seat.get("clips", {}))
    c = clips.get(PLACED)
    if c is None or int(cast(int, c.get("frames", 0))) <= 0:
        return [Failure(body, label, PLACED, "no frames", 0.0, -1, "a measured placed seated loop")]
    out: list[Failure] = []
    for joint in GIRDLE:
        lo, hi = ROM_DEG[joint]
        for key in (f"{s}_{joint}" for s in SIDES):
            span = _span(c, key)
            if span is None:
                out.append(Failure(body, label, PLACED, f"{key}: no measurement", 0.0, -1, "a reading"))
                continue
            bound = f"{lo}..{hi} deg (ROM_DEG, mwcast/sit_gates.py)"
            if span[0] < lo:
                out.append(Failure(body, label, PLACED, key, span[0], int(span[1]), bound))
            if span[2] > hi:
                out.append(Failure(body, label, PLACED, key, span[2], int(span[3]), bound))
    return out


def _ground(body: str, label: str, clip: str, c: Mapping[str, object], sink_mm: float) -> list[Failure]:
    """The ground row (step-26 §15.1): each foot's lowest support point no deeper than `floor.sink.foot`."""
    out: list[Failure] = []
    for side in SIDES:
        span = _span(c, f"{side}_foot_mm")
        if span is None:
            out.append(Failure(body, label, clip, f"{side} foot: no measurement", 0.0, -1, "a reading"))
        elif span[0] < -sink_mm:
            out.append(
                Failure(
                    body,
                    label,
                    clip,
                    f"{side} foot under the floor (mm)",
                    span[0],
                    int(span[1]),
                    f"-{sink_mm} mm ({SINK})",
                )
            )
    return out


def judge(report: Mapping[str, object], tolerances: Tolerances) -> list[Failure]:
    sink = tolerances.bound(SINK)
    float_mm = tolerances.bound(FLOAT)
    seat_mm = seat_contact_mm()
    out: list[Failure] = []
    for row in cast(list[dict[str, object]], report["bodies"]):
        out += zero_failures(str(row["id"]), row)
        out += failures(str(row["id"]), cast(list[dict[str, object]], row["seats"]), sink, float_mm, seat_mm)
    return out


def table(report: Mapping[str, object]) -> str:
    """Per body and seat: the worst of each measure over the three clips."""
    head = ["body", "seat"] + [k for k in ROM_DEG] + ["foot_min_mm", "seat_mm"]
    lines = ["  ".join(head)]
    for row in cast(list[dict[str, object]], report["bodies"]):
        for seat in cast(list[dict[str, object]], row["seats"]):
            if seat.get("cut"):
                flex = seat.get("seat_flexion_deg")
                why = (
                    f"legs do not reach from its set, reach {seat.get('reach_m')}"
                    if seat.get("unreached")
                    else f"hip flexion {flex} deg"
                )
                lines.append(f"{row['id']}  {seat_label(seat)}  cut ({why})")
                continue
            clips = cast(Mapping[str, Mapping[str, object]], seat["clips"])
            cells = [str(row["id"]), seat_label(seat)]
            for joint in ROM_DEG:
                keys = ["spine_flexion"] if joint == "spine_flexion" else [f"{s}_{joint}" for s in SIDES]
                spans = [
                    s
                    for name, c in clips.items()
                    if name != XFADE
                    for k in keys
                    if (s := _span(c, k)) is not None
                ]
                cells.append(
                    f"{min(s[0] for s in spans):.1f}..{max(s[2] for s in spans):.1f}" if spans else "-"
                )
            feet = [
                s for c in clips.values() for k in ("left_foot_mm", "right_foot_mm") if (s := _span(c, k))
            ]
            cells.append(f"{min(s[0] for s in feet):.1f}" if feet else "-")
            idle = _span(clips.get("SitIdle", {}), "seat_contact_mm")
            cells.append(f"{idle[0]:+.1f}..{idle[2]:+.1f}" if idle else "-")
            lines.append("  ".join(cells))
    return "\n".join(lines)


def run(
    repo_root: Path,
    out: Path,
    chosen: Sequence[ground.Body],
    seats: Sequence[tuple[float, float]],
    environ: Mapping[str, str],
    plants: Sequence[str] = (),
) -> dict[str, object]:
    """Import the client project (a no-op when it is current) and run the probe; return its `sit.json`."""
    godot = pose_sheet.find_godot(environ)
    project = repo_root / pose_sheet.CLIENT
    out.mkdir(parents=True, exist_ok=True)
    listing = [
        {"id": b.id, "reference": True}
        if b.manifest is None
        else {"id": b.id, "manifest": str(b.manifest.resolve())}
        for b in chosen
    ]
    bodies = out / "bodies.json"
    bodies.write_text(json.dumps(listing, indent=2) + "\n", encoding="utf-8")
    result = out / "sit.json"
    result.unlink(missing_ok=True)
    pose_sheet.run_logged(
        [godot, "--headless", "--path", str(project), "--import"], out / "import.log", IMPORT_TIMEOUT_S
    )
    command = [
        godot,
        "--headless",
        "--path",
        str(project),
        "--fixed-fps",
        "30",
        "--script",
        PROBE,
        "--",
        "--bodies",
        str(bodies.resolve()),
        "--out",
        str(out.resolve()),
        "--seats",
        ",".join(f"{h}:{d}" for h, d in seats),
        *plants,
    ]
    pose_sheet.run_logged(command, out / "probe.log", PROBE_TIMEOUT_S)
    if not result.exists():
        raise SitGatesError(f"Godot wrote no {result}; see {out / 'probe.log'}")
    return cast(dict[str, object], json.loads(result.read_text(encoding="utf-8")))


# Where the played clips put the hands and the feet round a seat (PR S34-f, coordinator decision D-s4-2,
# 2026-11-30): the probe's `--zones` records, per body, seat and clip, the farthest forearm/hand/finger vertex
# above the seat to either side (`arm_lateral_mm`) and the farthest shin/foot/toe vertex below it to either
# side and forward (`leg_lateral_mm`, `leg_forward_mm`), from the pelvis point. The zones file keeps, per
# seat height, the most over every body that plays the clips there (a `cut` pair plays none); the street
# bench's generator draws its standards and armrests outside them
# (`tools/presentation/social_cafe/builders/streetscape.gd`).
ZONES = "clients/3d-spike/assets/characters/sit_zones.json"
ZONE_KEYS = {
    "arm_lateral_mm": "arm_lateral_m",
    "leg_lateral_mm": "leg_lateral_m",
    "leg_forward_mm": "leg_forward_m",
}


ZONE_SIDES = {
    "arm_left_mm": "arm_left_m",
    "arm_right_mm": "arm_right_m",
    "leg_left_mm": "leg_left_m",
    "leg_right_mm": "leg_right_m",
    "leg_forward_mm": "leg_forward_m",
}
# The held pose only (coordinator decision 2026-11-30, D-s4-2 (a)): a seat furnishing is kept clear of where
# the hands and feet rest while seated, the seated loop. The transitions' sweep (SitDown, StandUp) is judged
# where it meets drawn furniture by the no-clipping gate over the played clips (S34-f §5.7 item 4), not by
# these zones.
ZONE_CLIP = "SitIdle"
# The strict reading of D-s6-1 (operator, 2026-11-30): the seat's front edge and its backrest are allowed
# contact surfaces bound by `item.overlap.parts`, so a bench's back and its end standards are drawn clear of
# where the played clips (all three, every frame) put the trunk and the legs. The frames of `SitDown` under
# the cross-fade out of the standing loop (`SitDown.xfade`, §5.3) are the standing loop's, drawn in front of
# the seat, and are left out.
PLAYED_CLIPS = ("SitDown", "SitIdle", "StandUp")


def _merge_bins(entry: dict[str, object], name: str, bins: object, step: float, least: bool = False) -> None:
    """Fold a record's per-band maxima (band index -> mm) into `entry[name]` (band near edge, m -> m);
    with `least`, its per-band minima."""
    if not isinstance(bins, Mapping) or step <= 0.0:
        return
    into = cast(dict[str, float], entry.setdefault(name, {}))
    for k, mm in cast(Mapping[str, float], bins).items():
        edge = f"{int(k) * step:.2f}"
        value = float(mm) / 1000.0
        if least:
            into[edge] = round(min(into.get(edge, value), value), 4)
        else:
            into[edge] = round(max(into.get(edge, 0.0), value), 4)


def zones(report: Mapping[str, object]) -> list[dict[str, object]]:
    """Per seat height of a `--zones` run: the most of each zone measure over the bodies, in the seated loop
    (`ZONE_CLIP`), with each body's own (`by_body`, per side)."""
    by_height: dict[float, dict[str, object]] = {}
    step = float(cast(float, report.get("zone_bin_m", 0.0)))
    for row in cast(list[dict[str, object]], report["bodies"]):
        for seat in cast(list[dict[str, object]], row["seats"]):
            if seat.get("cut"):
                continue
            height = float(cast(float, seat["height_m"]))
            entry = by_height.setdefault(height, {"height_m": height, "bodies": [], "by_body": {}})
            clip = cast(Mapping[str, Mapping[str, object]], seat.get("clips", {})).get(ZONE_CLIP)
            if clip is None:
                continue
            for key, name in ZONE_KEYS.items():
                span = clip.get(key)
                if isinstance(span, list) and len(cast(list[object], span)) == 4:
                    most = float(cast(list[float], span)[2]) / 1000.0
                    entry[name] = round(max(float(cast(float, entry.get(name, 0.0))), most), 4)
            own: dict[str, object] = {"set": str(seat.get("set", ""))}
            for key, name in ZONE_SIDES.items():
                span = clip.get(key)
                if isinstance(span, list) and len(cast(list[object], span)) == 4:
                    own[name] = round(float(cast(list[float], span)[2]) / 1000.0, 4)
            cast(dict[str, object], entry["by_body"])[str(row["id"])] = own
            for kind in ("arm", "leg"):
                _merge_bins(entry, f"{kind}_lateral_by_forward_m", clip.get(f"{kind}_bins"), step)
            # the played clips, every frame of the three (D-s6-1): the trunk behind the pelvis point by height
            # over the seat (a back's setback), the shins and feet to either side by forward band (standards)
            records = cast(Mapping[str, Mapping[str, object]], seat.get("clips", {}))
            for name, record in records.items():
                if name not in PLAYED_CLIPS:
                    continue
                _merge_bins(entry, "trunk_back_by_height_m", record.get("trunk_bins"), step)
                _merge_bins(entry, "leg_played_lateral_by_forward_m", record.get("leg_bins"), step)
                # the shins and feet under the seat by depth below it, the nearest forward (decision (b),
                # 2026-12-01): a bench seat's front edge is drawn behind it
                _merge_bins(entry, "leg_front_by_drop_m", record.get("leg_front_bins"), step, least=True)
            cast(list[str], entry["bodies"]).append(str(row["id"]))
    return [by_height[h] for h in sorted(by_height)]


def clips_sha256(repo_root: Path) -> dict[str, str]:
    """The hash of each of CLIP_FILES as it is in the client now."""
    folder = repo_root / pose_sheet.CLIENT / "assets/characters"
    return {name: hashlib.sha256((folder / name).read_bytes()).hexdigest() for name in CLIP_FILES}


def write_zones(repo_root: Path, report: Mapping[str, object]) -> Path:
    """Write the zones file from a `--zones` run (refused for a planted run, or one without zones)."""
    plants = cast(dict[str, float], report.get("plants", {}))
    if (
        not report.get("ik", False)
        or float(plants.get("knee_deg", 0.0)) != 0.0
        or float(plants.get("lift_factor", 1.0)) != 1.0
        or float(plants.get("shrug_deg", 0.0)) != 0.0
    ):
        raise SitGatesError("a planted run is never recorded")
    seats = zones(report)
    if not seats or any(not all(n in s for n in ZONE_KEYS.values()) for s in seats):
        raise SitGatesError("no zone records: run cast.py sit-gates --zones")
    doc = {
        "format": 1,
        "about": (
            "Where the recorded seated loop (SitIdle of sit_chair_lib.glb, sit_stool_lib.glb) puts the "
            "hands and the feet round a seat, per seat height: the farthest forearm, hand or finger vertex "
            "above the seat to either side of the pelvis point (arm_lateral_m), and the farthest shin, foot "
            "or toe vertex below the seat to either side (leg_lateral_m) and forward (leg_forward_m), over "
            "every frame of the seated loop with the fit applied, on every body that sits there (a cut pair "
            "sits in one frame and is left out); by_body keeps each body's own per side. The transitions are "
            "judged where they meet drawn furniture by the no-clipping gate over the played clips, not here. "
            "A seat furnishing's standards and armrests are drawn outside these zones (PR S34-f, coordinator "
            "decisions D-s4-2, 2026-11-30). The same, per band of how far forward of the pelvis point a "
            "vertex is (arm_lateral_by_forward_m, leg_lateral_by_forward_m: the band's near edge, metres, "
            "band_m wide), so a part is kept clear only of what reaches where it stands. Over every frame of "
            "the three played clips (SitDown, SitIdle, StandUp; D-s6-1, strict reading, 2026-11-30): "
            "trunk_back_by_height_m, per band of height over the seat, the farthest hips, spine, chest, "
            "shoulder or neck vertex behind the pelvis point (a bench's back is drawn behind it); "
            "leg_played_lateral_by_forward_m, the shins' and feet's lateral reach per forward band (a "
            "bench's end standards stand clear of it); leg_front_by_drop_m, per band of depth below the seat "
            "top, the nearest any shin, foot or toe vertex comes forward of the pelvis point (a bench's seat "
            "front stands behind it; decision (b), 2026-12-01). The measure is checked against Godot's own "
            "skinning "
            "and a T-pose's span (sit_gates.gd --zones-check)."
        ),
        "measured_by": (
            "tools/character_pipeline/cast.py sit-gates --zones --write "
            "(clients/3d-spike/tools/sit_gates.gd; "
            f"Godot {report['godot']})"
        ),
        "band_m": float(cast(float, report.get("zone_bin_m", 0.0))),
        "seats": seats,
    }
    path = repo_root / ZONES
    path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
    return path


def write(
    repo_root: Path, report: Mapping[str, object], chosen: Sequence[ground.Body], tolerances: Tolerances
) -> list[Path]:
    """Record each body's `sit_gates` block. A planted run is refused."""
    plants = cast(dict[str, float], report.get("plants", {}))
    if (
        not report.get("ik", False)
        or float(plants.get("knee_deg", 0.0)) != 0.0
        or float(plants.get("lift_factor", 1.0)) != 1.0
        or float(plants.get("shrug_deg", 0.0)) != 0.0
    ):
        raise SitGatesError(f"a planted run (ik {report.get('ik')}, {plants}) is never recorded")
    rows = {str(r["id"]): r for r in cast(list[dict[str, object]], report["bodies"])}
    index_path = repo_root / pose_sheet.CLIENT / ground.INDEX
    index = json.loads(index_path.read_text())
    written: list[Path] = []
    clips = clips_sha256(repo_root)
    for body in chosen:
        row = rows.get(body.id)
        if row is None:
            continue
        # the zones' per-band records go to the zones file only (`write_zones`), not into every manifest
        seats = json.loads(json.dumps(row["seats"]))
        for seat in seats:
            for clip in cast(dict[str, dict[str, object]], seat.get("clips", {})).values():
                clip.pop("arm_bins", None)
                clip.pop("leg_bins", None)
                clip.pop("trunk_bins", None)
        block = {
            CLAV_ZERO: row.get(CLAV_ZERO),
            "seats": seats,
            "rom_deg": {k: list(v) for k, v in ROM_DEG.items()},
            "seat_mm": seat_contact_mm(),
            "tolerances": ground.TOLERANCES,
            "tolerances_sha256": tolerances.sha256,
            "clips_sha256": clips,
            "pass": not zero_failures(body.id, row)
            and not failures(
                body.id,
                cast(list[dict[str, object]], row["seats"]),
                tolerances.bound(SINK),
                tolerances.bound(FLOAT),
                seat_contact_mm(),
            ),
            "measured_by": (
                "tools/character_pipeline/cast.py sit-gates (clients/3d-spike/tools/sit_gates.gd, every "
                "frame of SitDown, SitIdle and StandUp, the fit applied, foot grounding on; "
                f"Godot {report['godot']})"
            ),
        }
        if body.manifest is None:
            index["characters"][body.id]["sit_gates"] = block
            continue
        manifest = json.loads(body.manifest.read_text())
        manifest["sit_gates"] = block
        body.manifest.write_text(json.dumps(manifest, indent=2) + "\n")
        written.append(body.manifest)
    index_path.write_text(json.dumps(index, indent=2) + "\n")
    written.append(index_path)
    return written
