extends SceneTree

## The first-person eye does not sink below its seated height on the way to a seat, or back (#981).
##
##   godot --headless --path clients/3d-spike --fixed-fps 240 --script res://scripts/checks/held_eye_check.gd
##
## The reference body is seated on a stool in one frame (a `cut` seat: the pose cross-fades, no clip plays) and on a
## chair by the recorded clips, and stands up from the chair. At every skeleton update, after every modifier, the eye is
## `HumanSeat.held_eye` of the drawn `Head` bone, as `Player` takes it. While the body is on its way (`share` below 1) the
## eye stays between its seated and its standing height, with the limits below. Every drawn frame is read, 240 a
## second of the engine's time, so a slow machine sees as much of the 0.2 s cross-fade as a fast one.
## With the eye taken from the head as drawn, the stool fails: it sinks 10 mm here, 43 mm in the running client. With
## the whole rise added at once it fails too: it rises 15 mm on the reference body, 23 mm on Nils Aaltonen's.

const FIGURE_HEIGHT_M := 1.72
## The window stools of Social Café (`bar_chair_round_01`), where the dip was found.
const STOOL_M := 0.6893
## The cast body whose seated eye is nearest its standing one, so that it rises the most on the way to the stool.
const TALLEST_SEATED := "nils-aaltonen"
const CHAIR_M := 0.45
const DEPTH_M := 0.5
const BELOW_M := 0.005
## A person leans forward before rising, and the recorded head goes down 3 cm with it (`EYE_OFF_M`, `slice_probe_sit.gd`).
const BELOW_RISING_M := 0.04
const ABOVE_M := 0.01
## How long the seated eye is read: short of a breath, which moves it by 1.5 cm.
const SEATED_S := 0.3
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
	var reference := {"kind": "reference"}
	await _sit(stage, "stool, in one frame", reference, STOOL_M, false)
	await _sit(stage, "chair, by the clips", reference, CHAIR_M, true)
	var cast := SliceCast.load_pack(SlicePack.select().dir)
	var tall := cast.body_for(TALLEST_SEATED) if cast != null else {}
	if String(tall.get("kind", "")) == "cast":
		await _sit(stage, "stool, in one frame, %s" % TALLEST_SEATED, tall, STOOL_M, false)
	else:
		print("SKIP %s: no buildable cast body in this checkout" % TALLEST_SEATED)
	print("held_eye_check: %s" % ("PASS" if _fails == 0 else "FAIL, %d" % _fails))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _sit(stage: Node3D, case: String, spec: Dictionary, surface: float, animate: bool) -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = hash("held-eye")
	var n := NPC.make_body(rng, NPC.Pose.STAND, FIGURE_HEIGHT_M, spec)
	stage.add_child(n)
	var h: Human = n.body
	for i in 10:
		await process_frame
	var bone := h.skeleton.find_bone("Head")
	var way: Array[float] = []
	var seated: Array[float] = []
	h.skeleton.skeleton_updated.connect(func() -> void:
		if h.is_sitting() and not h.seat.measuring:
			var head := (h.skeleton.global_transform * h.skeleton.get_bone_global_pose(bone)).origin.y - n.global_position.y
			(way if h.seat.share < 1.0 else seated).append(h.seat.held_eye(CameraRig.EYE_HEIGHT, head)))
	await h.sit_on(surface, animate, DEPTH_M if animate else 0.0)
	await _until(func() -> bool: return h.seat._seat_phase == "idle" and h.seat.share >= 1.0, case)
	await create_timer(SEATED_S).timeout
	if not seated.is_empty():
		var low: float = seated.min()
		_judge("%s, sitting down" % case, way, low, BELOW_M)
		if animate:
			way.clear()
			h.stand(true, DEPTH_M)
			await _until(func() -> bool: return not h.is_sitting(), case)
			_judge("%s, standing up" % case, way, low, BELOW_RISING_M)
	else:
		_fail("%s: never drawn seated" % case)
	n.queue_free()
	await process_frame


func _until(done: Callable, case: String) -> void:
	for i in MOST_FRAMES:
		if done.call():
			return
		await process_frame
	_fail("%s: not done after %d frames" % [case, MOST_FRAMES])


## The eye's `way` against its `seated` height and its standing one.
func _judge(case: String, way: Array[float], seated: float, below: float) -> void:
	if way.size() < MIN_FRAMES:
		_fail("%s: only %d frames on the way" % [case, way.size()])
		return
	var low: float = way.min()
	var high: float = way.max()
	print("HELD_EYE %s: %d frames from %.3f to %.3f m, seated at %.3f m" % [case, way.size(), low, high, seated])
	if low < minf(seated, CameraRig.EYE_HEIGHT) - below:
		_fail("%s: the eye sinks to %.3f m, seated it is at %.3f m" % [case, low, seated])
	if high > maxf(seated, CameraRig.EYE_HEIGHT) + ABOVE_M:
		_fail("%s: the eye rises to %.3f m, standing it is at %.3f m" % [case, high, CameraRig.EYE_HEIGHT])
