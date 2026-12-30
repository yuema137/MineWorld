extends SceneTree

## A body measures a seat the same wherever it is measured (PR S34-f §15 session 8).
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/seat_measure_check.gd
##
## Before a figure first sits, the client measures its look on every depicted seat height with a hidden copy standing
## where the figure appeared (`SliceFigures._premeasure`, `Human.premeasure`): the set's reach, the grounded
## hips-over-seat and the hip flexion over the played clips, which decides whether the seat is `cut` for that body
## (`Human.seat_cut`). The seat gate (`tools/sit_gates.gd`) measures the same body by the same call on a level floor
## at y = 0 with no camera. The two must agree, or the client cuts a seat the gate let through (the defect: a look
## first measured on a pavement read 138.7 deg of hip flexion where the gate reads 116.5 deg, and was drawn `cut`).
##
## So this check measures the reference body (the default character, the one body every checkout has, at the
## stature the figures build it) on the Social Café and Lakeside depiction files' seat heights, once in the gate's
## surroundings and once in each of: the whole floor a pavement higher (`SliceFarFieldView.PAVEMENT_M`, the street's
## kerb), one foot on the pavement, no floor at all, and a camera beyond the foot grounding's `ik_distance_m`. Every
## measurement must equal the gate's: reach and flexion to the gate's recorded precision (0.1 deg, `sit_gates.gd`
## snaps flexion so), the grounded hips-over-seat within its own settle rule (0.5 mm). Prints one `MEASURE` row per
## surroundings and seat, `[FAIL] ...` per disagreement, and `seat_measure_check: PASS` only when none.
##
## The same is measured with the frames slowed to `SLOW_FPS`, as a busy machine draws them, and must equal the gate's too
## (#830, #899: poses were read once per drawn frame, wherever the clip had got to by then).
##
## Agreement alone would pass a body measured in some other pose everywhere. So in every surroundings the pose measured on
## a seat within reach must be a seated one, twice. The clips' hip flexion is nearer to a right angle than to standing
## straight, and no more than a hip bends (`JointAngles.ranges()`, AAOS). And the pose the hips-over-seat is read in has
## its thighs nearer to level than to upright: the lowest seat vertex is less than cos 45 deg of a thigh under the hips
## (a standing body's is at the knee, a whole thigh under them).
##
## The feet must also take hold of the ground at their own rate in the steps of a measurement, however slow the frames.
##
## Then the measuring cut short, at instants that fall into each of its parts: the body stands up and sits down again, it
## stands and stays, it is freed. It must end shown, animated and where it was last asked to be, and the look's cache must
## hold the gate's numbers or none: every later body of the look takes them from there.

## The stature `SliceFigures` builds a look at (`NPC.make_body(rng, NPC.Pose.STAND, 1.72, ...)`).
const FIGURE_HEIGHT_M := 1.72
const WORLDS := ["social-cafe", "lakeside"]
## The gate records flexion to 0.1 deg; the grounded hips-over-seat settles to 0.5 mm (`Human.seat_settled_pose`).
const FLEX_EQUAL_DEG := 0.1
const OVER_EQUAL_M := 0.0005
const SLOW_FPS := 6
## Half way between standing (0 deg) and a right angle at the hip.
const SEATED_FLEX_MIN_DEG := 45.0

## When the measuring is cut short, seconds after it began: in the sets' poses, the grounded seat, and the clips.
const CUT_SHORT_S := [0.1, 0.3, 1.5, 4.0]
const SIT_DEPTH_M := 0.4

var _stage: Node3D
var _fails := 0


func _init() -> void:
	_run.call_deferred()


func _frames(n: int) -> void:
	for i in n:
		await process_frame


func _slab(top: float, size: Vector3, at: Vector3) -> void:
	var body := StaticBody3D.new()
	body.collision_layer = Build.LAYER_WORLD
	body.collision_mask = 0
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = size
	shape.shape = box
	shape.position = Vector3(at.x, top - size.y * 0.5, at.z)
	body.add_child(shape)
	_stage.add_child(body)


