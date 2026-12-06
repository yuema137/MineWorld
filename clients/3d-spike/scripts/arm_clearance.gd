## The standing arms clear the body: the offline-baked correction, applied by the Stand clip's own position (PR S26-ac
## revision 5, `.structured-coding/plans/mvp0/pr-s26ac-arm-clearance.md` §9a).
##
## Why it exists. The recorded idle (`Stand`, 100STYLE `Neutral`, `DEP-146`) is one performer's arms on every body. On
## a broad or bulky-clothed body the skinned arm crosses the body's own surface: G-9w measured up to 103 mm (step-26
## F-S26-15). The pipeline measures, per body and per Stand frame, the smallest shoulder abduction (and, where the
## forearm still meets the thigh, the smallest outward wrist offset) at which the arm clears the body by the contact
## tolerance (`cast.py arm-bake`, `mwcast/arm_bake.py`), and records it in a table beside the body. Nothing here
## searches or is tuned per body: the table is derived data with an input hash `scripts/check_cast.py` verifies.
##
## What it does, after the AnimationTree, `Posture`, `GroundContact` and `FootGrounding`, only in how the body is drawn:
##
## 1. It reads the Stand clip's playback position from the tree and interpolates the table between frames.
## 2. Each baked arm is turned outward about the body's forward axis through its shoulder joint by θ, then, where the
##    table holds an offset s, the wrist is moved outward by s along the body's lateral axis only (never forward, back
##    or up) by a two-bone solve with the elbow's pole held: the same solve the bake judged.
## 3. Both are scaled by Stand's weight in the locomotion blend (1 standing, 0 from walking pace on, 0 seated): a
##    linear approximation across cross-fades (§9a.4, AC-11 bounds it).
## 4. `LimitAngularVelocityModifier3D` after it holds the arm chains under `max_arm_deg_per_s`.
##
## Refusal. A table baked from another recording (its `stand_clip_sha256` is not the playing Stand's) or under another
## plant is not applied at all, and the body is named once in the log: a stale table never corrects a different
## recording, and the idle keeps driving. It sends nothing and writes no authoritative state.
class_name ArmClearance
extends SkeletonModifier3D

const DIR := "res://assets/characters/arm_clearance/"
const DATA := "res://assets/characters/arm_clearance.json"
const INDEX := "res://assets/characters/cast/index.json"
const SIDES := ["Left", "Right"]
const STAND_POSITION := "parameters/Locomotion/Stand/current_position"
const BLEND := "parameters/Locomotion/blend_position"

## Off: no body gets the modifier (the ground probe's `--arm-clearance off`, the asset-only reading).
static var enabled := true
## The adduction plant the probe applies (`pose_sheet.gd --plant-arm-adduct`); a table baked under another plant is
## refused. Always 0 in the client.
static var plant_deg := 0.0
static var _clip_hash := {}
static var _rate := -1.0

var human: Node3D
var tree: AnimationTree
## The walking pace at which Stand's weight in the locomotion blend reaches 0.
var walk_mps := 1.0
## Per side: {"theta": PackedFloat32Array, "shift": PackedFloat32Array}; only the baked sides.
var arms := {}
var frames := 0
var fps := 30.0
## This body's rest hips height over the one the table was baked at: the offset scales with the body. Measured on
## the first drawn frame, when the body is in the scene tree.
var hips_scale := -1.0
var _baked_hips_m := 0.0
## The correction applied in the last frame, per side: {"theta": deg, "shift": m} (diagnostics and the probe).
var last := {}
var _bones := {}
var _limit: LimitAngularVelocityModifier3D


## The modifier for body `id`, or null when there is no table (the town figure), the arm clearance is off, or the
## table is refused (logged once, naming the body).
static func for_body(h: Node3D, sk: Skeleton3D, id: String, stand: Animation) -> ArmClearance:
	if not enabled or id == "":
		return null
	var path := DIR + id + ".json"
	if not FileAccess.file_exists(path):
		return null
	var doc: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	var problem := check(doc, clip_sha256(stand), plant_deg)
	if problem != "":
		push_warning("ArmClearance: %s: %s; not applied" % [id, problem])
		return null
	var t: Dictionary = doc
	var ac := ArmClearance.new()
	ac.name = "ArmClearance"
	ac.human = h
	ac.frames = int(t["frames"])
	ac.fps = float(t["fps"])
	for side: String in (t["arms"] as Dictionary):
		var row: Dictionary = t["arms"][side]
		ac.arms[side] = {"theta": PackedFloat32Array(row["theta_deg"]), "shift": PackedFloat32Array(row["shift_m"])}
		ac._bones[side] = [sk.find_bone(side + "UpperArm"), sk.find_bone(side + "LowerArm"), sk.find_bone(side + "Hand")]
		if (ac._bones[side] as Array).has(-1):
			push_warning("ArmClearance: %s: no %s arm chain; not applied" % [id, side])
			return null
	ac._baked_hips_m = float(t["hips_m"])
	sk.add_child(ac)
	ac._build_limit(sk)
	return ac


