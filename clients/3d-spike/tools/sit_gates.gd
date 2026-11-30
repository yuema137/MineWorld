## The sitting-clip probe (PR S34-f C3, SD-34f-3; AC-34f-6): every body the client draws sits down, sits and
## gets up with the recorded clips (`Human.sit_on(height, true, depth)`, the fit of SD-34f-2 applied: pelvis
## height, the take's path scaled to the depth, the planted feet kept on the floor by `FootGrounding`), and every
## frame is measured after every modifier:
##
## - the lower body's joint angles from the clinical zero (hip flexion, abduction, rotation; knee flexion; ankle
##   dorsiflexion; spine flexion), per side, by geometry on the posed skeleton against the rest (the retargeted
##   rest is the standard humanoid's: legs straight down, feet forward, trunk upright);
## - the planted feet against the floor: each foot's lowest support point (`GroundContact`'s), metres above y = 0;
## - in the seated loop, G-13's seat contact: the body's lowest seat vertex (`SeatContact`) against the seat.
##
## The angles are `JointAngles`' (`scripts/joint_angles.gd`), the client's own reading. A seat where the played clips
## would bend the body's hip past the cited range (`Human.seat_cut`) is not sat on here: the row says `cut` with the
## measured flexion.
##
##     godot --headless --path clients/3d-spike --fixed-fps 30 -s tools/sit_gates.gd -- \
##         --bodies <json> --out <dir> --seats <h:d,h:d,...> [--no-ik] [--plant-knee <deg>] [--plant-lift <m>]
##
## `--bodies` is `mwcast/ground.py bodies()`'s listing. `--seats`: each seat's surface height and the depth from
## the sit point to the pelvis point, metres. It measures and records; it decides nothing: `cast.py sit-gates`
## judges `<out>/sit.json` against the cited ranges and the tolerance file (`mwcast/sit_gates.py`). The plants are
## the planted mutations of the design (§8): `--no-ik` skips the foot grounding (X-34f-7), `--plant-knee` turns
## the left knee of one frame of the chair `SitDown` this many degrees past full extension, after every modifier
## (X-34f-5), and
## `--plant-lift` multiplies the fit's vertical pelvis offset's seated value (X-34f-6, e.g. 2).
extends SceneTree

const FPS := 30.0
const SIDES := ["Left", "Right"]

var _args := {}
var _stage: Node3D
var _h: Human
var _clip := ""
## the record this frame goes into: `_clip`, or `XFADE` for the cross-fade out of the standing loop
var _rec := ""
var _height := 0.45
var _frame := 0
## clip -> { measure -> [min, frame at min, max, frame at max] }
var _worst := {}


func _initialize() -> void:
	var raw := OS.get_cmdline_user_args()
	var i := 0
	while i < raw.size():
		var key: String = raw[i]
		if key.begins_with("--") and i + 1 < raw.size() and not (raw[i + 1] as String).begins_with("--"):
			_args[key.substr(2)] = raw[i + 1]
			i += 2
		else:
			_args[key.trim_prefix("--")] = true
			i += 1
	_stage = Node3D.new()
	_stage.name = "SitGates"
	root.add_child(_stage)
	_run.call_deferred()


func _run() -> void:
	var out: String = _args.get("out", "")
	if out == "" or not _args.has("bodies") or not _args.has("seats"):
		printerr("sit_gates: --out, --bodies and --seats are required")
		quit(2)
		return
	DirAccess.make_dir_recursive_absolute(out)
	var listing: Variant = JSON.parse_string(FileAccess.get_file_as_string(String(_args["bodies"])))
	if typeof(listing) != TYPE_ARRAY:
		printerr("sit_gates: --bodies is not a JSON array")
		quit(2)
		return
	var seats: Array = []
	for pair: String in String(_args["seats"]).split(","):
		seats.append([float(pair.get_slice(":", 0)), float(pair.get_slice(":", 1))])
	Human.foot_grounding = not _args.has("no-ik")
	_floor()
	await _frames_n(2)
	var bodies: Array = []
	var planted := false
	for entry: Dictionary in listing:
		_h = _build_body(entry)
		_h.skeleton.skeleton_updated.connect(_on_updated)
		await _frames_n(30)
		# after the body's own modifiers exist, so the plant is the skeleton's last
		if _args.has("plant-knee") and not planted:
			_plant_knee(float(_args["plant-knee"]))
			planted = true
		var rows: Array = []
		for seat: Array in seats:
			rows.append(await _sit_once(float(seat[0]), float(seat[1])))
		_h.skeleton.skeleton_updated.disconnect(_on_updated)
		bodies.append({"id": entry["id"], "seats": rows})
		print("sit_gates: %s %s" % [entry["id"], JSON.stringify(rows)])
		_h.queue_free()
		await _frames_n(2)
	var report := {"format": 1, "godot": Engine.get_version_info()["string"], "fps": FPS,
		"ik": Human.foot_grounding, "plants": {"knee_deg": float(_args.get("plant-knee", 0.0)),
		"lift_factor": float(_args.get("plant-lift", 1.0))}, "bodies": bodies, "zone_bin_m": ZONE_BIN_M}
	var f := FileAccess.open(out.path_join("sit.json"), FileAccess.WRITE)
	f.store_string(JSON.stringify(report, "  "))
	f.close()
	print("sit_gates: wrote %s" % out.path_join("sit.json"))
	quit(0)


