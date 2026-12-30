# SPDX-License-Identifier: GPL-2.0-or-later
"""Recorded clips from a BVH take -> one GLB of named actions, retargetable through the client's bone map
(PR S26-c-pose, `DEP-146`; PR S34-f C1, `DEP-166`). Replaces `stand_from_bvh.py`, whose steps it keeps unchanged.

    blender --background --factory-startup --python-exit-code 1 --python clip_from_bvh.py -- \
        <spec.json> <take.bvh> <out.glb> [<out.json>]

The spec (committed beside this script, `clips/<name>.json`) names the take's SHA-256, its rig (joint names and the
joints folded away), its units, and the actions to cut. Nothing here is a pose number. For each take the script:

1. checks the take's SHA-256 against the spec and imports it with Blender's own BVH importer;
2. makes a copy of its skeleton without the joints the humanoid profile does not have, every remaining bone
   following the recording in world space (Copy Transforms, baked with visual keying), so no rotation of the
   recording is lost; for a spec with `rest_frame`, that copy's rest is the performer's own standing pose at that
   frame (turned rigidly about the vertical to the rest's facing), because the client retargets each frame as a
   rotation from the rest and the CMU conversion's rest is not a standing pose (PR S34-f C1 repair); for a spec with
   `rest_align`, each clavicle of that rest is then raised by the angle the standing library's rest holds the
   clavicle above its standing loop, measured from that library (I-34f-7 amended 2026-12-05, operator approved), so
   the performer's relaxed stance plays as the standing loop's;
3. renames the bones to the `mixamorig_*` names the 3D client's bone map (`vitruvian_bonemap.tres`) maps onto
   `SkeletonProfileHumanoid`, so the clips retarget through the same import path as every body;
4. cuts each action from the take. Two kinds:
   - `standing-loop` (100STYLE's idle, unchanged from `stand_from_bvh.py`): the standing part of the take, looped
     at the pair of frames whose poses are closest, the hips' horizontal drift (mean and linear trend) removed;
   - `frames` (the sitting takes): the frame range the spec names, chosen by viewing the take and recorded in the
     PR ledger. `loop: true` closes the loop as above inside that range and removes the drift; with
     `there_and_back: true` beside it the whole range plays forward and then backward instead, so the loop ends in
     the pose it starts in whatever the recording does between (#1058); with `spread_step_deg: <degrees>` beside it
     the step that each joint still makes where the loop starts over is spread over the loop, if none is larger than that
     (`loop_ends.py`); otherwise the hips' whole horizontal path is
     taken off the clip and written to the sidecar JSON instead, so the client can play it as the body's own path to
     the seat (`human.gd`), scaled to the seat's depth (S34-f SD-34f-2);
   and, for a take with `face_frame`, turns the whole take about the vertical so the performer faces the rest
   pose's facing at that frame (the facing is measured, from the two thigh joints; the take keeps every rotation
   relative to it);
5. exports the skeleton with a one-triangle mesh skinned to the hips (Godot builds a `Skeleton3D` only for a skin
   some mesh uses; `tools/animation_trim.py` does the same) and the actions.

The sidecar (`<out.json>`, takes with `frames` actions only) records per action its length, its frame range, and
the hips' horizontal path in the faced frame, in units of the take's rest hips height (the client's import
normalises the hips' position track by the same height, so a body of any size scales it by its own).
"""

import hashlib
import json
import math
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Quaternion, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))  # Blender runs a script without its folder on the path
import loop_ends  # noqa: E402

args = sys.argv[sys.argv.index("--") + 1 :]
SPEC, BVH, OUT = args[0], args[1], args[2]
SIDE = args[3] if len(args) > 3 else None
spec = json.load(open(SPEC))

digest = hashlib.sha256(open(BVH, "rb").read()).hexdigest()
if digest != spec["sha256"]:
    raise SystemExit(f"clip_from_bvh: {BVH} has SHA-256 {digest}, the spec pins {spec['sha256']}")