## "" when `doc` is a table this body may apply, else why not: the format, the shape, the recording and the plant.
static func check(doc: Variant, stand_sha256: String, plant: float) -> String:
	if typeof(doc) != TYPE_DICTIONARY or int((doc as Dictionary).get("format", 0)) != 1:
		return "not a format-1 arm-clearance table"
	var t: Dictionary = doc
	for key in ["frames", "fps", "hips_m", "arms", "stand_clip_sha256", "plant_arm_adduct_deg"]:
		if not t.has(key):
			return "the table has no '%s'" % key
	if String(t["stand_clip_sha256"]) != stand_sha256:
		return "baked from another Stand recording (%s, playing %s)" % [
			String(t["stand_clip_sha256"]).left(12), stand_sha256.left(12)]
	if not is_equal_approx(float(t["plant_arm_adduct_deg"]), plant):
		return "baked under the adduction plant %s, running under %s" % [t["plant_arm_adduct_deg"], plant]
	for side: String in (t["arms"] as Dictionary):
		var row: Dictionary = t["arms"][side]
		if (row["theta_deg"] as Array).size() != int(t["frames"]) or (row["shift_m"] as Array).size() != int(t["frames"]):
			return "the %s arm's rows are not one per frame" % side
	return ""


## The recording's identity: SHA-256 over every track's path, type and keys (time and value). Cached per clip.
static func clip_sha256(anim: Animation) -> String:
	if anim == null:
		return ""
	var key := anim.get_instance_id()
	if _clip_hash.has(key):
		return _clip_hash[key]
	var ctx := HashingContext.new()
	ctx.start(HashingContext.HASH_SHA256)
	ctx.update(var_to_bytes([anim.length, anim.get_track_count()]))
	for t in anim.get_track_count():
		ctx.update(var_to_bytes([String(anim.track_get_path(t)), anim.track_get_type(t), anim.track_get_key_count(t)]))
		for k in anim.track_get_key_count(t):
			ctx.update(var_to_bytes([anim.track_get_key_time(t, k), anim.track_get_key_value(t, k)]))
	var out := ctx.finish().hex_encode()
	_clip_hash[key] = out
	return out


## The rate limit's value, read by reference from `arm_clearance.json` (which names `foot_grounding.json`'s
## `max_leg_deg_per_s`: the same reason, twice the fastest normal joint swing; it stops pops, not motion).
static func max_deg_per_s() -> float:
	if _rate > 0.0:
		return _rate
	var doc: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(DATA))
	var ref: Dictionary = doc["tunables"]["max_arm_deg_per_s"]["reference"]
	var src: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(String(ref["file"])))
	_rate = float(src["tunables"][String(ref["key"])]["value"])
	return _rate


func _build_limit(sk: Skeleton3D) -> void:
	var limit := LimitAngularVelocityModifier3D.new()
	limit.name = "ArmAngularLimit"
	sk.add_child(limit)
	limit.max_angular_velocity = deg_to_rad(max_deg_per_s())
	limit.chain_count = arms.size()
	var i := 0
	for side: String in arms:
		limit.set_root_bone_name(i, side + "UpperArm")
		limit.set_end_bone_name(i, side + "Hand")
		i += 1
	_limit = limit


## Reset the rate limit, so that it holds this correction's changes and never a switch of clip (`Human.set_gait`).
func reset_limit() -> void:
	if _limit != null:
		_limit.reset()


## Stand's weight in the locomotion blend: 1 standing, falling linearly to 0 at walking pace; 0 seated.
func stand_weight() -> float:
	if tree == null:
		return 0.0
	if String(tree.get("parameters/Mode/current_state")) == "sit":
		return 0.0
	var b := float(tree.get(BLEND))
	return clampf(1.0 - b / maxf(walk_mps, 1e-3), 0.0, 1.0)


