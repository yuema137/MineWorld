## The sitting-clip probe (PR S34-f C3, SD-34f-3; AC-34f-6): every body the client draws sits down, sits and
## gets up with the recorded clips (`Human.sit_on(height, true, depth)`, the fit of SD-34f-2 applied: pelvis
## height, the take's path scaled to the depth, the planted feet kept on the floor by `FootGrounding`), and every
## frame is measured after every modifier:
##
## - the lower body's joint angles from the clinical zero (hip flexion, abduction, rotation; knee flexion; ankle
##   dorsiflexion; spine flexion), per side, by geometry on the posed skeleton against the rest (the retargeted
##   rest is the standard humanoid's: legs straight down, feet forward, trunk upright);
## - the planted feet against the floor: each foot's lowest support point (`GroundContact`'s), metres above y = 0;
## - in the seated loop, G-13's seat contact: the body's lowest seat vertex (`SeatContact`) against the seat;
## - the shoulder girdle's clavicle elevation, from the body's own standing loop (`_standing_clavicles`, recorded per
##   body as `clavicle_zero_deg`), the relaxed standing rest the cited bounds are measured from.
##
## Each body is built as the client draws a person (`NPC.make_body`, `_build_body`), and the zones are measured in the
## seat's frame from the pelvis point (`_seat_xf`), as the world's clip gate measures (PR S34-f §15 session 14).
## The angles are `JointAngles`' (`scripts/joint_angles.gd`), the client's own reading. A seat where the played clips
## would bend the body's hip past the cited range (`Human.seat_cut`) is not sat on here: the row says `cut` with the
## measured flexion.
##
##     godot --headless --path clients/3d-spike --fixed-fps 30 -s tools/sit_gates.gd -- \
##         --bodies <json> --out <dir> --seats <h:d,h:d,...> [--no-ik] [--plant-knee <deg>] [--plant-lift <m>]
##         [--zones] [--zones-check]
##
## `--zones-check` checks the zone measure on known poses first (see `_zone_check`); its Godot-skinning comparison
## needs a renderer, so run it without `--headless` (headless, `skin_err_mm` is -1: not checked).
##
## `--bodies` is `mwcast/ground.py bodies()`'s listing. `--seats`: each seat's surface height and the depth from
## the sit point to the pelvis point, metres. It measures and records; it decides nothing: `cast.py sit-gates`
## judges `<out>/sit.json` against the cited ranges and the tolerance file (`mwcast/sit_gates.py`). The plants are
## the planted mutations of the design (§8): `--no-ik` skips the foot grounding (X-34f-7), `--plant-knee` turns
## the left knee of one frame of the chair `SitDown` this many degrees past full extension, after every modifier
## (X-34f-5),
## `--plant-lift` multiplies the fit's vertical pelvis offset's seated value (X-34f-6, e.g. 2), and `--plant-shrug`
## turns the first body's left clavicle up this many degrees on the middle frame of its first `SitIdle`, after every
## modifier (session "shoulders": the shoulder girdle row must name body, clip, frame and value).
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
## The clavicle row's zero, per side: this body's own standing loop (`_standing_clavicles`)
var _clav_zero := {"Left": 0.0, "Right": 0.0}
## While > 0: the standing loop's frames being summed into `_clav_sum`
var _clav_count := 0
var _clav_sum := {"Left": 0.0, "Right": 0.0}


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
		await SliceQuit.when_drained(self, 2)
		return
	DirAccess.make_dir_recursive_absolute(out)
	var listing: Variant = JSON.parse_string(FileAccess.get_file_as_string(String(_args["bodies"])))
	if typeof(listing) != TYPE_ARRAY:
		printerr("sit_gates: --bodies is not a JSON array")
		await SliceQuit.when_drained(self, 2)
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
		if _args.has("plant-shrug") and not planted:
			_plant_shrug(float(_args["plant-shrug"]))
			planted = true
		var check := {}
		if _args.has("zones-check"):
			check = await _zone_check()
			print("sit_gates: zones-check %s %s" % [entry["id"], JSON.stringify(check)])
		_clav_zero = await _standing_clavicles()
		var rows: Array = []
		for seat: Array in seats:
			rows.append(await _sit_once(float(seat[0]), float(seat[1])))
		_h.skeleton.skeleton_updated.disconnect(_on_updated)
		bodies.append({"id": entry["id"], "clavicle_zero_deg": {"left": snappedf(float(_clav_zero["Left"]), 0.01),
			"right": snappedf(float(_clav_zero["Right"]), 0.01)}, "seats": rows})
		if not check.is_empty():
			bodies[-1]["zone_check"] = check
		print("sit_gates: %s %s" % [entry["id"], JSON.stringify(rows)])
		_npc.queue_free()
		await _frames_n(2)
	var report := {"format": 1, "godot": Engine.get_version_info()["string"], "fps": FPS,
		"ik": Human.foot_grounding, "plants": {"knee_deg": float(_args.get("plant-knee", 0.0)),
		"lift_factor": float(_args.get("plant-lift", 1.0)), "shrug_deg": float(_args.get("plant-shrug", 0.0))},
		"bodies": bodies, "zone_bin_m": ZONE_BIN_M}
	var f := FileAccess.open(out.path_join("sit.json"), FileAccess.WRITE)
	f.store_string(JSON.stringify(report, "  "))
	f.close()
	print("sit_gates: wrote %s" % out.path_join("sit.json"))
	await SliceQuit.when_drained(self, 0)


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