def clavicle_elevation(pos: dict, side: str) -> float:
    """The clavicle's elevation, degrees: the clavicle joint -> shoulder joint vector against the thorax's up axis
    (chest joint -> neck joint), from joint positions keyed by the client's names (`mixamorig_` dropped). The same
    measure as the client's `JointAngles.clavicle_elevation` (Chest = mixamorig_Spine1, vitruvian_bonemap.tres)."""
    up = (pos["Neck"] - pos["Spine1"]).normalized()
    clav = (pos[f"{side}Arm"] - pos[f"{side}Shoulder"]).normalized()
    return math.degrees(math.asin(max(-1.0, min(1.0, clav.dot(up)))))


def standing_rest_offsets(library: str) -> dict:
    """`rest_align` (I-34f-7 amended 2026-12-05, operator approved; PR S34-f §15 session 14): per side, how far the
    standing library's rest holds the clavicle above its own standing loop, degrees -- the loop's mean clavicle
    elevation over every frame of its action, less the rest's, by `clavicle_elevation`, negated. Measured here from
    the committed library, never typed."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=library)
    arm = next(o for o in bpy.context.scene.objects if o.type == "ARMATURE")
    # the standing loop by its exact name (`stand_lib.json`'s one action); any other match is refused, so an added
    # action never changes what is measured (red team, 2026-12-06)
    named = [a for a in bpy.data.actions if a.name == STAND_ACTION]
    if len(named) != 1:
        raise SystemExit(f"clip_from_bvh: {library} has {len(named)} actions named {STAND_ACTION!r}, not one")
    action = named[0]
    arm.animation_data_create()
    arm.animation_data.action = action

    def joints(rest: bool) -> dict:
        out = {}
        for b in arm.pose.bones:
            key = b.name.removeprefix("mixamorig_")
            out[key] = (arm.data.bones[b.name].head_local if rest else b.head).copy()
        return out

    rest = joints(True)
    lo, hi = (round(x) for x in action.frame_range)
    sums = {"Left": 0.0, "Right": 0.0}
    for f in range(lo, hi + 1):
        bpy.context.scene.frame_set(f)
        p = joints(False)
        for side in sums:
            sums[side] += clavicle_elevation(p, side)
    n = hi - lo + 1
    out = {side: clavicle_elevation(rest, side) - sums[side] / n for side in sums}
    print(f"clip_from_bvh: {library}: {action.name} frames {lo}..{hi}; its rest holds the clavicles "
          f"L {out['Left']:+.3f} R {out['Right']:+.3f} deg above the loop's mean")
    return out


ALIGN = None
# the standing library's loop (`clips/stand_lib.json` names its one action so)
STAND_ACTION = "Stand"
if "rest_align" in spec:
    if "rest_frame" not in spec:
        raise SystemExit("clip_from_bvh: rest_align aligns a rest_frame's rest; the spec has no rest_frame")
    ALIGN = standing_rest_offsets(str((Path(SPEC).parent / spec["rest_align"]["library"]).resolve()))

# each rig's joint -> the mixamorig name the client's bone map uses (vitruvian_bonemap.tres); joints folded away
RIGS = {
    # 100STYLE (Mason, Starke & Komura 2022): four chest joints, the humanoid profile has three
    "100style": (
        {"Hips": "Hips", "Chest": "Spine", "Chest2": "Spine1", "Chest3": "Spine2", "Neck": "Neck", "Head": "Head"},
        {
            "Collar": "Shoulder", "Shoulder": "Arm", "Elbow": "ForeArm", "Wrist": "Hand",
            "Hip": "UpLeg", "Knee": "Leg", "Ankle": "Foot", "Toe": "ToeBase",
        },
        ["Chest4"],
    ),
    # CMU Graphics Lab Motion Capture Database, B. Hahne's MotionBuilder-friendly BVH conversion (2010): a hip
    # joint each side, a lower back, two neck joints and two finger joints and a thumb each hand
    "cmu": (
        {"Hips": "Hips", "LowerBack": "Spine", "Spine": "Spine1", "Spine1": "Spine2", "Neck": "Neck", "Head": "Head"},
        {
            "Shoulder": "Shoulder", "Arm": "Arm", "ForeArm": "ForeArm", "Hand": "Hand",
            "UpLeg": "UpLeg", "Leg": "Leg", "Foot": "Foot", "ToeBase": "ToeBase",
        },
        ["LHipJoint", "RHipJoint", "Neck1", "LeftFingerBase", "LeftHandIndex1", "LThumb",
         "RightFingerBase", "RightHandIndex1", "RThumb"],
    ),
}
centre, sided, DROPPED = RIGS[spec["rig"]]
NAMES = dict(centre)
for side in ("Left", "Right"):
    NAMES |= {f"{side}{k}": f"{side}{v}" for k, v in sided.items()}

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_anim.bvh(filepath=BVH, global_scale=spec["scale"], update_scene_fps=True, update_scene_duration=True)
src = next(o for o in bpy.context.scene.objects if o.type == "ARMATURE")
scene = bpy.context.scene
f0, f1 = scene.frame_start, scene.frame_end
tag = "clip_from_bvh"
print(f"{tag}: {BVH}: {f1 - f0 + 1} frames at {scene.render.fps} fps; bones {[b.name for b in src.data.bones]}")
hips_rest = src.data.bones["Hips"].head_local
print(f"{tag}: rest hips at {tuple(round(c, 3) for c in hips_rest)} (BVH units)")
src_hips = src.pose.bones["Hips"]


def pose_at(frame: int) -> list:
    scene.frame_set(frame)
    return [pb.matrix_basis.to_quaternion().copy() for pb in src.pose.bones]


def closest_loop(a0: int, a1: int) -> tuple:
    """The pair (start, end) in a0..a1 with the closest poses (sum of the bones' local rotation angles), the loop at
    least half the range (searched every 4 frames, then refined frame by frame round the best pair)."""
    poses = {f: pose_at(f) for f in range(a0, a1 + 1)}

    def distance(fa: int, fb: int) -> float:
        return sum(qa.rotation_difference(qb).angle for qa, qb in zip(poses[fa], poses[fb]))

    half = (a1 - a0) // 2
    best_pair, best_d = (a0, a1), math.inf
    for fa in range(a0, a0 + half + 1, 4):
        for fb in range(fa + half, a1 + 1, 4):
            d = distance(fa, fb)
            if d < best_d:
                best_pair, best_d = (fa, fb), d
    fa0, fb0 = best_pair
    for fa in range(max(a0, fa0 - 3), min(a0 + half, fa0 + 3) + 1):
        for fb in range(max(fa + half, fb0 - 3), min(a1, fb0 + 3) + 1):
            d = distance(fa, fb)
            if d < best_d:
                best_pair, best_d = (fa, fb), d
    print(f"{tag}: loop {best_pair[0]}..{best_pair[1]} ({(best_pair[1] - best_pair[0]) / scene.render.fps:.2f} s), "
          f"closing distance {math.degrees(best_d):.2f} deg summed over {len(poses[best_pair[0]])} joints")
    return best_pair


def play_back(rig, a: int, b: int) -> None:
    """The keyed action of `rig` over a..b goes on to 2b - a with the same recorded poses in the opposite order: frame
    b + k is frame b - k. No pose is changed."""
    for f in range(b - 1, a - 1, -1):
        scene.frame_set(f)
        for pb in rig.pose.bones:
            turned = "rotation_quaternion" if pb.rotation_mode == "QUATERNION" else "rotation_euler"
            for channel in ("location", turned, "scale"):
                pb.keyframe_insert(channel, frame=2 * b - f)
    print(f"{tag}: {a}..{b} played there and back: {2 * (b - a) / scene.render.fps:.3f} s")


def spread_step(rig, name: str, a: int, b: int, limit_deg: float) -> None:
    """The keyed action of `rig` over a..b ends in the pose it starts in (`loop_ends.spread`, bone by bone). The first
    frame keeps its pose: the client reads a seat's reach and the hips' height over it there."""
    frames = range(a, b + 1)
    tracks = {pb.name: ([], [], []) for pb in rig.pose.bones}
    for f in frames:
        scene.frame_set(f)
        for pb in rig.pose.bones:
            place, turn, size = pb.matrix_basis.decompose()
            for track, value in zip(tracks[pb.name], (tuple(turn), tuple(place), size)):
                track.append(value)
    steps = {}
    for bone, (turns, places, sizes) in tracks.items():
        try:
            turns, places, steps[bone] = loop_ends.spread(turns, places, limit_deg)
        except loop_ends.LoopError as error:
            raise SystemExit(f"{tag}: {name}: {bone}: {error}") from error
        tracks[bone] = (turns, places, sizes)
    for i, f in enumerate(frames):
        scene.frame_set(f)
        for pb in rig.pose.bones:
            turns, places, sizes = tracks[pb.name]
            pb.matrix_basis = Matrix.LocRotScale(Vector(places[i]), Quaternion(turns[i]), sizes[i])
            pb.keyframe_insert("location", frame=f)
            pb.keyframe_insert("rotation_quaternion" if pb.rotation_mode == "QUATERNION" else "rotation_euler", frame=f)
    worst = max(steps, key=steps.get)
    print(f"{tag}: {name}: {a}..{b}: the loop ends as it starts; the largest step spread over it is {steps[worst]:.2f} deg ({worst})")


def standing_part() -> tuple:
    """100STYLE's idle take walks in, stands and walks out. The standing part is the longest run of frames in which
    both ankles stay within FOOT_PLANT_M of their median position over the take (a planted foot; the take stands for
    most of its length, so the median is the standing position)."""
    FOOT_PLANT_M = 0.02  # method constant: a planted foot's drift, well above optical mocap noise (~1 mm)
    ankles = [src.pose.bones["LeftAnkle"], src.pose.bones["RightAnkle"]]
    pos = []
    for f in range(f0, f1 + 1):
        scene.frame_set(f)
        pos.append([(src.matrix_world @ a.matrix).translation.copy() for a in ankles])

    def median(vals):
        s = sorted(vals)
        return s[len(s) // 2]

    med = [Vector((median([p[k].x for p in pos]), median([p[k].y for p in pos]), 0.0)) for k in range(2)]
    planted = [all((Vector((p[k].x, p[k].y, 0.0)) - med[k]).length < FOOT_PLANT_M for k in range(2)) for p in pos]
    run_a, run_len, cur_a = f0, 0, None
    for i, ok in enumerate(planted + [False]):
        if ok and cur_a is None:
            cur_a = i
        elif not ok and cur_a is not None:
            if i - cur_a > run_len:
                run_a, run_len = cur_a, i - cur_a
            cur_a = None
    a0, a1 = f0 + run_a, f0 + run_a + run_len - 1
    print(f"{tag}: standing part {a0}..{a1} ({run_len / scene.render.fps:.2f} s of {(f1 - f0 + 1) / scene.render.fps:.2f} s)")
    return a0, a1


# the actions' frame ranges
cuts = []
for act in spec["actions"]:
    if act["kind"] == "standing-loop":
        cuts.append((act, *closest_loop(*standing_part())))
    elif act.get("loop") and not act.get("there_and_back"):
        cuts.append((act, *closest_loop(*act["frames"])))
    else:
        cuts.append((act, *act["frames"]))

# the target skeleton: a copy without the folded joints
tgt = src.copy()
tgt.data = src.data.copy()
tgt.animation_data_clear()
scene.collection.objects.link(tgt)
bpy.context.view_layer.objects.active = tgt
for o in scene.objects:
    o.select_set(o == tgt)
bpy.ops.object.mode_set(mode="EDIT")
eb = tgt.data.edit_bones
for name in DROPPED:
    parent = eb[name].parent
    for child in list(eb[name].children):
        child.use_connect = False
        child.parent = parent
    eb.remove(eb[name])
# the rest stands on the floor: the BVH's rest has the hips at the origin, and the client normalises the hips'
# position track by the rest hips height (`Normalize Position Tracks`), so the rest is lifted by its lowest joint
lift = -min(min(b.head.z, b.tail.z) for b in eb)
for b in eb:
    b.head.z += lift
    b.tail.z += lift
rest_hips_h = eb["Hips"].head.z
print(f"{tag}: rest lifted {lift:.3f} m (hips rest height {rest_hips_h:.3f} m)")


def facing(left: Vector, right: Vector) -> float:
    """The heading (radians about +z) a body faces whose left thigh joint is at `left` and right at `right`."""
    lateral = Vector((left.x - right.x, left.y - right.y, 0.0))
    ahead = Vector((0.0, 0.0, 1.0)).cross(lateral)
    return math.atan2(ahead.y, ahead.x)


turn = 0.0
if "face_frame" in spec:
    thigh_l = next(k for k, v in NAMES.items() if v == "LeftUpLeg")
    thigh_r = next(k for k, v in NAMES.items() if v == "RightUpLeg")
    rest = facing(eb[thigh_l].head, eb[thigh_r].head)
    scene.frame_set(spec["face_frame"])
    lt = src.pose.bones[thigh_l].matrix.translation
    rt = src.pose.bones[thigh_r].matrix.translation
    turn = rest - facing(lt, rt)
    print(f"{tag}: the take turned {math.degrees(turn):+.1f} deg about +z so the performer faces the rest's facing "
          f"at frame {spec['face_frame']}")

if "rest_frame" in spec:
    # The rest becomes the performer's own standing pose at `rest_frame` (S34-f C1 repair). The client retargets
    # each frame as a rotation from the rest (Godot's rest fixer keeps the pose relative to the rest), and every
    # body's rest is a neutral standing pose. The CMU conversion's rest is not one: its hip joints sit 27 deg in
    # front of the root, so the recording turns the root ~27 deg while the performer stands upright, and a body
    # played from that rest stood with its pelvis pitched by that much. The standing frame is a recorded pose,
    # turned rigidly about the vertical to face the rest's facing and set back over the rest hips; no joint
    # rotation is written. The motion is baked in world space below, so it is the same whatever the rest is.
    thigh_l = next(k for k, v in NAMES.items() if v == "LeftUpLeg")
    thigh_r = next(k for k, v in NAMES.items() if v == "RightUpLeg")
    face_rest = facing(eb[thigh_l].head, eb[thigh_r].head)
    scene.frame_set(spec["rest_frame"])
    lt = src.pose.bones[thigh_l].matrix.translation
    rt = src.pose.bones[thigh_r].matrix.translation
    rest_turn = face_rest - facing(lt, rt)
    hips_now = src_hips.matrix.translation
    shift = Matrix.Translation(Vector((eb["Hips"].head.x, eb["Hips"].head.y, 0.0)))
    place = shift @ Matrix.Rotation(rest_turn, 4, "Z") @ Matrix.Translation(Vector((-hips_now.x, -hips_now.y, 0.0)))
    for b in eb:
        b.use_connect = False
    for b in eb:
        length = b.length
        b.matrix = place @ src.pose.bones[b.name].matrix
        b.length = length
    relift = -min(min(b.head.z, b.tail.z) for b in eb)
    for b in eb:
        b.head.z += relift
        b.tail.z += relift
    rest_hips_h = eb["Hips"].head.z
    print(f"{tag}: rest set to the standing pose at frame {spec['rest_frame']} (turned {math.degrees(rest_turn):+.1f} "
          f"deg, lifted {relift:+.3f} m; hips rest height {rest_hips_h:.3f} m)")
    if ALIGN is not None:
        # `rest_align` (I-34f-7 amended 2026-12-05, operator approved): the performer's standing frame is a relaxed
        # stance, while the standing library's rest holds the clavicles above its relaxed loop (100STYLE's T-pose).
        # The client plays a clip as rotations from its rest, so each clavicle's rest here is raised by the standing
        # library's measured offset (`standing_rest_offsets`): the performer's relaxed stance then plays as the
        # standing loop's. The clavicle and the bones it carries turn rigidly about the clavicle joint (the axis
        # across the clavicle and the thorax's up), so only the clavicle's rest changes; the motion is baked in
        # world space below and is unchanged. No pose is keyed.
        by_name = {v: k for k, v in NAMES.items()}

        def rest_pos() -> dict:
            return {v: eb[k].head.copy() for k, v in NAMES.items() if k in eb}

        for side, deg in ALIGN.items():
            pos = rest_pos()
            before = clavicle_elevation(pos, side)
            up = (pos["Neck"] - pos["Spine1"]).normalized()
            clav = eb[by_name[f"{side}Shoulder"]]
            axis = (pos[f"{side}Arm"] - pos[f"{side}Shoulder"]).normalized().cross(up).normalized()
            pivot = clav.head.copy()
            turn_m = Matrix.Translation(pivot) @ Matrix.Rotation(math.radians(deg), 4, axis) @ Matrix.Translation(-pivot)
            for b in [clav, *clav.children_recursive]:
                b.transform(turn_m)
            after = clavicle_elevation(rest_pos(), side)
            print(f"{tag}: rest_align {side} clavicle {before:+.3f} -> {after:+.3f} deg (raised {deg:+.3f} deg)")

bpy.ops.object.mode_set(mode="POSE")
for pb in tgt.pose.bones:
    c = pb.constraints.new("COPY_TRANSFORMS")
    c.target = src
    c.subtarget = pb.name
    c.target_space = "WORLD"
    c.owner_space = "WORLD"

spin = Matrix.Rotation(turn, 4, "Z")
seat_ref = None
sidecar = {"take": spec["take"], "sha256": spec["sha256"], "rest_hips_height_m": round(rest_hips_h, 4),
           "fps": scene.render.fps, "actions": {}}
if "face_frame" in spec:
    scene.frame_set(spec["face_frame"])
    seat_ref = (spin @ src_hips.matrix.translation).copy()
    # the take's own seated hips height above its floor (the BVH's ground plane), which places the take's seat
    sidecar["seated_hips_height_m"] = round(seat_ref.z, 4)
# the hips in the armature's own space (turned), for every action, before any key moves the armature object
hips_of = {}
for act, a, b in cuts:
    for f in range(a, b + 1):
        scene.frame_set(f)
        hips_of[f] = spin @ src_hips.matrix.translation
baked = []
for act, a, b in cuts:
    # the recording's own armature object is moved against what the action takes off the hips, frame by frame,
    # before the copy is baked (Blender's ground plane is x, y); the take's turn is applied the same way
    frames = list(range(a, b + 1))
    world = [hips_of[f] for f in frames]
    n = len(frames)
    if act["kind"] == "standing-loop" or act.get("loop"):
        # the hips' horizontal drift: the mean ground-plane position and its linear trend over the loop are removed;
        # the take's sway stays
        mean = sum(world, Vector()) / n
        ts = [(f - a) / max(b - a, 1) for f in frames]
        tm = sum(ts) / n
        slope = sum(((t - tm) * (w - mean) for t, w in zip(ts, world)), Vector()) / max(sum((t - tm) ** 2 for t in ts), 1e-9)
        offsets = [mean + slope * (ts[i] - tm) for i in range(n)]
        print(f"{tag}: {act['name']}: hips horizontal drift removed: mean ({mean.x:.3f}, {mean.y:.3f}) m, "
              f"trend ({slope.x:.3f}, {slope.y:.3f}) m per loop")
    else:
        # the whole horizontal path comes off the clip and goes to the sidecar, relative to the seated hips
        offsets = list(world)
        path = [[round((f - a) / scene.render.fps, 4),
                 round((w.x - seat_ref.x) / rest_hips_h, 4), round((w.y - seat_ref.y) / rest_hips_h, 4)]
                for f, w in zip(frames, world)][::4]
        sidecar["actions"][act["name"]] = {"frames": [a, b], "length_s": round((b - a) / scene.render.fps, 4),
                                           "hips_path": path}
        print(f"{tag}: {act['name']}: hips path from ({path[0][1]:+.3f}, {path[0][2]:+.3f}) to "
              f"({path[-1][1]:+.3f}, {path[-1][2]:+.3f}) rest hips heights")
    for i, f in enumerate(frames):
        if turn:
            src.rotation_euler = (0.0, 0.0, turn)
            src.keyframe_insert("rotation_euler", frame=f)
        src.location = Vector((-offsets[i].x, -offsets[i].y, 0.0))
        src.keyframe_insert("location", frame=f)
    if len(cuts) > 1:
        tgt.animation_data_create()
        tgt.animation_data.action = None
    bpy.ops.nla.bake(
        frame_start=a,
        frame_end=b,
        only_selected=False,
        visual_keying=True,
        clear_constraints=len(cuts) == 1,
        use_current_action=True,
        bake_types={"POSE"},
    )
    action = tgt.animation_data.action
    action.name = act["name"]
    if act.get("there_and_back"):
        play_back(tgt, a, b)
    limit = loop_ends.limit_of(act)
    if limit is not None:
        spread_step(tgt, act["name"], a, b, limit)
    if len(cuts) > 1:
        action.use_fake_user = True
        track = tgt.animation_data.nla_tracks.new()
        track.name = act["name"]
        track.strips.new(act["name"], int(action.frame_range[0]), action)
        tgt.animation_data.action = None
    baked.append(action)
bpy.ops.object.mode_set(mode="OBJECT")
if len(cuts) > 1:
    for pb in tgt.pose.bones:
        for c in list(pb.constraints):
            pb.constraints.remove(c)

# the client's names
for bone in tgt.data.bones:
    bone.name = "mixamorig_" + NAMES[bone.name]
tgt.name = tgt.data.name = spec["name"]

# a one-triangle mesh skinned to the hips, and the export
mesh = bpy.data.meshes.new(spec["name"] + "_skin")
h = tgt.data.bones["mixamorig_Hips"].head_local
mesh.from_pydata([h, h + Vector((0.01, 0, 0)), h + Vector((0, 0.01, 0))], [], [(0, 1, 2)])
ob = bpy.data.objects.new(spec["name"] + "_skin", mesh)
scene.collection.objects.link(ob)
ob.parent = tgt
ob.vertex_groups.new(name="mixamorig_Hips").add([0, 1, 2], 1.0, "REPLACE")
mod = ob.modifiers.new("Armature", "ARMATURE")
mod.object = tgt
bpy.data.objects.remove(src, do_unlink=True)
for x in list(bpy.data.actions):
    if x not in baked:
        bpy.data.actions.remove(x)
for o in scene.objects:
    o.select_set(o in (tgt, ob))
if len(cuts) == 1:
    scene.frame_start, scene.frame_end = cuts[0][1], cuts[0][2]
bpy.ops.export_scene.gltf(
    filepath=OUT,
    export_format="GLB",
    use_selection=True,
    export_animations=True,
    export_animation_mode="ACTIONS" if len(cuts) == 1 else "NLA_TRACKS",
    export_force_sampling=True,
    export_frame_range=len(cuts) == 1,
    export_anim_slide_to_zero=True,
    export_def_bones=False,
)
print(f"{tag}: wrote {OUT}")
if SIDE and sidecar["actions"]:
    with open(SIDE, "w") as fh:
        json.dump(sidecar, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(f"{tag}: wrote {SIDE}")
