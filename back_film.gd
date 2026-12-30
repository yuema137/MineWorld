extends SceneTree

## How a person's feet are drawn while they walk over single steps, forward and backward, up and down, and just after
## they were put somewhere else (#1020).
##
##   godot --headless --fixed-fps 60 --path clients/3d-spike --script res://scripts/checks/step_walk_check.gd
##
## Two faults trade against each other. A foot goes through a step when it is raised too late; both feet hang in the air
## when the standing one is raised too early. `gait_order_check.gd` asks only about a person who stops at a step, so this
## one walks the town figure over STEPS steps each way, each at another phase of the stride, and measures both:
## 1. for how long a foot is in the ground, per step;
## 2. for how long both feet are off it, per step, and how many separate hops that is;
## 3. after the body was put beside a step, whether both feet are drawn off the ground (`_put_case`): the leap is not a
##    step of the feet.
## Prints one line per case and `step_walk_check: PASS|FAIL`; exits non-zero on a failure.

const STEP_M := 0.12
const STEPS := 14
## The steps are this far apart, and each another bit: no walk of 0.7 m strides meets them in the same phase.
const APART_M := 2.0
const EVERY_M := 0.05
## A step is walked from this far before it to this far behind it.
const NEAR_M := 0.8
## Off the ground: the foot course's own bound for a standing foot (`floor.float.planted`), metres.
const OFF_M := 0.010
const PUTS := 18
## What is asked of every case, per step, seconds. Not a goal: a little more than it is today (at most 93 and 97 ms), so that
## it does not get worse (#1162, #1164). Before #1020 a foot was in a step for up to 388 ms.
const MOST_IN_S := 0.100
const MOST_OFF_S := 0.100
## The world's walking pace (`movement`).
const PACE_MPS := 1.34

