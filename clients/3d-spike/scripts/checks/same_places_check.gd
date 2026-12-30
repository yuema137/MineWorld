extends SceneTree

## Every place lies at the same point of the scene in every game, whichever place the player begins in and whichever way
## they walk from there (#1199), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/same_places_check.gd
##
## Each world with a recorded observation of every place (`tests/fixtures/observations/layout/`), and a made-up town whose
## doors stand at three heights, is begun once in each of its places, and walked through from there doorway by doorway.
## After every step
##   each place known so far has the origin, and the drawn room, door or street, that it has from the first beginning (a
##   world whose depiction draws no entry begins at the scene's origin: there all may be shifted by the same), and
##   at the end every place is drawn, and the ground drawn in the street is its floor: at its seats within GROUND_M, and at
##   its doorways too or up to one doorstep (STEP_M) higher.
##
## Prints `[FAIL] …` lines and `same_places_check: PASS|FAIL`; exits non-zero on a failure.

const RECORDED_DIR := "../../tests/fixtures/observations/layout"
## Whose far field a world is drawn with that has none of its own.
const PLAIN_FAR_FIELD := "bodies-yard"
const SAME_M := 0.001
const GROUND_M := 0.03
## The highest doorstep drawn at a doorway: the café's, 0.15 m.
const STEP_M := 0.16
## How far above and below a point its ground is looked for.
const LOOK_M := 1.0


## A made-up town: the street, a house whose door has the pavement's height, one up three steps, a station hall up one
## step, and behind the hall a platform whose own door is higher again.
class StepsTown extends SliceDepiction:
	const PAVEMENT := 0.1
	var _rows := [
		[Vector3(0, PAVEMENT, -0.4), 0.0, "low house", "low", 0.2, 0.1],
		[Vector3(10, 0.55, -0.4), 0.0, "high house", "high", 0.2, 0.0],
		[Vector3(20, 0.25, -0.4), 0.0, "lobby", "lobby", 0.2, 0.05],
		[Vector3(20, 0.45, -11.4), 0.0, "track", "track", 0.2, 0.0]]

	func doors() -> Array:
		return _rows

	func depictions() -> Array[Dictionary]:
		var road := PackedStringArray(["road"])
		return [SliceDepiction.entry(road, "road", SliceLayout.STREET, -1, Vector3.ZERO),
			SliceDepiction.entry(PackedStringArray(["low"]), "low", SliceLayout.ROOM, 0),
			SliceDepiction.entry(PackedStringArray(["high"]), "high", SliceLayout.ROOM, 1),
			SliceDepiction.entry(PackedStringArray(["lobby"]), "lobby", SliceLayout.ROOM, 2),
			SliceDepiction.entry(PackedStringArray(["track"]), "track", SliceLayout.ROOM, 3)]

	## What a person standing in each place perceives of it. A room's own doorway is its frame's origin.
	static func seen() -> Array[MineWorldObservation]:
		return [
			_place("road", [[0, 0, "low", 0, 0], [10, 0, "high", 0, 0], [20, 0, "lobby", 0, 0], [-9, 5, "green", 0, 0]]),
			_place("low", [[0, 0, "road", 0, 0]]),
			_place("high", [[0, 0, "road", 10, 0]]),
			_place("lobby", [[0, 0, "road", 20, 0], [0, 10, "track", 0, 0]]),
			_place("track", [[0, 0, "lobby", 0, 10]]),
			_place("green", [[0, 0, "road", -9, 5]])]

	static func _place(id: String, ways: Array) -> MineWorldObservation:
		var leads := ways.map(func(w: Array) -> Dictionary: return {"to": {"entity": w[2], "entity_type": "place"},
			"here": {"x": w[0] * 1000, "y": w[1] * 1000}, "there": {"x": w[3] * 1000, "y": w[4] * 1000}, "to_tags": [w[2]]})
		var shape := {"component_type": "place-shape", "entity": id, "schema_version": 1, "payload": {"floor": {}}}
		var passages := {"component_type": "passages", "entity": id, "schema_version": 1, "payload": {"leads_to": leads}}
		var at := {"place": {"entity": id, "entity_type": "place"}, "local": {"x": 0, "y": 0}}
		return MineWorldObservation.new({"observer": "me", "self_location": at, "entities": [
			{"id": id, "entity_type": "place", "tags": [id], "location": null, "components": [shape, passages]}]})


