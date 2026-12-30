extends SceneTree

## A person's feet stay out of a plain floor while they stop and walk on, whoever changes the gait first in a frame: the
## figures (`SliceFigures`) or the body's own animation (#1016).
##
##   godot --headless --fixed-fps 144 --path clients/3d-spike --script res://scripts/checks/gait_order_check.gd
##
## Defect it was written for: a limit on how fast a leg turned (gone since #1020) started anew when the gait changes. The client's figures
## change the gait after the animation of that frame has run, so the limit started anew one frame too early, held the old
## pose, and the feet were drawn 37 to 73 mm in the floor for about 8 frames. `gait_limit_check.gd` guards the arms' limit against that.
## What this one guards beside it is the client's own drawing of a start and a stop:
## 1. A figure's speed jumps from nothing to a walk in one frame. The legs follow it (`NPC.follow`), so no joint may turn
##    in a frame of a start or a stop by much more than it does in the walk itself.
## 2. A person who has stopped, or sets off, has no foot in a step, although the legs' speed is behind the body's: the
##    grounding goes by the body's own speed (`_step_case`). So does the player's own body (`_player_case`, #1020).
## 3. A jog that comes to a stop blends through the walk: its clips never switch in one frame (`_jog_case`).
## 4. A walk that ended on a seat does not go on when the person stands up (`_sit_case`).
##
## `SliceFigures` itself draws a person as the client does: a position a world second further on every STRIDE_S, which it
## reaches a little early, so it stands for a moment and walks on. Once it stands behind the person in the tree, as in the
## client, and once before it. Bodies: the town figure and, when its scene is present, the first cast look of the
## default pack (else `SKIP`, never a pass). No foot may be deeper in the floor than `floor.sink.foot`.
## A case in `KNOWN` fails today and has an issue. The bound is the same for it; its measured time is written down, and the
## check fails when the time is longer, and also when it is shorter, so that a repaired case leaves the list.
## Prints `KNOWN …` and `[FAIL] …` lines and `gait_order_check: PASS|FAIL`; exits non-zero on a failure.

## A world second's walk, metres (1.34 m/s, `movement`'s walking pace), and the seconds between two: a little more, as
## when an observation comes late.
const STRIDE_M := 1.34
const STRIDE_S := 1.03
const STRIDES := 8
## The step a person stops at: a door step's height, how many tries, how much further its edge is each time, and how long
## they stand there.
const STEP_M := 0.12
const STEPS := 6
const STEP_EVERY_M := 0.04
const STAND_S := 1.0
## The player's body is this far from the step it stops at: its own radius, and a little, so that it does not climb it.
const CAPSULE_M := 0.26
## A player's walk is caught this many times, 0.05 s apart: over a whole stride.
const PLAYER_TRIES := 20
## The step cases that fail today: at which frames a second, the issue, and for how many frames a foot is in the step.
const KNOWN := {"the player, jogging": {"fps": 144, "issue": "#1122", "frames": 8}}