## The body, built as the client draws a person (PR S34-f §15 session 14, one path with the world): an `NPC` from
## `NPC.make_body` (`SliceFigures._build`, `SliceProbeSeat`), seeded by the body's id as they seed it, so whatever the
## person node does round the body while it sits is measured here too. The reference body keeps the gate's stature
## (`Human.CANONICAL_HEIGHT`), as before; a cast body is built at its own.
var _npc: NPC
## The seat's frame: the person node's transform when the seat began. The zones are measured in it, from the pelvis
## point, so a body that turned on the seat is seen turned (the world's clip gate measures from the fixed point too).
var _seat_xf := Transform3D.IDENTITY


func _build_body(entry: Dictionary) -> Human:
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(String(entry["id"]))
	if entry.get("reference", false):
		_npc = NPC.make(rng, NPC.Pose.STAND, Human.CANONICAL_HEIGHT, true)
	else:
		var m: Variant = JSON.parse_string(FileAccess.get_file_as_string(String(entry["manifest"])))
		_npc = NPC.make_body(rng, NPC.Pose.STAND, 0.0, {"kind": "cast", "manifest": m})
	var h := _npc.body
	h.blink_hold = 0.0
	_stage.add_child(_npc)
	return h


## The person back on the stage's origin, facing +z, the body on its node: where every seat, loop and placement
## starts; the seat's frame is taken there.
func _home() -> void:
	_npc.global_transform = Transform3D.IDENTITY
	_h.position = Vector3.ZERO
	_h.rotation = Vector3.ZERO
	_seat_xf = _npc.global_transform


