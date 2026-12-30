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
##    and how high the lower foot then is (printed only). Also that the foot that stands does not slide on level ground;
## 3. after the body was put beside a step, whether both feet are drawn off the ground when those of a person who walked
##    there are not (`_put_case`): the leap is not a step of the feet;
## 4. for how long both feet are off a slope, up and backward down (`_ramp_case`): a slope is not a step.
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
## The foot that stands moves over the ground by at most this, m/s: 0.4 to 0.5 today, forward and backward. A clip that is
## played the wrong way round slides it at twice the walking pace, and the grounding takes the other foot for the standing one.
const MOST_SLIDE_MPS := 1.0
const PUTS := 18
## A foot that the body's new place put into the step comes out of it in two frames, and in the first may pass its top by
## this much, metres: it is on its way to where the foot of the one who walked there stands. A little more than today (27 mm).
const OUT_OF_IT_M := 0.030
## Slopes that are walked too, degrees, and for how long both feet may be off each in all, seconds: a foot is not in a step
## there (`FootGrounding._in_step`). Like MOST_OFF_S a little more than today, which is what it was before #1020.
const RAMPS_DEG := {5.7: 1.75, 10.0: 0.90, 14.0: 0.55}
const RAMP_M := 14.0
## What is asked of every case, per step, seconds. Not a goal: a little more than it is today (at most 93 and 97 ms), so that
## it does not get worse (#1162, #1164). Before #1020 a foot was in a step for up to 388 ms.
const MOST_IN_S := 0.100
const MOST_OFF_S := 0.100
## The world's walking pace (`movement`).
const PACE_MPS := 1.34