var _fails := 0
var _least := INF
var _stops := 0
## The most a leg or arm joint turns in a second, degrees: while the person sets off, stops and walks on, and in the walk.
var _turn := 0.0
var _last := {}
## Where the step begins (INF while nothing is measured), how often a foot's point was over it, and for how many seconds on
## end each foot is in it, and was at most.
var _edge := INF
var _over := 0
var _in_step := {}
var _longest := 0.0
const JOINTS := ["LeftUpperLeg", "LeftLowerLeg", "RightUpperLeg", "RightLowerLeg", "LeftUpperArm", "LeftLowerArm",
	"RightUpperArm", "RightLowerArm"]


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var sink := SliceClipContact.new().sink_m
	_check(sink > 0.0, "no floor.sink.foot in the tolerance file")
	var looks := [["town figure", null, ""]]
	var cast := SliceCast.load_pack(SlicePack.select().dir)
	if cast != null:
		var names: Array = cast.looks.keys()
		names.sort()
		for look: String in names:
			if String(cast.body_for(cast.character_for(look, "7")).get("kind", "")) == "cast":
				looks.append([look, cast, look])
				break
	if looks.size() == 1:
		print("SKIP cast body: no buildable cast look in this checkout")
	for l: Array in looks:
		for behind: bool in [true, false]:
			await _case(l[0], l[1], l[2], behind, sink)
		for jog: bool in [false, true]:
			await _step_case(l[0], l[1], l[2], sink, jog)
		await _jog_case(l[0], l[1], l[2])
		await _sit_case(l[0], l[1], l[2])
	for jog: bool in [false, true]:
		await _player_case(sink, jog)
	print("gait_order_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _case(label: String, cast: SliceCast, look: String, behind: bool, sink: float) -> void:
	var stage := Node3D.new()
	var figures := SliceFigures.new()
	figures.world_root = stage
	figures.cast = cast
	for n: Node in ([stage, figures] if behind else [figures, stage]):
		root.add_child(n)
	_see(figures, look, 0.0)
	for i in 30:
		await process_frame
	var n: NPC = figures.nodes["7"]
	_least = INF
	_stops = 0
	_turn = 0.0
	_last = {}
	n.body.skeleton.skeleton_updated.connect(_measure.bind(n.body))
	var walked := false
	for k in STRIDES:
		_see(figures, look, STRIDE_M * (k + 1))
		var t := 0.0
		var z := n.global_position.z
		while t < STRIDE_S:
			await process_frame
			t += root.get_process_delta_time()
			var walks := n.global_position.z > z
			z = n.global_position.z
			_stops += int(walked and not walks)
			walked = walks
	var order := "after" if behind else "before"
	print("%s, the gait changed %s the animation: %d stops, the lowest foot %.1f mm from the floor, a joint turns %.0f deg/s"
		% [label, order, _stops, _least * 1000.0, _turn])
	_check(_stops >= STRIDES - 2, "%s, %s: it stopped %d times, so nothing was tried" % [label, order, _stops])
	_check(_least >= -sink, "%s, the gait changed %s the animation: a foot is %.1f mm in the floor" % [label, order,
		-_least * 1000.0])
	var most := float(FootGrounding.tunables()["max_joint_deg_per_s"])
	_check(_turn <= most, "%s, the gait changed %s the animation: a joint turns %.0f deg/s, more than %.0f" % [label, order,
		_turn, most])
	figures.queue_free()
	stage.queue_free()
	await process_frame


## A person walks or jogs up to a step and stops before it, one foot over it or not: the step's edge is another STEP_EVERY_M from
## where they stand each time, so the walk is caught in other phases too. The legs still move for a moment, so a foot may
## come over the edge while the person stands; it may be in the step only for the time the grounding takes to find the
## ground (once a physics tick) and to hold a foot (`influence_per_s`). The same while the person sets off again and the
## legs are still far behind (`GAIT_PER_S`); a foot that swings through an edge at a full walk is not asked about here.
func _step_case(label: String, cast: SliceCast, look: String, sink: float, jog: bool) -> void:
	var pace := "jogging" if jog else "walking"
	var way := Player.JOG_SPEED if jog else STRIDE_M
	var held_s := 1.0 / float(FootGrounding.tunables()["influence_per_s"]) + 1.0 / Engine.physics_ticks_per_second
	_longest = 0.0
	_over = 0
	for k in STEPS:
		var stage := Node3D.new()
		var figures := _stage(stage, cast)
		var stop := way * (1.0 + 0.1 * k)
		var edge := stop + STEP_EVERY_M * k
		Build.box(stage, Vector3(0.0, -0.05, 0.0), Vector3(8.0, 0.1, 12.0), StandardMaterial3D.new(), 0.0, true, Build.LAYER_WORLD)
		Build.box(stage, Vector3(0.0, STEP_M * 0.5, edge + 1.0), Vector3(4.0, STEP_M, 2.0), StandardMaterial3D.new(), 0.0, true, Build.LAYER_WORLD)
		_see(figures, look, 0.0)
		for i in 30:
			await process_frame
		var n: NPC = figures.nodes["7"]
		_see(figures, look, stop, way)
		_edge = INF
		_in_step = {"left": 0.0, "right": 0.0}
		n.body.skeleton.skeleton_updated.connect(_measure_step.bind(n.body, sink))
		var still := 0.0
		var z := -1.0
		while still < STAND_S:
			await process_frame
			still = still + root.get_process_delta_time() if n.global_position.z == z and z > 0.0 else 0.0
			z = n.global_position.z
			_edge = edge if still > 0.0 else INF
		_see(figures, look, stop + way, way)
		var off := 0.0
		while off < 1.0 / NPC.GAIT_PER_S:
			await process_frame
			off += root.get_process_delta_time()
		figures.queue_free()
		stage.queue_free()
		await process_frame
	print("%s, %s, at a step, stopping and setting off: a foot was in it for at most %.0f ms, %.0f are allowed" % [label, pace, _longest * 1000.0,
		held_s * 1000.0])
	_check(_over > 0, "%s, %s: no foot stood over the step, so nothing was tried" % [label, pace])
	_judge("%s, %s" % [label, pace], held_s)


## The player's own body does the same: it walks by its key, lets go, and stands before a step it does not reach. Each try
## is walked twice, first without the step, to know where the body comes to stand.
func _player_case(sink: float, jog: bool) -> void:
	var pace := "jogging" if jog else "walking"
	var held_s := 1.0 / float(FootGrounding.tunables()["influence_per_s"]) + 1.0 / Engine.physics_ticks_per_second
	_longest = 0.0
	_over = 0
	for k in PLAYER_TRIES:
		var stood := await _walk_and_stand(0.9 + 0.05 * k, INF, sink, jog)
		var again := await _walk_and_stand(0.9 + 0.05 * k, stood + CAPSULE_M, sink, jog)
		_check(absf(again - stood) < 0.02, "the player: stood %.2f m further on with the step there" % (again - stood))
	print("the player, %s, at a step, stopping: a foot was in it for at most %.0f ms, %.0f are allowed" % [pace, _longest * 1000.0,
		held_s * 1000.0])
	_check(_over > 0, "the player, %s: no foot stood over the step, so nothing was tried" % pace)
	_judge("the player, %s" % pace, held_s)


## Holds the longest time a foot was in the step to `held_s`; a case in `KNOWN` to the time it is known for, exactly.
func _judge(what: String, held_s: float) -> void:
	var frames := roundi(_longest / root.get_process_delta_time())
	var known: Dictionary = KNOWN.get(what, {})
	if known.is_empty() or roundi(1.0 / root.get_process_delta_time()) != known["fps"]:
		_check(_longest <= held_s, "%s, at a step: a foot stays in it for %.0f ms" % [what, _longest * 1000.0])
		return
	print("KNOWN %s, at a step: a foot stays in it for %d frames, %d are written down (%s)" % [what, frames, known["frames"], known["issue"]])
	_check(frames <= known["frames"], "%s, at a step: a foot stays in it for %d frames, longer than the %d of %s" % [what, frames,
		known["frames"], known["issue"]])
	_check(frames >= known["frames"], "%s, at a step: a foot stays in it for only %d frames, %d are written down: set KNOWN and %s right"
		% [what, frames, known["frames"], known["issue"]])


## Walks or jogs the player's body for `secs`, lets the key go, and gives where it stands; a step begins at `edge`.
func _walk_and_stand(secs: float, edge: float, sink: float, jog: bool) -> float:
	var stage := Node3D.new()
	root.add_child(stage)
	Build.box(stage, Vector3(0.0, -0.05, 0.0), Vector3(8.0, 0.1, 12.0), StandardMaterial3D.new(), 0.0, true, Build.LAYER_WORLD)
	if edge != INF:
		Build.box(stage, Vector3(0.0, STEP_M * 0.5, edge + 1.0), Vector3(4.0, STEP_M, 2.0), StandardMaterial3D.new(), 0.0, true,
			Build.LAYER_WORLD)
	var player := Player.new()
	player.look_enabled = false
	player.scripted_look = true
	stage.add_child(player)
	player.set_camera(CameraRig.Mode.THIRD_REAR)
	player.rotation.y = PI
	for i in 30:
		await physics_frame
	_edge = INF
	_in_step = {"left": 0.0, "right": 0.0}
	player.body.body.skeleton.skeleton_updated.connect(_measure_step.bind(player.body.body, sink))
	if jog:
		Input.action_press("jog")
	Input.action_press("move_forward")
	for i in roundi(secs * Engine.physics_ticks_per_second):
		await physics_frame
	Input.action_release("move_forward")
	Input.action_release("jog")
	var t := 0.0
	while t < STAND_S:
		await process_frame
		t += root.get_process_delta_time()
		if Vector2(player.velocity.x, player.velocity.z).length() < FootGrounding.STANDING_MPS:
			_edge = edge
	var stood := player.global_position.z
	_edge = INF
	stage.queue_free()
	await process_frame
	return stood


## How long each drawn foot is in the step (from `_edge` on), by more than `sink` both ways.
func _measure_step(h: Human, sink: float) -> void:
	var drawn := h._ground.points_by_side()
	for side: String in FootGrounding.SIDES:
		var deep := false
		var most := -1.0
		for p: Vector3 in drawn[side]:
			var at := h._ground.floor_node.global_transform * p
			if at.z > _edge + sink:
				_over += 1
				most = maxf(most, STEP_M - at.y)
				deep = deep or STEP_M - at.y > sink
		_in_step[side] = float(_in_step[side]) + root.get_process_delta_time() if deep else 0.0
		if _edge < INF:
			var fg: FootGrounding = h._feet
			var x: Dictionary = fg.feet[side]
			print("TR %s %d %s in %.1f deep %.0f ease %.0f lift %.0f y %.0f/%.0f raise %.0f need %.0f inf %.2f %s%s behind %.0f body %.2f gait %.2f" % [
				h.name, Engine.get_process_frames(), side[0], most * 1000, float(_in_step[side]) * 1000, h._ground.ease * 1000, h._ground.last_lift * 1000, h._ground.ground_left * 1000,
				h._ground.ground_right * 1000, x["raise"] * 1000, x["need"] * 1000, x["influence"], "P" if x["planted"] else "-", "M" if x.get("meets", false) else "-",
				rad_to_deg(fg.behind[side]), fg.body_speed, fg.gait_speed])
		_longest = maxf(_longest, _in_step[side])


## A person jogs and stops. The place between the clips (idle, walk, jog) moves in a frame by no more than the share of a
## whole jog that `NPC.follow` takes.
func _jog_case(label: String, cast: SliceCast, look: String) -> void:
	var stage := Node3D.new()
	var figures := _stage(stage, cast)
	_see(figures, look, 0.0)
	for i in 30:
		await process_frame
	var n: NPC = figures.nodes["7"]
	var jog := maxf(n.body._jog_mps, Player.JOG_SPEED / n.body.scale.y)
	var top := 0.0
	var most := 0.0
	var last := 0.0
	for k in 3:
		_see(figures, look, Player.JOG_SPEED * mini(k + 1, 2), Player.JOG_SPEED)
		var t := 0.0
		while t < 1.0:
			await process_frame
			var dt := root.get_process_delta_time()
			t += dt
			var blend: float = n.body._tree.get("parameters/move/Locomotion/blend_position")
			top = maxf(top, blend)
			most = maxf(most, absf(blend - last) / (jog * NPC.GAIT_PER_S * dt))
			last = blend
	print("%s, jogging and stopping: the clips change by %.2f of what a frame may" % [label, most])
	_check(top > (n.body._walk_mps + n.body._jog_mps) * 0.5 and last < 0.1, "%s: no jog and stop was drawn" % label)
	_check(most <= 1.01, "%s, jogging and stopping: the clips switch in one frame (%.2f of what it may)" % [label, most])
	figures.queue_free()
	stage.queue_free()
	await process_frame


## A person sits down while the legs still play the rest of a walk, and stands up again: standing, not walking on the spot.
func _sit_case(label: String, cast: SliceCast, look: String) -> void:
	var stage := Node3D.new()
	var figures := _stage(stage, cast)
	_see(figures, look, 0.0)
	await process_frame
	var n: NPC = figures.nodes["7"]
	n.step(root.get_process_delta_time(), STRIDE_M)
	n.body.sit(0.45)
	n.body.stand()
	var blend: float = n.body._tree.get("parameters/move/Locomotion/blend_position")
	_check(blend == 0.0, "%s: stands up from a seat with the legs of a walk (%.2f)" % [label, blend])
	figures.queue_free()
	stage.queue_free()
	await process_frame


## The client's order: the figures stand behind the people in the tree.
func _stage(stage: Node3D, cast: SliceCast) -> SliceFigures:
	var figures := SliceFigures.new()
	figures.world_root = stage
	figures.cast = cast
	root.add_child(stage)
	root.add_child(figures)
	return figures


## One observation: the person at `z`, walking there at the world's pace, or at `speed`.
func _see(figures: SliceFigures, look: String, z: float, speed := STRIDE_M) -> void:
	figures.observe({"7": {"at": Vector3(0.0, 0.0, z), "yaw": 0.0, "label": "", "look": look, "name": "",
		"drawn_speed": speed if z > 0.0 else 0.0}})


func _measure(h: Human) -> void:
	_least = minf(_least, h._ground.lowest() * h.scale.y)
	for j: String in JOINTS:
		var q := h.skeleton.get_bone_pose_rotation(h.skeleton.find_bone(j))
		if _last.has(j):
			_turn = maxf(_turn, rad_to_deg(q.angle_to(_last[j])) / root.get_process_delta_time())
		_last[j] = q


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] %s" % what)
