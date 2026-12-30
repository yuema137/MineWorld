extends SceneTree

## Ceilings and lamps of plainly drawn rooms (#1150, #1152; `PRESENTATION.md` §6), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/shell_ceiling_check.gd [-- --world=<one recorded world>]
##
## 1. **Every recorded world**, with the selected pack and every other 3D pack beside it (`_packs`). A room whose style asks
##    for a ceiling is covered at GRID by GRID points, at one height, as its style and its solids say; every other plainly drawn place is open to the sky. Nothing the world discloses stands through
##    a ceiling, and a body that jumps does not reach it. A level ray from the middle of a room ends at a wall or leaves through
##    a doorway; the rear camera of a body there, at every pitch, is never above the ceiling, and its
##    boom never at its shortest, where the body fills the view. No part of a house is in the ceiling, and from inside a
##    place without one nobody looks up into a hollow house.
## 2. **Lamps** are as many as §6 says, hang in no solid, and burn while their light can be seen and no longer: they go out after
##    the pack's `linger_s` and `fade_s`, with the room's probe, and come back as they were.
## 3. **The lamp behind a closed shop's window**, or any other indoors without a shadow, reaches into no plainly drawn room.
## 4. **A made-up world** of three places -- a room behind a house front, a hall, an open court -- whose tags, sizes and pack are
##    its own. A height, a thickness or a number of lamps that stands in the code instead of the pack fails here.
## 5. **Closing from below** (`SliceCutMesh`): a body cut over a hole is closed there, with its cavities open.
##
## Prints `[FAIL] …` lines and `shell_ceiling_check: PASS|FAIL`; exits non-zero on a failure.

const GRID := 20
const SAME_M := 0.01
const RAYS := 72
## A body's height and how high it jumps, in metres.
const JUMP_TOP_M := 1.77 + 0.45
## One physics tick, in seconds.
const TICK := 1.0 / 60.0
## How long the made-up lamps take to go, and stay on unseen: not what a pack gets that leaves them out.
const FADE_S := 0.25
const LINGER_S := 0.4
const MADE_UP := {
	"format": 1,
	"materials": {"reed": {"colour": [0.5, 0.45, 0.3], "roughness": 0.9}},
	"default": {"wall": {"material": "reed", "height_m": 3.4}},
	"tags": {
		"guildroom": {"ceiling": {"material": "reed", "height_m": 4.2, "thick_m": 0.2},
			"lamps": {"spacing_m": 3.0, "at_most": 3, "colour": "#a0c0ff", "energy": 1.3, "range_m": 7.0,
				"fade_s": FADE_S, "linger_s": LINGER_S}},
		"unroofed": {"ceiling": null, "lamps": null},
	},
}

var _fails := 0
var _through := 0
var _rooms := 0


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree.
	_run.call_deferred()