## One seat: sit down, the seated loop once, get up; returns { height_m, depth_m, set, seat_flexion_deg, clips: { clip
## -> worst } }. First the body measures the seat as the client does before it sits (`Human.premeasure`): its hip
## flexion over the clips played hidden with the fit (`seat_flexion_deg`). Where that passes the cited range, the seat
## is `cut` for this body by the client's own rule (`Human.seat_cut`; coordinator decision (iii), 2026-11-30): the
## game takes it in one frame and plays no clip through it, so no clip is measured here; the row says `cut` with the
## measured flexion, and `mwcast/sit_gates.py` counts it neither as a pass nor as a miss.
func _sit_once(height: float, depth: float) -> Dictionary:
	_home()
	await _h.premeasure([height])
	# the body's reach on each set (`Human.seat_reach`, D-s4-1): which set the seat takes, and whether the legs reach
	var reach := {}
	for kind: String in Human.SIT_SETS:
		# to the micrometre: rounded to 0.1 mm, a reach just under a seat (erin-walsh 0.46196 m at a 0.462 m sweep seat,
		# session 7) was recorded equal to it, and the judges' strict "below the seat" refused the client's own cut
		reach[kind] = snappedf(_h.seat_reach(kind), 0.000001)
	# the set the seat takes (SD-34f-2, decision 2 of 2026-12-01): a higher take only at or above the midpoint of the
	# takes' seat heights measured on this body (their reaches); `check_cast.py` re-judges the choice and the reach cut
	# from the recorded reaches and the takes' order
	var chosen := _h.seat.set_for_surface(height)
	var order := HumanSeat.take_order()
	if _h.seat_unreached(height):
		print("sit_gates: CUT seat %.3f m: the legs do not reach the floor from its set, %s (%s)" % [height, chosen, reach])
		return {"height_m": height, "depth_m": depth, "cut": true, "unreached": true, "reach_m": reach,
			"set": chosen, "sets_by_take": order, "clips": await _placed(height)}
	var flex := snappedf(_h.seat_flexion(height), 0.1)
	if _h.seat_cut(height):
		print("sit_gates: CUT seat %.3f m: the played clips bend the hip to %.1f deg" % [height, flex])
		return {"height_m": height, "depth_m": depth, "cut": true, "seat_flexion_deg": flex, "reach_m": reach,
			"set": chosen, "sets_by_take": order, "clips": await _placed(height)}
	_home()
	await _frames_n(10)
	_height = height
	_worst = {}
	await _h.sit_on(height, true, depth)
	if _args.has("plant-lift"):
		_h.seat._seat_y = height + (_h.seat._seat_y - height) * float(_args["plant-lift"])
	var kind := _h.seat._seat_set
	_begin("SitDown")
	while _h.seat._seat_phase == "down":
		await process_frame
	var idle_s := (Human._sit_clips(kind)["SitIdle"] as Animation).length
	_begin("SitIdle")
	var idle_n := int(ceil(idle_s * FPS))
	var idle_check := {}
	if _args.has("zones-check"):
		await _frames_n(idle_n / 2)
		_check_out = {}
		await _check_at("idle")
		idle_check = _check_out["idle"]
		idle_n -= idle_n / 2 + 1
	await _frames_n(idle_n)
	_begin("StandUp")
	_h.stand(true, depth)
	while _h.is_sitting():
		await process_frame
	_begin("")
	var row := {"height_m": height, "depth_m": depth, "set": kind, "seat_flexion_deg": flex, "reach_m": reach,
		"sets_by_take": order, "clips": _worst.duplicate(true)}
	if not idle_check.is_empty():
		row["zone_check"] = idle_check
	return row


## A `cut` seat is still drawn: the game places the body seated in one frame and plays the seated loop
## (`Human.sit_on(height, false)`). The joint rows are the clips' (none played here), but the seated loop as placed
## is a drawn pose, so the shoulder girdle's row (`mwcast/sit_gates.py` GIRDLE, PR S34-f session "shoulders") is
## measured on every frame of one loop of it: `{ PLACED: { left_/right_clavicle_elevation, frames } }`.
const PLACED := "SitIdle.placed"


func _placed(height: float) -> Dictionary:
	_home()
	_worst = {}
	await _h.sit_on(height, false)
	_begin(PLACED)
	await _frames_n(int(ceil((Human._sit_clips(_h.seat._seat_set)["SitIdle"] as Animation).length * FPS)))
	_begin("")
	_h.stand()
	while _h.is_sitting():   # a seat out of the legs' reach is left over the pose's cross-fade
		await process_frame
	await _frames_n(10)
	return _worst.duplicate(true)


