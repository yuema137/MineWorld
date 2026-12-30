extends SceneTree

## No joint of a drawn person turns faster in a frame than a human joint can (#1020).
##
##   godot --headless --fixed-fps 60 --path clients/3d-spike --script res://scripts/checks/joint_speed_check.gd
##
## The player and another person stand, walk or jog, and stand again, on level ground and beside a step. In every frame
## each joint but the fingers' may turn by `max_joint_deg_per_s` (`foot_grounding.json`: the fastest knee measured in 79
## sprinters), or by as much as the clip itself turns it in that frame, if that is more. So what the drawing adds to the
## clip never makes a jump. Nor may a leg on level ground stay behind the pose it goes to for longer than HELD_S:
## a limit that holds a leg back through a jog stores up a jump, however slowly it is then let go. At a step the raise itself
## takes time; how long a foot may then be in the step is `gait_order_check`'s. A clip that is faster than a person is printed (`CLIP …`), not failed: the jog is, #1068.
##
## Defects it was written for, each in one frame: a limit on the legs held the jogging leg back and let it go when the
## speed changed (46 deg); a foot whose ground changed at a step's edge was raised at once (61 deg); the player's hand
## went back to the strap with the speed, in three frames (48 deg).
## Run it at 60 and at 144 frames per second (`client_sit_checks`). Prints `[FAIL] …` lines and
## `joint_speed_check: PASS|FAIL`; exits non-zero on a failure.

## Rounding of rotations read back from the skeleton.
const ROUNDING_DEG := 0.3
const STEP_M := 0.12
## As long as a foot may be in a step (`gait_order_check`). The limit this replaced held a jogging leg for 217 ms.
const HELD_S := 0.05
## The player's body stands this far from the step before it and behind it: its own radius, and a little.
const CAPSULE_M := 0.26
## Each way is caught this many times, a little later in the stride each time.
const TRIES := 8
const LATER_S := 0.05
const MOVE_S := 1.0
const STILL_S := 1.6
## Somebody the clips were not made for, and a limit that stands in no file.
const SMALL_M := 1.30
const SMALL_DEG_PER_S := 900.0
const FINGERS := ["Thumb", "Index", "Middle", "Ring", "Little"]