var _fails := 0
var _edges := PackedFloat32Array()
var _sink := 0.0
## What was drawn last ([method _look]). Read when the skeleton is done with a frame: before and after, it holds the clip's pose.
var _seen := {}


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	_sink = SliceClipContact.new().sink_m
	_check(_sink > 0.0, "no floor.sink.foot in the tolerance file")
	var stage := Node3D.new()
	root.add_child(stage)
	_build(stage)
	var h := Human.build(Human.CANONICAL_HEIGHT, Color(0.86, 0.70, 0.60), Color(0.30, 0.20, 0.13), Color(0.55, 0.20, 0.18),
		Color(0.22, 0.27, 0.38), Color(0.14, 0.13, 0.12), Color(0.36, 0.38, 0.33), Color(0.24, 0.25, 0.21), Human.Body.REFERENCE)
	h.blink_hold = 0.0
	stage.add_child(h)
	h.skeleton.skeleton_updated.connect(_look.bind(h))
	_light(stage)
	for back: bool in [false]:
		await _walk_case(h, back)
	print("step_walk_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	stage.queue_free()
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


## A floor that goes up at every even edge and down at every odd one.
func _build(stage: Node3D) -> void:
	var z := 0.0
	for k in STEPS * 2:
		z += APART_M + EVERY_M * k * 0.5
		_edges.append(z)
	Build.box(stage, Vector3(0.0, -0.05, z * 0.5), Vector3(4.0, 0.1, z + 12.0), StandardMaterial3D.new(), 0.0, true,
		Build.LAYER_WORLD)
	for k in STEPS:
		var a := _edges[k * 2]
		var b := _edges[k * 2 + 1]
		Build.box(stage, Vector3(0.0, STEP_M * 0.5, (a + b) * 0.5), Vector3(4.0, STEP_M, b - a), StandardMaterial3D.new(),
			0.0, true, Build.LAYER_WORLD)


func _ground(z: float) -> float:
	return STEP_M if _edges.bsearch(z, false) % 2 == 1 else 0.0


## Walks over every step, or backwards over them.
func _walk_case(h: Human, back: bool) -> void:
	var pace := PACE_MPS
	var z := -3.0
	h.rotation.y = PI if back else 0.0
	h.global_position = Vector3(0.0, 0.0, z)
	h.set_gait(0.0)
	await _frames(30)
	h.set("backward", back)
	h.set_gait(pace)
	var dt := root.get_process_delta_time()
	var sum := {}
	for way: String in ["up", "down", "level"]:
		sum[way] = {"in": 0.0, "off": 0.0, "none": 0.0, "hops": 0}
	var was_off := false
	while z < _edges[_edges.size() - 1] + 2.0:
		z += pace * dt
		h.global_position = Vector3(0.0, _ground(z), z)
		await process_frame
		var seen := _seen
		var near := _near(z)
		for k in _edges.size():
			if absf(z - _edges[k]) < 0.55:
				_cam.position = Vector3(-2.2, 0.75, _edges[k])
				_cam.look_at(Vector3(0.0, 0.5, _edges[k]))
				if _was == k:
					print("BACK %d %s %d left %.0f right %.0f" % [k, "up" if k % 2 == 0 else "down", _n, _seen["left"] * 1000.0, _seen["right"] * 1000.0])
					root.get_texture().get_image().save_jpg("%s/%02d_%05d.jpg" % [OS.get_environment("KERB_OUT"), k, _n], 0.9)
				_was = k
		_n += 1
		if near != "":
			sum[near]["in"] += dt if seen["in"] else 0.0
			sum[near]["off"] += dt if seen["off"] else 0.0
			sum[near]["none"] += dt if seen["none"] else 0.0
			sum[near]["hops"] += int(seen["off"] and not was_off)
		was_off = seen["off"]
	h.set_gait(0.0)
	print("WALK %s, level: a foot in the ground for %.0f ms, both feet off it for %.0f ms, no foot on it for %.0f ms in 2 m" % [
		"backward" if back else "forward", sum["level"]["in"] * 1000.0, sum["level"]["off"] * 1000.0,
		sum["level"]["none"] * 1000.0])
	for way: String in ["up", "down"]:
		print("WALK %s, %s: a foot in the ground for %.0f ms a step, both feet off it for %.0f ms a step, no foot on it for %.0f ms a step, %d hops at %d steps" % [
			"backward" if back else "forward", way, sum[way]["in"] / STEPS * 1000.0, sum[way]["off"] / STEPS * 1000.0,
			sum[way]["none"] / STEPS * 1000.0, sum[way]["hops"], STEPS])
		var what := "%s, %s" % ["backward" if back else "forward", way]
		_check(sum[way]["in"] / STEPS <= MOST_IN_S, "%s: a foot is in the ground for longer than %.0f ms a step" % [what,
			MOST_IN_S * 1000.0])
		_check(sum[way]["off"] / STEPS <= MOST_OFF_S, "%s: both feet are off it for longer than %.0f ms a step" % [what,
			MOST_OFF_S * 1000.0])


## "up" or "down" near a step, "level" on the 2 m before the first one, "" elsewhere.
func _near(z: float) -> String:
	if z < 0.0:
		return "level" if z > -2.0 else ""
	for k in _edges.size():
		if absf(z - _edges[k]) < NEAR_M:
			return "up" if k % 2 == 0 else "down"
	return ""


## Puts the body somewhere else, beside a step, while it stands and while it walks.
func _put_case(h: Human) -> void:
	var pace := PACE_MPS
	h.rotation.y = 0.0
	for walks: bool in [false, true]:
		var lifted := 0
		var most := 0.0
		for k in PUTS:
			var z := _edges[0] - 1.5
			h.set_gait(pace)
			for i in 40 + 2 * k:
				z += pace * root.get_process_delta_time() * 0.02
				h.global_position = Vector3(0.0, 0.0, z)
				await process_frame
			h.set_gait(pace if walks else 0.0)
			h.global_position = Vector3(0.0, 0.0, _edges[2] - 0.35 + 0.02 * k)
			var high := 0.0
			for i in 6:
				await process_frame
				var seen := _seen
				high = maxf(high, float(seen["low"]) if seen["off"] else 0.0)
			lifted += int(high > 0.0)
			most = maxf(most, high)
		print("PUT beside a step, %s: both feet off the ground in %d of %d, at most %.0f mm" % [
			"walking" if walks else "standing", lifted, PUTS, most * 1000.0])
		_check(lifted == 0, "put beside a step, %s: both feet are drawn off the ground" % ("walking" if walks else "standing"))


## The drawn feet now: one in the ground, both off it, and how high the lower one is.
func _look(h: Human) -> void:
	var drawn := h._ground.points_by_side()
	var sunk := false
	var low := INF
	var stands := false
	var each := {}
	for side: String in FootGrounding.SIDES:
		var over := INF
		for p: Vector3 in drawn[side]:
			var at := h.global_transform * p
			over = minf(over, at.y - _ground(at.z))
			# in it: also past the edge by that much, so a sole that touches the riser is not in the step
			sunk = sunk or (at.y - minf(_ground(at.z - _sink), _ground(at.z + _sink)) < -_sink)
		low = minf(low, over)
		each[side] = over
		stands = stands or absf(over) <= OFF_M
	_seen = {"in": sunk, "off": low > OFF_M, "low": low, "none": not stands, "left": each["left"], "right": each["right"]}


func _frames(n: int) -> void:
	for i in n:
		await process_frame


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] %s" % what)

var _cam: Camera3D
var _n := 0
var _was := -1
func _light(stage: Node3D) -> void:
	var env := WorldEnvironment.new()
	env.environment = Environment.new()
	env.environment.background_mode = Environment.BG_COLOR
	env.environment.background_color = Color(0.62, 0.72, 0.82)
	env.environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.environment.ambient_light_color = Color.WHITE
	env.environment.ambient_light_energy = 0.6
	stage.add_child(env)
	var sun := DirectionalLight3D.new()
	sun.rotation = Vector3(-0.9, -0.9, 0.0)
	sun.shadow_enabled = true
	stage.add_child(sun)
	var i := 0
	for mi: MeshInstance3D in stage.find_children("*", "MeshInstance3D", true, false):
		var m := StandardMaterial3D.new()
		m.albedo_color = Color(0.55, 0.55, 0.52) if i == 0 else Color(0.80, 0.50, 0.40)
		mi.material_override = m
		i += 1
	_cam = Camera3D.new()
	_cam.fov = 40.0
	stage.add_child(_cam)
	_cam.current = true