## The body measured, standing in `_stage`. Every one measures afresh: the look's cache would otherwise hand back the
## first one's numbers.
func _body() -> Human:
	HumanSeat._seat_cache.clear()
	await _frames(2)
	var h := Human.build(FIGURE_HEIGHT_M, NPC.REF_SKIN, NPC.REF_HAIR, NPC.REF_TEE, NPC.REF_JEANS, NPC.REF_SHOE,
		NPC.REF_HOODIE, NPC.REF_PACK, Human.Body.REFERENCE)
	h.blink_hold = 0.0
	_stage.add_child(h)
	await _frames(30)
	return h


## One body built and measured on `heights` in surroundings `kind`; returns { height -> [reach chair, reach stool,
## grounded over, flexion] }.
func _measure(kind: String, heights: Array) -> Dictionary:
	_stage = Node3D.new()
	root.add_child(_stage)
	var kerb := SliceFarFieldView.PAVEMENT_M
	match kind:
		"gate", "far camera", "slow frames":
			_slab(0.0, Vector3(20, 1, 20), Vector3.ZERO)
		"pavement":
			_slab(kerb, Vector3(20, 1, 20), Vector3.ZERO)
		"one foot on the pavement":
			_slab(0.0, Vector3(10, 1, 20), Vector3(-5, 0, 0))
			_slab(kerb, Vector3(10, 1, 20), Vector3(5, 0, 0))
	# far off, the feet have no hold when the measuring starts: with slowed frames too, or they would never take one there
	if kind in ["far camera", "slow frames"]:
		var cam := Camera3D.new()
		_stage.add_child(cam)
		cam.position = Vector3(0.0, 1.6, float(FootGrounding.tunables()["ik_distance_m"]) + 5.0)
		cam.current = true
	var h := await _body()
	if kind == "slow frames":
		Engine.max_fps = SLOW_FPS
		await _frames(2)
	var hurried := _watch_feet(h)
	await h.premeasure(heights)
	Engine.max_fps = 0
	if hurried[0] > 0:
		_fail("%s: the feet took hold faster than a step of 1/60 s allows, in %d steps" % [kind, hurried[0]])
	var out := {}
	for height: float in heights:
		var key := h.seat._seat_key(height)
		out[height] = [h.seat_reach("chair"), h.seat_reach("stool"), float(h.seat._seat_grounded.get(key, -1.0)),
			h.seat_flexion(height)]
		print("MEASURE %-26s seat %.4f m: reach chair %.4f stool %.4f m, hips over seat %.4f m, hip flexion %.1f deg" % [
			kind, height, out[height][0], out[height][1], out[height][2], out[height][3]])
		_check_seated(kind, height, h, out[height][2], out[height][3])
	_stage.queue_free()
	await _frames(2)
	return out


## Counts, in the returned array, the steps of a measurement in which a foot's hold on the ground (`FootGrounding`'s
## `influence`) grew by more than its rate allows in one step. The feet have a clock of their own; were it the drawn
## frame's, they would take hold in a step or two on a slow machine. The numbers above hide that: they are read after
## ten steps at the earliest.
func _watch_feet(h: Human) -> Array:
	var hurried := [0]
	var before := {}
	var most: float = float(FootGrounding.tunables()["influence_per_s"]) * HumanSeat.MEASURE_STEP_S + 1e-4
	h.skeleton.skeleton_updated.connect(func() -> void:
		var by_hand := h.skeleton.modifier_callback_mode_process == Skeleton3D.MODIFIER_CALLBACK_MODE_PROCESS_MANUAL
		for side: String in FootGrounding.SIDES:
			var now: float = h._feet.feet[side]["influence"]
			if by_hand and before.has(side) and now - float(before[side]) > most:
				hurried[0] += 1
			before[side] = now)
	return hurried