## The clavicle row's zero (PR S34-f §5.3, coordinator decision (B) of 2026-12-01): the sources measure the clavicle
## from the relaxed standing rest (Ludewig et al. 2009 Table I; Hallaceli et al. 2006 Table I), and a body's relaxed
## standing pose is its standing loop, not its skeleton's rest (the rig's T-pose clavicle: vera-lindgren's standing
## loop holds the clavicles 9.7 / 7.9 deg below it). So the zero is the mean of `JointAngles.clavicle_elevation` over
## one whole loop of this body's own `Stand` clip, after every modifier, the loop started as the game starts it.
func _standing_clavicles() -> Dictionary:
	_home()
	_h._tree.active = true
	_h._play("move", true)
	await _frames_n(30)
	var n := int(ceil((_h._player().get_animation("Stand") as Animation).length * FPS))
	_clav_sum = {"Left": 0.0, "Right": 0.0}
	_clav_count = n
	while _clav_count > 0:
		await process_frame
	return {"Left": float(_clav_sum["Left"]) / n, "Right": float(_clav_sum["Right"]) / n}


## The clavicle row of one side, from this body's standing loop (`_standing_clavicles`).
func _clavicle(sk: Skeleton3D, side: String) -> float:
	return JointAngles.clavicle_elevation(sk, side) - float(_clav_zero[side])


func _begin(clip: String) -> void:
	_clip = clip
	_frame = 0
	if clip != "":
		_worst[clip] = {"frames": 0}


## The record a frame goes into. The frames of `SitDown` drawn while the engine's cross-fade out of the standing loop
## still runs (the `move` → `<set>_down` transition's `xfade_time`, `Human.SEAT_XFADE_S`; the clip's position below it,
## or the machine not yet in the clip) are a blend of the standing loop and the take: they go into `XFADE`, which
## `mwcast/sit_gates.py` judges by the standing loop's own gate rows only (operator ruling 2026-11-29; PR S34-f §5.3,
## PIPELINE.md §15.4). Explicitly and only those frames; every other frame goes into its clip's record.
const XFADE := "SitDown.xfade"


func _record() -> String:
	if _clip != "SitDown":
		return _clip
	var playback := _h._tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	var in_clip := String(playback.get_current_node()) == "%s_down" % _h.seat._seat_set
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
	if _check_req != "":
		_check_now()
	if _clav_count > 0:
		for side: String in SIDES:
			_clav_sum[side] = float(_clav_sum[side]) + JointAngles.clavicle_elevation(_h.skeleton, side)
		_clav_count -= 1
	if _clip == "":
		return
	_rec = _record()
	var sk := _h.skeleton
	if _clip == PLACED:
		for side: String in SIDES:
			_keep("%s_clavicle_elevation" % side.to_lower(), _clavicle(sk, side))
		_worst[_rec]["frames"] = int(_worst[_rec]["frames"]) + 1
		_frame += 1
		return
	for side: String in SIDES:
		var a := JointAngles.angles(sk, side)
		a["clavicle_elevation"] = _clavicle(sk, side)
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
	# the zones are measured from the node (the pelvis point) while the body is on its way into, on, or out of the seat;
	# the frame after `StandUp` has the body back on its node, which the drawer moves to where the body stood in the
	# same call (`SliceFigures._on_settled`), so that frame is not a drawn pose round the seat (session 11)
	if _args.has("zones") and _h.is_sitting():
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
## The trunk (PR S34-f D-s6-1, strict reading, 2026-11-30): the hips, spine, chest, shoulders and neck -- what a
## backrest meets. `trunk_bins`: per band of height over the seat (band k spans k..k+1 times ZONE_BIN_M), the farthest
## any of their vertices reaches behind the pelvis point, mm; a bench's back is drawn behind it
## (`StationPieces.bench_back_setback`).
const TRUNK_BONES := ["Hips", "Spine", "Chest", "Shoulder", "Neck"]
## A zone point's kind, by its index in this list (`_zone_points`).
const ZONE_KINDS := ["arm", "leg", "trunk"]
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


## As [method _bin], keeping the least value per band (mm).
func _bin_min(key: String, bin: int, v: float) -> void:
	var w: Dictionary = _worst[_rec]
	if not w.has(key):
		w[key] = {}
	var bins: Dictionary = w[key]
	bins[bin] = minf(float(bins.get(bin, INF)), snappedf(v * 1000.0, 0.1))


