extends SceneTree

## A disclosed solid stops the player's body whatever its height (#1012), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/low_solid_check.gd
##
## The world lets nobody stand in or walk through a solid's footprint, however low the solid is. For each height of
## HEIGHTS, a floor with one solid of the footprint of High Street's clay pots, built by `SliceClientBodies` as a place
## discloses it, and the player's own body in front of it: walking and jogging, at the solid's middle and near its edge,
## the body stops at the solid's face and its feet stay on the floor. The camera still meets the solid at the solid's
## own height and nothing above it.
##
## Prints `[FAIL] …` lines and `low_solid_check: PASS|FAIL`; exits non-zero on a failure.

## Above the feet, millimetres: the clay pots of `worlds/social-cafe/places/street.yaml` for a body on the café's
## 150 mm door step (63) and for one on the pavement (213), and a solid at the waist.
const HEIGHTS := [63, 213, 900]
## The solid's footprint, millimetres.
const LO := Vector2i(-1310, -160)
const HI := Vector2i(-990, 160)
## Lines the body walks on, metres from the solid's middle.
const LINES := [0.0, 0.14]
const FROM_X := 0.0
const PUSH_FRAMES := 180
## How far the body may be over the face it stops at, or its feet over the floor, metres.
const SLACK_M := 0.01

var _fails := 0


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree.
	_run.call_deferred()


func _run() -> void:
	for height: int in HEIGHTS:
		await _check_height(height)
	print("low_solid_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] %s" % what)


func _check_height(height: int) -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	stage.add_child(_ground())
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
			await _push(player, height, line, jog)
	_check_camera(stage, height)
	stage.queue_free()
	await physics_frame


func _ground() -> StaticBody3D:
	var ground := StaticBody3D.new()
	ground.collision_layer = Build.LAYER_WORLD
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(20.0, 1.0, 20.0)
	cs.shape = box
	cs.position = Vector3(0.0, -0.5, 0.0)
	ground.add_child(cs)
	return ground


func _push(player: Player, height: int, line: float, jog: bool) -> void:
	# facing west (-x), as the solid lies
	player.place(Vector3(FROM_X, 0.0, line), 90.0, 0.0)
	for i in 10:
		await physics_frame
	var floor_y := player.global_position.y
	var rise := 0.0
	var west := player.global_position.x
	if jog:
		Input.action_press("jog")
	Input.action_press("move_forward")
	for i in PUSH_FRAMES:
		await physics_frame
		rise = maxf(rise, player.global_position.y - floor_y)
		west = minf(west, player.global_position.x)
	Input.action_release("move_forward")
	Input.action_release("jog")
	var face := HI.x / 1000.0 + Player.CAPSULE_RADIUS
	var case := "a solid %d mm high, %s, %.2f m off its middle" % [height, "jogging" if jog else "walking", line]
	print("%s: the body stops at x %.3f (its face allows %.3f), the feet rise %.0f mm" % [case, west, face, rise * 1000.0])
	_check(west < face + 0.05, "%s: the body never reached the solid" % case)
	_check(west >= face - SLACK_M, "%s: the body went %.0f mm over the solid's face" % [case, (face - west) * 1000.0])
	_check(rise <= SLACK_M, "%s: the feet rose %.0f mm" % [case, rise * 1000.0])


func _check_camera(stage: Node3D, height: int) -> void:
	var space := stage.get_world_3d().direct_space_state
	var top := height / 1000.0
	for row: Array in [[top - 0.02, true], [top + 0.02, false]]:
		var y: float = row[0]
		var hit := space.intersect_ray(PhysicsRayQueryParameters3D.create(Vector3(0.0, y, 0.0), Vector3(-3.0, y, 0.0),
			Build.CAMERA_MASK))
		_check(hit.is_empty() != bool(row[1]), "a solid %d mm high: the camera %s it at %.2f m" % [height,
			"does not meet" if row[1] else "meets", y])
