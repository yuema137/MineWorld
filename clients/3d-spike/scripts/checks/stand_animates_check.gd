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
## OFF_REST_DEG, read from the pose the animation wrote (between updates); and over WINDOW_S of game time after that,
## the clip the gait selects (Stand standing, Walk walking) must advance by at least ADVANCE_SHARE of the time, so a
## body held in a clip pose with its rate at 0 fails too. Prints one `ANIMATES` row per case, `[FAIL] ...` per breach, `stand_animates_check: PASS` only when
## none.

## Frames a body gets to leave `Start`: the transition is AUTO with no cross-fade, taken in the first processed frame;
## a few more let the skeleton update after every modifier.
const FRAMES := 10
## Drawn off its rest: frozen bodies read 0.04 deg (float noise of a skeleton at rest), moving ones 80-87 deg (red team,
## `_reviews/608-20261206-final.md`). One degree is 25 times the frozen reading and an eightieth of the moving one: a
## line between the two measured states, not a pose criterion.
const OFF_REST_DEG := 1.0
const FIGURE_HEIGHT_M := 1.72
## The game time over which the clip must be seen playing, seconds. Half a second, measured (§15 session 14, R3): a
## playing clip advanced 0.50 s (Stand) and 0.70 s (Walk) in it, a clip held at rate 0 exactly 0.000 s; it is shorter
## than both clips (Walk 1.33 s, Stand longer), so a frame's step never wraps the clip more than once.
const WINDOW_S := 0.5
## The share of that time the clip must advance. Measured: 1.00 standing, 1.39-1.40 walking at 1.45 m/s (the gait rate
## `Human.set_gait` sets), 0.00 held at rate 0; one half is a line between the two measured states, not a rate criterion.
const ADVANCE_SHARE := 0.5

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


## A locomotion clip's playback position, seconds: Stand through the body's own accessor (`Human.stand_clip_position`,
## #738), Walk at its blend point in the `move` state; -1 when the tree has none (then no advance is counted).
func _clip_position(n: NPC, clip: String) -> float:
	var at: Variant = n.body.stand_clip_position() if clip == "Stand" else \
		n.body._tree.get("parameters/move/Locomotion/%s/current_position" % clip)
	return float(at) if typeof(at) in [TYPE_FLOAT, TYPE_INT] else -1.0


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
	if node != Human.MOVE_STATE:
		_fail("%s at %.2f m/s is in %s, not move, after %d frames" % [label, gait, node, FRAMES])
	if off < OFF_REST_DEG:
		_fail("%s at %.2f m/s is drawn %.2f deg from its rest, under %.1f: frozen" % [label, gait, off, OFF_REST_DEG])
	# the clip itself plays (red team, re-check of 0479b908): a body held in a clip pose with its rate at 0 is off its
	# rest and in `move`, yet frozen. Over WINDOW_S of game time the clip the gait selects (Stand at 0, Walk at walking
	# speed) must advance by at least ADVANCE_SHARE of that time.
	var clip := "Stand" if gait == 0.0 else "Walk"
	var length := (n.body._player().get_animation(clip) as Animation).length
	var last := _clip_position(n, clip)
	var advanced := 0.0
	var elapsed := 0.0
	while elapsed < WINDOW_S:
		n.step(root.get_process_delta_time(), gait)
		await process_frame
		elapsed += root.get_process_delta_time()
		var pos := _clip_position(n, clip)
		if pos >= 0.0 and last >= 0.0:
			advanced += fposmod(pos - last, length)
		last = pos
	var share := advanced / maxf(elapsed, 1e-6)
	print("ANIMATES %-22s gait %.2f m/s: %s advanced %.3f s in %.3f s of game time (%.2f of it)" % [label, gait, clip,
		advanced, elapsed, share])
	if share < ADVANCE_SHARE:
		_fail("%s at %.2f m/s: %s advanced %.3f s in %.3f s (%.2f, under %.2f): held in a pose, not playing" % [label,
			gait, clip, advanced, elapsed, share, ADVANCE_SHARE])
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
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)
