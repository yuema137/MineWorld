extends SceneTree

## The wall beside an opened closed door stays solid to the camera and the pointing ray (#973), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/shell_door_walls_check.gd
##
## Each world of WORLDS is drawn from its depiction, and its street's recorded observation
## (`tests/fixtures/observations/layout/`) binds its closed doors to the places behind them (`SliceShellDoors`).
## At every such door, every STEP_M along the façade up to BESIDE_M to each side, two queries go straight at the
## façade: the pointing ray (`SliceTargeting.RAY_MASK`) at each height of HEIGHTS, and the camera's sphere
## (`CameraRig.PROBE_RADIUS`, `Build.CAMERA_MASK`) at the middle one. They are taken before the door is opened,
## once it is a passage, once the shell behind it is drawn too, and after `forget`:
##
## 1. Beside the passage (`SliceClientBodies.DOOR_GAP` wide) a query that the façade stopped before is stopped
##    at the same place. Once the room is drawn, the solid mass that stood in it is gone (3D-UP R-1): a query
##    through a window, which only that mass stopped, must still be stopped, no deeper than the room's inner
##    face (#976).
## 2. In the passage no art stops one on its way from the sill to the door's in-point; and once the room is
##    drawn, no art collider stands in the passage or in the room.
## 3. After `forget` every query is stopped where it was at first, and no box is left over.
## 4. The same holds for doors opened again in the frame of the `forget`: a restarted world's welcome and first
##    observation can come together.
##
## `SliceShellDoors.rest_of` with two holes: each point of a box lies in exactly one piece, or in a hole and in
## none. Two doors opened at once in one wall leave it solid between and beside them, and both passages open.
##
## The colliders of a drawn room's walls are the walls `SliceShells` draws, lintels too: with a street door near a
## corner the wall round the corner stays whole (#1034), and a room drawn without walls gets none.
##
## Nothing of the house's own art is drawn in such a room, and after `forget` all of it is drawn as at first (#1146).
##
## And in front of each door of the pack's place art stands a drawn step (`Build.STEP_GROUP`), as its builder
## put it there: the group is how the geometry probe tells it from a wall.
##
## What is drawn of the house in a drawn room is gone (#1146). That is judged by the room's own floor, height and edges
## (`SliceShells.interior`), never by the box the cut was made with, and a second time by lines of its own through each
## doorway and through the room, close over the floor too, against the drawn triangles. What a cut leaves of a face keeps
## its picture and its light: `SliceCutMesh` alone, on one triangle.
##
## The same is asked of a house of no bundled world (`_check_made_up_house`): its place, the room's size and the way its
## front looks are its own.
##
## A part that stops with a script error fails the check: each says when it is through.
##
## Prints `[FAIL] …` lines and `shell_door_walls_check: PASS|FAIL`; exits non-zero on a failure.

const WORLDS := ["social-cafe", "market-town"]
const RECORDED := "res://../../tests/fixtures/observations/layout/%s.json"
const STEP_M := 0.1
const BESIDE_M := 6.0
const HEIGHTS := [0.6, 1.2, 1.7]
## Where a query starts, in front of the façade, and how far it goes.
const FROM_M := 1.5
const LONG_M := 3.0
## The same stop, twice, in metres.
const SAME_M := 0.01
## A step stands this close in front of its door's sill.
const STEP_NEAR_M := 0.5
## The cut may reach this far past a room's edge, and leave this much over its floor and under its top.
const RIM_M := 0.03
const SKIN_M := 0.005
## Heights over the room's floor of the lines through it, and how far apart they run.
const LINES_M := [0.01, 0.1, 1.0, 2.0, 2.9]
const APART_M := 0.15
## Lines through a doorway lower than this start behind its sill: before it lies the drawn step.
const STEP_TOP_M := 0.45

var _fails := 0
var _through := 0


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree.
	_run.call_deferred()


