extends SceneTree

## Somebody who leaves the view from a seat and comes back walks where the world has them (#1080), headless:
##
##   godot --headless --path clients/3d-spike --fixed-fps 60 --script res://scripts/checks/leave_seat_check.gd
##
## `SliceFigures` draws a person at a seat. An observation no longer has them while they walk to the seat, sit down, are
## seated or get up, beside a drawn door and with none. They come back at once, after a third of a second, or once their
## figure is gone, standing, and the world then walks them on. In each of the 24 cases:
##
## 1. One figure is drawn of them as soon as they are back, and at the end (#1078).
## 2. It ends where the world has them, not at the old spot.
## 3. A person who stays away is gone.
##
## Prints `[FAIL] …` lines and `leave_seat_check: PASS|FAIL`; exits non-zero on a failure.

const WHO := "check-person"
## The seat: the pelvis over it, the sit point in front, its height and the slide between the two.
const PELVIS := Vector3(20.5, 0.0, 2.0)
const POINT := Vector3(20.5, 0.0, 1.51)
const HEIGHT_M := 0.45
const DEPTH_M := 0.49
## Where the world walks them after they are back, and the time for it, getting up included.
const ONWARD := Vector3(1.5, 0.0, 0.0)
const ONWARD_S := 7.0
## Seconds out of view; AWAY waits for the figure to be gone, getting up and walking out included. All waits are in game
## time, so a check at another frame rate looks at the same moments.
const BACK := [0.0, 0.33]
const AWAY := 25.0

var _fails := 0


## One drawn door, 1.5 m from the sit point.
class OneDoor extends SliceDepiction:
	func doors() -> Array:
		return [[Vector3(20.0, 0.0, 0.0), 0.0, "door", ""]]


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree.
	_run.call_deferred()


func _run() -> void:
	for door in [true, false]:
		for when in ["approach", "down", "seated", "rising"]:
			for back in BACK + [AWAY]:
				await _case(door, when, back)
	print("leave_seat_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _case(door: bool, when: String, back: float) -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	var layout := SliceLayout.new()
	layout.depiction = OneDoor.new()
	layout.doors = {"place": 0 if door else -1}
	var figures := SliceFigures.new()
	figures.world_root = stage
	figures.layout = layout
	stage.add_child(figures)
	_observe(figures, _at(POINT + Vector3(0.0, 0.0, -0.6)))
	await _wait(0.05)
	_observe(figures, _at(POINT), true)
	await _until(figures, when)
	var person: NPC = figures.nodes[WHO]
	var case := "left while %s, %s, back after %s" % [when, "a door near" if door else "no door near",
		"its figure was gone" if back == AWAY else "%.2f s" % back]
	_observe(figures, {})
	var t := 0.0
	while t < back and is_instance_valid(person):
		await process_frame
		t += root.get_process_delta_time()
	var gone := not is_instance_valid(person)
	_observe(figures, _at(POINT))
	await process_frame
	var drawn := _drawn(stage)
	await _wait(0.07)
	_observe(figures, _at(POINT + ONWARD))
	await _wait(ONWARD_S)
	var off: float = (figures.nodes[WHO] as NPC).global_position.distance_to(POINT + ONWARD)
	if back == AWAY and not gone:
		_fail(case, "still drawn after %.0f s out of view" % AWAY)
	elif drawn != 1 or _drawn(stage) != 1:
		_fail(case, "drawn %d times when back, %d times at the end" % [drawn, _drawn(stage)])
	elif off > 0.05:
		_fail(case, "drawn %.2f m from where the world has them" % off)
	else:
		print("  ok: %s" % case)
	stage.queue_free()
	await process_frame


## Waits until the person drawn at the seat is in the middle of `when`.
func _until(figures: SliceFigures, when: String) -> void:
	await _wait(0.08)
	if when == "approach":
		return
	var seat: HumanSeat = (figures.nodes[WHO] as NPC).body.seat
	for i in 9000:
		if figures._seated[WHO]["state"] == "seated" and not seat.measuring:
			break
		await process_frame
	await _wait(0.33 if when == "down" else 5.3)
	if when == "rising":
		_observe(figures, _at(POINT))
		await _wait(0.25)
	# what the case is named after is what is playing
	var phase: String = {"down": "down", "seated": "idle", "rising": "up"}[when]
	if seat._seat_phase != phase:
		_fail("left while %s" % when, "the seat plays %s" % seat._seat_phase)


## One observation, as the link gives it: the people first, then who sits.
func _observe(figures: SliceFigures, seen: Dictionary, sits := false) -> void:
	figures.observe(seen)
	for id in figures.nodes.keys():
		if sits:
			figures.seat(id, PELVIS, 0.0, HEIGHT_M, POINT, DEPTH_M)
		else:
			figures.unseat(id)


func _at(at: Vector3) -> Dictionary:
	return {WHO: {"at": at, "yaw": 0.0, "label": "Check"}}


## How many figures of a person `stage` draws; the hidden copies that measure a look are none.
func _drawn(stage: Node3D) -> int:
	return stage.get_children().filter(func(c: Node) -> bool:
		return c is NPC and not String(c.name).begins_with("Measure_")).size()


func _wait(seconds: float) -> void:
	var t := 0.0
	while t < seconds:
		await process_frame
		t += root.get_process_delta_time()


func _fail(case: String, why: String) -> void:
	_fails += 1
	print("[FAIL] %s: %s" % [case, why])
