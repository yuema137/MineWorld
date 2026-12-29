extends SceneTree

## What Lakeside draws stands on the ground drawn under it (#1149), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/things_on_ground_check.gd
##
## A place's floor is flat; the terrain drawn there need not be: the shore falls a metre and the yard rises
## 0.6 m. The world is drawn from its depiction, its furnishings from the recorded observations
## (`tests/fixtures/observations/layout/`), as the running client draws them. Of every furnishing, and of
## every boulder the depiction scatters, the lowest vertex drawn is held against the ground straight below it
## (the colliders of `Build.LAYER_WORLD`: terrain, decks, platforms and rooms' floors). It may lie no more
## than AIR_M above it. A furnishing's may lie no more than SUNK_M below it either; a scattered boulder is
## half buried on purpose. The three boulders of the shore must be among what was measured.
## In a room the floor is flat: a furnishing there may lie no more than FLOOR_M off it (#1168), and no terrain may
## come up through it.
##
## The box the camera meets for each solid (`SliceClientBodies`) begins where its piece stands. And on a made-up
## slope that falls in both directions a piece stands at the lowest corner of its solid.
##
## Prints `[FAIL] …` lines and `things_on_ground_check: PASS|FAIL`; exits non-zero on a failure.

const WORLD := "lakeside"
const RECORDED := "res://../../tests/fixtures/observations/layout/%s.json"
const AIR_M := 0.03
const SUNK_M := 0.15
## In a room.
const FLOOR_M := 0.003
## The ray to the ground starts this far above the lowest vertex, and goes this far below it.
const ABOVE_M := 1.0
const BELOW_M := 5.0

## A made-up ground: it falls by a fifth to the east and by a tenth to the south.
class Slope extends SliceDepiction:
	func terrain_under(x: float, z: float) -> float:
		return -0.2 * x - 0.1 * z


var _fails := 0
var _boulders := 0
var _in_rooms := 0


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree.
	_run.call_deferred()


