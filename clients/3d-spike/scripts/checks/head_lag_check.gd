extends SceneTree

## The head's lag behind the body (`Posture.head_tau`, the reference body only) goes by the game's time (#699).
##
##   godot --headless --path clients/3d-spike --fixed-fps 60 --script res://scripts/checks/head_lag_check.gd
##
## 1. **The clock.** The body sets off from standing twice, once with every frame held up for HOLD_MS. The head must be
##    drawn the same in every frame.
## 2. **The length.** Beside a twin whose head does not lag, the head must follow the twin's with a time constant of TAU_S,
##    reckoned here from the frame's length. Run at two frame rates (`client_sit_checks`), this tells the frame's time from
##    a count of frames, and a lag from none.
## 3. **A seat.** The lag is off while the body sits. On a chair and on a stool the body sits for SITS_S, longer than the
##    recorded loop, stands up and walks off: no frame of it turns the head by more than TURN_DEG. A loop that does not
##    end as it began turns it by 10 to 25 deg at each round (#1058), and a lag that starts from the pose before the
##    seat turns it afterwards. The chair's loop still does so (KNOWN_DEG). A seat that is `cut` for the body is left in
##    one frame by design (`human_seat.gd`): that one frame is not judged.

const HOLD_MS := 40
const FRAMES_S := 0.75
const WALK_MPS := 1.45
## `Posture.HEAD_TAU_D` as reviewed: the limit must not follow the code it judges.
const TAU_S := 0.18
## A line between the measured states: two runs with equally fast frames are up to 0.2 deg apart, a slow and a fast one
## were 8 deg apart by the clock.
const SAME_DEG := 0.5
## The head must have turned by more than this meanwhile, or nothing was tried.
const MOVED_DEG := 1.0
## Between the 2.4 deg of a head that goes on from its pose and the 6.9 to 32 deg of one that does not (#1044's review,
## #1058).
const TURN_DEG := 5.0
## Each recorded set's seat: a chair, and the bar stool of the Social Café.
const SEATS_M := {"chair": 0.45, "stool": 0.6893}
const SITS_S := 3.0
## What is known of a set while the body sits, and waits for a decision (#1058, the operator's question 39): the chair's
## loop steps by 9.7 deg where it starts over. A set found within TURN_DEG has no place here any more.
const KNOWN_DEG := {"chair": 10.5}
const DEPTH_M := 0.5
const MOST_FRAMES := 20000

var _fails := 0
## The parts that ran to their end: a script error ends one early and must not read as a pass.
var _done := 0


func _init() -> void:
	_run.call_deferred()


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)


