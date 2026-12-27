extends SceneTree

## The first-person eye goes straight from its standing height to its seated height, and back (#981).
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/held_eye_check.gd
##
## The reference body is seated on a stool in one frame (a `cut` seat: the pose cross-fades, no clip plays) and on a
## chair by the recorded clips, and stands up from the chair. At every skeleton update, after every modifier, the eye is
## `HumanSeat.held_eye` of the drawn `Head` bone, as `Player` takes it. While the body is on its way (`share` between 0
## and 1) the eye must not turn back by more than STOOL_TURN_M or CLIP_TURN_M. Every drawn frame is read, so a slow
## machine, which draws two or three frames of the cross-fade, cannot see more than this check does.
## With the eye taken from the head as drawn, the stool fails.

const FIGURE_HEIGHT_M := 1.72
## The window stools of Social Café (`bar_chair_round_01`), where the dip was found.
const STOOL_M := 0.6893
const CHAIR_M := 0.45
const DEPTH_M := 0.5
const STOOL_TURN_M := 0.015
## As in `slice_probe_sit.gd`: a person leans forward before rising, and the recorded head goes down 3 cm with it.
const CLIP_TURN_M := 0.04
const MIN_FRAMES := 5
const MOST_FRAMES := 20000

var _fails := 0


func _init() -> void:
	_run.call_deferred()


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)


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
	for row: Array in [["stool, in one frame", STOOL_M, false], ["chair, by the clips", CHAIR_M, true]]:
		await _sit(stage, row[0], row[1], row[2])
	print("held_eye_check: %s" % ("PASS" if _fails == 0 else "FAIL, %d" % _fails))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _sit(stage: Node3D, case: String, surface: float, animate: bool) -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = hash("held-eye")
	var n := NPC.make_body(rng, NPC.Pose.STAND, FIGURE_HEIGHT_M, {"kind": "reference"})
	stage.add_child(n)
	var h: Human = n.body
	for i in 10:
		await process_frame
	var bone := h.skeleton.find_bone("Head")
	var way: Array[float] = []
	h.skeleton.skeleton_updated.connect(func() -> void:
		if not h.seat.measuring and h.seat.share > 0.0 and h.seat.share < 1.0:
			var head := (h.skeleton.global_transform * h.skeleton.get_bone_global_pose(bone)).origin.y - n.global_position.y
			way.append(h.seat.held_eye(CameraRig.EYE_HEIGHT, head)))
	await h.sit_on(surface, animate, DEPTH_M if animate else 0.0)
	await _until(func() -> bool: return h.seat._seat_phase == "idle" and h.seat.share >= 1.0, case)
	_judge("%s, sitting down" % case, way, CLIP_TURN_M if animate else STOOL_TURN_M)
	if animate:
		way.clear()
		h.stand(true, DEPTH_M)
		await _until(func() -> bool: return not h.is_sitting(), case)
		_judge("%s, standing up" % case, way, CLIP_TURN_M)
	n.queue_free()
	await process_frame


func _until(done: Callable, case: String) -> void:
	for i in MOST_FRAMES:
		if done.call():
			return
		await process_frame
	_fail("%s: not done after %d frames" % [case, MOST_FRAMES])


func _judge(case: String, way: Array[float], limit: float) -> void:
	if way.size() < MIN_FRAMES:
		_fail("%s: only %d frames on the way" % [case, way.size()])
		return
	var up := signf(way[-1] - way[0])
	var far := -INF
	var turned := 0.0
	for eye in way:
		far = maxf(far, up * eye)
		turned = maxf(turned, far - up * eye)
	print("HELD_EYE %s: %d frames, %.3f to %.3f m, turned back by %.1f mm" % [case, way.size(), way[0], way[-1],
		turned * 1000.0])
	if turned > limit:
		_fail("%s: the eye turned back by %.3f m on its way (at most %.3f m)" % [case, turned, limit])