## The floor the feet's rays meet: a `LAYER_WORLD` slab whose top is y = 0. No seat collider: the seat is the
## surface height the fit sits the body on, and nothing under the feet is a seat.
func _floor() -> void:
	var body := StaticBody3D.new()
	body.collision_layer = Build.LAYER_WORLD
	body.collision_mask = 0
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(20.0, 1.0, 20.0)
	shape.shape = box
	shape.position = Vector3(0.0, -0.5, 0.0)
	body.add_child(shape)
	_stage.add_child(body)


func _build_body(entry: Dictionary) -> Human:
	var h: Human
	if entry.get("reference", false):
		h = Human.build(Human.CANONICAL_HEIGHT, Color(0.86, 0.70, 0.60), Color(0.30, 0.20, 0.13),
			Color(0.55, 0.20, 0.18), Color(0.22, 0.27, 0.38), Color(0.14, 0.13, 0.12),
			Color(0.36, 0.38, 0.33, 1.0), Color(0.24, 0.25, 0.21, 1.0), Human.Body.REFERENCE)
	else:
		var m: Variant = JSON.parse_string(FileAccess.get_file_as_string(String(entry["manifest"])))
		h = Human.build_character(m)
	h.blink_hold = 0.0
	_stage.add_child(h)
	return h


## One seat: sit down, the seated loop once, get up; returns { height_m, depth_m, set, seat_flexion_deg, clips: { clip
## -> worst } }. First the body measures the seat as the client does before it sits (`Human.premeasure`): its hip
## flexion over the clips played hidden with the fit (`seat_flexion_deg`). Where that passes the cited range, the seat
## is `cut` for this body by the client's own rule (`Human.seat_cut`; coordinator decision (iii), 2026-11-30): the
## game takes it in one frame and plays no clip through it, so no clip is measured here; the row says `cut` with the
## measured flexion, and `mwcast/sit_gates.py` counts it neither as a pass nor as a miss.
func _sit_once(height: float, depth: float) -> Dictionary:
	_h.global_position = Vector3.ZERO
	_h.rotation = Vector3.ZERO
	await _h.premeasure([height])
	# the body's reach on each set (`Human.seat_reach`, D-s4-1): which set the seat takes, and whether the legs reach
	var reach := {}
	for kind: String in Human.SIT_SETS:
		reach[kind] = snappedf(_h.seat_reach(kind), 0.0001)
	if _h.seat_unreached(height):
		print("sit_gates: CUT seat %.3f m: the legs reach the floor from neither set (%s)" % [height, reach])
		return {"height_m": height, "depth_m": depth, "cut": true, "unreached": true, "reach_m": reach}
	var flex := snappedf(_h.seat_flexion(height), 0.1)
	if _h.seat_cut(height):
		print("sit_gates: CUT seat %.3f m: the played clips bend the hip to %.1f deg" % [height, flex])
		return {"height_m": height, "depth_m": depth, "cut": true, "seat_flexion_deg": flex, "reach_m": reach}
	_h.global_position = Vector3.ZERO
	_h.rotation = Vector3.ZERO
	await _frames_n(10)
	_height = height
	_worst = {}
	await _h.sit_on(height, true, depth)
	if _args.has("plant-lift"):
		_h._seat_y = height + (_h._seat_y - height) * float(_args["plant-lift"])
	var kind := _h._seat_set
	_begin("SitDown")
	while _h._seat_phase == "down":
		await process_frame
	var idle_s := (Human._sit_clips(kind)["SitIdle"] as Animation).length
	_begin("SitIdle")
	await _frames_n(int(ceil(idle_s * FPS)))
	_begin("StandUp")
	_h.stand(true, depth)
	while _h.is_sitting():
		await process_frame
	_begin("")
	return {"height_m": height, "depth_m": depth, "set": kind, "seat_flexion_deg": flex, "reach_m": reach,
		"clips": _worst.duplicate(true)}