## The pose measured on a seat within reach is a seated one. A seat out of reach is `cut` without a measurement.
func _check_seated(kind: String, height: float, h: Human, over: float, flexion: float) -> void:
	if h.seat.seat_unreached(height):
		print("MEASURE %-26s seat %.4f m: out of this body's reach, not measured" % [kind, height])
		return
	var most := float(JointAngles.ranges()["hip_flexion"][1])
	if not (flexion >= SEATED_FLEX_MIN_DEG and flexion <= most):
		_fails += 1
		print("[FAIL] %s, seat %.4f m: hip flexion %.1f deg is no seated pose (%.0f to %.0f deg)" % [
			kind, height, flexion, SEATED_FLEX_MIN_DEG, most])
	var sk := h.skeleton
	var hip := sk.get_bone_global_rest(sk.find_bone("LeftUpperLeg")).origin
	var knee := sk.get_bone_global_rest(sk.find_bone("LeftLowerLeg")).origin
	var level := hip.distance_to(knee) * sk.global_transform.basis.get_scale().y * cos(deg_to_rad(SEATED_FLEX_MIN_DEG))
	if not (over > 0.0 and over < level):
		_fails += 1
		print("[FAIL] %s, seat %.4f m: hips %.4f m over the seat is no seated pose (under %.4f m)" % [
			kind, height, over, level])


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)


func _wait(seconds: float) -> void:
	await create_timer(seconds).timeout


## Nothing of the hidden measuring is left on the body, and the look's cache holds the gate's numbers `at_gate`, or none
## (`whole`: it must hold them).
func _check_left(case: String, h: Human, height: float, at_gate: Array, whole: bool) -> void:
	if h.seat.measuring or not h._inst.visible:
		_fail("%s: the body is %s" % [case, "still measured" if h.seat.measuring else "invisible"])
	if h._tree.process_mode == Node.PROCESS_MODE_DISABLED \
			or h.skeleton.modifier_callback_mode_process == Skeleton3D.MODIFIER_CALLBACK_MODE_PROCESS_MANUAL:
		_fail("%s: the body is frozen" % case)
	var kept := {
		"the feet keep the measurement's clock": h._feet.step_s >= 0.0,
		"the feet keep to the reference floor": h._feet.reference_floor,
		"the feet no longer look for the ground": not h._feet.enabled,
		"the seat no longer reports": h.seat._quiet,
	}
	for what: String in kept:
		if kept[what]:
			_fail("%s: %s" % [case, what])
	var over: Variant = h.seat._seat_grounded.get(h.seat._seat_key(height))
	var flexion := h.seat_flexion(height)
	if (whole or over != null) and (over == null or absf(float(over) - float(at_gate[2])) > OVER_EQUAL_M):
		_fail("%s: hips over seat kept as %s where the gate gives %.4f" % [case, over, at_gate[2]])
	if (whole or h.seat._bind_seat_cache()["flex"].has(h.seat._seat_key(height))) \
			and not absf(flexion - float(at_gate[3])) <= FLEX_EQUAL_DEG:
		_fail("%s: hip flexion kept as %.1f where the gate gives %.1f" % [case, flexion, at_gate[3]])


