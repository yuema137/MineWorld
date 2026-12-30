extends SceneTree

## How a correction is drawn (#984; step-11 §22 SD-E8, `docs/decisions/ARC-50.md`), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/glide_check.gd
##
## The player's own body is corrected from one point to another, as the link corrects it. In every case the body stands
## at the new place at once and stays there, whatever is in between, because what the client reports next starts from
## it. What is drawn catches up within `Player.GLIDE_SECONDS`:
##
##   free        nothing in between: the drawing moves evenly and starts where it was
##   table       a solid of the place in between: the drawing never reaches into it
##   person      a person in between: the same
##   step        the new place is on a step: the body stands on it
##   far         over `Player.GLIDE_UP_TO`: drawn there at once
##   twice       a second correction while the first is drawn: no jump of the drawing
##   seat        a seat takes the body while a correction is drawn: drawn where it is
##
## The eye and the visible body are drawn at the same place throughout.
##
## Prints `[FAIL] …` lines and `glide_check: PASS|FAIL`; exits non-zero on a failure.

const FROM := Vector3.ZERO
const TO := Vector3(-0.95, 0.0, 0.0)
## The table between the two, millimetres: 200 mm deep, so that a body is free of it on either side.
const TABLE := {"min": {"x": -575, "y": -400}, "max": {"x": -375, "y": 400}, "height": 750}
## A person beside the way: clear of both ends, 200 mm too close to the line between them.
const PERSON := Vector3(-0.475, 0.0, 0.3)
const STEP_M := 0.15
## How exactly the body stands at its new place, and how far the drawing may be in anything, metres.
const AT_M := 0.01
const IN_M := 0.005
## A frame of the glide may be this much longer than an even one, metres (C-3 of the bodies probe).
const SLACK_M := 0.005

var _fails := 0
var _stage: Node3D
var _player: Player


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree.
	_run.call_deferred()


func _run() -> void:
	await _free()
	await _in_between("table", func() -> void:
		var shape := {"floor": {"min": {"x": -4000, "y": -4000}, "max": {"x": 4000, "y": 4000}}, "solids": [TABLE]}
		_stage.add_child(SliceClientBodies.build("place", shape, [], SliceLayout.new())),
		func(p: Vector3) -> float: return _gap_to_table(p))
	await _in_between("person", func() -> void: _stage.add_child(_person(PERSON)),
		func(p: Vector3) -> float: return _flat(p - PERSON) - Player.CAPSULE_RADIUS)
	await _step()
	await _far()
	await _twice()
	await _seat()
	print("glide_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] %s" % what)


func _free() -> void:
	await _begin(FROM)
	_check(not _player.correct_to(TO), "free: a correction under %.1f m is glided" % Player.GLIDE_UP_TO)
	_check(_flat(_drawn() - FROM) < AT_M, "free: the drawing starts where it was, not %s" % _drawn())
	var frames := Player.GLIDE_SECONDS * Engine.physics_ticks_per_second
	var most := 0.0
	var last := _drawn()
	for i in ceili(frames) + 2:
		await physics_frame
		most = maxf(most, _flat(_drawn() - last))
		last = _drawn()
	_check(most <= _flat(TO - FROM) / frames + SLACK_M, "free: the drawing jumped %.0f mm in one frame" % (most * 1000.0))
	await _arrived("free", TO)
	_end()


## Something stands between the two places: the body is past it at once, the drawing goes round no corner through it.
func _in_between(case: String, build: Callable, gap: Callable) -> void:
	await _begin(FROM, build)
	_player.correct_to(TO)
	var least := INF
	for i in 20:
		_check(_flat(_player.global_position - TO) < AT_M, "%s: the body is at %s, not where it was put" % [case,
			_player.global_position])
		least = minf(least, float(gap.call(_drawn())) - Player.CAPSULE_RADIUS)
		await physics_frame
	print("%s: the drawing comes within %.0f mm of it" % [case, least * 1000.0])
	_check(least >= -IN_M, "%s: the drawing is %.0f mm inside it" % [case, -least * 1000.0])
	await _arrived(case, TO)
	_end()