func _begin(clip: String) -> void:
	_clip = clip
	_frame = 0
	if clip != "":
		_worst[clip] = {"frames": 0}


## The record a frame goes into. The frames of `SitDown` drawn while the engine's cross-fade out of the standing loop
## still runs (the `move` → `<set>_down` transition's `xfade_time`, `Human.SEAT_XFADE_S`; the clip's position below it,
## or the machine not yet in the clip) are a blend of the standing loop and the take: they go into `XFADE`, which
## `mwcast/sit_gates.py` judges by the standing loop's own gate rows only (operator ruling 2026-11-29; PR S34-f §5.3,
## PIPELINE.md §15.3). Explicitly and only those frames; every other frame goes into its clip's record.
const XFADE := "SitDown.xfade"


func _record() -> String:
	if _clip != "SitDown":
		return _clip
	var playback := _h._tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	var in_clip := String(playback.get_current_node()) == "%s_down" % _h._seat_set
	if in_clip and playback.get_current_play_position() >= Human.SEAT_XFADE_S:
		return _clip
	if not _worst.has(XFADE):
		_worst[XFADE] = {"frames": 0}
	return XFADE


func _keep(name: String, v: float) -> void:
	var w: Dictionary = _worst[_rec]
	var r: Array = w.get(name, [INF, -1, -INF, -1])
	if v < float(r[0]):
		r[0] = snappedf(v, 0.1)
		r[1] = _frame
	if v > float(r[2]):
		r[2] = snappedf(v, 0.1)
		r[3] = _frame
	w[name] = r


## Every drawn frame of a clip, after every modifier (the IK included).
func _on_updated() -> void:
	if _clip == "":
		return
	_rec = _record()
	var sk := _h.skeleton
	for side: String in SIDES:
		var a := JointAngles.angles(sk, side)
		for k: String in a:
			_keep("%s_%s" % [side.to_lower(), k], a[k])
	_keep("spine_flexion", JointAngles.spine_flexion(sk))
	if _h._ground != null:
		var low := _h._ground.lowest_by_side()
		for side: String in ["left", "right"]:
			# the floor node's frame is the body's own; its y = 0 is the floor
			_keep("%s_foot_mm" % side, float(low[side]) * 1000.0)
	if _clip == "SitIdle":
		_keep("seat_contact_mm", (SeatContact.lowest(_h) - _height) * 1000.0)
	if _args.has("zones"):
		_keep_zones()
	_worst[_rec]["frames"] = int(_worst[_rec]["frames"]) + 1
	_frame += 1


## `--zones` (PR S34-f, coordinator decision D-s4-2, 2026-11-30): where the played clips put the hands and the feet
## round the seat, from the skinned vertices as drawn (SliceClipContact's skinning, every frame, after every
## modifier), in the body's own frame from its node (the pelvis point): `arm_lateral_mm`, the farthest any forearm,
## hand or finger vertex above the seat reaches to either side; `leg_lateral_mm` and `leg_forward_mm`, the farthest
## any shin, foot or toe vertex below the seat reaches to either side and forward. A seat furnishing's standards and
## armrests are drawn outside these zones (`tools/presentation/.../streetscape.gd`, `sit_zones.json`).
const ARM_BONES := ["LowerArm", "Hand", "Thumb", "Index", "Middle", "Ring", "Little"]
const LEG_BONES := ["LowerLeg", "Foot", "Toes"]
var _zone_skin := {}
## The zones are also kept per band of how far forward of the pelvis point a vertex is (`arm_bins`, `leg_bins`: band
## index -> farthest to either side, mm; band k spans k..k+1 times this), so a furnishing part is kept clear only of
## what reaches where the part is (a standard under the seat, an armrest over it). A few centimetres: a slat's width,
## as the clip gate's plan grid (`SliceClipContact.CELL_M`).
const ZONE_BIN_M := SliceClipContact.CELL_M