## The measuring cut short at every instant of `CUT_SHORT_S`, on the seat `height`, which the gate measured as `at_gate`.
func _cut_short(height: float, at_gate: Array) -> void:
	_stage = Node3D.new()
	root.add_child(_stage)
	_slab(0.0, Vector3(20, 1, 20), Vector3.ZERO)
	Engine.max_fps = 60   # undrawn frames would run faster, and be through before the later instants
	for at: float in CUT_SHORT_S:
		var h := await _body()
		var up := [0]
		# standing ends where getting up would have ended, in front of the seat
		h.seat_settled.connect(func(which: String, offset: Vector3) -> void:
			up[0] += int(which == "up" and absf(offset.length() - SIT_DEPTH_M) < 0.001))
		h.sit_on(height, true, SIT_DEPTH_M)
		await _wait(at)
		if not h.seat.measuring:
			_fail("nothing was being measured %.2f s after sitting down" % at)
		h.stand(true, SIT_DEPTH_M)
		var case := "stood %.2f s into the measuring" % at
		if up[0] != 1 or h.is_sitting():
			_fail("%s: told %d times that it stood, sitting: %s" % [case, up[0], h.is_sitting()])
		await _wait(0.5)
		_check_left(case, h, height, at_gate, false)
		h.sit_on(height, true, SIT_DEPTH_M)
		await _wait(at)
		h.stand(true, SIT_DEPTH_M)
		h.sit_on(height, true, SIT_DEPTH_M)
		case = "stood %.2f s into the measuring and sat again" % at
		var waited := 0
		while h.is_settling() and waited < 2400:
			if not h.is_sitting():
				_fail("%s: said not to sit after %d frames" % [case, waited])
				break
			await process_frame
			waited += 1
		_check_left(case, h, height, at_gate, true)
		if not h.is_sitting() or h.seat._seat_phase != "idle":
			_fail("%s: not seated (phase '%s')" % [case, h.seat._seat_phase])
		print("CUT SHORT at %.2f s: stood, sat again after %d frames, hips over seat %.4f m, hip flexion %.1f deg" % [
			at, waited, float(h.seat._seat_grounded.get(h.seat._seat_key(height), -1.0)), h.seat_flexion(height)])
		h.queue_free()
		# the body goes while it is measured, as a hidden copy's or a sitting person's does with its world
		for copy: bool in [true, false]:
			await _freed(at, height, copy)
	# at once too: only in its first frames does a measurement wait where the engine drops it with the body
	await _freed(0.0, height, true)
	Engine.max_fps = 0
	_stage.queue_free()
	await _frames(2)


## A body that goes `at` seconds into its measuring, a hidden `copy` or a sitting one, leaves nobody waiting for its look.
func _freed(at: float, height: float, copy: bool) -> void:
	var h := await _body()
	if copy:
		h.premeasure([height])
	else:
		h.sit_on(height, true, SIT_DEPTH_M)
	var busy: Dictionary = h.seat._bind_seat_cache()
	if copy and int(busy["busy"]) != 1:
		_fail("a copy's measuring is not counted")
	await _wait(at)
	h.free()
	await _wait(0.2)
	if int(busy["busy"]) != 0:
		_fail("freed %.2f s into the measuring: its look still counts as being measured" % at)


func _run() -> void:
	var heights: Array = []
	for world: String in WORLDS:
		for h: float in SliceSeating.new(SlicePack.select().dir, world).heights():
			if not heights.has(h):
				heights.append(h)
	if heights.is_empty():
		print("[FAIL] no depicted seat height in %s" % [WORLDS])
		await SliceQuit.when_drained(self, 1)
		return
	var gate := await _measure("gate", heights)
	for kind: String in ["pavement", "one foot on the pavement", "no floor", "far camera", "slow frames"]:
		var got := await _measure(kind, heights)
		for height: float in heights:
			var a: Array = gate[height]
			var b: Array = got[height]
			var names := ["reach chair", "reach stool", "hips over seat", "hip flexion"]
			var bounds := [OVER_EQUAL_M, OVER_EQUAL_M, OVER_EQUAL_M, FLEX_EQUAL_DEG]
			for i in 4:
				# a seat the legs reach from neither set is not measured (-1, -inf) in both, which is agreement
				if not (float(a[i]) == float(b[i]) or absf(float(a[i]) - float(b[i])) <= float(bounds[i])):
					_fails += 1
					print("[FAIL] %s, seat %.4f m: %s %.4f where the gate's surroundings give %.4f (equal within %s)" % [
						kind, height, names[i], b[i], a[i], bounds[i]])
	# a seat within the body's reach: only there is every part measured
	var reached: Array = heights.filter(func(height: float) -> bool: return float(gate[height][2]) > 0.0)
	if reached.is_empty():
		_fail("no seat is within the body's reach")
	else:
		await _cut_short(reached[0], gate[reached[0]])
	if _fails == 0:
		print("seat_measure_check: PASS (%d seat heights, 4 surroundings and slow frames against the gate's)" % heights.size())
	else:
		print("seat_measure_check: FAIL, %d disagreements" % _fails)
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)