func _run() -> void:
	for part: Callable in [_check_rest_of, _check_two_doors, _check_two_doorways, _check_corner_doorway, _check_no_walls, _check_cut]:
		part.call()
	for world in WORLDS:
		await _check_world(world)
	await _check_made_up_house()
	var parts := 7 + WORLDS.size()
	_check(_through == parts, "all %d parts of the check came to their end" % parts, "%d did" % _through)
	print("shell_door_walls_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _check_world(world: String) -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	SliceDoors.rows.clear()
	var depiction := SliceWorlds.open(world) as SliceDataDepiction
	var far := MineWorldFarField.load_for(SlicePack.select().dir, depiction.far_field_key(), "3d")
	_check(far.ok(), "%s: its far field loads" % world, far.refusal_line("check"))
	var drawn := depiction.build(stage, far, true)
	await _settle()
	_check_steps(world, depiction, drawn)
	var recorded: Array = JSON.parse_string(FileAccess.get_file_as_string(RECORDED % world))
	var by_place := {}
	for frame in recorded:
		var o := MineWorldObservation.new(frame)
		by_place[o.place()] = o
	# as `SliceMain` does: what is drawn before anything is added
	depiction.art.assign(drawn.get_children())
	var art := _faces(depiction)
	var layout := SliceLayout.new()
	layout.depiction = depiction
	for place in by_place:
		var alone := SliceLayout.new()
		alone.learn(by_place[place])
		if alone.drawn_as.get(place, "") == SliceLayout.STREET:
			layout.learn(by_place[place])
	var closed: Array = layout.drawn_as.keys().filter(func(p: String) -> bool:
		return layout.drawn_as[p] == SliceLayout.SHELL and layout.doors.get(p, -1) >= 0)
	_check(not closed.is_empty(), "%s has a place behind a closed drawn door" % world, "none")
	var shells := SliceShells.load_pack(SlicePack.select().dir)
	var opener := SliceShellDoors.new()
	var before := {}
	var shapes := _shapes(drawn)
	for place in closed:
		before[place] = _stops(layout.door_of(place))
	opener.observe(layout, shells, drawn)
	await _settle()
	for place in closed:
		_compare("%s, place %s, a passage" % [world, place], layout.door_of(place), before[place], INF)
	for place in closed:
		# as `SliceLink` does: the place's own doorways are learned before it is drawn
		layout.learn(by_place[place])
		shells.observe(by_place[place], layout, drawn)
	opener.observe(layout, shells, drawn)
	await _settle()
	for place in closed:
		_compare("%s, place %s, its room drawn" % [world, place], layout.door_of(place), before[place],
			FROM_M + float(layout.door_of(place)[4]))
	_check_rooms("%s, the rooms drawn" % world, closed, layout, shells, drawn)
	_check_brick(world, closed, layout, shells, art)
	# no frame between: the room's part of each wall is cut again with the passage
	opener.forget()
	opener.observe(layout, shells, drawn)
	await _settle()
	for place in closed:
		_compare("%s, place %s, forgotten and opened in one frame" % [world, place], layout.door_of(place), before[place],
			FROM_M + float(layout.door_of(place)[4]))
	_check_rooms("%s, forgotten and opened in one frame" % world, closed, layout, shells, drawn)
	opener.forget()
	shells.forget()   # as `SliceLink` does with it
	await _settle()
	for place in closed:
		_compare("%s, place %s, forgotten" % [world, place], layout.door_of(place), before[place])
	var now := _faces(depiction)
	_check(now == art, "%s: every mesh of the art is as it was" % world, "not all")
	_check(_shapes(drawn) == shapes, "%s: %d art collision shapes, as many as before the doors opened" % [world, shapes],
		str(_shapes(drawn)))
	stage.queue_free()
	await _settle()
	_through += 1


## No enabled art collider meets a passage or the drawn room behind it.
func _check_rooms(label: String, closed: Array, layout: SliceLayout, shells: SliceShells, drawn: Node3D) -> void:
	var standing := []
	for place in closed:
		var regions: Array[AABB] = [SliceShellDoors.passage(layout.door_of(place)), shells.interior(place)]
		for n in drawn.find_children("*", "CollisionShape3D", true, false):
			var cs := n as CollisionShape3D
			var body := cs.get_parent() as StaticBody3D
			if body != null and not _of_a_room(cs) and body.collision_layer & Build.LAYER_ART != 0 and not cs.disabled \
					and SliceShellDoors.meets(cs.global_transform * cs.shape.get_debug_mesh().get_aabb(), regions):
				standing.append("place %s: %s" % [place, body.name])
	_check(standing.is_empty(), "%s: no art collider in %d passages and rooms" % [label, closed.size()],
		"%d stand there: %s" % [standing.size(), "; ".join(PackedStringArray(standing.slice(0, 3)))])


## A house of no bundled world: a solid mass whose front looks east and a party wall in it, one closed door, and behind the
## door a room of 5.4 by 4.2 m. The brick is in the room before the door opens and gone after.
func _check_made_up_house() -> void:
	var place := "weavers-loft"
	var stage := Node3D.new()
	root.add_child(stage)
	var depiction := SliceDepiction.new()
	var art := {}
	for box: AABB in [AABB(Vector3(5.0, 0.0, -14.0), Vector3(14.0, 9.0, 11.0)), AABB(Vector3(16.3, 0.0, -13.0), Vector3(0.3, 7.0, 9.0))]:
		var piece := MeshInstance3D.new()
		var solid := BoxMesh.new()
		solid.size = box.size
		piece.mesh = solid
		stage.add_child(piece)
		piece.global_position = box.get_center()
		depiction.art.append(piece)
		art[piece] = [piece.mesh, true]
	SliceDoors.rows = [[Vector3(20.0, 0.0, -7.0), PI * 0.5, "a made-up door", "", 1.0, 0.0]]
	var layout := SliceLayout.new()
	layout.depiction = depiction
	layout.drawn_as[place] = SliceLayout.SHELL
	layout.doors[place] = 0
	layout.origins[place] = Vector3(13.6, 0.0, -5.3)
	layout.passages[place] = [{"here": {"x": 5000, "y": 1700}, "to": "the street"}]
	var shells := SliceShells.new()
	shells._draw(stage, layout, place, {"floor": {"min": {"x": 0, "y": 0}, "max": {"x": 5400, "y": 4200}}})
	var room := shells.interior(place).grow(-SKIN_M)
	var standing := func() -> int:
		return art.keys().filter(func(n: MeshInstance3D) -> bool:
			return _triangles(n).any(func(face: Array) -> bool: return _area(_within(face, room)) > 1e-6)).size()
	_check(standing.call() == 1, "a made-up house: its party wall stands in the room at first", "%d pieces do" % standing.call())
	var opener := SliceShellDoors.new()
	opener.observe(layout, shells, stage)
	await _settle()
	_check_brick("a made-up house", [place], layout, shells, art)
	opener.forget()
	_check(standing.call() == 1, "a made-up house: its party wall is back once the world is left", "%d pieces" % standing.call())
	SliceDoors.rows.clear()
	stage.queue_free()
	await _settle()
	_through += 1


## The mesh of every drawn piece of the depiction's art.
func _faces(depiction: SliceDataDepiction) -> Dictionary:
	var out := {}
	for top in depiction.art:
		for n: MeshInstance3D in ([top] if top is MeshInstance3D else []) + top.find_children("*", "MeshInstance3D", true, false):
			out[n] = [n.mesh, n.visible]
	return out


## No face of the house's art is drawn in the room, and what stands outside every room is all still there.
func _check_brick(world: String, closed: Array, layout: SliceLayout, shells: SliceShells, art: Dictionary) -> void:
	for place in closed:
		var room := shells.interior(place)
		room.position.y += SKIN_M
		# the storey above may begin exactly on the room's top
		room.size.y -= SKIN_M * 2.0
		var near: Array = []
		var standing := {}
		for n: MeshInstance3D in art:
			if n.mesh == null or not n.is_visible_in_tree() or not room.intersects(n.global_transform * n.get_aabb()):
				continue
			for face in _triangles(n):
				near.append([n.name, face])
				if _area(_within(face, room)) > 1e-6:
					standing[n.name] = standing.get(n.name, 0) + 1
		_check(standing.is_empty(), "%s, place %s: nothing of the house is drawn in the room" % [world, place],
			"%d pieces are, faces of each: %s" % [standing.size(), str(standing).left(200)])
		_check_lines("%s, place %s" % [world, place], shells.interior(place), layout.door_of(place), near)
		# the way in, as wide as a body, from the sill to a step into the room, over the door step and under the lintel
		var door := layout.door_of(place)
		var sill: Vector3 = door[0]
		var inside: Vector3 = SliceLayout.in_point(door)
		var way := AABB(sill, Vector3.ZERO).expand(inside + (inside - sill))
		way = AABB(way.position + Vector3(-0.25, 0.45, -0.25), Vector3(way.size.x + 0.5, 1.3, way.size.z + 0.5))
		var across := {}
		for n: MeshInstance3D in art:
			if n.mesh == null or not n.is_visible_in_tree() or not way.intersects(n.global_transform * n.get_aabb()):
				continue
			var area := 0.0
			for face in _triangles(n):
				area += _area(_within(face, way))
			if area > 0.01:
				across[n.name] = snappedf(area, 0.01)
		_check(across.is_empty(), "%s, place %s: nothing of the house is drawn across its doorway" % [world, place],
			"%s (m2)" % across)
	var rooms: Array = closed.map(func(p: String) -> AABB:
		var room := shells.interior(p)
		return AABB(room.position - Vector3(RIM_M, 0.0, RIM_M), room.size + Vector3(RIM_M, 0.0, RIM_M) * 2.0))
	var outside := func(face: Array) -> float:
		return _area(PackedVector3Array(face)) - rooms.reduce(func(sum: float, room: AABB) -> float: return sum + _area(_within(face, room)), 0.0)
	var wrong := []
	for n: MeshInstance3D in art:
		if n.mesh == art[n][0] or art[n][0] == null:
			continue
		var before := 0.0
		var after := 0.0
		for face in _triangles(n):
			after += outside.call(face)
		var whole := MeshInstance3D.new()
		whole.mesh = art[n][0]
		for face in _triangles(whole):
			before += outside.call(face.map(func(p: Vector3) -> Vector3: return n.global_transform * p))
		whole.free()
		if absf(before - after) > 0.001 * maxf(before, 1.0):
			wrong.append("%s: %.2f m2, before %.2f" % [n.name, after, before])
	_check(wrong.is_empty(), "%s: outside the rooms the cut pieces are as large as before" % world, "; ".join(PackedStringArray(wrong)))


## Straight lines through the room from wall to wall, and from a metre out in the street through its doorway: none meets a face of `near`,
## the house's faces around the room.
func _check_lines(label: String, room: AABB, door: Array, near: Array) -> void:
	var lines := []
	for up: float in LINES_M:
		for axis in [Vector3.AXIS_X, Vector3.AXIS_Z]:
			var side := Vector3.AXIS_Z if axis == Vector3.AXIS_X else Vector3.AXIS_X
			for k in range(1, int(room.size[side] / APART_M)):
				var from := room.position + Vector3(0.0, up, 0.0)
				from[side] += k * APART_M
				var to := from
				to[axis] += room.size[axis]
				lines.append([from, to])
	var across := lines.size()
	var out := _outward(door)
	var along := Vector3(out.z, 0.0, -out.x)
	for i in range(-4, 5):
		for j in 20:
			var at: Vector3 = (door[0] as Vector3) + along * (i * 0.1)
			var up := 0.01 + j * 0.1
			at.y = room.position.y + up
			lines.append([at + out * (1.0 if up > STEP_TOP_M else -SAME_M), at - out * (float(door[4]) + 2.0)])
	var met := {}
	for line in lines:
		for entry in near:
			var face: Array = entry[1]
			if Geometry3D.segment_intersects_triangle(line[0], line[1], face[0], face[1], face[2]) != null:
				met[entry[0]] = met.get(entry[0], 0) + 1
	_check(met.is_empty(), "%s: %d lines through the room and %d through its doorway meet nothing of the house (%d faces near)"
		% [label, across, lines.size() - across, near.size()], "met, by piece: %s" % met)


## One triangle, turned and moved, with a box cut out of its middle: at each corner of what is left, the picture's point
## and the light's direction are those the whole triangle had there.
func _check_cut() -> void:
	var corners := PackedVector3Array([Vector3(-2.0, 0.0, 0.0), Vector3(2.0, 0.0, 0.0), Vector3(0.0, 3.0, 0.0)])
	var normals := PackedVector3Array([Vector3(-0.6, 0.0, 0.8), Vector3(0.6, 0.0, 0.8), Vector3(0.0, 0.6, 0.8)])
	var picture := PackedVector2Array([Vector2(0.0, 1.0), Vector2(3.0, 0.5), Vector2(1.0, -2.0)])
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = corners
	arrays[Mesh.ARRAY_NORMAL] = normals
	arrays[Mesh.ARRAY_TEX_UV] = picture
	var whole := ArrayMesh.new()
	whole.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	var at := Transform3D(Basis(Vector3.UP, 0.7), Vector3(5.0, 1.0, -3.0))
	var hole := AABB(at * Vector3(0.0, 1.0, 0.0), Vector3.ZERO).grow(0.4)
	var rest := SliceCutMesh.without(whole, at, hole)
	var left := rest.surface_get_arrays(0) if rest != null else arrays
	var points: PackedVector3Array = left[Mesh.ARRAY_VERTEX]
	var wrong := []
	for k in points.size():
		var share := Geometry3D.get_triangle_barycentric_coords(points[k], corners[0], corners[1], corners[2])
		var uv := picture[0] * share.x + picture[1] * share.y + picture[2] * share.z
		var normal := (normals[0] * share.x + normals[1] * share.y + normals[2] * share.z).normalized()
		if uv.distance_to(left[Mesh.ARRAY_TEX_UV][k]) > 0.001 or normal.distance_to(left[Mesh.ARRAY_NORMAL][k]) > 0.01:
			wrong.append(points[k])
	_check(rest != null and points.size() > 3 and wrong.is_empty(),
		"a cut triangle keeps its picture and its light at all %d corners" % points.size(), "wrong at %s" % [wrong.slice(0, 3)])
	_through += 1


static func _triangles(n: MeshInstance3D) -> Array:
	var points := n.mesh.get_faces()
	var at := n.global_transform if n.is_inside_tree() else Transform3D.IDENTITY
	return range(0, points.size(), 3).map(func(i: int) -> Array: return [at * points[i], at * points[i + 1], at * points[i + 2]])


## What of `face` lies in `room`: its corners, cut by the room's six sides; fewer than three when nothing does.
static func _within(face: Array, room: AABB) -> PackedVector3Array:
	var left := PackedVector3Array(face)
	for side: Plane in [Plane(Vector3.LEFT, -room.position.x), Plane(Vector3.RIGHT, room.end.x), Plane(Vector3.DOWN, -room.position.y),
			Plane(Vector3.UP, room.end.y), Plane(Vector3.FORWARD, -room.position.z), Plane(Vector3.BACK, room.end.z)]:
		if left.size() >= 3:
			left = Geometry3D.clip_polygon(left, side)
	return left


static func _area(points: PackedVector3Array) -> float:
	var out := 0.0
	for k in range(1, points.size() - 1):
		out += (points[k] - points[0]).cross(points[k + 1] - points[0]).length() * 0.5
	return out


## Every door of the place art has a drawn step in front of its sill.
func _check_steps(world: String, depiction: SliceDataDepiction, drawn: Node3D) -> void:
	var steps := get_nodes_in_group(Build.STEP_GROUP).filter(func(n: Node) -> bool: return drawn.is_ancestor_of(n))
	var without := []
	var doors := 0
	for m in depiction.models.placed:
		for e in (m["entrances"] as Dictionary).values():
			doors += 1
			var at: Vector3 = (e as Node3D).global_position
			if not steps.any(func(n: Node3D) -> bool:
				return Vector2(n.global_position.x - at.x, n.global_position.z - at.z).length() < STEP_NEAR_M):
				without.append(str((e as Node3D).get_path()))
	_check(without.is_empty(), "%s: %d drawn steps, one before each of its %d doors" % [world, steps.size(),
		doors], "none before %s" % [without])


static func _outward(door: Array) -> Vector3:
	return Vector3(sin(float(door[1])), 0.0, cos(float(door[1])))


## How far each query at `door` goes before something stops it (INF: nothing does), by [offset, height].
func _stops(door: Array) -> Dictionary:
	var out := {}
	var normal := _outward(door)
	var along := Vector3(normal.z, 0.0, -normal.x)
	var space := root.get_world_3d().direct_space_state
	for i in range(-roundi(BESIDE_M / STEP_M), roundi(BESIDE_M / STEP_M) + 1):
		var at := i * STEP_M
		for h in HEIGHTS:
			var from: Vector3 = (door[0] as Vector3) + along * at + normal * FROM_M + Vector3(0.0, h, 0.0)
			var ray := PhysicsRayQueryParameters3D.create(from, from - normal * LONG_M, SliceTargeting.RAY_MASK)
			var hit := space.intersect_ray(ray)
			out[["the pointing ray", at, h]] = INF if hit.is_empty() else from.distance_to(hit["position"])
		var ball := PhysicsShapeQueryParameters3D.new()
		var sphere := SphereShape3D.new()
		sphere.radius = CameraRig.PROBE_RADIUS
		ball.shape = sphere
		ball.transform = Transform3D(Basis.IDENTITY, (door[0] as Vector3) + along * at + normal * FROM_M
			+ Vector3(0.0, HEIGHTS[1], 0.0))
		ball.motion = -normal * LONG_M
		ball.collision_mask = Build.CAMERA_MASK
		var safe := space.cast_motion(ball)
		out[["the camera", at, HEIGHTS[1]]] = INF if safe.is_empty() or safe[0] >= 1.0 else LONG_M * safe[0]
	return out


## The queries now against those `before`: all of them, or, with `facade_m`, those beside the passage. One that
## went as deep as `facade_m`, through a window, need only be stopped no deeper than before.
func _compare(label: String, door: Array, before: Dictionary, facade_m := -1.0) -> void:
	var now := _stops(door)
	var half := SliceClientBodies.DOOR_GAP * 0.5
	var inner := FROM_M + _outward(door).dot((door[0] as Vector3) - SliceLayout.in_point(door))
	var changed := []
	var blocked := []
	var beside := 0
	for query in now:
		var width := CameraRig.PROBE_RADIUS if query[0] == "the camera" else 0.0
		if facade_m < 0.0 or absf(query[1]) > half + width + SAME_M:
			beside += 1
			var same: bool = now[query] == before[query] or absf(now[query] - before[query]) <= SAME_M
			if facade_m >= 0.0 and before[query] >= facade_m - width - SAME_M:
				same = now[query] <= before[query] + SAME_M
			if not same:
				changed.append("%s %.1f m from the door, %.1f m up: stopped after %.2f m, before %.2f m"
					% [query[0], query[1], query[2], now[query], before[query]])
		elif absf(query[1]) < half - width - SAME_M and now[query] < inner - width - SAME_M \
				and now[query] > FROM_M - width - SAME_M:
			blocked.append("%s %.1f m from its middle, %.1f m up, after %.2f m" % [query[0], query[1], query[2], now[query]])
	_check(changed.is_empty(), "%s: %d queries %sare stopped as before" % [label, beside,
		"beside the passage " if facade_m >= 0.0 else ""],
		"%d are not: %s" % [changed.size(), "; ".join(PackedStringArray(changed.slice(0, 3)))])
	if facade_m < 0.0:
		return
	_check(blocked.is_empty(), "%s: nothing stands in the passage" % label, "%d queries are stopped: %s"
		% [blocked.size(), "; ".join(PackedStringArray(blocked.slice(0, 3)))])


## A wall ten metres long and three high, and the mass behind it, less a passage and the room it leads to, which
## overlap; and the same less two passages apart. Points off every face, 0.1 m apart.
func _check_rest_of() -> void:
	var box := AABB(Vector3(-5.0, 0.0, -2.0), Vector3(10.0, 3.0, 2.0))
	var passage := AABB(Vector3(-1.0, 0.0, -0.8), Vector3(2.0, 2.5, 0.8))
	var cases := {
		"a passage and its room": [passage, AABB(Vector3(-2.0, 0.0, -2.0), Vector3(5.0, 2.7, 1.6))],
		"two passages": [passage, AABB(Vector3(2.5, 0.0, -0.8), Vector3(2.0, 2.5, 0.8))],
	}
	for name in cases:
		var holes: Array[AABB] = []
		holes.assign(cases[name])
		var pieces := SliceShellDoors.rest_of(box, holes)
		var wrong := []
		var points := 0
		for x in 100:
			for y in 30:
				for z in 20:
					var p := box.position + Vector3(x + 0.5, y + 0.5, z + 0.5) * 0.1
					var inside := pieces.filter(func(b: AABB) -> bool: return b.has_point(p)).size()
					var want := 0 if holes.any(func(h: AABB) -> bool: return h.has_point(p)) else 1
					points += 1
					if inside != want:
						wrong.append("%s in %d pieces, not %d" % [p, inside, want])
		_check(wrong.is_empty(), "a box less %s: %d points, each in one piece or in a hole" % [name, points],
			"%d are not: %s" % [wrong.size(), "; ".join(PackedStringArray(wrong.slice(0, 3)))])
	_through += 1


func _check_two_doors() -> void:
	var wall := AABB(Vector3(-5.0, 0.0, -0.3), Vector3(10.0, 3.0, 0.3))
	var doors: Array[AABB] = [AABB(Vector3(-3.0, 0.0, -0.3), Vector3(2.0, 2.5, 0.3)),
		AABB(Vector3(1.0, 0.0, -0.3), Vector3(2.0, 2.5, 0.3))]
	var stage := Node3D.new()
	root.add_child(stage)
	Build.box_blocker(stage, wall.get_center(), wall.size)
	var opener := SliceShellDoors.new()
	for door in doors:
		opener._switch_off(stage, [door] as Array[AABB], 0.0)
	var volume := 0.0
	var clear := true
	for n in stage.find_children("*", "CollisionShape3D", true, false):
		var cs := n as CollisionShape3D
		if not cs.disabled:
			var size := (cs.shape as BoxShape3D).size
			volume += size.x * size.y * size.z
			clear = clear and not SliceShellDoors.meets(cs.global_transform * AABB(-size * 0.5, size), doors)
	var want := wall.get_volume() - doors[0].get_volume() - doors[1].get_volume()
	_check(clear and absf(volume - want) < 1e-3, "two doors opened at once in one wall leave the rest of it, %.2f m3" % want,
		"%.2f m3, the passages %s" % [volume, "open" if clear else "not open"])
	stage.queue_free()
	_through += 1


## A drawn room of eight metres by six with its street door in the south and a second doorway in the east.
func _check_two_doorways() -> void:
	_check_walls("two doorways", [{"x": 2000, "y": 400}, {"x": 7600, "y": 3000}])


## The same room with its one door 0.7 m from the south-west corner: the west wall stays whole.
func _check_corner_doorway() -> void:
	_check_walls("a doorway 0.7 m from a corner", [{"x": 700, "y": 400}])


## A drawn room of eight metres by six with doorways `here`: at every point of a grid through its walls a wall is drawn and
## stops the camera, except in a doorway below its lintel, and nothing does anywhere else.
func _check_walls(label: String, here: Array) -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	var shells := SliceShells.new()
	var style := shells.style_for([])
	shells.build(stage, {"floor": {"min": {"x": 0, "y": 0}, "max": {"x": 8000, "y": 6000}}},
		here.map(func(p: Dictionary) -> Dictionary: return {"here": p}), Vector3.ZERO, style)
	var room := Rect2(0.0, 0.0, 8.0, 6.0)
	var drawn := _boxes(stage, "MeshInstance3D")
	var stops := _boxes(stage, "CollisionShape3D")
	var half := float(style["opening"]["width_m"]) * 0.5
	for up: float in [1.0, float(style["opening"]["height_m"]) + 0.3]:
		var wrong := []
		var standing := 0
		for x in 84:
			for y in 64:
				var p := Vector2(-0.2 + (x + 0.5) * 0.1, -0.2 + (y + 0.5) * 0.1)
				var wall := room.grow(SliceClientBodies.WALL_THICKNESS).has_point(p) and not room.has_point(p)
				for d: Dictionary in here:
					var at := Vector2(d["x"], d["y"]) / 1000.0
					# the first doorway of each case is in the south wall, the other in the east
					if up < float(style["opening"]["height_m"]) and (p.y < 0.0 and absf(p.x - at.x) < half if d == here[0]
							else p.x > room.end.x and absf(p.y - at.y) < half):
						wall = false
				standing += 1 if wall else 0
				var q := Vector3(p.x, up, -p.y)
				for kind: Array in [["drawn", drawn], ["stopping", stops]]:
					if wall != kind[1].any(func(b: AABB) -> bool: return b.has_point(q)):
						wrong.append("%s: %s wall %s" % [q, "no" if wall else "a", kind[0]])
		_check(standing > 0 and wrong.is_empty(), "%s, %.1f m up: a wall drawn and stopping at each of %d points, and nowhere else"
			% [label, up, standing], "%d are wrong: %s" % [wrong.size(), "; ".join(PackedStringArray(wrong.slice(0, 3)))])
	stage.queue_free()
	_through += 1


## A place whose style draws no walls gets no colliders for them.
func _check_no_walls() -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	var shells := SliceShells.new()
	shells.file = {"default": {"wall": null}}
	shells.build(stage, {"floor": {"min": {"x": 0, "y": 0}, "max": {"x": 8000, "y": 6000}}}, [], Vector3.ZERO, shells.style_for([]))
	var stops := _shapes(stage)
	_check(stops == 0, "a place drawn without walls gets no colliders for them", "%d" % stops)
	stage.queue_free()
	_through += 1


## The scene boxes of the nodes of `kind` under `top`.
func _boxes(top: Node3D, kind: String) -> Array:
	return top.find_children("*", kind, true, false).map(func(n: Node) -> AABB:
		var bounds: AABB = (n as CollisionShape3D).shape.get_debug_mesh().get_aabb() if n is CollisionShape3D \
			else (n as MeshInstance3D).get_aabb()
		return (n as Node3D).global_transform * bounds)


func _shapes(drawn: Node3D) -> int:
	return drawn.find_children("*", "CollisionShape3D", true, false).filter(func(cs: Node) -> bool:
		return not _of_a_room(cs) and cs.get_parent() is StaticBody3D and (cs.get_parent() as StaticBody3D).collision_layer == Build.LAYER_ART
		).size()


## Whether `n` belongs to a plainly drawn room, not to the houses' art.
func _of_a_room(n: Node) -> bool:
	while n != null and n.name != SliceShells.NODE_NAME:
		n = n.get_parent()
	return n != null


func _settle() -> void:
	for i in 3:
		await physics_frame


func _check(ok: bool, what: String, else_what: String) -> void:
	if ok:
		print("  ok: %s" % what)
	else:
		_fails += 1
		print("[FAIL] %s: %s" % [what, else_what])
