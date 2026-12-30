## The arms clear the body: the offline-baked correction per locomotion clip, applied by each clip's own playback
## position and summed by the clips' blend weights (PR S26-ac revision 5, `.structured-coding/plans/mvp0/
## pr-s26ac-arm-clearance.md` §9a; PR S26-ad, `pr-s26ad-gait-arm-clearance.md` §2.3).
##
## Why it exists. The recorded clips (`Stand`, 100STYLE `Neutral`, `DEP-146`; `Walk` and `Jog_Fwd`, the UAL library)
## are one performer's arms on every body. On a broad or bulky-clothed body the skinned arm crosses the body's own
## surface: G-9w measured up to 103 mm standing (step-26 F-S26-15) and 60.5 mm walking (#794). The pipeline measures,
## per body, per clip and per clip frame, the smallest shoulder abduction (and, where the forearm still meets the
## thigh, the smallest outward wrist offset) at which the arm clears the body by the contact tolerance
## (`cast.py arm-bake`, `mwcast/arm_bake.py`), and records it in a table beside the body. Nothing here searches or is
## tuned per body: the table is derived data with an input hash `scripts/check_cast.py` verifies.
##
## What it does, after the AnimationTree, `Posture`, `GroundContact` and `FootGrounding`, only in how the body is drawn:
##
## 1. For each locomotion clip it reads the clip's blend weight and playback position (`Human.clip_weights`,
##    `Human.clip_position`, which know the tree layout) and interpolates that clip's rows between frames. Under the
##    blend space's `sync` a hidden clip keeps advancing, so a clip that takes over is read where it has got to.
## 2. θ = Σ w_c · θ_c(pos_c), and likewise s: a weighted sum, exact at weight 1 and a linear approximation on the
##    Stand ↔ Walk cross-fade, which G-9w judges at the full bound (§2.5). Above walking pace the blend is pinned to
##    the walk or the jog point, so one clip has weight 1.
## 3. Each baked arm is turned outward about the body's forward axis through its shoulder joint by θ, then, where s
##    is not 0, the wrist is moved outward by s along the body's lateral axis only (never forward, back or up) by a
##    two-bone solve with the elbow's pole held: the same solve the bake judged.
## 4. `LimitAngularVelocityModifier3D` after it holds the arm chains under `max_arm_deg_per_s`.
##
## A clip's block holds only the arms it baked: the strap grip's arm is skipped in `Stand` (S26-ac §9a.4b) and baked
## in `Walk` and `Jog_Fwd`, where the hand has let go.
##
## Refusal. A table baked from another recording (a clip block's `clip_sha256` is not the playing clip's) or under
## another plant is not applied at all, and the body is named once in the log: a stale table never corrects a
## different recording, and the clips keep driving. It sends nothing and writes no authoritative state.
class_name ArmClearance
extends SkeletonModifier3D

const DIR := "res://assets/characters/arm_clearance/"
const DATA := "res://assets/characters/arm_clearance.json"
const INDEX := "res://assets/characters/cast/index.json"
const SIDES := ["Left", "Right"]
const FORMAT := 2
## The baked clips: `Human.LOCOMOTION`, the blend space's points.
const CLIPS := ["Stand", "Walk", "Jog_Fwd"]

## Off: no body gets the modifier (the ground probe's `--arm-clearance off`, the asset-only reading).
static var enabled := true
## The adduction plant the probe applies (`pose_sheet.gd --plant-arm-adduct`); a table baked under another plant is
## refused. Always 0 in the client.
static var plant_deg := 0.0
static var _clip_hash := {}
static var _rate := -1.0

## The body (`Human`): its clips' weights and positions are read through it, which knows the tree layout.
var human: Human
## Per clip: {"frames": int, "fps": float, "arms": {side: {"theta": PackedFloat32Array, "shift": PackedFloat32Array}}};
## only the sides that clip baked.
var clips := {}
## This body's rest hips height over the one the table was baked at: the offset scales with the body. Measured on
## the first drawn frame, when the body is in the scene tree.
var hips_scale := -1.0
var _baked_hips_m := 0.0
## The correction applied in the last frame, per side: {"theta": deg, "shift": m} (diagnostics and the probe).
var last := {}
## Per side: [UpperArm, LowerArm, Hand] bone indices, for every side some clip baked.
var _bones := {}
var _limit: LimitAngularVelocityModifier3D
var _switched := false
## How many times faster than a real walk the gait is played (`Human.set_gait`): the rate limit grows with it.
var time_lapse := 1.0:
	set(v):
		if v != time_lapse and _limit != null:
			_limit.max_angular_velocity = deg_to_rad(max_deg_per_s()) * v
		time_lapse = v


