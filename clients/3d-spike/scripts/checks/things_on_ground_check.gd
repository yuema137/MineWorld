extends SceneTree

## What Lakeside draws stands on the ground drawn under it (#1149), and in every world the floor that is drawn is the
## ground feet stand on (#1009), headless:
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
## In every world of WORLDS, where a body can stand (each place's floor but its solids, a point every STEP_M), the
## drawn floor and the ground are one surface (#1009). The drawn meshes are measured, not their colliders. A piece
## counts when it is at least a foot's length wide both ways (SPAN):
##   a drawn floor lying FLOOR_M to STEP_UP_M above the ground: feet sink into it;
##   ground with nothing drawn within FLOOR_M under it: feet stand on air.
## What is drawn higher than STEP_UP_M is no floor but a thing in the way, and the geometry probe's matter.
##
## Prints `[FAIL] …` lines and `things_on_ground_check: PASS|FAIL`; exits non-zero on a failure.

const WORLD := "lakeside"
const WORLDS := [WORLD, "social-cafe", "market-town", "commute-town", "bodies-yard"]
## The far field of a world the pack has none for (a world of the tests): its plain ground is drawn from this one's.
const PLAIN_FAR_FIELD := "bodies-yard"
const RECORDED := "res://../../tests/fixtures/observations/layout/%s.json"
const AIR_M := 0.03
const SUNK_M := 0.15
## In a room, and between a drawn floor and the ground.
const FLOOR_M := 0.003
## The highest a floor may be drawn above the ground and still be one: twice a kerb.
const STEP_UP_M := 0.3
const STEP_M := 0.1
## A piece of floor holds a square of this many points each way: 0.3 m, a foot's length. Its neighbouring points
## differ by no more than LEVEL_M.
const SPAN := 3
const LEVEL_M := 0.02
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
	for world: String in WORLDS:
		var made := await _draw(world)
		_floors_are_ground(world, made)
		if world == WORLD:
			_things_stand(made)
		(made["stage"] as Node3D).free()
	print("things_on_ground_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


## Draws `world` as the running client does: its depiction (or plain ground), its places and its furnishings.
func _draw(world: String) -> Dictionary:
	var stage := Node3D.new()
	root.add_child(stage)
	var depiction := SliceWorlds.open(world)
	var pack: String = SlicePack.select().dir
	var far := MineWorldFarField.load_for(pack, depiction.far_field_key(), "3d")
	if not far.ok():
		far = MineWorldFarField.load_for(pack, PLAIN_FAR_FIELD, "3d")
	var drawn := depiction.build(stage, far, true)
	var layout := SliceLayout.new()
	layout.depiction = depiction
	var seen: Array[MineWorldObservation] = []
	for frame in JSON.parse_string(FileAccess.get_file_as_string(RECORDED % world)):
		seen.append(MineWorldObservation.new(frame))
	# A place is drawn once a neighbour's passage has told where it lies, so the list is gone through until
	# nothing new can come.
	for i in seen.size():
		for o in seen:
			layout.learn(o)
	var shells := SliceShells.load_pack(pack)
	var furnishings := SliceFurnishings.load_pack(pack)
	for o in seen:
		shells.observe(o, layout, drawn)
		furnishings.observe(o, layout, drawn)
	for i in 3:
		await physics_frame
	return {"stage": stage, "depiction": depiction, "drawn": drawn, "layout": layout, "seen": seen,
		"furnishings": furnishings}


func _things_stand(made: Dictionary) -> void:
	var layout: SliceLayout = made["layout"]
	var seen: Array[MineWorldObservation] = made["seen"]
	var furnishings: SliceFurnishings = made["furnishings"]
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
	_rooms(made["depiction"])
	_check(_boulders == 3, "the shore's three boulders were measured", str(_boulders))
	var scattered := 0
	for thing in (made["drawn"] as Node3D).find_child("Scatter", true, false).get_children():
		if thing is MeshInstance3D:
			scattered += 1
			_stands("scattered boulder %d" % scattered, thing, INF)
	_check(scattered > 0, "scattered boulders were measured", "none")


# --- the drawn floor and the ground -------------------------------------------------------------------------------

## The points of one place's floor a body can stand on, and what is drawn there.
class Ground:
	var place := ""
	## The corner with the least x and z, its height the place's floor.
	var corner := Vector3.ZERO
	var nx := 0
	var nz := 0
	## At each point: the ground's height, NAN in a solid, -INF where there is none.
	var ground := PackedFloat32Array()
	## The lowest drawn surface more than FLOOR_M above the ground (INF: none up to STEP_UP_M), and its mesh.
	var over := PackedFloat32Array()
	var mesh_over: Array[String] = []
	## The highest drawn surface that is not over it (-INF: none).
	var under := PackedFloat32Array()

	func at(k: int) -> Vector2:
		@warning_ignore("integer_division")
		return Vector2(corner.x + (k / nz + 0.5) * STEP_M, corner.z + (k % nz + 0.5) * STEP_M)


func _floors_are_ground(world: String, made: Dictionary) -> void:
	var places := _grounds(made)
	var layout: SliceLayout = made["layout"]
	if places.is_empty():
		# a world whose places have no shape has no floor to draw: its people stand on the plain ground
		_check(layout.passages.keys().all(func(p: String) -> bool: return layout.drawn_as.get(p, "") == SliceLayout.SHELL)
			and made["depiction"] is SlicePlainDepiction, "%s: only its plain ground is drawn" % world, "no floor was measured")
		return
	for mesh: MeshInstance3D in (made["stage"] as Node3D).find_children("*", "MeshInstance3D", true, false):
		if mesh.mesh != null and mesh.is_visible_in_tree():
			_lay(mesh, String((made["stage"] as Node3D).get_path_to(mesh)), places)
	for g: Ground in places:
		var what := "%s, place %s %s" % [world, g.place, layout.tags.get(g.place, [])]
		var bare := PackedFloat32Array()
		var points := 0
		for k in g.ground.size():
			var on := g.ground[k]
			points += int(not is_nan(on))
			g.over[k] = g.over[k] - on if g.over[k] < INF else NAN
			# nothing at the ground's height, and no floor over it
			bare.append(NAN if is_nan(on) or not is_nan(g.over[k]) or (on > -INF and g.under[k] >= on - FLOOR_M)
				else maxf(g.under[k] - on, -BELOW_M) if on > -INF else -BELOW_M)
		_check(points > 0, "%s: %d points measured" % [what, points], "none")
		_none(what, "the drawn floor is ground", g, g.over)
		_none(what, "on the ground a floor is drawn", g, bare)


## No piece of `off` (at each point a height off the ground, NAN where nothing is wrong) is a floor's size.
func _none(what: String, right: String, g: Ground, off: PackedFloat32Array) -> void:
	var found := []
	var done := PackedByteArray()
	done.resize(off.size())
	for first in off.size():
		if done[first] or is_nan(off[first]):
			continue
		done[first] = 1
		var piece := {first: true}
		var next := [first]
		while not next.is_empty():
			var k: int = next.pop_back()
			@warning_ignore("integer_division")
			var i := k / g.nz
			var j := k % g.nz
			for n: int in [k - g.nz if i > 0 else -1, k + g.nz if i < g.nx - 1 else -1, k - 1 if j > 0 else -1,
					k + 1 if j < g.nz - 1 else -1]:
				if n >= 0 and not done[n] and not is_nan(off[n]) and absf(off[n] - off[k]) <= LEVEL_M:
					done[n] = 1
					piece[n] = true
					next.append(n)
		if piece.size() >= SPAN * SPAN and _wide(piece, g.nz):
			found.append(_told(piece, g, off))
	_check(found.is_empty(), "%s: %s" % [what, right], "; ".join(found))


## Whether `piece` holds a square of SPAN points each way.
func _wide(piece: Dictionary, nz: int) -> bool:
	for k: int in piece:
		if k % nz > nz - SPAN:
			continue
		var whole := true
		for i in SPAN:
			for j in SPAN:
				whole = whole and piece.has(k + i * nz + j)
		if whole:
			return true
	return false


func _told(piece: Dictionary, g: Ground, off: PackedFloat32Array) -> String:
	var low := INF
	var high := -INF
	var meshes := {}
	for k: int in piece:
		low = minf(low, off[k])
		high = maxf(high, off[k])
		if g.mesh_over[k] != "":
			meshes[g.mesh_over[k]] = true
	return "%.2f m2 about %s, %.1f to %.1f mm %s" % [piece.size() * STEP_M * STEP_M,
		g.at(piece.keys()[piece.size() >> 1]), low * 1000.0, high * 1000.0, ", ".join(meshes.keys().slice(0, 4))]


## Every place's points, with the height of the ground there: the first collider of `Build.LAYER_WORLD` from
## STEP_UP_M above where a body stands.
func _grounds(made: Dictionary) -> Array[Ground]:
	var layout: SliceLayout = made["layout"]
	var depiction: SliceDepiction = made["depiction"]
	var space := root.get_world_3d().direct_space_state
	var out: Array[Ground] = []
	for o: MineWorldObservation in made["seen"]:
		var place := o.place()
		var shape: Variant = o.component_value(place, "place-shape")
		if typeof(shape) != TYPE_DICTIONARY or out.any(func(g: Ground) -> bool: return g.place == place):
			continue
		var box := _scene_box(layout, place, shape["floor"])
		var g := Ground.new()
		g.place = place
		g.corner = box.position
		g.nx = int(box.size.x / STEP_M)
		g.nz = int(box.size.z / STEP_M)
		g.ground.resize(g.nx * g.nz)
		g.over.resize(g.ground.size())
		g.over.fill(INF)
		g.under.resize(g.ground.size())
		g.under.fill(-INF)
		g.mesh_over.resize(g.ground.size())
		var solids: Array = shape.get("solids", []).map(func(s: Dictionary) -> Rect2:
			var over := _scene_box(layout, place, s)
			return Rect2(over.position.x, over.position.z, over.size.x, over.size.z))
		for k in g.ground.size():
			var p := g.at(k)
			if solids.any(func(s: Rect2) -> bool: return s.has_point(p)):
				g.ground[k] = NAN
				continue
			var stands := depiction.terrain_under(p.x, p.y)
			if is_nan(stands):
				stands = g.corner.y
			var hit := space.intersect_ray(PhysicsRayQueryParameters3D.create(Vector3(p.x, stands + STEP_UP_M, p.y),
				Vector3(p.x, stands - BELOW_M, p.y), Build.LAYER_WORLD))
			g.ground[k] = -INF if hit.is_empty() else (hit["position"] as Vector3).y
		out.append(g)
	return out


func _scene_box(layout: SliceLayout, place: String, rect: Dictionary) -> AABB:
	return AABB(layout.to_scene(place, rect["min"]), Vector3.ZERO).expand(layout.to_scene(place, rect["max"]))


## Enters every face of `mesh` that looks up into the points it covers.
func _lay(mesh: MeshInstance3D, path: String, places: Array[Ground]) -> void:
	var bounds := mesh.global_transform * mesh.get_aabb()
	for g in places:
		if not bounds.intersects(AABB(g.corner - Vector3(0.0, BELOW_M, 0.0),
				Vector3(g.nx * STEP_M, BELOW_M * 2.0, g.nz * STEP_M))):
			continue
		var faces := mesh.global_transform * mesh.mesh.get_faces()
		for f in range(0, faces.size(), 3):
			var a := faces[f]
			var b := faces[f + 1]
			var c := faces[f + 2]
			var up := (c - a).cross(b - a)
			if up.y <= 0.7 * up.length():
				continue
			for i in range(maxi(0, ceili((minf(a.x, minf(b.x, c.x)) - g.corner.x) / STEP_M - 0.5)),
					mini(g.nx, floori((maxf(a.x, maxf(b.x, c.x)) - g.corner.x) / STEP_M - 0.5) + 1)):
				for j in range(maxi(0, ceili((minf(a.z, minf(b.z, c.z)) - g.corner.z) / STEP_M - 0.5)),
						mini(g.nz, floori((maxf(a.z, maxf(b.z, c.z)) - g.corner.z) / STEP_M - 0.5) + 1)):
					_enter(g, i * g.nz + j, a, b, c, up.y, path)


## Enters the face a, b, c, whose doubled area seen from above is `area`, at point `k` when it covers it.
func _enter(g: Ground, k: int, a: Vector3, b: Vector3, c: Vector3, area: float, path: String) -> void:
	var on := g.ground[k]
	if is_nan(on):
		return
	var p := g.at(k)
	var u := ((p.x - c.x) * (b.z - c.z) - (p.y - c.z) * (b.x - c.x)) / area
	var v := ((p.x - a.x) * (c.z - a.z) - (p.y - a.z) * (c.x - a.x)) / area
	if u < -0.0001 or v < -0.0001 or u + v > 1.0001:
		return
	var y := u * a.y + v * b.y + (1.0 - u - v) * c.y
	if y > on + FLOOR_M:
		if y <= on + STEP_UP_M and y < g.over[k]:
			g.over[k] = y
			g.mesh_over[k] = path
	else:
		g.under[k] = maxf(g.under[k], y)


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