var fails := 0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var worlds := 0
	for file in DirAccess.get_files_at(ProjectSettings.globalize_path("res://").path_join(RECORDED_DIR).simplify_path()):
		if file.get_extension() != "json":
			continue
		var w := RecordedWorld.draw(file.get_basename(), root, PLAIN_FAR_FIELD)
		await physics_frame
		await physics_frame
		_world(file.get_basename(), w.depiction, w.seen, w)
		worlds += 1
		w.stage.free()
		await process_frame
	if worlds == 0:
		_fail("no recorded world was found")
	var steps := _world("the town with steps", StepsTown.new(), StepsTown.seen())
	if absf(steps.origins["road"].y - StepsTown.PAVEMENT) > SAME_M:
		_fail("the town with steps: the street lies at %.3f m, its pavement at %.3f" % [steps.origins["road"].y,
			StepsTown.PAVEMENT])
	print("same_places_check: %s" % ("PASS" if fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if fails == 0 else 1)


## Returns the layout of the first beginning.
func _world(world: String, depiction: SliceDepiction, seen: Array[MineWorldObservation], w: RecordedWorld = null) -> SliceLayout:
	var first: SliceLayout = null
	for start in seen:
		var layout := SliceLayout.new()
		layout.depiction = depiction
		var from := "%s begun at place %s %s" % [world, start.place(), start.entity(start.place())["tags"]]
		if first == null:
			_walk(layout, start.place(), seen, func() -> void: pass)
			first = layout
			layout = SliceLayout.new()
			layout.depiction = depiction
		var wrong := {}
		_walk(layout, start.place(), seen, _compare.bind(wrong, first, layout, start.place()))
		for o in seen:
			if not layout.is_drawn(o.place()):
				wrong["place %s is not drawn" % o.place()] = true
		if not wrong.is_empty():
			_fail("%s: %s" % [from, "; ".join(wrong.keys())])
		if w != null and layout.street != "":
			_on_ground(from, layout, w)
	print("%s: %d beginnings" % [world, seen.size()])
	return first


## Begins in `start` and goes through every doorway, each place as soon as it is reached; `step` after each place.
func _walk(layout: SliceLayout, start: String, seen: Array[MineWorldObservation], step: Callable) -> void:
	var by_place := {}
	for o in seen:
		by_place[o.place()] = o
	var ahead := [start]
	var been := {}
	while not ahead.is_empty():
		var place: String = ahead.pop_back()
		if been.has(place) or not by_place.has(place):
			continue
		been[place] = true
		layout.learn(by_place[place])
		step.call()
		for p in layout.passages[place]:
			ahead.append(p["to"])


func _compare(wrong: Dictionary, first: SliceLayout, layout: SliceLayout, start: String) -> void:
	var shift := Vector3.ZERO
	if layout.depiction.depictions().is_empty() and layout.is_drawn(start):
		shift = layout.origins[start] - first.origins[start]
	for place: String in layout.origins:
		if not first.is_drawn(place):
			continue
		var by: Vector3 = layout.origins[place] - first.origins[place] - shift
		if by.length() > SAME_M:
			wrong["place %s lies (%.3f, %.3f, %.3f) m off" % [place, by.x, by.y, by.z]] = true
		if layout.drawn_as[place] != first.drawn_as[place] or layout.volumes[place] != first.volumes[place]:
			wrong["place %s is a %s \"%s\", not a %s \"%s\"" % [place, layout.drawn_as[place], layout.volumes[place],
				first.drawn_as[place], first.volumes[place]]] = true


func _on_ground(from: String, layout: SliceLayout, w: RecordedWorld) -> void:
	for p: Dictionary in layout.passages[layout.street]:
		_ground_at("%s: the doorway to %s" % [from, p["to"]], layout.to_scene(layout.street, p["here"]), STEP_M, w)
	for p: Dictionary in w.furnishings.sit_points.get(layout.street, []):
		_ground_at("%s: %s" % [from, p["key"]], layout.to_scene(layout.street, p["at"]), GROUND_M, w)


func _ground_at(what: String, at: Vector3, highest: float, w: RecordedWorld) -> void:
	var hit := w.stage.get_world_3d().direct_space_state.intersect_ray(PhysicsRayQueryParameters3D.create(
		at + Vector3.UP * LOOK_M, at + Vector3.DOWN * LOOK_M, Build.LAYER_WORLD | Build.LAYER_WALK_AID))
	var off: float = INF if hit.is_empty() else hit["position"].y - at.y
	if off < -GROUND_M or off > highest:
		_fail("%s: the ground is drawn %.0f mm above the street's floor" % [what, off * 1000.0])


func _fail(why: String) -> void:
	fails += 1
	print("[FAIL] ", why)
