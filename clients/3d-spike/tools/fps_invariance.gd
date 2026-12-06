## The frame-rate invariance probe (PR S34-f §15 session 14, red team 2026-12-06): one standing and one seated person,
## built as the client draws people (`NPC.make_body`), advanced over the same game time at the frame rate the run was
## started with (`--fixed-fps <rate>`, passed again as `--rate`). At every whole second of game time (frame `k * rate`,
## the same instant at every rate), inside the skeleton's update (after every modifier), it records each person's node
## yaw and position and the world position of three bones: the pelvis (`Hips`), a clavicle (`LeftShoulder`) and a foot
## (`LeftFoot`). `mwcast/fps_invariance.py` runs it at several rates and compares: a pose that depends on the frame
## rate (a per-frame accumulator, as the seated heading drift was) differs between them.
##
## The seated person is placed on the seat at once (`Human.sit_on(height, false)`); its record starts at the first whole
## second after its seated loop first starts over (`Human.seat_loop_start`), where the loop is started again, so every
## rate samples the same instants of the loop. The standing person's record starts at frame 0.
##
##     godot --headless --path clients/3d-spike --fixed-fps <rate> -s tools/fps_invariance.gd -- \
##         --rate <rate> --manifest <character.yaml> --out <file.json> --seconds <n> --seat <m>
extends SceneTree

const BONES := ["Hips", "LeftShoulder", "LeftFoot"]

var _args := {}
var _frame := 0
var _rate := 30


func _initialize() -> void:
	var raw := OS.get_cmdline_user_args()
	var i := 0
	while i + 1 < raw.size():
		_args[(raw[i] as String).trim_prefix("--")] = raw[i + 1]
		i += 2
	_rate = int(_args.get("rate", "30"))
	process_frame.connect(func() -> void: _frame += 1)
	_run.call_deferred()


func _run() -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	var floor_body := StaticBody3D.new()
	floor_body.collision_layer = Build.LAYER_WORLD
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(20.0, 1.0, 20.0)
	shape.shape = box
	shape.position = Vector3(0.0, -0.5, 0.0)
	floor_body.add_child(shape)
	stage.add_child(floor_body)
	var m: Variant = JSON.parse_string(FileAccess.get_file_as_string(String(_args["manifest"])))
	var seconds := int(_args.get("seconds", "6"))
	var height := float(_args.get("seat", "0.45"))
	var stand := _person(stage, m, "invariance-stand", Vector3(-1.5, 0.0, 0.0))
	var seat := _person(stage, m, "invariance-seat", Vector3(1.5, 0.0, 0.0))
	var out := {"rate": _rate, "seconds": seconds, "seat_m": height, "standing": [], "seated": []}
	_record(stand, out["standing"], 0, seconds)
	await seat.body.sit_on(height, false)
	var wrapped := await seat.body.seat_loop_start()
	out["seated_loop_wrapped"] = wrapped
	# the next whole second of game time, the same instant at every rate; the seated loop starts over there
	while _frame % _rate != 0:
		await process_frame
	var playback := seat.body._tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	playback.start("%s_idle" % seat.body.seat_set(), true)
	out["seated_from_s"] = _frame / _rate
	out["seated_facing_deg"] = rad_to_deg(seat.rotation.y)
	_record(seat, out["seated"], _frame, seconds)
	while (out["standing"] as Array).size() < seconds or (out["seated"] as Array).size() < seconds:
		await process_frame
	var f := FileAccess.open(String(_args["out"]), FileAccess.WRITE)
	f.store_string(JSON.stringify(out, "  "))
	f.close()
	print("fps_invariance: rate %d wrote %s" % [_rate, _args["out"]])
	quit(0)


func _person(stage: Node3D, m: Variant, seed_name: String, at: Vector3) -> NPC:
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(seed_name)
	var n := NPC.make_body(rng, NPC.Pose.STAND, 0.0, {"kind": "cast", "manifest": m})
	stage.add_child(n)
	n.global_position = at
	n.body.blink_hold = 0.0
	return n


## Records `n` at every whole second after frame `from` (`seconds` samples), inside its skeleton's update.
func _record(n: NPC, into: Array, from: int, seconds: int) -> void:
	var sk := n.body.skeleton
	var ids := BONES.map(func(b: String) -> int: return sk.find_bone(b))
	# the pose the animation wrote (the largest bone rotation from the rest), read between updates where Godot has
	# restored the poses the modifiers changed, as `stand_animates_check.gd` reads it; taken at each frame's start
	var anim := {"off": 0.0}
	process_frame.connect(func() -> void:
		if not is_instance_valid(n):
			return
		var worst := 0.0
		for b in sk.get_bone_count():
			worst = maxf(worst, rad_to_deg(sk.get_bone_pose_rotation(b).angle_to(
				sk.get_bone_rest(b).basis.get_rotation_quaternion())))
		anim["off"] = worst)
	var on_update := func() -> void:
		if _frame <= from or (_frame - from) % _rate != 0 or into.size() >= seconds:
			return
		var row := {"t_s": (_frame - from) / _rate, "yaw_deg": rad_to_deg(n.rotation.y),
			"node": [n.global_position.x, n.global_position.y, n.global_position.z]}
		# that the person is drawn in a clip, not at rest (red team, final review R1: a frozen standing person made
		# the standing half compare rest poses): the state machine's node and the largest bone rotation from the rest
		var pb := n.body._tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
		row["state"] = String(pb.get_current_node())
		row["off_rest_deg"] = anim["off"]
		for k in BONES.size():
			var p: Vector3 = sk.global_transform * sk.get_bone_global_pose(ids[k]).origin
			row[BONES[k]] = [p.x, p.y, p.z]
		into.append(row)
	sk.skeleton_updated.connect(on_update)