var _fails := 0
var _human: Human
var _bones: Array[int] = []
var _clip := {}
var _clip_turn := {}
var _drawn := {}
## The worst of a case: what the drawing added over what is allowed, and the clip's own fastest turn, degrees a second.
var _worst := {}
var _fastest_clip := {}
var _frames := 0
## How long each leg has been behind its grounded pose without a break, seconds; the longest of a case, and the furthest.
var _held := {}
var _longest := 0.0
var _furthest := 0.0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var cast := SliceCast.load_pack(SlicePack.select().dir)
	var look := ""
	if cast != null:
		var names: Array = cast.looks.keys()
		names.sort()
		for l: String in names:
			if String(cast.body_for(cast.character_for(l, "7")).get("kind", "")) == "cast":
				look = l
				break
	if look == "":
		print("SKIP cast body: no buildable cast look in this checkout")
	for jog: bool in [false, true]:
		for step: bool in [false, true]:
			await _player_case(jog, step)
			await _other_case(jog, step, null, "")
			if look != "":
				await _other_case(jog, step, cast, look)
	await _small_case()
	print("joint_speed_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _player_case(jog: bool, step: bool) -> void:
	_begin()
	for k in TRIES:
		# first without the step, to know where the body comes to stand
		var stood := await _walk(jog, MOVE_S + LATER_S * k, INF) if step else INF
		await _walk(jog, MOVE_S + LATER_S * k, stood + CAPSULE_M if step else INF, true)
	_end("the player", jog, step)


## Walks or jogs the player's body for `secs`, lets the keys go, and gives where it stands. A step begins at `edge`, and
## another one ends behind the body's start.
func _walk(jog: bool, secs: float, edge: float, measured := false) -> float:
	var stage := _stage(edge, -CAPSULE_M if edge != INF else -INF)
	var player := Player.new()
	player.look_enabled = false
	player.scripted_look = true
	stage.add_child(player)
	player.set_camera(CameraRig.Mode.THIRD_REAR)
	player.rotation.y = PI
	await _wait(0.6)
	if measured:
		_watch(player.body.body)
	if jog:
		Input.action_press("jog")
	Input.action_press("move_forward")
	await _wait(secs)
	Input.action_release("move_forward")
	Input.action_release("jog")
	await _wait(STILL_S)
	var stood := player.global_position.z
	_unwatch()
	stage.queue_free()
	await process_frame
	return stood


func _other_case(jog: bool, step: bool, cast: SliceCast, look: String) -> void:
	_begin()
	var speed := Player.JOG_SPEED if jog else Player.WALK_SPEED
	for k in TRIES:
		var stop := speed * (2.0 + 0.1 * k)
		var stage := _stage(stop + 0.03 * k if step else INF, -0.03 * k if step else -INF)
		var camera := Camera3D.new()
		stage.add_child(camera)
		camera.position = Vector3(-3.0, 1.6, 2.0)
		var figures := SliceFigures.new()
		figures.world_root = stage
		figures.cast = cast
		root.add_child(figures)
		_see(figures, look, 0.0, 0.0)
		await _wait(0.6)
		_watch((figures.nodes["7"] as NPC).body)
		for at: float in [stop * 0.5, stop]:
			_see(figures, look, at, speed)
			await _wait(stop * 0.5 / speed)
		await _wait(STILL_S)
		_unwatch()
		figures.queue_free()
		stage.queue_free()
		await process_frame
	_end("a cast body" if look != "" else "the town figure", jog, step)


## A person of other proportions, under another limit than the file's: the rule knows neither the body nor the number.
func _small_case() -> void:
	var was: Dictionary = FootGrounding.tunables().duplicate()
	FootGrounding._tunables["max_joint_deg_per_s"] = SMALL_DEG_PER_S
	_begin()
	for k in TRIES:
		var stage := _stage(2.0 + LATER_S * k, -INF)
		var h := Human.build(SMALL_M, Color.WHITE, Color.WHITE, Color.WHITE, Color.WHITE, Color.WHITE, Color.WHITE, Color.WHITE,
			Human.Body.REFERENCE)
		stage.add_child(h)
		await _wait(0.6)
		_watch(h)
		var pace := Player.WALK_SPEED * h.scale.y
		h.set_gait(pace)
		while h.global_position.z < 3.0:
			var z := h.global_position.z + pace * root.get_process_delta_time()
			h.global_position = Vector3(0.0, STEP_M if z > 2.0 + LATER_S * k else 0.0, z)
			await process_frame
		_unwatch()
		stage.queue_free()
		await process_frame
	if float(_worst["over"]) < -ROUNDING_DEG:
		_fail("a person of %.2f m: nothing came near the limit of %.0f deg/s, so it was not tried" % [SMALL_M, SMALL_DEG_PER_S])
	_end("a person of %.2f m, at most %.0f deg/s," % [SMALL_M, SMALL_DEG_PER_S], false, true)
	FootGrounding._tunables = was


func _see(figures: SliceFigures, look: String, z: float, speed: float) -> void:
	figures.observe({"7": {"at": Vector3(0.0, 0.0, z), "yaw": 0.0, "label": "", "look": look, "name": "",
		"drawn_speed": speed}})


func _stage(front: float, back: float) -> Node3D:
	var stage := Node3D.new()
	root.add_child(stage)
	var plain := StandardMaterial3D.new()
	Build.box(stage, Vector3(0.0, -0.05, 4.0), Vector3(16.0, 0.1, 40.0), plain, 0.0, true, Build.LAYER_WORLD)
	if front != INF:
		Build.box(stage, Vector3(0.0, STEP_M * 0.5, front + 1.0), Vector3(4.0, STEP_M, 2.0), plain, 0.0, true, Build.LAYER_WORLD)
	if back != -INF:
		Build.box(stage, Vector3(0.0, STEP_M * 0.5, back - 1.0), Vector3(4.0, STEP_M, 2.0), plain, 0.0, true, Build.LAYER_WORLD)
	return stage


func _wait(secs: float) -> void:
	var t := 0.0
	while t < secs:
		await process_frame
		t += root.get_process_delta_time()


func _watch(h: Human) -> void:
	_human = h
	_clip = {}
	_clip_turn = {}
	_drawn = {}
	_bones = []
	for i in h.skeleton.get_bone_count():
		var bone := h.skeleton.get_bone_name(i)
		if not FINGERS.any(func(f: String) -> bool: return f in bone):
			_bones.append(i)
	(h._tree as AnimationMixer).mixer_applied.connect(_on_clip)
	h.skeleton.skeleton_updated.connect(_on_drawn)


func _unwatch() -> void:
	if _human == null:
		return
	(_human._tree as AnimationMixer).mixer_applied.disconnect(_on_clip)
	_human.skeleton.skeleton_updated.disconnect(_on_drawn)
	_human = null


## The clips' pose of this frame, before anything is added to it.
func _on_clip() -> void:
	for i in _bones:
		var q := _human.skeleton.get_bone_pose_rotation(i)
		if _clip.has(i):
			_clip_turn[i] = rad_to_deg(q.angle_to(_clip[i]))
		_clip[i] = q


func _on_drawn() -> void:
	var secs := root.get_process_delta_time()
	var human_can := float(FootGrounding.tunables()["max_joint_deg_per_s"]) * secs
	for i in _bones:
		var q := _human.skeleton.get_bone_pose_rotation(i)
		if _drawn.has(i) and _clip_turn.has(i):
			var turn := rad_to_deg(q.angle_to(_drawn[i]))
			var over := turn - maxf(human_can, _clip_turn[i])
			var bone := _human.skeleton.get_bone_name(i)
			if _worst.is_empty() or over > float(_worst["over"]):
				_worst = {"over": over, "turn": turn, "clip": _clip_turn[i], "may": human_can, "bone": bone}
			var speed: float = _clip_turn[i] / secs
			if _fastest_clip.is_empty() or speed > float(_fastest_clip["speed"]):
				_fastest_clip = {"speed": speed, "bone": bone}
		_drawn[i] = q
	_frames += 1
	for side: String in _human._feet.behind:
		var left := rad_to_deg(_human._feet.behind[side])
		_held[side] = float(_held.get(side, 0.0)) + secs if left > ROUNDING_DEG else 0.0
		_longest = maxf(_longest, _held[side])
		_furthest = maxf(_furthest, left)


func _begin() -> void:
	_worst = {}
	_fastest_clip = {}
	_frames = 0
	_held = {}
	_longest = 0.0
	_furthest = 0.0


func _end(who: String, jog: bool, step: bool) -> void:
	var case := "%s %s and stops%s" % [who, "jogs" if jog else "walks", " at a step" if step else ""]
	if _worst.is_empty():
		_fail("%s: nothing was measured" % case)
		return
	print("%s: %d frames, nearest to the limit %s: %.1f deg in a frame (the clip %.1f, a person can %.1f)" % [case, _frames,
		_worst["bone"], _worst["turn"], _worst["clip"], _worst["may"]])
	print("HELD %s: a leg is behind its pose by %.1f deg at most, for %.0f ms at most" % [case, _furthest, _longest * 1000.0])
	if not step and _longest > HELD_S + 0.001:
		_fail("%s: a leg stays behind its pose for %.0f ms, %.0f are allowed" % [case, _longest * 1000.0, HELD_S * 1000.0])
	var limit := float(FootGrounding.tunables()["max_joint_deg_per_s"])
	if float(_fastest_clip["speed"]) > limit:
		print("CLIP %s: the clip itself turns %s at %.0f deg/s, a person can %.0f (#1068)" % [case, _fastest_clip["bone"],
			_fastest_clip["speed"], limit])
	if float(_worst["over"]) > ROUNDING_DEG:
		_fail("%s: %s turns %.1f deg in one frame; a person can %.1f, the clip has %.1f" % [case, _worst["bone"],
			_worst["turn"], _worst["may"], _worst["clip"]])


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)