func _bin(key: String, bin: int, lat: float) -> void:
	var w: Dictionary = _worst[_rec]
	if not w.has(key):
		w[key] = {}
	var bins: Dictionary = w[key]
	bins[bin] = maxf(float(bins.get(bin, 0.0)), snappedf(lat * 1000.0, 0.1))


func _zone_kind(bone: String) -> String:
	for b: String in ARM_BONES:
		if bone.contains(b):
			return "arm"
	for b: String in LEG_BONES:
		if bone.contains(b):
			return "leg"
	return ""


func _keep_zones() -> void:
	if _zone_skin.get("body") != _h:
		var data := SliceClipContact._skin_data(_h)
		var picks: Array = []
		for s: Dictionary in data.get("surfaces", []):
			var idx := PackedInt32Array()
			var kind := PackedStringArray()
			var bone_of: PackedStringArray = s["bone"]
			for i in bone_of.size():
				var k := _zone_kind(bone_of[i])
				if k != "":
					idx.append(i)
					kind.append(k)
			picks.append({"s": s, "idx": idx, "kind": kind})
		_zone_skin = {"body": _h, "picks": picks}
	var sk := _h.skeleton
	var skg := sk.global_transform
	var basis := _h.global_transform.basis
	var side_axis := basis.x.normalized()
	var fwd := basis.z.normalized()
	var o := _h.global_position
	var poses := {}
	var arm_x := 0.0
	var leg_x := 0.0
	var leg_z := -INF
	for pick: Dictionary in _zone_skin["picks"]:
		var s: Dictionary = pick["s"]
		var mats: Array[Transform3D] = []
		for b in (s["bind_bone"] as Array).size():
			var bone: int = s["bind_bone"][b]
			if not poses.has(bone):
				poses[bone] = sk.get_bone_global_pose(bone)
			mats.append(skg * (poses[bone] as Transform3D) * (s["bind_pose"][b] as Transform3D))
		var v: PackedVector3Array = s["v"]
		var bi: PackedInt32Array = s["bi"]
		var bw: PackedFloat32Array = s["bw"]
		var per: int = s["per"]
		var idx: PackedInt32Array = pick["idx"]
		var kind: PackedStringArray = pick["kind"]
		for n in idx.size():
			var i := idx[n]
			var p := Vector3.ZERO
			for k in per:
				var w := bw[i * per + k]
				if w > 0.0:
					p += (mats[bi[i * per + k]] * v[i]) * w
			var rel := p - o
			var lat := absf(rel.dot(side_axis))
			var bin := floori(rel.dot(fwd) / ZONE_BIN_M)
			if kind[n] == "arm" and p.y > o.y + _height:
				arm_x = maxf(arm_x, lat)
				_bin("arm_bins", bin, lat)
			elif kind[n] == "leg" and p.y < o.y + _height:
				leg_x = maxf(leg_x, lat)
				leg_z = maxf(leg_z, rel.dot(fwd))
				_bin("leg_bins", bin, lat)
	_keep("arm_lateral_mm", arm_x * 1000.0)
	_keep("leg_lateral_mm", leg_x * 1000.0)
	if leg_z > -INF:
		_keep("leg_forward_mm", leg_z * 1000.0)


## X-34f-5: in the chair `SitDown`, on the clip's middle frame, the left knee turned to `deg` past full extension
## (the rest's straight knee, bent the other way about the profile's flexion axis). It acts as the last modifier
## of the skeleton, after the foot grounding's IK, so the IK cannot absorb it and the drawn frame carries it.
func _plant_knee(deg: float) -> void:
	var plant := KneePlant.new()
	plant.gates = self
	plant.deg = deg
	plant.frame = int(round((Human._sit_clips("chair")["SitDown"] as Animation).length * FPS * 0.5))
	_h.skeleton.add_child(plant)
	print("sit_gates: PLANTED left knee %.0f deg past full extension at chair SitDown frame %d, after the IK"
		% [deg, plant.frame])


class KneePlant:
	extends SkeletonModifier3D
	var gates: Object
	var deg := 0.0
	var frame := 0

	func _process_modification() -> void:
		if gates._clip != "SitDown" or gates._frame != frame or gates._h._seat_set != "chair":
			return
		var sk := get_skeleton()
		var i := sk.find_bone("LeftLowerLeg")
		var rest := sk.get_bone_rest(i).basis.get_rotation_quaternion()
		sk.set_bone_pose_rotation(i, rest * Quaternion(Vector3.RIGHT, deg_to_rad(-deg)))


func _frames_n(n: int) -> void:
	for i in n:
		await process_frame