## The modifier for body `id`, or null when there is no table (the town figure), the arm clearance is off, or the
## table is refused (logged once, naming the body). `anims` are the playing clips by name (`CLIPS`).
static func for_body(h: Human, sk: Skeleton3D, id: String, anims: Dictionary) -> ArmClearance:
	if not enabled or id == "":
		return null
	var path := DIR + id + ".json"
	if not FileAccess.file_exists(path):
		return null
	var doc: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	var hashes := {}
	for clip: String in CLIPS:
		hashes[clip] = clip_sha256(anims.get(clip) as Animation)
	var problem := check(doc, hashes, plant_deg)
	if problem != "":
		push_warning("ArmClearance: %s: %s; not applied" % [id, problem])
		return null
	var t: Dictionary = doc
	var ac := ArmClearance.new()
	ac.name = "ArmClearance"
	ac.human = h
	for clip: String in CLIPS:
		var block: Dictionary = t["clips"][clip]
		var arms := {}
		for side: String in (block["arms"] as Dictionary):
			var row: Dictionary = block["arms"][side]
			arms[side] = {"theta": PackedFloat32Array(row["theta_deg"]), "shift": PackedFloat32Array(row["shift_m"])}
			if not ac._bones.has(side):
				ac._bones[side] = [sk.find_bone(side + "UpperArm"), sk.find_bone(side + "LowerArm"),
					sk.find_bone(side + "Hand")]
				if (ac._bones[side] as Array).has(-1):
					push_warning("ArmClearance: %s: no %s arm chain; not applied" % [id, side])
					return null
		ac.clips[clip] = {"frames": int(block["frames"]), "fps": float(block["fps"]), "arms": arms}
	ac._baked_hips_m = float(t["hips_m"])
	sk.add_child(ac)
	ac._build_limit(sk)
	return ac


## "" when `doc` is a table this body may apply, else why not: the format, the shape, each clip's recording (`hashes`,
## clip name -> the playing clip's `clip_sha256`) and the plant.
static func check(doc: Variant, hashes: Dictionary, plant: float) -> String:
	if typeof(doc) != TYPE_DICTIONARY or int((doc as Dictionary).get("format", 0)) != FORMAT:
		return "not a format-%d arm-clearance table" % FORMAT
	var t: Dictionary = doc
	for key in ["hips_m", "clips", "plant_arm_adduct_deg"]:
		if not t.has(key):
			return "the table has no '%s'" % key
	if not is_equal_approx(float(t["plant_arm_adduct_deg"]), plant):
		return "baked under the adduction plant %s, running under %s" % [t["plant_arm_adduct_deg"], plant]
	for clip: String in CLIPS:
		if not (t["clips"] as Dictionary).has(clip):
			return "the table has no %s block" % clip
		var block: Dictionary = t["clips"][clip]
		for key in ["frames", "fps", "arms", "clip_sha256"]:
			if not block.has(key):
				return "the %s block has no '%s'" % [clip, key]
		var want := String(hashes.get(clip, ""))
		if String(block["clip_sha256"]) != want:
			return "baked from another %s recording (%s, playing %s)" % [clip, String(block["clip_sha256"]).left(12),
				want.left(12)]
		for side: String in (block["arms"] as Dictionary):
			var row: Dictionary = block["arms"][side]
			if (row["theta_deg"] as Array).size() != int(block["frames"]) \
					or (row["shift_m"] as Array).size() != int(block["frames"]):
				return "the %s arm's %s rows are not one per frame" % [side, clip]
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
	limit.chain_count = _bones.size()
	var i := 0
	for side: String in _bones:
		limit.set_root_bone_name(i, side + "UpperArm")
		limit.set_end_bone_name(i, side + "Hand")
		i += 1
	_limit = limit


## The clip is switched (`Human.set_gait`): the rate limit holds this correction's changes and never that switch, so it
## starts anew at the first pose the animation has written after it ([method animated]).
func reset_limit() -> void:
	_switched = true


## The animation has written this frame's pose, before any modifier runs (`AnimationMixer.mixer_applied`).
func animated() -> void:
	if _switched and _limit != null:
		_limit.reset()
	_switched = false


## Clip `clip`'s θ (degrees) and s (metres) for `side` at clip time `t`, linearly between frames, cyclic; zero when
## the clip did not bake that side.
func at(clip: String, side: String, t: float) -> Vector2:
	var block: Dictionary = clips[clip]
	var arms: Dictionary = block["arms"]
	if not arms.has(side):
		return Vector2.ZERO
	var frames: int = block["frames"]
	var f := fposmod(t * float(block["fps"]), float(frames))
	var i0 := int(floorf(f)) % frames
	var i1 := (i0 + 1) % frames
	var u := f - floorf(f)
	var th: PackedFloat32Array = arms[side]["theta"]
	var sh: PackedFloat32Array = arms[side]["shift"]
	return Vector2(lerpf(th[i0], th[i1], u), lerpf(sh[i0], sh[i1], u))


## The summed correction for `side` this frame: Σ over the clips of weight × that clip's row at its own position.
func summed(side: String, weights: Dictionary) -> Vector2:
	var v := Vector2.ZERO
	for clip: String in CLIPS:
		var w := float(weights.get(clip, 0.0))
		if w <= 0.0:
			continue
		var pos: Variant = human.clip_position(clip)
		if typeof(pos) not in [TYPE_FLOAT, TYPE_INT]:
			continue
		v += at(clip, side, float(pos)) * w
	return v


func _process_modification() -> void:
	var sk := get_skeleton()
	if sk == null or human == null:
		return
	if hips_scale < 0.0:
		var rest := sk.global_transform * sk.get_bone_global_rest(sk.find_bone("Hips"))
		var here := rest.origin.y - human.global_position.y
		hips_scale = here / _baked_hips_m if _baked_hips_m > 0.0 and here > 0.0 else 1.0
	var weights: Dictionary = human.clip_weights()
	var to_sk := sk.global_transform.affine_inverse()
	var fwd: Vector3 = to_sk.basis * human.global_transform.basis.z
	fwd = Vector3(fwd.x, 0.0, fwd.z).normalized()
	var left := Vector3.UP.cross(fwd).normalized()
	var unit := 1.0 / maxf(sk.global_transform.basis.get_scale().x, 1e-6)
	for side: String in _bones:
		var v := summed(side, weights)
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
