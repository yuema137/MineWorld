extends SceneTree

## A person's feet stay out of a plain floor while they stop and walk on, whoever changes the gait first in a frame: the
## figures (`SliceFigures`) or the body's own animation (#1016).
##
##   godot --headless --fixed-fps 144 --path clients/3d-spike --script res://scripts/checks/gait_order_check.gd
##
## Defect it guards: the limit on how fast a leg turns starts anew when the gait changes, so that it never holds the
## switch of clip. The client's figures change the gait after the animation of that frame has run. The limit then started
## anew one frame too early, held the old pose, and the feet were drawn 37 to 73 mm in the floor for about 8 frames.
## The other half: a figure's speed jumps from nothing to a walk in one frame. The legs follow it (`NPC.follow`), so no
## joint may turn in a frame of a start or a stop by much more than it does in the walk itself.
##
## `SliceFigures` itself draws a person as the client does: a position a world second further on every STRIDE_S, which it
## reaches a little early, so it stands for a moment and walks on. Once it stands behind the person in the tree, as in the
## client, and once before it. Bodies: the town figure and, when its scene is present, the first cast look of the
## default pack (else `SKIP`, never a pass). No foot may be deeper in the floor than `floor.sink.foot`.
## Prints `[FAIL] …` lines and `gait_order_check: PASS|FAIL`; exits non-zero on a failure.

## A world second's walk, metres (1.34 m/s, `movement`'s walking pace), and the seconds between two: a little more, as
## when an observation comes late.
const STRIDE_M := 1.34
const STRIDE_S := 1.03
const STRIDES := 8

var _fails := 0
var _least := INF
var _stops := 0
## The most a leg or arm joint turns in a second, degrees: while the person sets off, stops and walks on, and in the walk.
var _turn := 0.0
var _last := {}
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
	var most := 2.0 * float(FootGrounding.tunables()["max_leg_deg_per_s"])
	_check(_turn <= most, "%s, the gait changed %s the animation: a joint turns %.0f deg/s, more than %.0f" % [label, order,
		_turn, most])
	figures.queue_free()
	stage.queue_free()
	await process_frame


## One observation: the person at `z`, walking there at the world's pace.
func _see(figures: SliceFigures, look: String, z: float) -> void:
	figures.observe({"7": {"at": Vector3(0.0, 0.0, z), "yaw": 0.0, "label": "", "look": look, "name": "",
		"drawn_speed": STRIDE_M if z > 0.0 else 0.0}})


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