## The table's θ (degrees) and s (metres) for `side` at clip time `t`, linearly between frames, cyclic.
func at(side: String, t: float) -> Vector2:
	var row: Dictionary = arms[side]
	var f := fposmod(t * fps, float(frames))
	var i0 := int(floorf(f)) % frames
	var i1 := (i0 + 1) % frames
	var u := f - floorf(f)
	var th: PackedFloat32Array = row["theta"]
	var sh: PackedFloat32Array = row["shift"]
	return Vector2(lerpf(th[i0], th[i1], u), lerpf(sh[i0], sh[i1], u))


func _process_modification() -> void:
	var sk := get_skeleton()
	if sk == null or tree == null:
		return
	if hips_scale < 0.0:
		var rest := sk.global_transform * sk.get_bone_global_rest(sk.find_bone("Hips"))
		var here := rest.origin.y - human.global_position.y
		hips_scale = here / _baked_hips_m if _baked_hips_m > 0.0 and here > 0.0 else 1.0
	var w := stand_weight()
	var t := float(tree.get(STAND_POSITION))
	var to_sk := sk.global_transform.affine_inverse()
	var fwd: Vector3 = to_sk.basis * human.global_transform.basis.z
	fwd = Vector3(fwd.x, 0.0, fwd.z).normalized()
	var left := Vector3.UP.cross(fwd).normalized()
	var unit := 1.0 / maxf(sk.global_transform.basis.get_scale().x, 1e-6)
	for side: String in arms:
		var v := at(side, t) * w
		last[side] = {"theta": v.x, "shift": v.y * hips_scale}
		if v.x == 0.0 and v.y == 0.0:
			continue
		var b: Array = _bones[side]
		var outward := left if side == "Left" else -left
		var up_pose := sk.get_bone_global_pose(b[0])
		var shoulder := up_pose.origin
		var elbow := sk.get_bone_global_pose(b[1]).origin
		var axis := fwd if (Basis(fwd, deg_to_rad(5.0)) * (elbow - shoulder)).dot(outward) > (elbow - shoulder).dot(outward) else -fwd
		if v.x != 0.0:
			up_pose.basis = Basis(axis, deg_to_rad(v.x)) * up_pose.basis
			sk.set_bone_global_pose(b[0], up_pose)
		if v.y != 0.0:
			_reach(sk, b, outward * v.y * hips_scale * unit)


## The wrist moved by `offset` (skeleton space) by a two-bone solve with the elbow's pole held (`arm_bake._two_bone`).
func _reach(sk: Skeleton3D, b: Array, offset: Vector3) -> void:
	var s := sk.get_bone_global_pose(b[0]).origin
	var e := sk.get_bone_global_pose(b[1]).origin
	var wr := sk.get_bone_global_pose(b[2]).origin
	var target := wr + offset
	var a := (e - s).length()
	var c := (wr - e).length()
	var to := target - s
	var d := to.length()
	if d >= a + c or d <= absf(a - c) or d < 1e-6:
		return
	var u := to / d
	var pole := e - s
	var side_v := pole - u * pole.dot(u)
	if side_v.length() < 1e-6:
		return
	side_v = side_v.normalized()
	var along := (a * a - c * c + d * d) / (2.0 * d)
	var new_e := s + u * along + side_v * sqrt(maxf(a * a - along * along, 0.0))
	var r1 := _between(e - s, new_e - s)
	var up_pose := sk.get_bone_global_pose(b[0])
	up_pose.basis = r1 * up_pose.basis
	sk.set_bone_global_pose(b[0], up_pose)
	var lo_pose := sk.get_bone_global_pose(b[1])
	var r2 := _between(r1 * (wr - e), target - new_e)
	lo_pose.basis = r2 * lo_pose.basis
	sk.set_bone_global_pose(b[1], lo_pose)


static func _between(a: Vector3, b: Vector3) -> Basis:
	var ua := a.normalized()
	var ub := b.normalized()
	var axis := ua.cross(ub)
	if axis.length() < 1e-9:
		return Basis()
	return Basis(axis.normalized(), atan2(axis.length(), ua.dot(ub)))


## The protagonist's id, the index's reference body (her table is found by it).
static func reference_id() -> String:
	var doc: Variant = JSON.parse_string(FileAccess.get_file_as_string(INDEX))
	if typeof(doc) != TYPE_DICTIONARY:
		return ""
	var chars: Dictionary = (doc as Dictionary).get("characters", {})
	for id: String in chars:
		if String((chars[id] as Dictionary).get("body", "")) == "reference":
			return id
	return ""