func _zone_kind(bone: String) -> String:
	for b: String in ARM_BONES:
		if bone.contains(b):
			return "arm"
	for b: String in LEG_BONES:
		if bone.contains(b):
			return "leg"
	for b: String in TRUNK_BONES:
		if bone.contains(b):
			return "trunk"
	return ""


func _zone_picks() -> Array:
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
	return _zone_skin["picks"]


## This frame's skinned forearm/hand/finger (kind 0), shin/foot/toe (kind 1) and trunk (kind 2) vertices as drawn, in the body's own
## frame from its node: a flat list of [kind, lateral (signed, + the body's left: the node faces +z, so its +x is
## the body's left), forward, height over the node], metres. The skinning is SliceClipContact's (A-4), checked
## against Godot's own mesh in the bind pose by `--zones-check`.
func _zone_points() -> PackedFloat32Array:
	var out := PackedFloat32Array()
	var sk := _h.skeleton
	var skg := sk.global_transform
	# the seat's frame (`_seat_xf`), not the body's own: a body that turned on the seat reaches where it turned to
	var basis := _seat_xf.basis
	var side_axis := basis.x.normalized()
	var fwd := basis.z.normalized()
	var o := _seat_xf.origin
	var poses := {}
	for pick: Dictionary in _zone_picks():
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
			out.append_array([ZONE_KINDS.find(kind[n]), rel.dot(side_axis), rel.dot(fwd), rel.y])
	return out


## The zones of this frame. Each side is kept apart (`arm_left_mm`, `arm_right_mm`, `leg_left_mm`, `leg_right_mm`,
## from the node, which is the pelvis point the depiction places): a take whose pelvis sits off the point's line
## reaches farther to one side than to the other, and a furnishing on each side is kept clear of that side's reach.
## `arm_lateral_mm` and `leg_lateral_mm` are the larger side, as before.
func _keep_zones() -> void:
	var pts := _zone_points()
	var most := {"arm_left": 0.0, "arm_right": 0.0, "leg_left": 0.0, "leg_right": 0.0}
	var leg_z := -INF
	var back := -INF
	var j := 0
	while j < pts.size():
		var kind := int(pts[j])
		var lat := pts[j + 1]
		var ahead := pts[j + 2]
		var up := pts[j + 3]
		j += 4
		var side := "left" if lat > 0.0 else "right"
		var bin := floori(ahead / ZONE_BIN_M)
		if kind == 2:
			if up > _height:
				back = maxf(back, -ahead)
				_bin("trunk_bins", floori((up - _height) / ZONE_BIN_M), -ahead)
		elif kind == 0 and up > _height:
			most["arm_" + side] = maxf(most["arm_" + side], absf(lat))
			_bin("arm_bins", bin, absf(lat))
		elif kind == 1 and up < _height:
			most["leg_" + side] = maxf(most["leg_" + side], absf(lat))
			leg_z = maxf(leg_z, ahead)
			_bin("leg_bins", bin, absf(lat))
			# where the shins and feet come up under the seat (coordinator decision (b), 2026-12-01): per band of how
			# far below the seat a vertex is (band k spans k..k+1 times ZONE_BIN_M, k < 0), the nearest any comes
			# forward of the pelvis point; a seat's front edge is drawn behind it (`StationPieces.bench_seat_front`)
			_bin_min("leg_front_bins", floori((up - _height) / ZONE_BIN_M), ahead)
	for k: String in most:
		_keep(k + "_mm", most[k] * 1000.0)
	_keep("arm_lateral_mm", maxf(most["arm_left"], most["arm_right"]) * 1000.0)
	_keep("leg_lateral_mm", maxf(most["leg_left"], most["leg_right"]) * 1000.0)
	if leg_z > -INF:
		_keep("leg_forward_mm", leg_z * 1000.0)
	if back > -INF:
		_keep("trunk_back_mm", back * 1000.0)
	var hips := _h.skeleton.find_bone("Hips")
	if hips >= 0:
		var hp := _h.skeleton.global_transform * _h.skeleton.get_bone_global_pose(hips).origin - _seat_xf.origin
		_keep("hips_lateral_mm", hp.dot(_seat_xf.basis.x.normalized()) * 1000.0)