func _step() -> void:
	await _begin(FROM, func() -> void: _stage.add_child(_box(Vector3(2.0, STEP_M, 2.0), Vector3(-1.4, STEP_M * 0.5, 0.0))))
	var to := Vector3(-0.8, 0.0, 0.0)
	_player.correct_to(to)
	await _arrived("step", to)
	_check(absf(_player.global_position.y - STEP_M) < AT_M, "step: the body stands at %.3f m, the step is %.3f m high"
		% [_player.global_position.y, STEP_M])
	_end()


func _far() -> void:
	await _begin(FROM)
	var to := Vector3(-1.5, 0.0, 0.0)
	_check(_player.correct_to(to), "far: a correction over %.1f m is not glided" % Player.GLIDE_UP_TO)
	_check(_flat(_drawn() - to) < AT_M, "far: drawn at %s" % _drawn())
	await _arrived("far", to)
	_end()


func _twice() -> void:
	await _begin(FROM)
	_player.correct_to(TO)
	for i in 3:
		await physics_frame
	var before := _drawn()
	_player.correct_to(Vector3(-0.5, 0.0, 0.3))
	_check(_flat(_drawn() - before) < AT_M, "twice: the drawing jumped %.0f mm" % (_flat(_drawn() - before) * 1000.0))
	await _arrived("twice", Vector3(-0.5, 0.0, 0.3))
	_end()


func _seat() -> void:
	await _begin(FROM)
	_player.correct_to(TO)
	await physics_frame
	# as `SlicePlayerSeat` takes it, but without its own `end_glide`: being held must end the glide by itself
	_player.held = true
	_player.global_position = Vector3(1.0, 0.0, 1.0)
	for i in 2:
		await physics_frame
	_check(_flat(_drawn() - _player.global_position) < 0.001, "seat: drawn %.0f mm beside the seat"
		% (_flat(_drawn() - _player.global_position) * 1000.0))
	_check(not _player.gliding(), "seat: still gliding")
	_end()


## After the glide and a second with no input the body and its drawing are at `to`.
func _arrived(case: String, to: Vector3) -> void:
	for i in 60:
		await physics_frame
	_check(not _player.gliding(), "%s: still gliding a second later" % case)
	_check(_flat(_player.global_position - to) < AT_M, "%s: the body ends %.0f mm from where it was put" % [case,
		_flat(_player.global_position - to) * 1000.0])
	_check(_flat(_drawn() - to) < AT_M, "%s: the drawing ends %.0f mm from there" % [case, _flat(_drawn() - to) * 1000.0])


## Where the visible body is; the eye must be there too.
func _drawn() -> Vector3:
	var at := _player.body.global_position
	var eye := _player.rig.first_person.global_position
	_check(_flat(eye - at) < 0.05, "the eye is %.0f mm from the drawn body" % (_flat(eye - at) * 1000.0))
	return at


func _begin(at: Vector3, build := Callable()) -> void:
	_stage = Node3D.new()
	root.add_child(_stage)
	_stage.add_child(_box(Vector3(20.0, 1.0, 20.0), Vector3(0.0, -0.5, 0.0)))
	if build.is_valid():
		build.call()
	_player = Player.new()
	_player.look_enabled = false
	_player.scripted_look = true
	_stage.add_child(_player)
	_player.set_art_blocks(false)
	_player.place(at, 90.0, 0.0)
	for i in 10:
		await physics_frame


func _end() -> void:
	_stage.queue_free()


func _flat(v: Vector3) -> float:
	return Vector2(v.x, v.z).length()


func _gap_to_table(p: Vector3) -> float:
	var x := maxf(maxf(TABLE["min"]["x"] / 1000.0 - p.x, p.x - TABLE["max"]["x"] / 1000.0), 0.0)
	var z := maxf(absf(p.z) - 0.4, 0.0)
	return Vector2(x, z).length()


func _person(at: Vector3) -> StaticBody3D:
	var person := StaticBody3D.new()
	person.collision_layer = Build.LAYER_BODIES
	var cs := CollisionShape3D.new()
	var capsule := CapsuleShape3D.new()
	capsule.radius = Player.CAPSULE_RADIUS
	capsule.height = Player.CAPSULE_HEIGHT
	cs.shape = capsule
	cs.position = at + Vector3(0.0, Player.CAPSULE_HEIGHT * 0.5, 0.0)
	person.add_child(cs)
	return person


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