func _run() -> void:
	await _clock()
	await _length()
	for kind: String in SEATS_M:
		await _seat(kind)
	if _done != 2 + SEATS_M.size():
		_fail("only %d of %d parts ran to their end" % [_done, 2 + SEATS_M.size()])
	print("head_lag_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _body(at := Vector3.ZERO) -> NPC:
	var rng := RandomNumberGenerator.new()
	rng.seed = hash("head-lag")
	var n := NPC.make_body(rng, NPC.Pose.PUPPET, 1.72, {"kind": "reference"})
	root.add_child(n)
	n.global_position = at
	return n


## How many frames FRAMES_S is, or 0 with a failure when a frame takes no time, as before the first one is drawn.
func _frames() -> int:
	var delta := root.get_process_delta_time()
	if delta <= 0.0:
		_fail("a frame takes no time, so no number of frames can be reckoned")
		return 0
	return roundi(FRAMES_S / delta)


func _head(n: NPC) -> Quaternion:
	var sk := n.body.skeleton
	return sk.get_bone_global_pose(sk.find_bone("Head")).basis.get_rotation_quaternion()


func _clock() -> void:
	await process_frame
	await process_frame  # before the first frame has passed, a frame takes no time
	# reckoned once: at 90 fps FRAMES_S is 67.5 frames, and a rounding of the frame's time makes it 67 or 68 (#1139)
	var frames := _frames()
	var fast := await _heads(0, frames)
	var slow := await _heads(HOLD_MS, frames)
	if frames == 0 or fast.size() < frames or slow.size() < frames:
		return
	var apart := 0.0
	var moved := 0.0
	for i in fast.size():
		apart = maxf(apart, rad_to_deg(fast[i].angle_to(slow[i])))
		moved = maxf(moved, rad_to_deg(fast[i].angle_to(fast[0])))
	print("HEAD_LAG clock: the head turned %.2f deg; with slow frames it is up to %.3f deg elsewhere" % [moved, apart])
	if moved <= MOVED_DEG:
		_fail("the head turned only %.2f deg, so nothing was tried" % moved)
	if apart > SAME_DEG:
		_fail("the head is drawn %.3f deg elsewhere when the frames take longer" % apart)
	_done += 1


## The `Head` bone's direction in each of the first `frames` frames of setting off, every frame held up for `hold_ms`.
func _heads(hold_ms: int, frames: int) -> Array[Quaternion]:
	await process_frame  # both runs are built at the same point of a frame
	var n := _body()
	for i in 10:
		await process_frame
	var out: Array[Quaternion] = []
	n.body.skeleton.skeleton_updated.connect(func() -> void: out.append(_head(n)))
	for i in MOST_FRAMES:
		if out.size() >= frames:
			break
		n.follow(root.get_process_delta_time(), WALK_MPS)
		OS.delay_msec(hold_ms)
		await process_frame
	if out.size() < frames:
		_fail("the body was drawn only %d times in %d frames" % [out.size(), MOST_FRAMES])
	n.queue_free()
	await process_frame
	return out.slice(0, frames)


func _length() -> void:
	await process_frame
	var n := _body()
	var twin := _body(Vector3(3.0, 0.0, 0.0))
	twin.body._posture.head_tau = 1e-6
	for i in 10:
		await process_frame
	var want := n.body._posture._head_q
	var off := 0.0
	var behind := 0.0
	for i in _frames():
		var delta := root.get_process_delta_time()
		n.follow(delta, WALK_MPS)
		twin.follow(delta, WALK_MPS)
		await twin.body.skeleton.skeleton_updated
		await process_frame
		var goal := twin.body._posture._head_q
		want = want.slerp(goal, 1.0 - exp(-delta / TAU_S))
		off = maxf(off, rad_to_deg(want.angle_to(n.body._posture._head_q)))
		behind = maxf(behind, rad_to_deg(want.angle_to(goal)))
	print("HEAD_LAG length: up to %.2f deg behind, %.3f deg off a lag of %.2f s" % [behind, off, TAU_S])
	if behind <= MOVED_DEG:
		_fail("the head was at most %.2f deg behind, so nothing was tried" % behind)
	if off > SAME_DEG:
		_fail("the head is %.2f deg from where a lag of %.2f s has it" % [off, TAU_S])
	n.queue_free()
	twin.queue_free()
	await process_frame
	_done += 1


func _seat(kind: String) -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	Build.box(stage, Vector3(0.0, -0.05, 0.0), Vector3(20.0, 0.1, 20.0), StandardMaterial3D.new(), 0.0, true, Build.LAYER_WORLD)
	var n := _body()
	for i in 30:
		await process_frame
	await n.body.sit_on(SEATS_M[kind], false)
	await _until(func() -> bool: return n.body.seat._seat_phase == "idle" and n.body.seat.share >= 1.0)
	for i in 30:
		await process_frame
	if n.body.seat._seat_set != kind:
		_fail("the %s: the body took the seat by the clips of the %s" % [kind, n.body.seat._seat_set])
	var most := {"turn": 0.0, "last": _head(n), "each": PackedFloat32Array()}
	n.body.skeleton.skeleton_updated.connect(func() -> void:
		var q := _head(n)
		most["each"].append(rad_to_deg(q.angle_to(most["last"])))
		most["last"] = q)
	for i in roundi(SITS_S / root.get_process_delta_time()):
		await process_frame
	var sitting := _most(most["each"])
	var cut: bool = n.body.seat._seat_was_cut
	# it gets up as its loop has just begun: the loop plays on under the fade, and its known step (KNOWN_DEG) is not one of
	# getting up
	if not await n.body.seat.seat_loop_start():
		_fail("the %s: the seated loop never starts over" % kind)
	await process_frame
	most["each"] = PackedFloat32Array()
	n.body.stand(true, DEPTH_M)
	await _until(func() -> bool: return not n.body.is_sitting())
	for i in _frames():
		n.follow(root.get_process_delta_time(), WALK_MPS)
		await process_frame
	var each: PackedFloat32Array = most["each"]
	var up := _most(each.slice(1) if cut else each)
	print("HEAD_LAG %s: a frame turns the head by at most %.2f deg sitting, %.2f deg getting up and walking off%s" % [
		kind, sitting, up, " (without the frame in which it leaves a cut seat)" if cut else ""])
	if sitting > float(KNOWN_DEG.get(kind, TURN_DEG)):
		_fail("the %s: a frame turns the head by %.1f deg while the body sits" % [kind, sitting])
	if KNOWN_DEG.has(kind) and sitting <= TURN_DEG:
		_fail("the %s: no frame turns the head by more than %.1f deg any more: take it out of KNOWN_DEG" % [kind, TURN_DEG])
	if up > TURN_DEG:
		_fail("the %s: a frame turns the head by %.1f deg as the body gets up and walks off" % [kind, up])
	if sitting <= 0.0 or up <= 0.0:
		_fail("the %s: the head never moved, so nothing was tried" % kind)
	n.queue_free()
	stage.queue_free()
	await process_frame
	_done += 1


func _most(turns: PackedFloat32Array) -> float:
	return 0.0 if turns.is_empty() else float(Array(turns).max())


func _until(done: Callable) -> void:
	for i in MOST_FRAMES:
		if done.call():
			return
		await process_frame
	_fail("the seat: not done after %d frames" % MOST_FRAMES)
