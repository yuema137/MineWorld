extends SceneTree

## Getting up with a movement key held (#1070): no frame moves the player back, and the walk is reported from its start.
##
##   godot --headless --fixed-fps 60 --path clients/3d-spike --script res://scripts/checks/stand_up_check.gd
##
## The link and the player's seat are the real ones; a stand-in answers for the server, some frames after it was asked.
## It lets go of the seat at the sit point, takes every move, and sends an observation every tenth of a second and after
## each answer; the first one after the body is let go arrives no sooner than a tenth of a second later. Three seats: a bench, left by the recorded clip, and a stool and a chair, left in one frame.
##
## Two cases more on the bench have a world whose answers come before the observations that show them (#1210): the first
## step is answered, and the next observation still shows the person getting up. The same on the first steps in the world.
##
## The last case is a person moved while getting up: the body goes on from where the world has it, not from the seat.
##
## Prints `[FAIL] …` lines and `stand_up_check: PASS|FAIL`; exits non-zero on a failure.

const ME := "9"
const HERE := "1"
## Seats of the default world's depiction: the point, and the way it faces (millidegrees).
const SEATS := [["street-bench-north.1", 180000], ["window-stools.1", 0], ["table-1.1", 90000]]
## What the stand-in shows: one person at one seat, `standing` and `seated`.
const SHOWN := "res://../../tests/fixtures/observations/sitting/getting-up.json"
## Frames from the client to the server and back again, each way: a near server and a far one.
const DELAYS := [1, 9]
const OBSERVE_EVERY := 6
## Frames by which an observation comes after an answer sent with it, in the world that is slow to show.
const SHOWS_LATE := 12
## A step back smaller than this is the floor's, not a jump.
const STILL_M := 0.001
const WALK_FRAMES := 60


## The world as this client sees it: one person, one place, one seat.
class World extends MineWorldClient:
	var delay := 0
	var shows_late := 0
	var sits_at := ""
	var at := Vector2.ZERO       ## millimetres
	var point := {}              ## the seat: its key, position and facing
	var tags := []               ## its place's
	var shown := {}              ## [constant SHOWN]
	var asked := []              ## every request, in order: [frame, action type]
	var pushed := Vector2.INF    ## where somebody moves the person as they stand up
	var body_seat: SlicePlayerSeat
	var _was_held := false
	var _frame := 0
	var _look := OBSERVE_EVERY   ## the frame of the next observation nobody asked for
	var _acted: Variant = null
	var _to_server := []
	var _to_client := []
	var _views := []

	func _process(_delta: float) -> void:
		_frame += 1
		while not _to_server.is_empty() and _to_server[0][0] <= _frame:
			_decide(_to_server.pop_front())
		if _frame >= _look:
			_look = _frame + OBSERVE_EVERY
			_show()
		_pause_at_release()
		for sent: Array in [_to_client, _views]:
			while not sent.is_empty() and sent[0][0] <= _frame:
				(sent.pop_front()[1] as Callable).call()
				_pause_at_release()

	func submit(action_type: String, target: Variant = null, payload: Variant = {}, at_: Variant = null) -> String:
		_tokens += 1
		asked.append([_frame, action_type])
		_to_server.append([_frame + delay, "c%d" % _tokens, action_type, payload])
		submitted_request.emit("c%d" % _tokens, {"action_type": action_type, "target": target, "payload": payload,
			"actor_location": at_})
		return "c%d" % _tokens

	## Once the seat has let the body go, nothing arrives for a tenth of a second.
	func _pause_at_release() -> void:
		var held := body_seat.holds()
		if _was_held and not held:
			_look = _frame + OBSERVE_EVERY
			for message: Array in _to_client + _views:
				message[0] = maxi(message[0], _frame + OBSERVE_EVERY)
		_was_held = held

	func is_seated() -> bool:
		return true

	func _decide(request: Array) -> void:
		var ok := true
		if request[2] == SliceIntents.STAND:
			sits_at = ""
			if pushed != Vector2.INF:
				at = pushed
		elif request[2] == SliceLink.MOVE_ACTION:
			ok = sits_at == ""
			if ok:
				at = SliceLink._mm(request[3]["to"]["local"])
		_acted = "a-" + String(request[1])
		var id: String = _acted
		_send_out(func() -> Callable:
			return func() -> void: resolved.emit(request[1], id, {"accepted": {}} if ok else {"rejected": "seated"}))
		_show()

	## What is sent is what is true now; it arrives later.
	func _send_out(made: Callable) -> void:
		var arrives: Callable = made.call()
		_to_client.append([_frame + delay, arrives])

	func _show() -> void:
		var obs := now()
		_views.append([_frame + delay + shows_late, func() -> void:
			latest = obs
			observed.emit(obs)])

	func now() -> MineWorldObservation:
		var frame: Dictionary = shown["seated" if sits_at != "" else "standing"].duplicate(true)
		var place: Dictionary = frame["entities"][0]
		var person: Dictionary = frame["entities"][1]
		place["tags"] = tags
		place["components"][0]["payload"] = [point]
		if sits_at != "":
			person["components"][0]["payload"]["seated"]["point"] = sits_at
		for location: Dictionary in [frame["self_location"], person["location"]]:
			location["local"] = {"x": at.x, "y": at.y, "z": 0}
		return MineWorldObservation.new(frame, _acted)


var fails := 0
var ended := 0
var stage: Node3D
var player: SlicePlayer
var link: SliceLink
var world: World


func _init() -> void:
	_run.call_deferred()


func _check(ok: bool, why: String) -> void:
	if not ok:
		fails += 1
		print("[FAIL] ", why)


