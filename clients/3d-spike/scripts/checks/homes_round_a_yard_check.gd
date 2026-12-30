extends SceneTree

## Houses round a yard are rooms one walks into (#1172), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/homes_round_a_yard_check.gd
##
## Two worlds, drawn from their depiction files and the recorded observations of their places: Lakeside, and
## `ropewalk-homes`, made up for the tests (three homes of other names, sizes and door sides; its depiction is
## `tests/fixtures/depictions/`). In each, every place tagged HOME that opens onto a place tagged YARD
##   is drawn as a room of the depiction, not from its disclosed shape alone;
##   lets a body in: a person's cylinder moved from before the door to behind it touches nothing on the way in or out;
##   keeps a body out beside the door: the same way ASIDE_M along the wall is stopped;
##   has its floor at the height of the yard before the door, to LEVEL_M;
##   has nothing of the depiction's `scatter` (flowers, grass, stones) growing in it.
## The yard is not a home. Nothing here knows a home's name, its size or how many there are.
##
## Prints `[FAIL] …` lines and `homes_round_a_yard_check: PASS|FAIL`; exits non-zero on a failure.

## World -> its depiction file ("" for the pack's own).
const WORLDS := {"lakeside": "", "ropewalk-homes": "res://../../tests/fixtures/depictions/ropewalk-homes.yaml"}
const HOME := "residential"
const YARD := "outdoor"
## A person as the server moves one: 250 mm round. It stands clear of the floor.
const RADIUS_M := 0.25
const TALL_M := 1.5
const CLEAR_M := 0.15
## How far before and behind the wall the way begins and ends.
const WAY_M := 1.0
## Beside the door: clear of a doorway up to 1.3 m wide, and on the wall of a door 0.7 m from a corner.
const ASIDE_M := 0.9
const LEVEL_M := 0.02

var _fails := 0


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree.
	_run.call_deferred()


func _run() -> void:
	for world: String in WORLDS:
		await _world(world, WORLDS[world])
	print("homes_round_a_yard_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _world(world: String, file: String) -> void:
	var w := RecordedWorld.draw(world, root, RecordedWorld.PLAIN_FAR_FIELD, file)
	for i in 3:
		await physics_frame
	var layout := w.layout
	var homes := 0
	for o in w.seen:
		var home := o.place()
		if not layout.tags[home].has(HOME):
			continue
		for way: Dictionary in layout.passages[home]:
			var yard: String = way["to"]
			if not layout.tags.get(yard, []).has(YARD):
				continue
			homes += 1
			var what := "%s, home %s" % [world, home]
			_check(not layout.tags[yard].has(HOME), "%s: its yard is no home" % what, str(layout.tags[yard]))
			_check(layout.drawn_as.get(home, "") == SliceLayout.ROOM, "%s: drawn as a room" % what,
				str(layout.drawn_as.get(home, "not at all")))
			if layout.is_drawn(home) and layout.is_drawn(yard):
				_door(what, layout.to_scene(home, way["here"]), layout.to_scene(yard, way["there"]))
			_check(_grows_in(w, home) == 0, "%s: nothing grows in it" % what, "%d things do" % _grows_in(w, home))
	_check(homes >= 2, "%s: %d homes open onto a yard" % [world, homes], "at least two are wanted")
	w.stage.free()
	await process_frame


## The door between `inside` and `outside`, the two points its passage states.
func _door(what: String, inside: Vector3, outside: Vector3) -> void:
	var flat := Vector3(inside.x - outside.x, 0.0, inside.z - outside.z)
	var into := flat.normalized()
	var sill := outside + flat * 0.5
	var before := sill - into * WAY_M
	var way := into * WAY_M * 2.0
	_check(_free(before, way) >= 1.0 and _free(before + way, -way) >= 1.0, "%s: a body walks in and out" % what,
		"stopped after %.2f and %.2f of the way" % [_free(before, way), _free(before + way, -way)])
	var aside := into.cross(Vector3.UP) * ASIDE_M
	for side: Vector3 in [aside, -aside]:
		_check(_free(before + side, way) < 1.0, "%s: the wall beside the door keeps it out" % what, "it walks through")
	var in_at := _ground(sill + into * WAY_M)
	var out_at := _ground(before)
	_check(absf(in_at - out_at) <= LEVEL_M, "%s: its floor is level with the yard" % what,
		"%.0f mm in, %.0f mm out" % [in_at * 1000.0, out_at * 1000.0])


## How many things of the depiction's scatter stand inside the drawn walls of `home`: each is placed by its seed, as
## the builder places it (a headless run keeps no drawn copies to ask).
func _grows_in(w: RecordedWorld, home: String) -> int:
	var data := w.depiction as SliceDataDepiction
	var found := 0
	for p: Dictionary in data.places():
		if not Array(p["tags"]).all(func(tag: String) -> bool: return w.layout.tags[home].has(tag)):
			continue
		for entry: Dictionary in data._section("scatter"):
			var rng := RandomNumberGenerator.new()
			rng.seed = int(entry["seed"])
			for at: Vector2 in DepictionScatter._points(entry, rng):
				found += int((p["footprint"] as Rect2).has_point(at))
	return found


## How much of `way` a person's cylinder goes from `from` before it touches something: 1 for all of it.
func _free(from: Vector3, way: Vector3) -> float:
	var shape := CylinderShape3D.new()
	shape.radius = RADIUS_M
	shape.height = TALL_M
	var query := PhysicsShapeQueryParameters3D.new()
	query.shape = shape
	query.transform = Transform3D(Basis.IDENTITY, Vector3(from.x, _ground(from) + CLEAR_M + TALL_M * 0.5, from.z))
	query.motion = way
	query.collision_mask = Build.LAYER_WORLD | Build.LAYER_ART
	return root.get_world_3d().direct_space_state.cast_motion(query)[0]


## The ground at `at`: the higher of two rays 20 mm apart, for one ray down a line of the terrain's grid can
## pass between two of its triangles.
func _ground(at: Vector3) -> float:
	var found := NAN
	for beside in [Vector3.ZERO, Vector3(0.02, 0.0, 0.02)]:
		var hit := root.get_world_3d().direct_space_state.intersect_ray(PhysicsRayQueryParameters3D.create(
			at + beside + Vector3.UP, at + beside + Vector3.DOWN * 3.0, Build.LAYER_WORLD))
		if not hit.is_empty() and not found >= (hit["position"] as Vector3).y:
			found = (hit["position"] as Vector3).y
	return found


func _check(ok: bool, what: String, else_what: String) -> void:
	if ok:
		print("  ok: %s" % what)
	else:
		_fails += 1
		print("[FAIL] %s: %s" % [what, else_what])
