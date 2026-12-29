extends SceneTree

## The head's lag behind the body goes by the game's time, not by the clock on the wall (#699).
##
##   godot --headless --path clients/3d-spike --fixed-fps 60 --script res://scripts/checks/head_lag_check.gd
##
## The reference body (the only one whose head lags, `Posture.head_tau`) sets off from standing twice, once with every
## frame held up for HOLD_MS. The game's time is the same in both, so the head must be drawn the same in every frame.
## By the clock the slow run's head lagged less, and a probe read a head that no player sees.

const HOLD_MS := 40
const FRAMES := 45
const WALK_MPS := 1.45
## A line between the measured states: two runs with equally fast frames are up to 0.2 deg apart, a slow and a fast one
## were 8 deg apart by the clock.
const SAME_DEG := 0.5
## The head must have turned by more than this meanwhile, or nothing was tried.
const MOVED_DEG := 1.0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var fast := await _heads(0)
	var slow := await _heads(HOLD_MS)
	var apart := 0.0
	var moved := 0.0
	for i in FRAMES:
		apart = maxf(apart, rad_to_deg(fast[i].angle_to(slow[i])))
		moved = maxf(moved, rad_to_deg(fast[i].angle_to(fast[0])))
	print("HEAD_LAG: the head turned %.2f deg; with slow frames it is up to %.3f deg elsewhere" % [moved, apart])
	var ok := true
	if moved <= MOVED_DEG:
		ok = false
		print("[FAIL] the head turned only %.2f deg, so nothing was tried" % moved)
	if apart > SAME_DEG:
		ok = false
		print("[FAIL] the head is drawn %.3f deg elsewhere when the frames take longer" % apart)
	print("head_lag_check: %s" % ("PASS" if ok else "FAIL"))
	await SliceQuit.when_drained(self, 0 if ok else 1)


## The `Head` bone's direction in each of FRAMES frames of setting off, every frame held up for `hold_ms`.
func _heads(hold_ms: int) -> Array[Quaternion]:
	await process_frame  # both runs are built at the same point of a frame
	var rng := RandomNumberGenerator.new()
	rng.seed = hash("head-lag")
	var n := NPC.make_body(rng, NPC.Pose.PUPPET, 1.72, {"kind": "reference"})
	root.add_child(n)
	for i in 10:
		await process_frame
	var out: Array[Quaternion] = []
	var sk := n.body.skeleton
	var head := sk.find_bone("Head")
	sk.skeleton_updated.connect(func() -> void: out.append(sk.get_bone_global_pose(head).basis.get_rotation_quaternion()))
	while out.size() < FRAMES:
		n.follow(root.get_process_delta_time(), WALK_MPS)
		OS.delay_msec(hold_ms)
		await process_frame
	n.queue_free()
	await process_frame
	return out
