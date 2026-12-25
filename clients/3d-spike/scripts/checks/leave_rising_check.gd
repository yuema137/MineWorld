extends SceneTree

## A seated person told to stand and leave in the same moment stands up first, then walks (PR S34-f SD-34f-4, "on
## standing, standing up, then walking"; red team R1, §15 session 14; its reproduction `_scratch/rt/c4/probe_final.gd`).
##
##   godot --headless --path clients/3d-spike --fixed-fps 60 --script res://scripts/checks/leave_rising_check.gd
##
## The reference body (the one body every checkout has, at the stature the figures build it) is seated by
## `SliceFigures.seat` on a 0.45 m seat with a slide, one bound door 1.8 m ahead (within `SliceFigures.DOOR_WALK`). When
## it sits, the observation drops it: `unseat`, then `_leave`, as one observation that stands and loses the person
## does. Every frame after: while the body is still sitting (its getting-up clip playing) the node must not move;
## once it has stood, the node is moved by the stand's offset (`_on_settled`), so the drawn pelvis does not jump between
## the last sitting and the first standing frame (within G-13's band, `JointAngles.seat_contact_m`), and walks into
## the door. Prints
## `[FAIL] ...` per breach and `leave_rising_check: PASS` only when none. On the defect (the door walk during the clip)
## the node moved 2.2 m while the body sat and was freed before it stood.

const FIGURE_HEIGHT_M := 1.72
const SEAT_M := 0.45
const DEPTH_M := 0.5
## A node that moved less than this while its body sat has not walked (the skeleton's own drift is in the body, not
## the node; the node is moved only by `_walk` or the stand's offset): a millimetre, the probe's own precision.
const STILL_M := 0.001

var _frame := 0
var _fails := 0


func _init() -> void:
	process_frame.connect(func() -> void: _frame += 1)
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
	var figs := SliceFigures.new()
	stage.add_child(figs)
	var layout := SliceLayout.new()
	SliceDoors.rows = [[Vector3(0.0, 0.0, 1.8), 0.0, "check-door", ""]]
	layout.doors = {"check-room": 0}
	figs.layout = layout
	var rng := RandomNumberGenerator.new()
	rng.seed = hash("leave-rising")
	var n := NPC.make_body(rng, NPC.Pose.STAND, FIGURE_HEIGHT_M, {"kind": "reference"})
	stage.add_child(n)
	var id := "check-person"
	var point := Vector3(0.0, 0.0, DEPTH_M)
	n.global_position = point
	figs.nodes[id] = n
	figs._goal[id] = {"at": Vector3.ZERO, "yaw": 0.0, "speed": 0.0, "changed": 0.0}
	var sat := [false]
	var stood := [false]
	n.body.seat_settled.connect(func(which: String, _o: Vector3) -> void:
		if which == "down":
			sat[0] = true
		elif which == "up":
			stood[0] = true)
	figs.seat(id, Vector3.ZERO, 0.0, SEAT_M, point, DEPTH_M)
	var t0 := _frame
	while not sat[0]:
		await process_frame
		if _frame - t0 > 3000:
			_fail("never seated (phase %s)" % n.body.seat._seat_phase)
			await SliceQuit.when_drained(self, 1)
			return
	for i in 30:
		await process_frame
	figs.unseat(id)
	figs._leave(id)
	if not figs._going.has(id):
		_fail("the leave did not walk to the door (going %s)" % figs._going.has(id))
	var start := n.global_position
	var moved_sitting := 0.0
	var sitting_frames := 0
	var walked := false
	# the drawn pelvis at every skeleton update (after every modifier), with whether the body was still sitting: the
	# handover from the getting-up clip to the walk must not move it (red team re-check, note 1: the stand's offset
	# applied to the going node; without it the body jumps back to its node, about 0.5 m)
	var sk := n.body.skeleton
	var hips := sk.find_bone("Hips")
	var drawn: Array = []   # [sitting, world position]
	var on_update := func() -> void:
		if is_instance_valid(n):
			drawn.append([n.body.is_sitting(), sk.global_transform * sk.get_bone_global_pose(hips).origin])
	sk.skeleton_updated.connect(on_update)
	for f in 1200:
		await process_frame
		if not is_instance_valid(n):
			walked = true
			break
		var moved := Vector2(n.global_position.x - start.x, n.global_position.z - start.z).length()
		if n.body.is_sitting():
			sitting_frames += 1
			moved_sitting = maxf(moved_sitting, moved)
	# the handover: the last update drawn sitting and the first drawn standing
	var jump := -1.0
	for k in range(1, drawn.size()):
		if drawn[k - 1][0] and not drawn[k][0]:
			var a: Vector3 = drawn[k - 1][1]
			var b: Vector3 = drawn[k][1]
			jump = Vector2(b.x - a.x, b.z - a.z).length()
			break
	print("LEAVE_RISING sitting %d frames, node moved %.4f m while sitting, stood %s, walked into the door %s, pelvis moved %.4f m at the handover" % [
		sitting_frames, moved_sitting, stood[0], walked, jump])
	# within the gate's G-13 band (`sit_joint_ranges.json` seat_contact): a frame of the clip's own end, not a jump
	var band := JointAngles.seat_contact_m()
	if jump < 0.0:
		_fail("no frame drawn standing after the getting-up clip")
	elif band <= 0.0 or jump > band:
		_fail("the pelvis jumped %.3f m between the last sitting and the first standing frame (bound %.3f m)" % [jump,
			band])
	if sitting_frames == 0:
		_fail("the body was never seen getting up (no frame sitting after the leave)")
	if moved_sitting > STILL_M:
		_fail("the node moved %.3f m while the body was still getting up" % moved_sitting)
	if not stood[0]:
		_fail("the body never stood before it was freed")
	if not walked:
		_fail("the person never walked into the door")
	print("leave_rising_check: %s" % ("PASS" if _fails == 0 else "FAIL, %d" % _fails))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)