## `--zones-check` (coordinator decision 2026-11-30, D-s4-2 (a)): the zone measure is checked, on every body, on poses
## whose answer is known without it, before the seated loop's zones are trusted:
##
## - **Godot's own skinning.** In each checked pose the measure's skinned vertices are compared with the same vertices
##   as Godot skins them itself (`MeshInstance3D.bake_mesh_from_current_skeleton_pose`, read in the skeleton's update,
##   after every modifier, as the measure reads its poses); the largest distance is `skin_err_mm`.
## - **tpose** (`A_TPose`, the arms out level): the fingertip-to-fingertip span against the body's stature
##   (`span_over_stature`; arm span is about the stature in adults), and the skinned extent to each side against the
##   skeleton's own joints of the same bones (`bone_*_mm`, joint centres, no skinning: the skin reaches a little past).
## - **stand** (the standing loop, the arms down) and **idle** (the seated loop, its middle frame): the same skin and
##   joint extents, so the seated numbers are read beside the standing ones on the same body.
var _check_req := ""
var _check_out := {}


func _zone_check() -> Dictionary:
	_check_out = {}
	var box := AABB()
	var first := true
	for mi: MeshInstance3D in _h.skeleton.find_children("*", "MeshInstance3D", true, false):
		if mi.visible and mi.mesh != null:
			var b := mi.global_transform * mi.get_aabb()
			box = b if first else box.merge(b)
			first = false
	_stature_m = box.size.y
	_h.debug_clip("A_TPose")
	await _frames_n(10)
	await _check_at("tpose")
	_h._player().stop()
	_h._tree.active = true
	_h._play("move", true)
	await _frames_n(45)
	await _check_at("stand")
	return _check_out.duplicate(true)


## Measure in the next skeleton update (after every modifier).
func _check_at(name: String) -> void:
	_check_req = name
	while _check_req != "":
		await process_frame


func _check_now() -> void:
	var row := _extents()
	row.merge(_skin_err())
	_check_out[_check_req] = row
	_check_req = ""


func _skin_err() -> Dictionary:
	var pts := _zone_points()
	# the frame `_zone_points` measures in
	var o := _seat_xf.origin
	var basis := _seat_xf.basis
	var worst := 0.0
	var n := 0
	var baked := {}
	for pick: Dictionary in _zone_picks():
		var s: Dictionary = pick["s"]
		var mi := s["mi"] as MeshInstance3D
		if not baked.has(mi):
			# headless, the dummy renderer registers no skin and Godot cannot bake: not checked (-1)
			var got := mi.bake_mesh_from_current_skeleton_pose()
			if got == null:
				return {"skin_err_mm": -1.0}
			baked[mi] = got
		var surf := (s["surface"] as int)
		var godot_v: PackedVector3Array = (baked[mi] as ArrayMesh).surface_get_arrays(surf)[Mesh.ARRAY_VERTEX]
		var xf := mi.global_transform
		for i: int in pick["idx"]:
			var g := xf * godot_v[i] - o
			var drawn := Vector3(g.dot(basis.x.normalized()), g.y, g.dot(basis.z.normalized()))
			var ours := Vector3(pts[n * 4 + 1], pts[n * 4 + 3], pts[n * 4 + 2])
			worst = maxf(worst, ours.distance_to(drawn))
			n += 1
	return {"vertices": n, "skin_err_mm": snappedf(worst * 1000.0, 0.01)}


