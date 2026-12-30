extends SceneTree

## The 3D body's doorway hold (`doorway_hold.gd`, #857), step by step, without a server.
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/doorway_hold_check.gd
##
## Then the slice's own link at a doorway: the connection is lost while a crossing is asked for, and once it is back the
## same door is asked for again.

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
	await _lost_at_the_door()
	await process_frame
	print("doorway_hold_check: ", "PASS" if _fails == 0 else "FAIL")
	await SliceQuit.when_drained(self, 1 if _fails else 0)


## A connection that is up and keeps what is asked on it.
class Line extends MineWorldClient:
	var crossings: Array[String] = []

	func submit(_action: String, _target: Variant = null, payload: Variant = {}, _at: Variant = null) -> String:
		crossings.append(payload["to"]["place"]["entity"])
		return "line-%d" % crossings.size()


func _lost_at_the_door() -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	for room: Array in [["this", 1.0], ["other", -1.0]]:
		var volume := Area3D.new()
		volume.set_meta("place_id", room[0])
		volume.position.z = room[1]
		var shape := CollisionShape3D.new()
		shape.shape = BoxShape3D.new()
		(shape.shape as BoxShape3D).size = Vector3(2.0, 2.0, 2.0)
		volume.add_child(shape)
		stage.add_child(volume)
	var player := SlicePlayer.new()
	stage.add_child(player)
	player.set_physics_process(false)
	var link := SliceLink.new()
	link.player = player
	link.world_root = stage
	stage.add_child(link)
	link.start("ws://127.0.0.1:9", "visitor", "", "player")
	link.set_physics_process(false)
	link.client.set_process(false)
	var line := Line.new()
	stage.add_child(line)
	line.set_process(false)
	line.state = MineWorldClient.State.SEATED
	# The link hears of the loss from the client it was started with.
	var heard := link.client
	link.client = line
	link.layout.volumes = {"this": "this", "other": "other"}
	link.layout.origins = {"this": Vector3.ZERO, "other": Vector3.ZERO}
	link.here = "this"
	link._reconcile = false
	_press(link, player)
	_press(link, player)
	_check(line.crossings == ["other"], "the link asks for the crossing once: %s" % [line.crossings])
	line.state = MineWorldClient.State.RECONNECTING
	heard.reconnecting.emit(1)
	_press(link, player)
	line.state = MineWorldClient.State.SEATED
	_press(link, player)
	_check(line.crossings == ["other", "other"], "after a reconnect the same door is asked for again: %s" % [line.crossings])
	stage.queue_free()


## The keys held into the doorway for one step of the link, long enough after its last report.
func _press(link: SliceLink, player: SlicePlayer) -> void:
	player.global_position = FAR
	player.wishes_to_move = true
	link._physics_process(1.0)


func _step(to: Vector3, place: String, wishes := true) -> bool:
	_player.global_position = to
	_player.wishes_to_move = wishes
	return _hold.waits(_player, "this", place)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] ", what)
