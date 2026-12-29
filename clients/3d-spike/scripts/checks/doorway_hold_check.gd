extends SceneTree

## The 3D body's doorway hold (`doorway_hold.gd`, #857), step by step, without a server.
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/doorway_hold_check.gd

const NEAR := Vector3(0.0, 0.0, 0.4)
const FAR := Vector3(0.0, 0.0, -0.1)

var _fails := 0
var _hold := DoorwayHold.new()
var _player := Player.new()


func _init() -> void:
	_run()


func _run() -> void:
	root.add_child(_player)
	await process_frame
	_player.set_physics_process(false)
	_step(NEAR, "this")
	_check(_step(FAR, "other") and _hold.asks("other"), "a step out waits and is asked for")
	_hold.asked("a", "other", _player)
	_hold.hold(_player)
	_check(_player.global_position.is_equal_approx(NEAR), "the step is taken back")
	_check(_step(FAR, "other") and not _hold.asks("other"), "one request at a time")
	# The world has the body 3 m back from the doorway: standing there again is not having left it.
	_hold.answered("a", false, _player, NEAR + Vector3(0.0, 0.0, 3.0))
	_step(NEAR + Vector3(0.0, 0.0, 3.0), "this")
	_step(FAR, "other")
	_check(not _hold.asks("other"), "put back where the world has it, the held key does not ask at once")
	_step(NEAR, "this", false)
	_step(FAR, "other")
	_check(_hold.asks("other"), "a new press asks at once")
	_hold.asked("b", "other", _player)
	_step(NEAR, "this", false)
	_hold.answered("b", false, _player, NEAR)
	_step(FAR, "other")
	_check(_hold.asks("other"), "a refusal of the press before does not count against this one")
	_hold.asked("c", "other", _player)
	_hold.hold(_player)
	_hold.answered("c", true, _player, NEAR)
	_check(_player.global_position.is_equal_approx(FAR), "let across, the body stands where it had stepped")
	_check(not _step(FAR, "other"), "and waits no more")
	_player.queue_free()
	await process_frame
	print("doorway_hold_check: ", "PASS" if _fails == 0 else "FAIL")
	await SliceQuit.when_drained(self, 1 if _fails else 0)


func _step(to: Vector3, place: String, wishes := true) -> bool:
	_player.global_position = to
	_player.wishes_to_move = wishes
	return _hold.waits(_player, "this", place)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] ", what)