var _fails := 0
var _edges := PackedFloat32Array()
var _sink := 0.0
## The ramp the body is on: metres up per metre, 0 while it walks over the steps.
var _slope := 0.0
## What was drawn last ([method _look]). Read when the skeleton is done with a frame: before and after, it holds the clip's pose.
var _seen := {}
## The same for each body.
var _by := {}


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	_sink = SliceClipContact.new().sink_m
	_check(_sink > 0.0, "no floor.sink.foot in the tolerance file")
	var stage := Node3D.new()
	root.add_child(stage)
	_build(stage)
	var h := _person(stage)
	for back: bool in [false, true]:
		await _walk_case(h, back)
	await _put_case(stage)
	for deg: float in RAMPS_DEG:
		await _ramp_case(stage, h, deg)
	print("step_walk_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	stage.queue_free()
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _person(stage: Node3D) -> Human:
	var h := Human.build(Human.CANONICAL_HEIGHT, Color.WHITE, Color.WHITE, Color.WHITE, Color.WHITE, Color.WHITE,
		Color.WHITE, Color.WHITE, Human.Body.REFERENCE)
	h.blink_hold = 0.0
	stage.add_child(h)
	h.skeleton.skeleton_updated.connect(_look.bind(h))
	return h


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
	if _slope > 0.0:
		return maxf(z, 0.0) * _slope
	return STEP_M if _edges.bsearch(z, false) % 2 == 1 else 0.0


## Walks over every step, or backwards over them.
func _walk_case(h: Human, back: bool) -> void:
	var pace := PACE_MPS
	var z := -3.0
	h.rotation.y = PI if back else 0.0
	h.global_position = Vector3(0.0, 0.0, z)
	h.set_gait(0.0)
	await _frames(30)
	h.backward = back
	h.set_gait(pace)
	var dt := root.get_process_delta_time()
	var slid := 0.0
	var stood := 0.0
	var last := {}
	var sum := {}
	for way: String in ["up", "down", "level"]:
		sum[way] = {"in": 0.0, "off": 0.0, "none": 0.0, "hops": 0, "high": [], "run": 0, "longest": 0}
	var was_off := false
	while z < _edges[_edges.size() - 1] + 2.0:
		z += pace * dt
		h.global_position = Vector3(0.0, _ground(z), z)
		await process_frame
		var seen := _seen
		var near := _near(z)
		if near == "level" and seen["at"].has("side") and last.get("side", "") == seen["at"]["side"]:
			slid += Vector3(seen["at"]["p"] - last["p"]).length()
			stood += dt
		last = seen["at"]
		if near != "":
			sum[near]["in"] += dt if seen["in"] else 0.0
			sum[near]["off"] += dt if seen["off"] else 0.0
			sum[near]["none"] += dt if seen["none"] else 0.0
			sum[near]["hops"] += int(seen["off"] and not was_off)
			sum[near]["run"] = int(sum[near]["run"]) + 1 if seen["off"] else 0
			sum[near]["longest"] = maxi(sum[near]["longest"], sum[near]["run"])
			if seen["off"]:
				(sum[near]["high"] as Array).append(float(seen["low"]) * 1000.0)
		was_off = seen["off"]
	h.backward = false
	h.set_gait(0.0)
	var slides := slid / maxf(stood, dt)
	print("WALK %s, level: the foot that stands slides at %.2f m/s" % ["backward" if back else "forward", slides])
	_check(stood > 0.0 and slides <= MOST_SLIDE_MPS, "%s: the foot that stands slides at more than %.1f m/s" % [
		"backward" if back else "forward", MOST_SLIDE_MPS])
	print("WALK %s, level: a foot in the ground for %.0f ms, both feet off it for %.0f ms, no foot on it for %.0f ms in 2 m" % [
		"backward" if back else "forward", sum["level"]["in"] * 1000.0, sum["level"]["off"] * 1000.0,
		sum["level"]["none"] * 1000.0])
	for way: String in ["up", "down"]:
		print("WALK %s, %s: a foot in the ground for %.0f ms a step, both feet off it for %.0f ms a step, no foot on it for %.0f ms a step, %d hops at %d steps" % [
			"backward" if back else "forward", way, sum[way]["in"] / STEPS * 1000.0, sum[way]["off"] / STEPS * 1000.0,
			sum[way]["none"] / STEPS * 1000.0, sum[way]["hops"], STEPS])
		var high: Array = sum[way]["high"]
		high.sort()
		if not high.is_empty():
			print("HIGH %s, %s: in %d frames with both feet off it, the lower foot is %.0f mm up (median), %.0f mm (95th percentile), %.0f mm at most; %d frames over 20 mm; at most %d in a row" % [
				"backward" if back else "forward", way, high.size(), high[high.size() / 2], high[int(0.95 * (high.size() - 1))],
				high[-1], high.filter(func(mm: float) -> bool: return mm > 20.0).size(), sum[way]["longest"]])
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


## Puts a body somewhere else, beside a step, while it stands and while it walks. Next to it another one of the same gait
## walks to the same place: a foot it lifts there it lifts for the step, not because it was put.
func _put_case(stage: Node3D) -> void:
	var put := _person(stage)
	var came := _person(stage)
	var dt := root.get_process_delta_time()
	for walks: bool in [false, true]:
		var lifted := 0
		var most := 0.0
		for k in PUTS:
			var target := _edges[2] - 0.35 + 0.02 * k
			var before := 40 + 2 * k
			_gait(put, came, PACE_MPS)
			for i in before:
				put.global_position = Vector3(-1.0, 0.0, _edges[0] - 1.5 + PACE_MPS * dt * 0.02 * i)
				came.global_position = Vector3(1.0, 0.0, target - PACE_MPS * dt * (before - i))
				await process_frame
			_gait(put, came, PACE_MPS if walks else 0.0)
			var high := 0.0
			var was_in := false
			for i in 6:
				# a walking body goes on: the gait follows the body's own speed (`NPC.follow`, `Player`), so a body that
				# stands or is blocked fades out of its walk within a few frames, which `gait_order_check.gd` asks about
				var at := target + (PACE_MPS * dt * i if walks else 0.0)
				put.global_position = Vector3(-1.0, _ground(at), at)
				came.global_position = Vector3(1.0, _ground(at), at)
				await process_frame
				if _by[put]["off"] and not _by[came]["off"]:
					var low := float(_by[put]["low"])
					if was_in and low <= OUT_OF_IT_M:
						print("  put %.0f mm before the step, into it: coming out, the foot is %.0f mm above its top for a frame" % [
							350.0 - 20.0 * k, low * 1000.0])
					else:
						high = maxf(high, low)
				was_in = _by[put]["in"]
			lifted += int(high > 0.0)
			if high > 0.0:
				print("  put %.0f mm before the step: both feet %.0f mm up" % [350.0 - 20.0 * k, high * 1000.0])
			most = maxf(most, high)
		print("PUT beside a step, %s: both feet off the ground in %d of %d, at most %.0f mm" % [
			"walking" if walks else "standing", lifted, PUTS, most * 1000.0])
		_check(lifted == 0, "put beside a step, %s: both feet are drawn off the ground" % ("walking" if walks else "standing"))
	put.queue_free()
	came.queue_free()


func _gait(a: Human, b: Human, speed: float) -> void:
	a.set_gait(speed)
	b.set_gait(speed)


## Walks up a ramp, and backward down it.
func _ramp_case(stage: Node3D, h: Human, deg: float) -> void:
	for n: Node in stage.get_children():
		if n != h:
			n.queue_free()
	var angle := deg_to_rad(deg)
	_slope = tan(angle)
	var ramp := StaticBody3D.new()
	ramp.collision_layer = Build.LAYER_WORLD
	var shape := CollisionShape3D.new()
	shape.shape = BoxShape3D.new()
	(shape.shape as BoxShape3D).size = Vector3(4.0, 0.2, RAMP_M / cos(angle) + 4.0)
	ramp.add_child(shape)
	ramp.basis = Basis(Vector3.RIGHT, -angle)
	ramp.position = Vector3(0.0, RAMP_M * 0.5 * _slope, RAMP_M * 0.5) - ramp.basis.y * 0.1
	stage.add_child(ramp)
	h.set_gait(0.0)
	h.rotation.y = 0.0
	h.global_position = Vector3(0.0, _ground(0.5), 0.5)
	await _frames(30)
	h.set_gait(PACE_MPS)
	var dt := root.get_process_delta_time()
	for back: bool in [false, true]:
		h.backward = back
		var off := 0.0
		var z := 0.5
		while z < RAMP_M - 0.5:
			z += PACE_MPS * dt
			var at := RAMP_M - z if back else z
			h.global_position = Vector3(0.0, _ground(at), at)
			await process_frame
			off += dt if _seen["off"] and z > 1.5 else 0.0
		print("RAMP %.1f degrees, %s: both feet off it for %.0f ms in %.0f m" % [deg, "backward down" if back else "forward up",
			off * 1000.0, RAMP_M - 2.0])
		_check(off <= RAMPS_DEG[deg], "a slope of %.1f degrees: both feet are off it for longer than %.0f ms" % [deg,
			RAMPS_DEG[deg] * 1000.0])
	h.backward = false
	_slope = 0.0


## The drawn feet now: one in the ground, both off it, and how high the lower one is.
func _look(h: Human) -> void:
	var drawn := h._ground.points_by_side()
	var sunk := false
	var low := INF
	var stands := false
	var at_ := {}
	for side: String in FootGrounding.SIDES:
		var over := INF
		for p: Vector3 in drawn[side]:
			var at := h.global_transform * p
			over = minf(over, at.y - _ground(at.z))
			# in it: also past the edge by that much, so a sole that touches the riser is not in the step
			sunk = sunk or (at.y - minf(_ground(at.z - _sink), _ground(at.z + _sink)) < -_sink)
		if over < low and over <= OFF_M:
			var sum := Vector3.ZERO
			for p: Vector3 in drawn[side]:
				sum += h.global_transform * p
			at_ = {"side": side, "p": sum / drawn[side].size()}
		low = minf(low, over)
		stands = stands or absf(over) <= OFF_M
	_by[h] = {"in": sunk, "off": low > OFF_M, "low": low, "none": not stands, "at": at_}
	_seen = _by[h]


func _frames(n: int) -> void:
	for i in n:
		await process_frame


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] %s" % what)