func _run() -> void:
	_check_lid()
	_check_window_lamp()
	_check_lamp_places()
	_check_refused()
	await _check_made_up()
	var worlds := Array(RecordedWorld.all())
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--world="):
			worlds = [a.trim_prefix("--world=")]
	var packs := _packs()
	for pack in packs:
		SlicePack.current = pack
		for world in worlds:
			await _check_world(world)
	var parts := 5 + worlds.size() * packs.size()
	_check(_through == parts, "all %d parts of the check came to their end" % parts, "%d did" % _through)
	_check(_rooms > 0, "%d rooms with a ceiling were looked at" % _rooms, "none")
	print("shell_ceiling_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


## The selected pack and the 3D packs in the folders beside it that draw plain rooms.
func _packs() -> Array[SlicePack]:
	var mine := SlicePack.select()
	var out: Array[SlicePack] = [mine]
	var shelf := mine.dir.get_base_dir().get_base_dir()
	for folder in DirAccess.get_directories_at(shelf):
		var other := SlicePack.open(shelf.path_join(folder).path_join(mine.dir.get_file()))
		if other.dir != mine.dir and other.ok() and FileAccess.file_exists(other.dir.path_join(SliceShells.BINDING_FILE)):
			out.append(other)
	return out


func _check_world(world: String) -> void:
	var pack := SlicePack.current.dir.get_base_dir().get_file()
	var w := RecordedWorld.draw(world, root, RecordedWorld.PLAIN_FAR_FIELD)
	await _settle()
	w.open_doors()
	await _settle()
	var rig := CameraRig.new()
	w.stage.add_child(rig)
	rig.apply_mode(CameraRig.Mode.THIRD_REAR)
	for place: String in w.shells._built:
		_check_place("%s, %s, place %s" % [pack, world, place], w.shells, place, w.drawn)
		if w.shells.has_ceiling(place):
			_check_camera("%s, %s, place %s" % [pack, world, place], w.shells, place, rig)
		else:
			_check_no_hollow("%s, %s, place %s" % [pack, world, place], w.shells.interior(place), w.depiction.art)
	_check_windows("%s, %s" % [pack, world], w)
	w.stage.queue_free()
	await _settle()
	_through += 1


## The ceiling of `place`, or its sky, and its lamps.
func _check_place(label: String, shells: SliceShells, place: String, drawn: Node3D) -> void:
	var shape: Dictionary = shells._built[place][0]
	var style: Dictionary = shells._built[place][2]
	var room := shells.interior(place)
	var node: Node3D = shells.nodes[place]
	var lids: Array[AABB] = []
	for mi: MeshInstance3D in node.find_children("*", "MeshInstance3D", true, false):
		var box := mi.global_transform * mi.get_aabb()
		if mi.get_parent() is SliceShellLamps or box.position.y < room.position.y + 2.2 or box.size.y > 1.0:
			continue
		if box.size.x > room.size.x and box.size.z > room.size.z:
			lids.append(box)
	var lamps := node.find_children("*", "OmniLight3D", true, false)
	if not shells.has_ceiling(place):
		_check(lids.is_empty() and lamps.is_empty(), "%s: open to the sky, without lamps" % label,
			"%d ceilings, %d lamps" % [lids.size(), lamps.size()])
		return
	_rooms += 1
	# the height, computed here from the style and the disclosure alone
	var tall := float((style["ceiling"] as Dictionary).get("height_m", style["wall"]["height_m"]))
	for s: Dictionary in shape.get("solids", []):
		tall = maxf(tall, float(s["height"]) / 1000.0)
	var space := root.get_world_3d().direct_space_state
	var bare := 0
	for x in GRID:
		for z in GRID:
			var p := room.position + Vector3((x + 0.5) / GRID * room.size.x, tall - 0.05, (z + 0.5) / GRID * room.size.z)
			var up := space.intersect_ray(PhysicsRayQueryParameters3D.create(p, p + Vector3.UP * 0.1, Build.LAYER_ART))
			var over := lids.any(func(b: AABB) -> bool: return b.has_point(p + Vector3.UP * (0.05 + SAME_M)))
			if up.is_empty() or absf((up["position"] as Vector3).y - room.position.y - tall) > SAME_M or not over:
				bare += 1
	_check(bare == 0 and lids.size() == 1, "%s: covered at %d points, %.2f m over its floor" % [label, GRID * GRID, tall],
		"%d are not, %d ceilings" % [bare, lids.size()])
	_check(tall > JUMP_TOP_M, "%s: a body that jumps stays under the ceiling" % label, "%.2f m" % tall)
	_check_walls(label, room, node)
	_check_pierced(label, room, tall, shells, drawn)
	if style["lamps"] == null:
		return
	var solids: Array = (shape.get("solids", []) as Array).filter(func(s: Dictionary) -> bool:
		return float(s["height"]) / 1000.0 > tall - 0.4)
	var inside := lamps.filter(func(l: OmniLight3D) -> bool:
		return solids.any(func(s: Dictionary) -> bool:
			var a := SliceShells._at(shells._built[place][1], SliceShells._m(s["min"]))
			var b := SliceShells._at(shells._built[place][1], SliceShells._m(s["max"]))
			return Rect2(minf(a.x, b.x), minf(a.z, b.z), absf(b.x - a.x), absf(b.z - a.z)).has_point(
				Vector2(l.global_position.x, l.global_position.z))))
	var out := lamps.filter(func(l: OmniLight3D) -> bool: return not room.has_point(l.global_position))
	_check(not lamps.is_empty() and lamps.size() <= int(style["lamps"].get("at_most", 8)) and inside.is_empty() and out.is_empty(),
		"%s: %d lamps, all in the room and none in a solid" % [label, lamps.size()], "%d in a solid, %d outside" % [
		inside.size(), out.size()])


## Level rays from the middle of the room end at its walls, which are as thick as `SliceClientBodies` has them (a ray can end
## on the side of a doorway), or leave through a doorway.
func _check_walls(label: String, room: AABB, node: Node3D) -> void:
	var space := root.get_world_3d().direct_space_state
	var doorways: Array = (node.get_node("Lamps") as SliceShellLamps).doorways
	var walled := room.grow(SliceClientBodies.WALL_THICKNESS + SAME_M)
	var away := []
	for up: float in [1.0, 1.6, 2.6]:
		var from := room.get_center()
		from.y = room.position.y + up
		for k in RAYS:
			var way := Vector3(sin(TAU * k / RAYS), 0.0, cos(TAU * k / RAYS))
			var hit := space.intersect_ray(PhysicsRayQueryParameters3D.create(from, from + way * 60.0, Build.LAYER_ART))
			var end: Vector3 = hit["position"] if not hit.is_empty() else from + way * 60.0
			if walled.has_point(end):
				continue
			var through := doorways.any(func(d: Array) -> bool:
				var out := Vector3(sin(float(d[1])), 0.0, cos(float(d[1])))
				var sill: Vector3 = d[0]
				if way.dot(out) <= 0.0 or up > float(d[6]):
					return false
				var at := from + way * ((sill - from).dot(out) / way.dot(out))
				return absf((at - sill).dot(Vector3(out.z, 0.0, -out.x))) <= float(d[5]) * 0.5 + SAME_M)
			if not through:
				away.append("%.1f m up, %d degrees" % [up, 360 * k / RAYS])
	_check(away.is_empty(), "%s: %d level rays end at its walls or in a doorway" % [label, RAYS * 3], "%d leave: %s" % [away.size(),
		"; ".join(PackedStringArray(away.slice(0, 3)))])


## Nothing drawn outside the room's own walls and ceiling is inside the ceiling.
func _check_pierced(label: String, room: AABB, tall: float, shells: SliceShells, drawn: Node3D) -> void:
	var slab := AABB(room.position + Vector3(0.0, tall, 0.0), Vector3(room.size.x, room.size.y - tall, room.size.z)).grow(-0.002)
	var own := drawn.get_node(SliceShells.NODE_NAME)
	var through := {}
	for mi: MeshInstance3D in drawn.find_children("*", "MeshInstance3D", true, false):
		if mi.mesh == null or not mi.is_visible_in_tree() or own.is_ancestor_of(mi) and mi.get_parent() is SliceShellLamps == false \
				or not slab.intersects(mi.global_transform * mi.get_aabb()):
			continue
		var faces := mi.mesh.get_faces()
		for i in range(0, faces.size(), 3):
			if _reaches_in([mi.global_transform * faces[i], mi.global_transform * faces[i + 1], mi.global_transform * faces[i + 2]], slab):
				through[mi.name] = true
				break
	_check(through.is_empty(), "%s: nothing is in its ceiling" % label, "%s" % str(through.keys()).left(200))


static func _reaches_in(face: Array, box: AABB) -> bool:
	var piece := PackedVector3Array(face)
	for plane: Plane in [Plane(Vector3.RIGHT, box.end.x), Plane(Vector3.LEFT, -box.position.x), Plane(Vector3.UP, box.end.y),
			Plane(Vector3.DOWN, -box.position.y), Plane(Vector3.BACK, box.end.z), Plane(Vector3.FORWARD, -box.position.z)]:
		piece = Geometry3D.clip_polygon(piece, plane)
		if piece.is_empty():
			return false
	return true


## The rear camera of a body in the middle of the room, looking up and down and all round.
func _check_camera(label: String, shells: SliceShells, place: String, rig: CameraRig) -> void:
	var room := shells.interior(place)
	var ceiling := room.position.y + room.size.y - SliceShellOverhead.thickness(shells._built[place][2])
	var above := 0
	var nearest := INF
	var views := 0
	for turned in range(0, 360, 15):
		for pitch in range(-85, 90, 5):
			rig.global_position = Vector3(room.get_center().x, room.position.y, room.get_center().z)
			rig.rotation = Vector3(0.0, deg_to_rad(turned), 0.0)
			rig.pitch = deg_to_rad(pitch)
			rig.snap()
			rig.update(TICK)
			views += 1
			above += 1 if rig.active().global_position.y > ceiling else 0
			nearest = minf(nearest, rig._rear_len)
	_check(above == 0, "%s: in %d views no camera is above the ceiling" % [label, views], "%d are" % above)
	# the boom is never let shorter than MIN_DISTANCE: there it is at its end, and the body fills the view
	_check(nearest > CameraRig.MIN_DISTANCE + SAME_M, "%s: nor is the boom at its shortest, the nearest is %.2f m" % [label, nearest],
		"%.2f m" % nearest)


## Lines straight up from a place without a ceiling: the first of the house's faces each meets looks down. A face that looks
## up is the inside of a hollow house.
func _check_no_hollow(label: String, room: AABB, art: Array) -> void:
	var faces := []
	var above := AABB(room.position, Vector3(room.size.x, 60.0, room.size.z))
	for top: Node in art:
		if not is_instance_valid(top):
			continue
		for mi: MeshInstance3D in ([top] if top is MeshInstance3D else []) + top.find_children("*", "MeshInstance3D", true, false):
			if mi.mesh == null or not mi.is_visible_in_tree() or not above.intersects(mi.global_transform * mi.get_aabb()):
				continue
			var points := mi.mesh.get_faces()
			for i in range(0, points.size(), 3):
				var f := [mi.global_transform * points[i], mi.global_transform * points[i + 1], mi.global_transform * points[i + 2]]
				var box := AABB(f[0], Vector3.ZERO).expand(f[1]).expand(f[2]).grow(0.001)
				if above.intersects(box):
					faces.append([f, box, mi.name, mi.global_transform.basis.determinant() < 0.0])
	var hollow := {}
	var over := 0
	for x in GRID:
		for z in GRID:
			var p := room.position + Vector3((x + 0.503) / GRID * room.size.x, 1.6, (z + 0.507) / GRID * room.size.z)
			var least := INF
			var first := []
			for entry: Array in faces:
				var b: AABB = entry[1]
				if p.x < b.position.x or p.x > b.end.x or p.z < b.position.z or p.z > b.end.z:
					continue
				var f: Array = entry[0]
				var at: Variant = Geometry3D.ray_intersects_triangle(p, Vector3.UP, f[0], f[1], f[2])
				if at != null and (at as Vector3).y < least:
					least = (at as Vector3).y
					first = entry
			if first.is_empty():
				continue
			over += 1
			# a front face is clockwise, a mirrored mesh's the other way round
			var f: Array = first[0]
			if ((f[2] - f[0] as Vector3).cross(f[1] - f[0]).y > 0.0) != first[3]:
				hollow[first[2]] = hollow.get(first[2], 0) + 1
	_check(hollow.is_empty(), "%s: open, and at %d of %d points under a house nobody looks into it" % [label, over, GRID * GRID],
		"%s" % hollow)


## The shadowless lamps that hang indoors reach into no plainly drawn room with walls, and never farther than their own. Every
## other keeps its range.
func _check_windows(world: String, w: RecordedWorld) -> void:
	var into := []
	var shorter := 0
	var out := 0
	var lamps := SliceWindowLamps.of(w.depiction.art)
	for lamp: OmniLight3D in lamps:
		var own: float = lamp.get_meta(SliceWindowLamps.OWN, lamp.omni_range)
		shorter += 1 if lamp.omni_range < own else 0
		out += 0 if lamp.visible else 1
		for place: String in w.shells._built:
			if w.shells._built[place][2]["wall"] == null or not lamp.visible:
				continue
			var room := w.shells.interior(place)
			var apart := lamp.global_position.distance_to(lamp.global_position.clamp(room.position, room.end))
			if lamp.omni_range > apart + SAME_M and lamp.get_meta(SliceWindowLamps.INDOORS, false) or lamp.omni_range > own:
				into.append("%s into place %s" % [lamp.global_position, place])
	_check(into.is_empty(), "%s: %d lamps without a shadow; %d shortened, %d of them out; none that hangs indoors reaches into a room" % [world,
		lamps.size(), shorter, out], "; ".join(PackedStringArray(into.slice(0, 3))))


## Under a roof a lamp ends at the next room, and is out in a room; in the open and with a shadow of its own it stays as it is.
func _check_window_lamp() -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	var roof := MeshInstance3D.new()
	roof.mesh = BoxMesh.new()
	(roof.mesh as BoxMesh).size = Vector3(5.0, 0.2, 5.0)
	stage.add_child(roof)
	roof.global_position = Vector3(0.0, 3.0, 0.0)
	var made := func(at: Vector3, shadow: bool) -> OmniLight3D:
		var lamp := OmniLight3D.new()
		lamp.omni_range = 6.0
		lamp.shadow_enabled = shadow
		stage.add_child(lamp)
		lamp.global_position = at
		return lamp
	# a hood too small for a roof, and a crown over it that is not level
	for over: Array in [[Vector3(0.3, 0.05, 0.3), Vector3(1.0, 2.1, 8.0), 0.0], [Vector3(6.0, 0.1, 6.0), Vector3(1.0, 5.0, 8.0), 0.4]]:
		var piece := MeshInstance3D.new()
		piece.mesh = BoxMesh.new()
		(piece.mesh as BoxMesh).size = over[0]
		stage.add_child(piece)
		piece.global_transform = Transform3D(Basis(Vector3.RIGHT, over[2]), over[1])
	var lamps := [made.call(Vector3(1.0, 2.0, 0.0), false), made.call(Vector3(-1.5, 2.0, 0.0), false),
		made.call(Vector3(1.0, 2.0, 8.0), false), made.call(Vector3(1.0, 2.0, 0.0), true)]
	var rooms: Array[AABB] = [AABB(Vector3(3.0, 0.0, -2.0), Vector3(4.0, 3.0, 12.0)), AABB(Vector3(-2.0, 0.0, -1.0), Vector3(1.0, 3.0, 2.0))]
	var ranges := func() -> Array: return lamps.map(func(l: OmniLight3D) -> float: return snappedf(l.omni_range, 0.001) if l.visible else -1.0)
	SliceWindowLamps.limit([stage], rooms)
	var near: Array = ranges.call()
	SliceWindowLamps.limit([stage], [])
	_check(near == [2.0, -1.0, 6.0, 6.0] and ranges.call() == [6.0, 6.0, 6.0, 6.0],
		"a lamp indoors ends at the next room or is out in it, others stay, and each gets its range back", "%s, %s" % [near, ranges.call()])
	stage.queue_free()
	_through += 1


## How many lamps, and where, in rooms made for it.
func _check_lamp_places() -> void:
	var shape := func(x: float, y: float, solids: Array) -> Dictionary:
		return {"floor": {"min": {"x": 0, "y": 0}, "max": {"x": x * 1000, "y": y * 1000}}, "solids": solids}
	var solid := func(a: Vector2, b: Vector2, tall: float) -> Dictionary:
		return {"min": {"x": a.x * 1000, "y": a.y * 1000}, "max": {"x": b.x * 1000, "y": b.y * 1000}, "height": tall * 1000}
	var style := func(more: Dictionary) -> Dictionary:
		var lamps := {"spacing_m": 5.0, "colour": "#ffffff", "energy": 1.0, "range_m": 6.0}
		lamps.merge(more, true)
		return {"wall": {"height_m": 3.0}, "ceiling": {}, "lamps": lamps}
	for case: Array in [[8.0, 6.0, {}, 2], [9.0, 7.0, {}, 2], [12.0, 9.0, {}, 4], [1.5, 1.5, {}, 1], [30.0, 30.0, {}, 4],
			[30.0, 30.0, {"at_most": 9}, 9], [30.0, 30.0, {"at_most": 32}, 25], [30.0, 4.0, {"spacing_m": 3.0}, 8]]:
		var found := SliceShellOverhead.lamp_points(style.call(case[2]), shape.call(case[0], case[1], []))
		var most := int((case[2] as Dictionary).get("at_most", 8))
		var room := Rect2(0.0, 0.0, case[0], case[1])
		_check(found.size() <= most and found.size() == case[3] and found.all(func(p: Vector2) -> bool:
			return room.has_point(p)), "a room of %s by %s m with %s: %d lamps" % [case[0], case[1], case[2], found.size()],
			"%d wanted" % case[3])
	# one lamp would hang in the middle of a 4 by 4 m room, where a post of 1 m stands, nearer to the east side
	var post: Dictionary = shape.call(4.0, 4.0, [solid.call(Vector2(1.2, 1.5), Vector2(2.2, 2.5), 3.0)])
	var beside := SliceShellOverhead.lamp_points(style.call({}), post)
	_check(beside.size() == 1 and beside[0].distance_to(Vector2(2.5, 2.0)) < SAME_M, "a lamp that would hang in a post hangs 0.3 m beside it",
		"%s" % [beside])
	var far := SliceShellOverhead.lamp_points(style.call({"clear_m": 0.7}), post)
	_check(far.size() == 1 and far[0].distance_to(Vector2(2.9, 2.0)) < SAME_M, "0.7 m, where the pack says so", "%s" % [far])
	var low := SliceShellOverhead.lamp_points(style.call({}), shape.call(4.0, 4.0, [solid.call(Vector2(1.2, 1.5), Vector2(2.2, 2.5), 1.0)]))
	_check(low.size() == 1 and low[0].distance_to(Vector2(2.0, 2.0)) < SAME_M, "over a solid that ends below it a lamp stays", "%s" % [low])
	# nowhere is 5 m clear: the corners are farthest, the ones on the open side
	var none := SliceShellOverhead.lamp_points(style.call({"clear_m": 5.0}), post)
	_check(none.size() == 1 and none[0].x > 3.7 and (none[0].y < 0.3 or none[0].y > 3.7), "where nothing is clear enough, the lamp hangs farthest from the post",
		"%s" % [none])
	_through += 1


## Three places of no bundled world, drawn with a pack of their own.
func _check_made_up() -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	var depiction := SliceDepiction.new()
	var house := MeshInstance3D.new()
	var mass := BoxMesh.new()
	mass.size = Vector3(14.0, 9.0, 11.0)
	house.mesh = mass
	stage.add_child(house)
	house.global_position = Vector3(12.0, 4.5, -8.5)
	depiction.art.append(house)
	SliceDoors.rows = [[Vector3(19.0, 0.0, -7.0), PI * 0.5, "a made-up door", "", 1.0, 0.0]]
	var layout := SliceLayout.new()
	layout.depiction = depiction
	layout.doors["loft"] = 0
	var shells := SliceShells.new()
	shells.file = MADE_UP
	var places := {
		"loft": [["guildroom"], Vector3(12.6, 0.0, -5.3), Vector2(5.4, 4.2), [{"here": {"x": 5000, "y": 1700}, "to": "byway"}]],
		"moot": [["guildroom"], Vector3(60.0, 0.0, -1.5), Vector2(11.0, 4.0), [{"here": {"x": 400, "y": 2000}, "to": "garth"}]],
		"garth": [["guildroom", "unroofed"], Vector3(40.0, 0.0, 0.0), Vector2(19.0, 7.0), [{"here": {"x": 18600, "y": 3500}, "to": "moot"}]],
	}
	for place: String in places:
		var row: Array = places[place]
		layout.drawn_as[place] = SliceLayout.SHELL
		layout.tags[place] = row[0]
		layout.origins[place] = row[1]
		layout.passages[place] = row[3]
		shells._draw(stage, layout, place, {"floor": {"min": {"x": 0, "y": 0}, "max": {"x": row[2].x * 1000, "y": row[2].y * 1000}}})
	SliceShellDoors.new().observe(layout, shells, stage)
	await _settle()
	for place: String in places:
		_check_place("made up, %s" % place, shells, place, stage)
	for place: String in ["loft", "moot"]:
		var top := shells.interior(place).size.y
		_check(absf(top - 4.4) < SAME_M, "made up, %s: the ceiling lies at 4.2 m and is 0.2 m thick" % place, "%.2f m" % top)
	_check(absf(shells.interior("garth").size.y - 3.4) < SAME_M, "made up: the court's walls are the pack's 3.4 m", "%s" % shells.interior("garth"))
	var count := func(place: String) -> int: return shells.nodes[place].find_children("*", "OmniLight3D", true, false).size()
	_check(count.call("moot") == 3 and count.call("garth") == 0, "made up: three lamps in the hall and none in the court",
		"%d and %d" % [count.call("moot"), count.call("garth")])
	var lamp: OmniLight3D = shells.nodes["moot"].find_children("*", "OmniLight3D", true, false)[0]
	_check(lamp.omni_range == 7.0 and is_equal_approx(lamp.light_energy, 1.3) and lamp.light_color.is_equal_approx(Color.html("#a0c0ff"))
		and absf(lamp.global_position.y - 3.9) < SAME_M, "made up: a lamp is as its pack says", "%s" % [[lamp.omni_range,
		lamp.light_energy, lamp.light_color, lamp.global_position.y]])
	_check_lit(shells, layout)
	await _check_switch(stage, shells)
	SliceDoors.rows.clear()
	shells.forget()
	_check(SliceShells.ways.is_empty(), "made up: no doorway is kept once the world is left", "%d" % SliceShells.ways.size())
	stage.queue_free()
	await _settle()
	_through += 1


## The hall's lamps: seen from the hall, from the court before its doorway, and through it; not from the loft or from behind.
func _check_lit(shells: SliceShells, _layout: SliceLayout) -> void:
	var lamps := shells.nodes["moot"].get_node("Lamps") as SliceShellLamps
	for case: Array in [["in the hall", Vector3(65.0, 1.6, -3.5), true], ["in the court, before the doorway", Vector3(55.0, 1.6, -3.5), true],
			["in the court, beside the doorway, the light on the ground in view", Vector3(58.6, 1.6, -0.6), true],
			["behind the hall", Vector3(75.0, 1.6, -3.5), false], ["in the loft", Vector3(15.0, 1.6, -7.0), false]]:
		_check(lamps.sees(case[1]) == case[2], "made up: the hall's light %s from %s" % ["is seen" if case[2] else "is not seen", case[0]],
			"it is the other way")
	_check(SliceShells.ways.size() == 2 and SliceShells.ways.all(func(way: Array) -> bool: return way[3] in ["moot", "garth"]),
		"made up: both sides of the doorway between hall and court are known to the camera, the house's door is not twice",
		"%s" % [SliceShells.ways])


## The hall's lamps and its probe with a camera that goes behind the hall and comes back.
func _check_switch(stage: Node3D, shells: SliceShells) -> void:
	var lamps := shells.nodes["moot"].get_node("Lamps") as SliceShellLamps
	var camera := Camera3D.new()
	stage.add_child(camera)
	camera.global_position = Vector3(65.0, 1.6, -3.5)
	camera.make_current()
	var full := func() -> bool: return lamps.probe.visible \
		and is_equal_approx(lamps.probe.ambient_color_energy, SliceMain.INTERIOR_AMBIENT_ENERGY) \
		and lamps.lamps.all(func(l: OmniLight3D) -> bool: return l.visible and is_equal_approx(l.light_energy, 1.3))
	var out := func() -> bool: return not lamps.probe.visible \
		and lamps.lamps.all(func(l: OmniLight3D) -> bool: return not l.visible)
	# a look comes every LOOK_FRAMES, and one tick more or less is the sum's rounding
	var looks := (SliceShellLamps.LOOK_FRAMES + 2) * TICK
	for time in 2:
		await _wait(LINGER_S + FADE_S + 2.0 * looks)
		_check(full.call(), "made up: the hall's lamps and probe burn at full strength while one is in it (%d)" % time, _light(lamps))
		camera.global_position = Vector3(75.0, 1.6, -3.5)
		await _wait(LINGER_S - TICK)
		_check(full.call(), "made up: they stay on for %.2f s unseen" % LINGER_S, _light(lamps))
		var went := LINGER_S - TICK
		while not out.call() and went < 3.0:
			await physics_frame
			went += TICK
		_check(went >= LINGER_S + FADE_S - 2.0 * TICK and went <= LINGER_S + FADE_S + looks,
			"made up: they are out %.2f s after, over the %.2f s of the pack" % [went, FADE_S], _light(lamps))
		camera.global_position = Vector3(65.0, 1.6, -3.5)
	camera.queue_free()


func _light(lamps: SliceShellLamps) -> String:
	return "probe %s at %.2f, lamps %s" % [lamps.probe.visible, lamps.probe.ambient_color_energy,
		lamps.lamps.map(func(l: OmniLight3D) -> Array: return [l.visible, snappedf(l.light_energy, 0.01)])]


func _wait(seconds: float) -> void:
	for i in roundi(seconds / TICK):
		await physics_frame


## A ceiling one bumps against and a lamp too near it are not drawn, also from a pack nobody has validated.
func _check_refused() -> void:
	for case: Array in [[2.2, null, false, false], [2.3, null, true, true], [4.2, 4.1, true, true], [4.2, 4.15, true, false]]:
		var lamps := {"spacing_m": 3.0, "colour": "#ffffff", "energy": 1.0, "range_m": 7.0}
		if case[1] != null:
			lamps["up_m"] = case[1]
		var style := {"wall": {"height_m": 3.4}, "ceiling": {"height_m": case[0]}, "lamps": lamps}
		var drawn := [SliceShellOverhead.has_ceiling(style), SliceShellOverhead.has_lamps(style)]
		_check(drawn == [case[2], case[3]], "a ceiling at %s m with a lamp at %s m: drawn %s" % [case[0], case[1], drawn],
			"%s wanted" % [[case[2], case[3]]])
	_through += 1


## A tower with a shaft in it, and beside it a sheet: cut out from below, the tower is closed, the shaft stays open and the
## sheet stays a sheet.
func _check_lid() -> void:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	_prism(tool, Rect2(-3.0, -2.0, 6.0, 4.0), 0.0, 8.0, false)
	_prism(tool, Rect2(-1.0, -1.0, 1.5, 1.0), 0.0, 8.0, true)
	for p: Vector3 in [Vector3(4.0, 0.0, 0.0), Vector3(4.0, 8.0, 0.0), Vector3(5.0, 8.0, 0.0)]:
		tool.set_normal(Vector3.BACK)
		tool.set_uv(Vector2(p.x, p.y))
		tool.add_vertex(p)
	var mesh := tool.commit()
	for at: Transform3D in [Transform3D.IDENTITY, Transform3D(Basis(Vector3.UP, 0.4), Vector3(20.0, 0.0, 5.0)),
			Transform3D(Basis.from_scale(Vector3(-1.0, 1.0, 1.0)), Vector3(0.0, 0.0, 9.0))]:
		var hole := AABB(at.origin + Vector3(-9.0, -1.0, -9.0), Vector3(9.5, 4.0, 18.0))
		var cut := SliceCutMesh.without(mesh, at, hole, true)
		var area := 0.0
		var up := 0
		var faces := cut.get_faces()
		for i in range(0, faces.size(), 3):
			var f := [at * faces[i], at * faces[i + 1], at * faces[i + 2]]
			if f.all(func(p: Vector3) -> bool: return absf(p.y - 3.0) < 1e-3):
				var n: Vector3 = (f[2] - f[0]).cross(f[1] - f[0])
				area += n.length() * 0.5
				if (n.y > 0.0) != (at.basis.determinant() < 0.0):
					up += 1
		var wanted := _covered(at, hole)
		_check(absf(area - wanted) < 0.03 * wanted and up == 0, "a tower at %s is closed from below but for its shaft: %.2f m2" % [at.origin, area],
			"%.2f m2 wanted, %d faces look up" % [wanted, up])
		var open := SliceCutMesh.without(mesh, at, hole)
		var flat := 0
		faces = open.get_faces()
		for i in range(0, faces.size(), 3):
			if range(3).all(func(k: int) -> bool: return absf((at * faces[i + k]).y - 3.0) < 1e-3):
				flat += 1
		_check(flat == 0, "and not closed where nobody asks", "%d faces" % flat)
	_through += 1


## The tower's ground less its shaft that lies over `hole`, counted in squares of 2 cm.
func _covered(at: Transform3D, hole: AABB) -> float:
	var back := at.affine_inverse()
	var n := 0
	for x in 500:
		for z in 500:
			var p := at.origin + Vector3(-5.0 + (x + 0.5) * 0.02, 0.0, -5.0 + (z + 0.5) * 0.02)
			var q := back * p
			var flat := Vector2(q.x, q.z)
			if p.x > hole.position.x and p.x < hole.end.x and Rect2(-3.0, -2.0, 6.0, 4.0).has_point(flat) \
					and not Rect2(-1.0, -1.0, 1.5, 1.0).has_point(flat):
				n += 1
	return n * 0.0004


## The four sides of an upright box, seen from outside, or from inside (`inward`).
static func _prism(tool: SurfaceTool, base: Rect2, low: float, high: float, inward: bool) -> void:
	var ring := [base.position, Vector2(base.position.x, base.end.y), base.end, Vector2(base.end.x, base.position.y)]
	if inward:
		ring.reverse()
	for k in 4:
		var a: Vector2 = ring[k]
		var b: Vector2 = ring[(k + 1) % 4]
		# clockwise from the side it is seen from
		for p: Vector3 in [Vector3(a.x, low, a.y), Vector3(a.x, high, a.y), Vector3(b.x, high, b.y),
				Vector3(a.x, low, a.y), Vector3(b.x, high, b.y), Vector3(b.x, low, b.y)]:
			tool.set_normal(Vector3((b - a).orthogonal().x, 0.0, (b - a).orthogonal().y).normalized())
			tool.set_uv(Vector2(p.x + p.z, p.y))
			tool.add_vertex(p)


func _settle() -> void:
	for i in 3:
		await physics_frame


func _check(ok: bool, what: String, else_what: String) -> void:
	if ok:
		print("  ok: %s" % what)
	else:
		_fails += 1
		print("[FAIL] %s: %s" % [what, else_what])
