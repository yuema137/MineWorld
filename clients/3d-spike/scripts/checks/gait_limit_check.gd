extends SceneTree

## The limits on how fast the legs and the arms turn let a change of gait through, and nothing else (#1016).
##
##   godot --headless --fixed-fps 60 --path clients/3d-spike --script res://scripts/checks/gait_limit_check.gd
##
## Two promises, for `LegAngularLimit` (`FootGrounding`) and `ArmAngularLimit` (`ArmClearance`):
## 1. The gait changes from standing to walking in one frame, after that frame's animation has run, as a figure's does.
##    The first pose of the walk is drawn as it is: behind the limit every joint stands as in front of it.
## 2. AFTER frames later a joint in front of each limit is turned by KICK_DEG at once. Behind the limit it turns by no
##    more than the limit allows in a frame: the limit is not left open by the change of gait.
##
## The body: the first cast look of the default pack, since the town figure has no arm correction (`SKIP` without the
## cast's files, never a pass). Prints `[FAIL] …` lines and `gait_limit_check: PASS|FAIL`; exits non-zero on a failure.

const AFTER := 10
const KICK_DEG := 60.0
## Rounding of a rotation read back from the skeleton.
const ROUNDING_DEG := 0.1

var _fails := 0
var _checked := 0


## Reads the joint in front of a limit, and turns it by `kick` degrees when asked.
class Probe:
	extends SkeletonModifier3D
	var bone := -1
	var kick := 0.0
	var before := Quaternion()

	func _process_modification() -> void:
		var sk := get_skeleton()
		before = sk.get_bone_pose_rotation(bone) * Quaternion(Vector3.RIGHT, deg_to_rad(kick))
		sk.set_bone_pose_rotation(bone, before)


## Calls `then` once, after every other node of this frame.
class Late:
	extends Node
	var then := Callable()

	func _process(_delta: float) -> void:
		if then.is_valid():
			var now := then
			then = Callable()
			now.call()


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var cast := SliceCast.load_pack(SlicePack.select().dir)
	var spec := {}
	if cast != null:
		var names: Array = cast.looks.values()
		names.sort()
		for c: Variant in names:
			spec = cast.body_for(String(c))
			if String(spec.get("kind", "")) == "cast":
				break
	if String(spec.get("kind", "")) == "cast":
		await _case(spec)
		_check(_checked == 2, "%d limits were tried, not 2" % _checked)
	else:
		print("SKIP cast body: no buildable cast look in this checkout")
	print("gait_limit_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _case(spec: Dictionary) -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = 1
	var n := NPC.make_body(rng, NPC.Pose.STAND, 1.72, spec)
	var late := Late.new()
	late.process_priority = 1000
	root.add_child(n)
	root.add_child(late)
	var h := n.body
	var sk := h.skeleton
	for limit: Array in [["LegAngularLimit", "LeftLowerLeg"], ["ArmAngularLimit", "RightLowerArm"]]:
		var at := sk.get_node_or_null(NodePath(String(limit[0]))) as LimitAngularVelocityModifier3D
		if at == null:
			_check(false, "the body has no %s" % limit[0])
			continue
		var probe := Probe.new()
		probe.bone = sk.find_bone(limit[1])
		sk.add_child(probe)
		sk.move_child(probe, at.get_index())
		var drawn := [Quaternion()]
		var read := func() -> void: drawn[0] = sk.get_bone_pose_rotation(probe.bone)
		sk.skeleton_updated.connect(read)
		h.set_gait(0.0)
		for i in 60:
			await process_frame
		var standing: Quaternion = drawn[0]
		late.then = h.set_gait.bind(Player.WALK_SPEED)
		await process_frame   # the frame in which the gait changes, after its animation
		await process_frame
		await process_frame   # the walk's first pose has been drawn
		var allowed := rad_to_deg(at.max_angular_velocity) * root.get_process_delta_time() + ROUNDING_DEG
		var jump := rad_to_deg(standing.angle_to(probe.before))
		var held := rad_to_deg((drawn[0] as Quaternion).angle_to(probe.before))
		_check(jump > 2.0 * allowed, "%s: the walk starts only %.1f deg from standing: nothing was tried" % [limit[0], jump])
		_check(held <= ROUNDING_DEG, "%s holds the walk's first pose back by %.1f deg" % [limit[0], held])
		for i in AFTER:
			await process_frame
		var last: Quaternion = drawn[0]
		probe.kick = KICK_DEG
		await process_frame
		await process_frame
		var turned := rad_to_deg(last.angle_to(drawn[0]))
		_check(turned <= allowed * 2.0, "%s lets a joint turn %.1f deg in two frames, more than %.1f" % [limit[0], turned,
			allowed * 2.0])
		print("%s: the walk starts %.1f deg away and is drawn within %.2f; a kick of %.0f deg turns it %.1f of %.1f deg" % [
			limit[0], jump, held, KICK_DEG, turned, allowed * 2.0])
		_checked += 1
		sk.skeleton_updated.disconnect(read)
		probe.queue_free()
		await process_frame
	n.queue_free()
	late.queue_free()
	await process_frame


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] %s" % what)
