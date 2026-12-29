extends SceneTree

## The player's way to a seat, a cancel on it, and getting up, tick by tick and without a server (#930; from #1064's review).
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/seat_way_check.gd
##
## 1. **The way.** The body walks to the sit point and turns; the view never jumps, and once the player has looked round
##    nothing but the player turns it.
## 2. **Getting up.** The body is at the sit point in the moment the seat lets it go. The observation that puts it there
##    comes later, by up to 0.1 s and more on a slow connection; until then the player would see it on the seat.
## 3. **A cancel.** Once the player has asked to stand, the body goes no further, and it is not moved when it is let go.
## 4. **A seat taken in one frame.** The hips are on it at once; the view goes there over the time of the pose's cross-fade.
##
## Prints `[FAIL] …` lines and `seat_way_check: PASS|FAIL`; exits non-zero on a failure.

## A tick of the view's way: 24 mm at a walk; the whole way is 583 mm.
const JUMP_M := 0.05


## Answers the seat as the link does, and only writes down which place the body is to take.
class Link extends SliceLink:
	var asked := []

	func _ready() -> void:
		pass

	func _process(_delta: float) -> void:
		pass

	func _physics_process(_delta: float) -> void:
		pass

	func adopt_server_position() -> void:
		asked.append("adopt")

	func keep_drawn_position() -> void:
		asked.append("keep")


## The sit point and the seated hips, as at a chair 0.45 m high.
const POINT := Vector3(0.5, 0.0, 0.3)
const PELVIS := Vector3(0.5, 0.0, 0.79)
## A stool higher than the body's legs reach: it is sat on in one frame.
const STOOL_M := 0.75
var fails := 0
var stage: Node3D
var player: SlicePlayer
var link: Link
var seat: SlicePlayerSeat


func _init() -> void:
	_run.call_deferred()


func _check(ok: bool, why: String) -> void:
	if not ok:
		fails += 1
		print("[FAIL] ", why)


func _begin() -> void:
	stage = Node3D.new()
	root.add_child(stage)
	var ground := StaticBody3D.new()
	ground.collision_layer = Build.LAYER_WORLD
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(20, 1, 20)
	cs.shape = box
	cs.position = Vector3(0, -0.5, 0)
	ground.add_child(cs)
	stage.add_child(ground)
	player = SlicePlayer.new()
	player.look_enabled = false
	player.scripted_look = true
	stage.add_child(player)
	player.place(Vector3.ZERO, 90.0, 0.0)
	link = Link.new()
	link.player = player
	seat = SlicePlayerSeat.new()
	seat.link = link
	stage.add_child(seat)
	for i in 10:
		await physics_frame


func _approach() -> void:
	seat._seat = {"at": PELVIS, "point": POINT, "yaw": 0.0, "height": 0.45}
	seat._depth = 0.49
	seat.seated_point = "x"
	seat.phase = "approach"
	player.hold()


func _run() -> void:
	await _way()
	await _cancel()
	await _cut()
	print("seat_way_check: %s" % ("PASS" if fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if fails == 0 else 1)


## 1 and 2.
func _way() -> void:
	await _begin()
	_approach()
	var was := player.rig.first_person.global_position
	var most := 0.0
	var view := 0.0
	var ticks := 0
	var forced := 0.0
	while seat.phase == "approach" and ticks < 600:
		await physics_frame
		ticks += 1
		var now := player.rig.first_person.global_position
		most = maxf(most, Vector2(now.x - was.x, now.z - was.z).length())
		was = now
		if ticks == 10:
			player.look(Vector2(120, 0))
			view = player.rotation.y
		if ticks > 10:
			forced = maxf(forced, absf(angle_difference(view, player.rotation.y)))
	print("WAY ticks %d, most %.1f mm a tick, view forced %.2f deg" % [ticks, most * 1000, rad_to_deg(forced)])
	_check(ticks > 20 and ticks < 200, "the way took %d ticks" % ticks)
	_check(most < JUMP_M, "the view jumped %.0f mm" % (most * 1000))
	_check(forced < 0.001, "the view was turned against the player")
	_check(absf(angle_difference(player.held_yaw, 0.0)) < 0.001, "not facing the seat")
	# getting up: in the moment the hold ends, before any observation
	seat.phase = "rising"
	seat._release()
	var off := Vector2(player.global_position.x - POINT.x, player.global_position.z - POINT.z).length()
	print("UP %.0f mm from the sit point, asked %s" % [off * 1000, link.asked])
	_check(off < 0.001, "after getting up the body is %.0f mm from the sit point" % (off * 1000))
	_check(link.asked == ["adopt"], "after getting up asked %s" % [link.asked])
	stage.queue_free()
	link.free()
	await physics_frame


## 3.
func _cancel() -> void:
	await _begin()
	_approach()
	for i in 12:
		await physics_frame
	seat._stand_sent = true
	var here := player.global_position
	for i in 6:
		await physics_frame
	_check(here.distance_to(player.global_position) < 0.001, "went on %.0f mm after asking to stand" % (here.distance_to(player.global_position) * 1000))
	seat._release()
	_check(here.distance_to(player.global_position) < 0.001, "the cancel jumped %.0f mm" % (here.distance_to(player.global_position) * 1000))
	_check(link.asked == ["keep"], "after a cancel asked %s" % [link.asked])
	print("CANCEL %.0f mm from the point, asked %s" % [here.distance_to(POINT) * 1000, link.asked])
	stage.queue_free()
	link.free()
	await physics_frame


## 4.
func _cut() -> void:
	await _begin()
	var human: Human = player.body.body
	await human.premeasure([STOOL_M])
	_approach()
	seat._seat["height"] = STOOL_M
	seat._cut = human.seat_cut(STOOL_M)
	_check(seat._cut, "a seat %.2f m high is not taken in one frame" % STOOL_M)
	var was := player.rig.first_person.global_position
	var most := 0.0
	var on_seat := 0
	var ticks := 0
	while Vector2(was.x - PELVIS.x, was.z - PELVIS.z).length() > 0.001 and ticks < 900:
		await physics_frame
		ticks += 1
		var now := player.rig.first_person.global_position
		if seat.phase == "seated":
			on_seat += 1
			most = maxf(most, Vector2(now.x - was.x, now.z - was.z).length())
		was = now
	var even := PELVIS.distance_to(POINT) / (Human.SEAT_XFADE_S * Engine.physics_ticks_per_second)
	print("CUT %d ticks, %d of them on the seat, most %.1f mm a tick, %.1f mm at an even pace" % [ticks, on_seat, most * 1000, even * 1000])
	_check(seat.phase == "seated" and ticks < 900, "the view never came to the seat")
	_check(most < even * 1.1, "the view jumped %.0f mm to a seat taken in one frame" % (most * 1000))
	stage.queue_free()
	link.free()
	await physics_frame