func _extents() -> Dictionary:
	var pts := _zone_points()
	var skin := {"arm_left": 0.0, "arm_right": 0.0, "leg_left": 0.0, "leg_right": 0.0}
	var j := 0
	while j < pts.size():
		if int(pts[j]) == 2:   # the trunk: not a limb's span
			j += 4
			continue
		var key := ("arm_" if pts[j] == 0.0 else "leg_") + ("left" if pts[j + 1] > 0.0 else "right")
		skin[key] = maxf(skin[key], absf(pts[j + 1]))
		j += 4
	var bone := {"arm_left": 0.0, "arm_right": 0.0, "leg_left": 0.0, "leg_right": 0.0}
	var which := {}
	var sk := _h.skeleton
	# the frame `_zone_points` measures the skin in
	var side_axis := _seat_xf.basis.x.normalized()
	for b in sk.get_bone_count():
		var k := _zone_kind(sk.get_bone_name(b))
		if k == "" or k == "trunk":
			continue
		var p := sk.global_transform * sk.get_bone_global_pose(b).origin - _seat_xf.origin
		var lat := p.dot(side_axis)
		var key := k + ("_left" if lat > 0.0 else "_right")
		if absf(lat) > bone[key]:
			bone[key] = absf(lat)
			which[key] = sk.get_bone_name(b)
	var row := {"bone_names": which}
	for k: String in skin:
		row[k + "_mm"] = snappedf(skin[k] * 1000.0, 0.1)
		row["bone_" + k + "_mm"] = snappedf(bone[k] * 1000.0, 0.1)
	row["skin_span_mm"] = snappedf((skin["arm_left"] + skin["arm_right"]) * 1000.0, 0.1)
	row["stature_mm"] = snappedf(_stature() * 1000.0, 0.1)
	row["span_over_stature"] = snappedf((skin["arm_left"] + skin["arm_right"]) / maxf(_stature(), 0.01), 0.001)
	return row


## The body's stature as drawn: its highest vertex over its lowest, skinned, standing (any surface).
var _stature_m := 0.0


func _stature() -> float:
	return _stature_m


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
		if gates._clip != "SitDown" or gates._frame != frame or gates._h.seat._seat_set != "chair":
			return
		var sk := get_skeleton()
		var i := sk.find_bone("LeftLowerLeg")
		var rest := sk.get_bone_rest(i).basis.get_rotation_quaternion()
		sk.set_bone_pose_rotation(i, rest * Quaternion(Vector3.RIGHT, deg_to_rad(-deg)))


## The shrug plant: the first body's left clavicle turned `deg` up about the thorax's front axis on the middle frame of
## its first animated `SitIdle` (either set), as the skeleton's last modifier.
func _plant_shrug(deg: float) -> void:
	var plant := ShrugPlant.new()
	plant.gates = self
	plant.deg = deg
	_h.skeleton.add_child(plant)
	print("sit_gates: PLANTED left clavicle %+.0f deg on the middle frame of the first SitIdle, after the IK" % deg)


class ShrugPlant:
	extends SkeletonModifier3D
	var gates: Object
	var deg := 0.0
	var done := false

	func _process_modification() -> void:
		if done or gates._clip != "SitIdle":
			return
		var mid := int(round((Human._sit_clips(gates._h.seat._seat_set)["SitIdle"] as Animation).length * FPS * 0.5))
		if gates._frame != mid:
			return
		done = true
		var sk := get_skeleton()
		var i := sk.find_bone("LeftShoulder")
		var g := sk.get_bone_global_pose(i)
		var arm := sk.get_bone_global_pose(sk.find_bone("LeftUpperArm")).origin
		var up := (sk.get_bone_global_pose(sk.find_bone("Neck")).origin
			- sk.get_bone_global_pose(sk.find_bone("Chest")).origin).normalized()
		var axis := (arm - g.origin).normalized().cross(up).normalized()
		var pg := sk.get_bone_global_pose(sk.get_bone_parent(i))
		var turned := Basis(axis, deg_to_rad(deg)) * g.basis
		sk.set_bone_pose_rotation(i, (pg.basis.orthonormalized().inverse() * turned.orthonormalized()).get_rotation_quaternion())


func _frames_n(n: int) -> void:
	for i in n:
		await process_frame
