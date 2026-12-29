extends SceneTree

## The player put somewhere by the world stands on the ground there in the very frame it is put (#1180), headless:
##
##   godot --headless --path clients/3d-spike --fixed-fps 60 --script res://scripts/checks/player_placed_check.gd
##
## The street's pavement is drawn 0.14 m above its place's floor, and the world names no height. The real link puts the
## real player (`SliceLink._put_body`): on the flat floor, on the pavement where they stand, a little to the side, far off
## on it, and from the floor onto it. In every frame drawn from then on
##   the lowest point of the soles is within SOLE_M of the ground, and
##   the first-person eye is within EYE_M of its height over the ground.
## On the way to a bench on the pavement, and in the moment the body is let go again, the eye stays at that height too, and
## once it is let go the soles are on the pavement: the bench's sit point has the height of the place's floor.
##
## Prints `[FAIL] …` lines and `player_placed_check: PASS|FAIL`; exits non-zero on a failure.

const PAVEMENT_M := 0.14
## Where the pavement begins (x); left of it lies the place's floor.
const EDGE_X := 0.0
const SOLE_M := 0.01
const EYE_M := 0.01
const FRAMES := 20
## A bench on the pavement: its sit point and the seated hips, as the place names them.
const POINT := Vector3(3.5, 0.0, 0.3)
const PELVIS := Vector3(3.5, 0.0, 0.79)

## The world names a point of the floor; how high the ground is drawn there it does not say.
class Link extends SliceLink:
	func _ready() -> void:
		pass

	func _process(_delta: float) -> void:
		pass

	func _physics_process(_delta: float) -> void:
		pass

	func to_scene(_place: String, local: Variant) -> Vector3:
		return Vector3(float(local["x"]) * 0.001, 0.0, float(local["y"]) * 0.001)

	func adopt_server_position() -> void:
		_put_body("p", {"x": POINT.x * 1000.0, "y": POINT.z * 1000.0})


