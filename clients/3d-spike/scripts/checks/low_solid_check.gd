extends SceneTree

## A disclosed solid stops the player's body, also a low one and also from a step beside it (#1012), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/low_solid_check.gd
##
## The world lets nobody walk through a solid's footprint. For each case of CASES, a floor with one solid of the
## footprint of High Street's clay pots, built by `SliceClientBodies` as a place discloses it, and the player's own body
## in front of it, on the floor or on a step that ends at the solid: walking and jogging, at the solid's middle and near
## its edge, the body stops at the solid's face and its feet stay where they stood. The camera still meets the solid at the solid's
## own height and nothing above it.
##
## Prints `[FAIL] …` lines and `low_solid_check: PASS|FAIL`; exits non-zero on a failure.

## [the solid's height, the height of the step in front of it], millimetres. First the case of #1012: a clay pot of
## `worlds/social-cafe/places/street.yaml` from the café's door step. Then the same pot from the pavement, a solid at
## the waist, and one lower than any in the bundled worlds, which the client stops at too.
const CASES := [[213, 150], [213, 0], [900, 0], [63, 0]]
## The solid's footprint, millimetres.
const LO := Vector2i(-1310, -160)
const HI := Vector2i(-990, 160)
## Lines the body walks on, metres from the solid's middle.
const LINES := [0.0, 0.14]
const FROM_X := 0.0
const PUSH_FRAMES := 180
## How far the body may be over the face it stops at, or its feet off the height they stood at, metres.
const SLACK_M := 0.01

var _fails := 0


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree.
	_run.call_deferred()


func _run() -> void:
	for case: Array in CASES:
		await _check_solid(case[0], case[1])
	print("low_solid_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] %s" % what)


func _check_solid(height: int, step: int) -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	stage.add_child(_box(Vector3(20.0, 1.0, 20.0), Vector3(0.0, -0.5, 0.0)))
	if step > 0:
		# from the solid's face to behind the body
		var top := step / 1000.0
		var west := HI.x / 1000.0
		stage.add_child(_box(Vector3(1.0 - west, top, 1.0), Vector3((1.0 + west) * 0.5, top * 0.5, 0.0)))
	var shape := {
		"floor": {"min": {"x": -4000, "y": -4000}, "max": {"x": 4000, "y": 4000}},
		"solids": [{"min": {"x": LO.x, "y": LO.y}, "max": {"x": HI.x, "y": HI.y}, "height": height}],
	}
	stage.add_child(SliceClientBodies.build("place", shape, [], SliceLayout.new()))
	var player := Player.new()
	player.look_enabled = false
	player.scripted_look = true
	stage.add_child(player)
	player.set_art_blocks(false)
	for line: float in LINES:
		for jog: bool in [false, true]:
			await _push(player, height, step, line, jog)
	_check_camera(stage, height)
	stage.queue_free()
	await physics_frame


## A piece of ground: a box on the layer that is walked on.
func _box(size: Vector3, centre: Vector3) -> StaticBody3D:
	var ground := StaticBody3D.new()
	ground.collision_layer = Build.LAYER_WORLD
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = size
	cs.shape = box
	cs.position = centre
	ground.add_child(cs)
	return ground


func _push(player: Player, height: int, step: int, line: float, jog: bool) -> void:
	# facing west (-x), as the solid lies
	var stands := step / 1000.0
	player.place(Vector3(FROM_X, stands, line), 90.0, 0.0)
	for i in 10:
		await physics_frame
	var off := absf(player.global_position.y - stands)
	var west := player.global_position.x
	if jog:
		Input.action_press("jog")
	Input.action_press("move_forward")
	for i in PUSH_FRAMES:
		await physics_frame
		off = maxf(off, absf(player.global_position.y - stands))
		west = minf(west, player.global_position.x)
	Input.action_release("move_forward")
	Input.action_release("jog")
	var face := HI.x / 1000.0 + Player.CAPSULE_RADIUS
	var case := "a solid %d mm high from a step of %d mm, %s, %.2f m off its middle" % [height, step,
		"jogging" if jog else "walking", line]
	print("%s: the body stops at x %.3f (its face allows %.3f), the feet are at most %.0f mm off" % [case, west, face,
		off * 1000.0])
	_check(west < face + 0.05, "%s: the body never reached the solid" % case)
	_check(west >= face - SLACK_M, "%s: the body went %.0f mm over the solid's face" % [case, (face - west) * 1000.0])
	_check(off <= SLACK_M, "%s: the feet left their height by %.0f mm" % [case, off * 1000.0])


func _check_camera(stage: Node3D, height: int) -> void:
	var space := stage.get_world_3d().direct_space_state
	var top := height / 1000.0
	for row: Array in [[top - 0.02, true], [top + 0.02, false]]:
		var y: float = row[0]
		var hit := space.intersect_ray(PhysicsRayQueryParameters3D.create(Vector3(0.0, y, 0.0), Vector3(-3.0, y, 0.0),
			Build.CAMERA_MASK))
		_check(hit.is_empty() != bool(row[1]), "a solid %d mm high: the camera %s it at %.2f m" % [height,
			"does not meet" if row[1] else "meets", y])
