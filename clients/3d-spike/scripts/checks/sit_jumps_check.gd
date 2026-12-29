extends SceneTree

## No drawn frame throws a person's body or hands about while they sit down and get up (#1121).
##
##   godot --headless --path clients/3d-spike --fixed-fps 60 --script res://scripts/checks/sit_jumps_check.gd
##
## A cast body whose arms are held off its trunk while it stands (`ArmClearance`) stands on the sit point, sits down on
## a chair and on a stool as `SliceFigures` makes it, sits, and gets up. It has stood and sat for longer than the clips
## last: a clip's path read at the standing or the seated loop's time then shows, and it put the body into the chair for
## one frame. Every frame is read as it was drawn, when the next one begins: the hips over the floor, and each hand
## against the hips.

const BODY := "nils-aaltonen"
const PACK := "../../presentation/mineworld-default/3D/characters/cast/%s/character.yaml"
## A seat of each recorded set; this body's legs reach the floor from a stool up to 0.536 m, and a higher one is taken in
## one frame by design (`HumanSeat.seat_cut`).
const SEATS_M := {"chair": 0.45, "stool": 0.53}
const DEPTH_M := 0.45
const STOOD_S := 5.0
const SAT_S := 4.0
## A line between the measured states, at 60 frames a second: the hips went 447 mm in one frame, and 70 mm sideways onto
## the stool's clip. They still go 16 to 30 mm where one clip hands the body to the next.
const HIPS_MM := 40.0
## The same for a hand: 130 mm, and 53 mm now (the right hand swings forward as getting up from a stool fades into
## standing).
const HAND_MM := 80.0
## The arms' correction while standing, or nothing was tried.
const HELD_OFF_DEG := 10.0

var _fails := 0
var _n: NPC
var _posed := {}
var _last := {}
var _most := {}
var _watching := false


func _init() -> void:
	_run.call_deferred()


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)


func _run() -> void:
	var manifest: Variant = JSON.parse_string(FileAccess.get_file_as_string(
		ProjectSettings.globalize_path("res://").path_join(PACK % BODY)))
	var scene := String((manifest as Dictionary).get("scene", "")) if manifest is Dictionary else ""
	if scene == "" or not ResourceLoader.exists(scene):
		print("SKIP cast body: %s is not in this checkout" % BODY)
	else:
		process_frame.connect(_drawn)
		for kind: String in SEATS_M:
			await _seat(kind, manifest)
	print("sit_jumps_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _seat(kind: String, manifest: Dictionary) -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	var rng := RandomNumberGenerator.new()
	rng.seed = hash("sit-jumps")
	_n = NPC.make_body(rng, NPC.Pose.PUPPET, 0.0, {"kind": "cast", "manifest": manifest})
	stage.add_child(_n)
	_n.global_position = Vector3(0.0, 0.0, DEPTH_M)   # a puppet: its heading does not drift while it stands
	var body := _n.body
	body.skeleton.skeleton_updated.connect(_pose)
	await body.premeasure([SEATS_M[kind]])
	await _wait(STOOD_S)
	var held: Dictionary = body._arms.last if body._arms != null else {}
	if held.is_empty() or float(held["Left"]["theta"]) < HELD_OFF_DEG:
		_fail("the %s: the standing arms are not held off the body (%s), so nothing was tried" % [kind, held])
	_last = {}
	_most = {}
	_watching = true
	await process_frame
	# timers fire after every node's own step: this frame is drawn with nothing but what `sit_on` itself does
	await create_timer(0.0).timeout
	_n.global_position = Vector3.ZERO
	await body.sit_on(SEATS_M[kind], true, DEPTH_M)
	if body.seat._seat_was_cut:
		_fail("the %s is cut for this body (reach %.3f m), so nothing was tried" % [kind, body.seat_reach(kind)])
	elif body.seat._seat_set != kind:
		_fail("the %s: the body sits as on a %s" % [kind, body.seat._seat_set])
	await _until(func() -> bool: return body.seat._seat_phase == "idle")
	await _wait(SAT_S)
	var stand_by := func(_which: String, offset: Vector3) -> void: _n.global_position += offset
	body.seat_settled.connect(stand_by)
	body.stand(true, DEPTH_M)
	await _until(func() -> bool: return not body.is_sitting())
	await _wait(1.0)
	_watching = false
	for part: String in _most:
		var bound := HIPS_MM if part == "hips" else HAND_MM
		var row: Array = _most[part]
		print("SIT_JUMPS %s: one frame moves the %s by at most %.1f mm (%s)" % [kind, part, row[0], row[1]])
		if float(row[0]) > bound:
			_fail("the %s: one frame moves the %s by %.0f mm (%s), more than %.0f" % [kind, part, row[0], row[1], bound])
	if _most.size() != 3:
		_fail("the %s: no frame was read" % kind)
	body.skeleton.skeleton_updated.disconnect(_pose)
	stage.queue_free()
	await process_frame


## The pose as drawn, after every modifier, in the skeleton's own frame: where the body is put may still change.
func _pose() -> void:
	var sk := _n.body.skeleton
	for part: Array in [["hips", "Hips"], ["left hand", "LeftHand"], ["right hand", "RightHand"]]:
		_posed[part[0]] = sk.get_bone_global_pose(sk.find_bone(part[1])).origin


## The last frame as it was drawn, against the one before it.
func _drawn() -> void:
	if not _watching or _posed.is_empty():
		return
	var xf := _n.body.skeleton.global_transform
	var hips: Vector3 = xf * (_posed["hips"] as Vector3)
	var now := {"hips": hips, "left hand": xf * (_posed["left hand"] as Vector3) - hips,
		"right hand": xf * (_posed["right hand"] as Vector3) - hips}
	var phase := _n.body.seat._seat_phase
	for part: String in now:
		if _last.has(part):
			var mm := (now[part] as Vector3).distance_to(_last[part]) * 1000.0
			if mm > float(_most.get(part, [-1.0])[0]):
				_most[part] = [mm, {"": "standing", "down": "sitting down", "idle": "seated", "up": "getting up"}.get(phase, phase)]
	_last = now


func _wait(seconds: float) -> void:
	for i in roundi(seconds / root.get_process_delta_time()):
		await process_frame


func _until(done: Callable) -> void:
	for i in 20000:
		if done.call():
			return
		await process_frame
	_fail("not done after 20000 frames")
