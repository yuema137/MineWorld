extends SceneTree

## A person nobody sits down or stands up plays its locomotion: standing and walking, it leaves the animation state
## machine's `Start` for `move` and is drawn off its skeleton's rest (PR S34-f §15 session 14, red team R1 of the
## final review; #704).
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/stand_animates_check.gd
##
## Defect it guards: from 2026-11-29 to `e82596c3` #608's state machine left `Start` only on a travel, so every body
## the client built (`NPC.make_body`) and never seated stood in its rest pose, standing or walking (the red team's
## probe: 0.04 deg from rest frozen, 80-87 deg moving), and `leave_rising_check` and `fps-invariance` still passed.
##
## Bodies: the reference body (every checkout has it) and, when its scene is present, the first cast look of the
## default pack (a checkout without the cast's LFS files says `SKIP`, never a pass), each built as the client builds a
## person, at gait 0 (standing) and at the reference body's walking speed. After FRAMES frames: the machine's current
## node must be `move`, and the largest bone rotation from the skeleton's rest, after every modifier, at least
## OFF_REST_DEG, read from the pose the animation wrote (between updates). Prints one `ANIMATES` row per case, `[FAIL] ...` per breach, `stand_animates_check: PASS` only when
## none.

## Frames a body gets to leave `Start`: the transition is AUTO with no cross-fade, taken in the first processed frame;
## a few more let the skeleton update after every modifier.
const FRAMES := 10
## Drawn off its rest: frozen bodies read 0.04 deg (float noise of a skeleton at rest), moving ones 80-87 deg (red team,
## `_reviews/608-20261206-final.md`). One degree is 25 times the frozen reading and an eightieth of the moving one: a
## line between the two measured states, not a pose criterion.
const OFF_REST_DEG := 1.0
const FIGURE_HEIGHT_M := 1.72

var _fails := 0


func _init() -> void:
	_run.call_deferred()


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)


## The largest bone rotation from the rest, degrees, of the pose the animation wrote: read between updates, where
## Godot has restored the poses the modifiers changed (`Skeleton3D` restores them after `skeleton_updated`), so a
## posture or IK modifier on a frozen body does not read as motion.
func _off_rest(n: NPC) -> float:
	var sk := n.body.skeleton
	await process_frame
	var worst := 0.0
	for i in sk.get_bone_count():
		var d := sk.get_bone_pose_rotation(i).angle_to(sk.get_bone_rest(i).basis.get_rotation_quaternion())
		worst = maxf(worst, rad_to_deg(d))
	return worst


func _case(label: String, spec: Dictionary, gait: float) -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(label)
	var n := NPC.make_body(rng, NPC.Pose.STAND, FIGURE_HEIGHT_M, spec)
	root.add_child(n)
	for f in FRAMES:
		n.step(root.get_process_delta_time(), gait)
		await process_frame
	var playback := n.body._tree.get("parameters/playback") as AnimationNodeStateMachinePlayback
	var node := String(playback.get_current_node())
	var off := await _off_rest(n)
	print("ANIMATES %-22s gait %.2f m/s: node %s, %.2f deg from rest after %d frames" % [label, gait, node, off, FRAMES])
	if node != "move":
		_fail("%s at %.2f m/s is in %s, not move, after %d frames" % [label, gait, node, FRAMES])
	if off < OFF_REST_DEG:
		_fail("%s at %.2f m/s is drawn %.2f deg from its rest, under %.1f: frozen" % [label, gait, off, OFF_REST_DEG])
	n.queue_free()
	await process_frame


func _run() -> void:
	var specs := [["reference", {"kind": "reference"}]]
	var cast := SliceCast.load_pack(SlicePack.select().dir)
	var spec := {}
	var name := ""
	if cast != null:
		var names: Array = cast.looks.values()
		names.sort()
		for c: Variant in names:
			spec = cast.body_for(String(c))
			if String(spec.get("kind", "")) == "cast":
				name = String(c)
				break
	if String(spec.get("kind", "")) == "cast":
		specs.append([name, spec])
	else:
		print("SKIP cast body: no buildable cast look in this checkout")
	for s: Array in specs:
		for gait: float in [0.0, Player.WALK_SPEED]:
			await _case(String(s[0]), s[1], gait)
	print("stand_animates_check: %s" % ("PASS" if _fails == 0 else "FAIL, %d" % _fails))
	quit(0 if _fails == 0 else 1)