func _run() -> void:
	for seat: Array in SEATS:
		for delay: int in DELAYS:
			await _gets_up("%s, %d frames away" % [seat[0], delay], seat, delay, Vector2.INF)
	for delay: int in DELAYS:
		await _gets_up("shown late, %d frames away" % delay, SEATS[0], delay, Vector2.INF, SHOWS_LATE)
	await _gets_up("moved meanwhile", SEATS[0], 1, Vector2(400, 300))
	_check(ended == (SEATS.size() + 1) * DELAYS.size() + 1, "%d cases ran to their end" % ended)
	print("stand_up_check: %s" % ("PASS" if fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if fails == 0 else 1)


func _begin(seat: Array, delay: int) -> void:
	stage = Node3D.new()
	root.add_child(stage)
	var ground := StaticBody3D.new()
	ground.collision_layer = Build.LAYER_WORLD
	ground.add_to_group(SliceProbeGeometry.GROUND_GROUP)
	ground.add_child(_box(Vector3(40, 1, 40), Vector3(0, -0.5, 0)))
	stage.add_child(ground)
	var room := Area3D.new()
	room.set_meta("place_id", "room")
	room.add_child(_box(Vector3(40, 10, 40), Vector3.ZERO))
	stage.add_child(room)
	player = SlicePlayer.new()
	player.look_enabled = false
	player.scripted_look = true
	stage.add_child(player)
	link = SliceLink.new()
	link.player = player
	link.world_root = stage
	stage.add_child(link)
	link.start("127.0.0.1:9", "visitor", "", "")
	link.client.disconnect_from_world("a stand-in answers")
	link.client.free()
	link.layout.anchor = HERE
	link.layout.origins[HERE] = Vector3.ZERO
	link.layout.volumes[HERE] = "room"
	world = World.new()
	world.observer = ME
	world.delay = delay
	world.body_seat = link.player_seat
	world.at = Vector2(-900, -900)
	world.shown = JSON.parse_string(FileAccess.get_file_as_string(SHOWN))
	world.point = {"key": seat[0], "at": {"x": 0, "y": 0}, "facing": seat[1]}
	world.tags = Array(link.seating.rule.points.filter(func(p: Dictionary) -> bool: return p["point"] == seat[0])[0]["tags"])
	link.client = world
	world.submitted_request.connect(link._on_submitted)
	world.observed.connect(link._on_observed)
	world.resolved.connect(link._on_resolved)
	link.add_child(world)


func _box(size: Vector3, at: Vector3) -> CollisionShape3D:
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = size
	cs.shape = box
	cs.position = at
	return cs


func _gets_up(case: String, seat: Array, delay: int, pushed: Vector2, late := 0) -> void:
	await _begin(seat, delay)
	world.shows_late = late
	world.pushed = pushed
	# they walk up to it first: the last step reported lies elsewhere than the seat
	Input.action_press("move_forward")
	for i in 40:
		await physics_frame
	Input.action_release("move_forward")
	for i in 40:
		await physics_frame
	_check(not world.asked.is_empty(), "%s: no step reported on the way there" % case)
	_check(link.correction.history.is_empty(), "%s: put back on the first steps in the world" % case)
	world.at = Vector2.ZERO
	world.sits_at = seat[0]
	var frames := 0
	while link.player_seat.phase != "seated" and frames < 600:
		await physics_frame
		frames += 1
	for i in 60:
		await physics_frame
	_check(link.player_seat.phase == "seated", "%s: never seated" % case)
	world.asked.clear()
	link.correction.history.clear()  # the one that put the body at the seat as it sat down
	Input.action_press("move_forward")
	frames = 0
	while link.player_seat.phase != "" and frames < 900:
		await physics_frame
		frames += 1
	_check(link.player_seat.phase == "", "%s: never let go" % case)
	var ahead := -player.global_transform.basis.z
	var start := player.drawn_at()
	var astray := SliceLink._mm(link.to_world(HERE, start)).distance_to(SliceLink._mm(world.latest.self_location()["local"]))
	var was := start
	var back := 0.0
	var first := -1
	for i in WALK_FRAMES:
		await physics_frame
		var now := player.drawn_at()
		back = maxf(back, -(now - was).dot(ahead))
		was = now
		if first < 0 and world.asked.any(func(a: Array) -> bool: return a[1] == SliceLink.MOVE_ACTION):
			first = i + 1
	var walked := (was - start).dot(ahead)
	Input.action_release("move_forward")
	for i in 60:
		await physics_frame
	var held := link.to_world(HERE, player.global_position)
	var off := world.at.distance_to(SliceLink._mm(held))
	print("UP %s%s: back %.0f mm in one frame, walked %.2f m in %d frames, first move after %d frames, %d corrections, %.0f mm from the world's place at the end"
		% [case, " (one frame)" if link.player_seat._cut else "", back * 1000, walked, WALK_FRAMES, first, link.correction.history.size(), off])
	_check(back < STILL_M, "%s: a frame moved the player %.0f mm back" % [case, back * 1000])
	_check(walked > 0.8, "%s: walked only %.2f m" % [case, walked])
	_check(astray < 50.0, "%s: let go %.0f mm from where the world has the player" % [case, astray])
	_check(first > 10, "%s: the first move was sent after %d frames, before anything was walked" % [case, first])
	_check(link.correction.history.is_empty(), "%s: %d corrections" % [case, link.correction.history.size()])
	_check(off < 2.0, "%s: at rest %.0f mm from where the world has the player" % [case, off])
	ended += 1
	stage.queue_free()
	for i in 3:
		await physics_frame
