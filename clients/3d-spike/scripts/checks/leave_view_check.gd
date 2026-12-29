extends SceneTree

## A person who is no longer perceived is no longer drawn, in every world (#1030), headless:
##
##   godot --headless --path clients/3d-spike --fixed-fps 60 --script res://scripts/checks/leave_view_check.gd
##
## Each world of WORLDS is opened as the client opens it (Bodies Yard has no depiction and is drawn plainly), and the
## layout learns every place's recorded observation (`tests/fixtures/observations/layout/`). In each bound place
## `SliceFigures` draws a person at the first doorway, and the next observation no longer has them:
##
## 1. Within GONE_S they are not drawn any more, and the leave is recorded once.
## 2. Beside a drawn door they walk into it first; in a world without one they go at once.
##
## The doors are the depiction's in use: a person beside a door of a stand-in depiction, in a town where another place
## has none, walks into that door, and not into one that no place is bound to or that `SliceDoors` still holds from
## another town.
##
## Somebody who turns round in a doorway is drawn once: back in view on the way to the door, they walk on as the same
## figure, and when they leave again none stays behind (#1078).
##
## Prints `[FAIL] …` lines and `leave_view_check: PASS|FAIL`; exits non-zero on a failure.

const WORLDS := ["bodies-yard", "lakeside", "social-cafe", "market-town"]
const RECORDED := "res://../../tests/fixtures/observations/layout/%s.json"
const WHO := "check-person"
## Longer than the walk into the farthest door a leaver is walked to (`SliceFigures.DOOR_WALK`) at a walk.
const GONE_S := 4.0

var _fails := 0


## A depiction whose doors are its own, not `SliceDoors.rows`.
class OwnDoors extends SliceDepiction:
	func doors() -> Array:
		return [[Vector3(20.0, 0.0, 0.0), 0.0, "own-door", ""], [Vector3(40.0, 0.0, 0.0), 0.0, "bound-to-nobody", ""]]


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree.
	_run.call_deferred()


func _run() -> void:
	for world in WORLDS:
		await _check_world(world)
	await _check_own_doors()
	await _check_turns_round()
	print("leave_view_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _check_world(world: String) -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	SliceDoors.rows.clear()
	var depiction := SliceWorlds.open(world)
	var far := MineWorldFarField.load_for(SlicePack.select().dir, depiction.far_field_key(), "3d")
	depiction.build(stage, far, true)
	var recorded: Array = JSON.parse_string(FileAccess.get_file_as_string(RECORDED % world))
	var layout := SliceLayout.new()
	# a place is bound by a neighbour's observation or by its own: twice round binds what the first round learned
	for frame in recorded + recorded:
		layout.learn(MineWorldObservation.new(frame))
	var places := layout.passages.keys().filter(func(p: String) -> bool:
		return layout.is_drawn(p) and not layout.passages[p].is_empty())
	_check(not places.is_empty(), "%s: places are bound" % world, "none")
	var walked := 0
	var drawn := []
	for place in places:
		var left := await _leaves(stage, layout, layout.to_scene(place, layout.passages[place][0]["here"]))
		if left.size() != 1:
			drawn.append(place)
		elif left[0]["walked"]:
			walked += 1
	_check(drawn.is_empty(), "%s: a person who leaves the view is gone in each of %d places" % [world, places.size()],
		"still drawn after %.0f s in place %s" % [GONE_S, ", ".join(PackedStringArray(drawn))])
	var has_doors := not depiction.doors().is_empty()
	_check((walked > 0) == has_doors, "%s: %d of them walk into a drawn door first" % [world, walked],
		"%d drawn doors, %d walked" % [depiction.doors().size(), walked])
	stage.queue_free()
	await process_frame


func _check_own_doors() -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	SliceDoors.rows = [[Vector3(0.0, 0.0, 0.0), 0.0, "another-town", ""]]
	var layout := SliceLayout.new()
	layout.depiction = OwnDoors.new()
	layout.doors = {"without": -1, "with": 0}
	var beside := await _leaves(stage, layout, Vector3(20.0, 0.0, 1.5))
	_check(beside.size() == 1 and beside[0]["door"] == "own-door", "a leaver walks into the door of the depiction in use",
		str(beside))
	var others := {"another town's door": Vector3(0.0, 0.0, 1.5), "a door no place is bound to": Vector3(40.0, 0.0, 1.5)}
	for other in others:
		var left := await _leaves(stage, layout, others[other])
		_check(left.size() == 1 and not left[0]["walked"], "a leaver beside %s goes at once" % other, str(left))
	stage.queue_free()


func _check_turns_round() -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	var layout := SliceLayout.new()
	layout.depiction = OwnDoors.new()
	layout.doors = {"with": 0}
	var figures := SliceFigures.new()
	figures.world_root = stage
	figures.layout = layout
	stage.add_child(figures)
	var here := Vector3(20.0, 0.0, 2.4)
	var seen := {WHO: {"at": here, "yaw": 0.0, "label": "Check"}}
	figures.observe(seen)
	var person: NPC = figures.nodes[WHO]
	await _frames(1)
	figures.observe({})
	await _frames(60)  # it turns round first, half a turn at a person's rate (#1170)
	var turned_at := person.global_position
	var change := figures.observe(seen)
	var same: bool = figures.nodes[WHO] == person
	person = figures.nodes[WHO]
	_check(turned_at.distance_to(here) > 0.05 and same and _drawn(stage) == [person],
		"somebody back before the door is the same figure, drawn once", str(_drawn(stage)))
	_check(person.global_position == turned_at and change["arrived"] == [WHO], "it goes on from where it is drawn",
		"%s, then %s; %s" % [turned_at, person.global_position, change])
	await _frames(180)  # half a turn again, then the walk back
	_check(person.global_position.distance_to(here) < 0.02 and figures.leaves.is_empty(), "it walks back to its place",
		"%s, leaves %s" % [person.global_position, figures.leaves])
	figures.observe({})
	await _frames(10)
	figures.observe(seen)
	await _frames(1)
	figures.observe({})
	await _frames(roundi(GONE_S * 60.0))
	_check(_drawn(stage).is_empty() and figures.leaves.size() == 1, "after leaving again nobody is drawn",
		"%s, leaves %s" % [_drawn(stage), figures.leaves])
	stage.queue_free()


## Every person drawn under `stage`; the hidden copies that measure a look are none.
func _drawn(stage: Node3D) -> Array:
	return stage.get_children().filter(func(c: Node) -> bool:
		return c is NPC and not String(c.name).begins_with("Measure_"))


func _frames(n: int) -> void:
	for i in n:
		await process_frame


## Draws a person at `at`, then observes the place without them. What `SliceFigures.leaves` holds once they are gone,
## [] while they are still drawn after GONE_S.
func _leaves(stage: Node3D, layout: SliceLayout, at: Vector3) -> Array:
	var figures := SliceFigures.new()
	figures.world_root = stage
	figures.layout = layout
	stage.add_child(figures)
	figures.observe({WHO: {"at": at, "yaw": 0.0, "label": "Check"}})
	var person: NPC = figures.nodes[WHO]
	await process_frame
	figures.observe({})
	var until := roundi(GONE_S * 60.0)
	while until > 0 and is_instance_valid(person):
		await process_frame
		until -= 1
	var gone := not is_instance_valid(person)
	if not gone:
		person.queue_free()
	figures.queue_free()
	return figures.leaves.duplicate() if gone else []


func _check(ok: bool, what: String, else_what: String) -> void:
	if ok:
		print("  ok: %s" % what)
	else:
		_fails += 1
		print("[FAIL] %s: %s" % [what, else_what])