var fails := 0
var player: SlicePlayer
var link: Link


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	_slab(-10.0, EDGE_X, 0.0)
	_slab(EDGE_X, 20.0, PAVEMENT_M)
	player = SlicePlayer.new()
	player.look_enabled = false
	player.scripted_look = true
	root.add_child(player)
	link = Link.new()
	link.player = player
	link.world_root = player.get_parent() as Node3D
	await _put("on the floor", Vector2(-5, 0), Vector2(-5, 0))
	await _put("on the pavement, where they stand", Vector2(3, 0), Vector2(3, 0))
	await _put("on the pavement, 0.2 m to the side", Vector2(3, 0), Vector2(3.2, 0))
	await _put("on the pavement, 5 m off", Vector2(3, 0), Vector2(8, 0))
	await _put("from the floor onto the pavement", Vector2(-5, 0), Vector2(3, 0))
	await _put("from the pavement onto the floor", Vector2(3, 0), Vector2(-5, 0))
	await _bench()
	link.free()
	print("player_placed_check: %s" % ("PASS" if fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if fails == 0 else 1)


func _slab(from_x: float, to_x: float, top: float) -> void:
	var ground := StaticBody3D.new()
	ground.collision_layer = Build.LAYER_WORLD
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(to_x - from_x, 1.0, 20.0)
	cs.shape = box
	cs.position = Vector3((from_x + to_x) * 0.5, top - 0.5, 0.0)
	ground.add_child(cs)
	root.add_child(ground)


func _ground(x: float) -> float:
	return PAVEMENT_M if x > EDGE_X else 0.0


## The player stands at `from` until all is still, and is then put at `to`.
func _put(what: String, from: Vector2, to: Vector2) -> void:
	player.place(Vector3(from.x, _ground(from.x), from.y), 90.0, 0.0)
	for i in 60:
		await process_frame
	link._put_body("p", {"x": to.x * 1000.0, "y": to.y * 1000.0})
	var human: Human = player.body.body
	var sole := [INF, -INF]
	var eye := [INF, -INF]
	var first := []
	for i in FRAMES:
		await human.skeleton.skeleton_updated
		var off := _lowest(human) - _ground(to.x)
		var high := player.rig.first_person.global_position.y - _ground(to.x) - CameraRig.EYE_HEIGHT
		if i < 3:
			first.append("%.0f/%.0f" % [off * 1000.0, high * 1000.0])
		sole = [minf(sole[0], off), maxf(sole[1], off)]
		eye = [minf(eye[0], high), maxf(eye[1], high)]
	print("%s: soles %.1f to %.1f mm, eye %.1f to %.1f mm off; the first frames %s"
		% [what, sole[0] * 1000.0, sole[1] * 1000.0, eye[0] * 1000.0, eye[1] * 1000.0, ", ".join(first)])
	if maxf(absf(sole[0]), absf(sole[1])) > SOLE_M:
		_fail("%s: the soles are %.0f to %.0f mm off the ground" % [what, sole[0] * 1000.0, sole[1] * 1000.0])
	if maxf(absf(eye[0]), absf(eye[1])) > EYE_M:
		_fail("%s: the eye is %.0f to %.0f mm off its height" % [what, eye[0] * 1000.0, eye[1] * 1000.0])


## The height of the lowest point of the soles as drawn.
func _lowest(human: Human) -> float:
	var low := INF
	for side: String in ["left", "right"]:
		for p: Vector3 in human._ground.last_points_world[side]:
			low = minf(low, p.y)
	return low


## The way to the bench, and let go before the body has sat: standing throughout.
func _bench() -> void:
	player.place(Vector3(3.0, PAVEMENT_M, 0.0), 90.0, 0.0)
	var seat := SlicePlayerSeat.new()
	seat.link = link
	root.add_child(seat)
	for i in 60:
		await process_frame
	seat._seat = {"at": PELVIS, "point": POINT, "yaw": 0.0, "height": 0.45}
	seat._depth = 0.49
	seat.seated_point = "x"
	seat.phase = "approach"
	player.hold()
	# the first-person eye, lowest and highest; the third-person cameras' pivot, furthest off
	var eye := [INF, -INF, 0.0]
	var human: Human = player.body.body
	var look := func() -> void:
		var high := player.rig.first_person.global_position.y - PAVEMENT_M - CameraRig.EYE_HEIGHT
		eye[2] = maxf(eye[2], absf(player.rig.global_position.y - PAVEMENT_M))
		eye[0] = minf(eye[0], high)
		eye[1] = maxf(eye[1], high)
	var ticks := 0
	while player.global_position.distance_to(POINT) > 0.02 and ticks < 200:
		await human.skeleton.skeleton_updated
		ticks += 1
		look.call()
	if ticks >= 200:
		_fail("the way to the bench never came to its sit point")
	# as an observation comes: after the physics tick of the frame that is drawn next
	await process_frame
	seat.phase = "rising"
	seat._release()
	var sole := 0.0
	for i in FRAMES:
		await human.skeleton.skeleton_updated
		look.call()
		sole = maxf(sole, absf(_lowest(human) - PAVEMENT_M))
	print("to a bench on the pavement and let go: eye %.1f to %.1f mm off, the other cameras %.1f mm, then soles at most %.1f mm"
		% [eye[0] * 1000.0, eye[1] * 1000.0, eye[2] * 1000.0, sole * 1000.0])
	if eye[2] > EYE_M:
		_fail("to a bench and let go: the third-person cameras are %.0f mm off their height" % (eye[2] * 1000.0))
	if sole > SOLE_M:
		_fail("let go at a bench: the soles are %.0f mm off the pavement" % (sole * 1000.0))
	if maxf(absf(eye[0]), absf(eye[1])) > EYE_M:
		_fail("to a bench and let go: the eye is %.0f to %.0f mm off its height" % [eye[0] * 1000.0, eye[1] * 1000.0])
	seat.queue_free()


func _fail(why: String) -> void:
	fails += 1
	print("[FAIL] ", why)