func _run() -> void:
	_on_a_slope()
	var stage := Node3D.new()
	root.add_child(stage)
	var depiction := SliceWorlds.open(WORLD)
	var far := MineWorldFarField.load_for(SlicePack.select().dir, depiction.far_field_key(), "3d")
	var drawn := depiction.build(stage, far, true)
	var layout := SliceLayout.new()
	layout.depiction = depiction
	var seen: Array[MineWorldObservation] = []
	for frame in JSON.parse_string(FileAccess.get_file_as_string(RECORDED % WORLD)):
		seen.append(MineWorldObservation.new(frame))
	# A place is drawn once a neighbour's passage has told where it lies, so the list is gone through until
	# nothing new can come.
	for i in seen.size():
		for o in seen:
			layout.learn(o)
	var furnishings := SliceFurnishings.load_pack(SlicePack.select().dir)
	for o in seen:
		furnishings.observe(o, layout, drawn)
	for i in 3:
		await physics_frame
	for place: String in furnishings.nodes:
		# `SliceBatch` merges a place's pieces built from primitives: they are measured together
		var merged := false
		for row: Dictionary in furnishings.rows[place]:
			var key: String = row["key"]
			var thing: Node3D = furnishings.nodes[place].get_node_or_null(key.validate_node_name())
			if thing == null:
				_check(false, "place %s, %s is drawn" % [place, key], "no node of that name")
				continue
			_boulders += int(row["kind"] == "boulder")
			if String(row["model"]).begins_with("piece:"):
				merged = true
			else:
				_stands("place %s, %s" % [place, key], thing, SUNK_M)
		if merged:
			_stands("place %s, its benches" % place, furnishings.nodes[place], SUNK_M)
		_camera_boxes(seen, layout, place, furnishings.rows[place])
		for s: Dictionary in _solids(seen, place):
			if furnishings.rows[place].any(func(r: Dictionary) -> bool: return r["key"] == s["furnishing"] and r["kind"] == "boulder"):
				_fills(layout, place, s, furnishings.nodes[place].get_node(String(s["furnishing"]).validate_node_name()),
					float(furnishings.kinds["boulder"]["sunk_m"]))
	_check(_in_rooms > 0, "furnishings in rooms were measured", "none")
	_rooms(depiction)
	_check(_boulders == 3, "the shore's three boulders were measured", str(_boulders))
	var scattered := 0
	for thing in drawn.find_child("Scatter", true, false).get_children():
		if thing is MeshInstance3D:
			scattered += 1
			_stands("scattered boulder %d" % scattered, thing, INF)
	_check(scattered > 0, "scattered boulders were measured", "none")
	print("things_on_ground_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


## A box of 2 m by 1 m about (3, -4) in the scene: its corner to the south-east, (4, -3.5), lies lowest.
func _on_a_slope() -> void:
	var shape := {"furnishings": [{"key": "box", "kind": "box", "at": {"x": 3000, "y": 4000}, "facing": 0}],
		"solids": [{"min": {"x": 2000, "y": 3500}, "max": {"x": 4000, "y": 4500}, "height": 500, "furnishing": "box"}]}
	var foot := SliceFurnishings.foot_of(Vector3.ZERO, shape, "box", Slope.new())
	_check(absf(foot - -0.45) < 0.001, "on a slope a box stands at its lowest corner, -0.45 m", "%.3f m" % foot)


## The camera's box of each solid of `place` begins at the height its piece stands at.
func _camera_boxes(seen: Array[MineWorldObservation], layout: SliceLayout, place: String, rows: Array) -> void:
	var at := seen.find_custom(func(o: MineWorldObservation) -> bool: return o.place() == place)
	var shape: Dictionary = seen[at].component_value(place, "place-shape")
	var boxes := SliceClientBodies.build(place, shape, layout.passages.get(place, []), layout)
	var off := []
	var met := 0
	for i in shape["solids"].size():
		var solid: Dictionary = shape["solids"][i]
		var box := boxes.get_node("Solid%dSeen" % i) as StaticBody3D
		var foot := box.position.y - ((box.get_child(0) as CollisionShape3D).shape as BoxShape3D).size.y * 0.5
		for row: Dictionary in rows:
			if row["key"] == solid.get("furnishing", ""):
				met += 1
				if absf(foot - (row["at"] as Vector3).y) > 0.001:
					off.append("%s: %.2f m, its piece %.2f m" % [row["key"], foot, (row["at"] as Vector3).y])
	boxes.free()
	_check(off.is_empty(), "place %s: the camera's %d boxes begin where their pieces stand" % [place, met], str(off))


## The world's solids of `place` that belong to a furnishing.
func _solids(seen: Array[MineWorldObservation], place: String) -> Array:
	for o in seen:
		if o.place() == place:
			return o.component_value(place, "place-shape")["solids"].filter(func(s: Dictionary) -> bool: return s.has("furnishing"))
	return []


## A stone is drawn as wide and as high as the solid that stops a body there, and `sunk` further down.
func _fills(layout: SliceLayout, place: String, solid: Dictionary, thing: Node3D, sunk: float) -> void:
	var box := AABB()
	for mesh: MeshInstance3D in thing.find_children("*", "MeshInstance3D", true, false):
		box = mesh.global_transform * mesh.get_aabb()
	var want := AABB(layout.to_scene(place, solid["min"]), Vector3.ZERO).expand(layout.to_scene(place, solid["max"]))
	var off := maxf(maxf(absf(box.position.x - want.position.x), absf(box.end.x - want.end.x)),
		maxf(absf(box.position.z - want.position.z), absf(box.end.z - want.end.z)))
	_check(off <= AIR_M, "place %s, %s is as wide as its solid" % [place, solid["furnishing"]], "%.2f m off" % off)
	var short := absf(box.size.y - float(solid["height"]) * 0.001 - sunk)
	_check(short <= AIR_M, "place %s, %s is as high as its solid" % [place, solid["furnishing"]], "%.2f m off" % short)


func _stands(what: String, thing: Node3D, sunk: float) -> void:
	var lowest := Vector3.INF
	for mesh: MeshInstance3D in [thing] if thing is MeshInstance3D else thing.find_children("*", "MeshInstance3D", true, false):
		for point in mesh.global_transform * mesh.mesh.get_faces():
			if point.y < lowest.y:
				lowest = point
	if lowest == Vector3.INF:
		_check(false, "%s has a mesh" % what, "none")
		return
	var hit := root.get_world_3d().direct_space_state.intersect_ray(PhysicsRayQueryParameters3D.create(
		lowest + Vector3.UP * ABOVE_M, lowest + Vector3.DOWN * BELOW_M, Build.LAYER_WORLD))
	var air: float = INF if hit.is_empty() else lowest.y - (hit["position"] as Vector3).y
	var in_room: bool = not hit.is_empty() and (hit["collider"] as Node).name.begins_with("FloorGround")
	_in_rooms += int(in_room)
	_check(air <= (FLOOR_M if in_room else AIR_M) and air >= -(FLOOR_M if in_room else sunk),
		"%s stands on the ground" % what, "its lowest point lies %.3f m above it" % air)


## The terrain under every room's floor stays under it.
func _rooms(d: SliceDataDepiction) -> void:
	for b: Dictionary in d._section("buildings"):
		if b.get("interior") == null:
			continue
		var plan := DepictionInteriors._plan(b, d, -SliceBoxDepiction.WALL_T * 0.5)
		var box := Rect2(plan[0], Vector2.ZERO)
		for p in plan:
			box = box.expand(p)
		var highest := -INF
		for i in 21:
			for j in 21:
				var at := box.position + box.size * Vector2(i, j) / 20.0
				highest = maxf(highest, d.terrain.height_at(at.x, at.y) - float(DepictionInteriors.floor_at([b], d, at.x, at.y)))
		_check(highest < 0.0, "%s: no terrain comes up through the floor" % b["name"], "%.3f m" % highest)


func _check(ok: bool, what: String, found: String) -> void:
	if not ok:
		_fails += 1
	print("  ok: %s" % what if ok else "[FAIL] %s: %s" % [what, found])
