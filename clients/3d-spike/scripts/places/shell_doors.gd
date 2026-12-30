## A closed drawn door that the world says is a passage, made passable (3D-UP R-1 with C1,
## `.structured-coding/plans/mvp0/pr-3d-undrawn-seat-place.md` §3.1; `docs/decisions/ARC-52.md`).
##
## `SliceLayout` binds the place behind a closed door as a SHELL glued on the door's in-point. The art
## drawn there was drawn as a closed front: a door leaf, the frontage's solid mass behind it, and the
## occluders made from that mass. The world's disclosed passage is the permission to walk through, so
## for collision and occlusion that door is treated exactly as an enterable door:
##
##   the passage   a box from the door's sill to its in-point, as wide as the disclosed colliders' gap
##                 (`SliceClientBodies.DOOR_GAP`) and as high as their walls (`WALL_TALL`)
##   the room      once the shell is drawn, its floor's box up to the same height (`SliceShells.interior`); the
##                 room's drawn walls then stop the camera and the pointing ray in the art's place (`_room_walls`)
##
## Every art collider (`Build.LAYER_ART`: what the camera boom, the targeting ray and the geometry probe
## meet; the body already ignores art where a place discloses its walls) whose box meets either region has
## that region cut out of it: its shape is disabled, and boxes of the same body stand for the rest of it, so
## the wall beside the door stays solid (#973; a frontage's wall is one box many metres long). The passage is
## cut right through whatever it meets, along the door's normal. A shape that is no box, or stands at an
## angle to the scene's axes, is switched off whole. An occluder that meets either region is hidden. What is
## drawn of the art inside the room is cut out of it (`_clear_room`): the frontage's solid mass begins a metre behind the
## front, and without the cut its brick stands across the room and through whoever is there. Nothing is moved. The regions are sizes the client already declares; none is fitted to the art. A
## closed door's reveal has no floor, so one is drawn through it in the shell's floor style
## (`_threshold_floor`), as an enterable door's art draws its threshold. The art drawn wholly inside the passage box -- the leaf -- is hidden (`_hide_leaf`), so the door reads as open,
## as the world says it is; an authored place asset (3D-UP-2) later draws a real open door.
##
## Presentation only. Which place the body is in stays the server's answer (`movement` decides the
## crossing); this only stops the scene's own art from standing in a doorway the world has.
class_name SliceShellDoors
extends RefCounted

## A region is pulled in by this much on every side, so art that only touches it is left alone.
const INSET := 0.02
## The cut of a room (`cleared`) begins this far above its floor: the ground there stays, and no wall keeps a foot.
const FLOOR_SKIN := 0.002

## place id -> how far it has been opened: 1 the passage only, 2 the passage and the drawn room.
var opened := {}
## The colliders' shapes and occluders switched off, to switch back on when the world instance changes.
var _shapes: Array[CollisionShape3D] = []
## The boxes that stand for the rest of a cut shape, dropped when the world instance changes.
var _rests: Array[CollisionShape3D] = []
var _occluders: Array[OccluderInstance3D] = []
## The floors drawn through doors' reveals (`_threshold_floor`), dropped when the world instance changes.
var _floors: Array[Node3D] = []
## The colliders of the rooms' walls (`_room_walls`), dropped when the world instance changes.
var _walls: Array[Node3D] = []
## The art meshes hidden inside a passage (`_hide_leaf`), shown again when the world instance changes.
var hidden_meshes: Array[MeshInstance3D] = []
## The art meshes a room was cut out of, each with the mesh it had, given back when the world instance changes.
var cut_meshes := {}


## Opens every closed door a SHELL is bound behind, and widens an opening once its shell is drawn.
## Returns true when anything was switched off.
func observe(layout: SliceLayout, shells: SliceShells, root: Node3D) -> bool:
	if root == null:
		return false
	var changed := false
	for place in layout.drawn_as:
		var at: int = layout.doors.get(place, -1)
		if layout.drawn_as[place] != SliceLayout.SHELL or at < 0 or not layout.is_drawn(place):
			continue
		var room: AABB = shells.interior(place) if shells != null else AABB()
		var level := 2 if room.has_volume() else 1
		if int(opened.get(place, 0)) >= level:
			continue
		var regions: Array[AABB] = [passage(layout.door_of(place))]
		if room.has_volume():
			regions.append(room)
		var counts := _switch_off(root, regions, float(layout.door_of(place)[1]))
		if room.has_volume():
			_clear_room(layout.depiction.art if layout.depiction != null else [], room)
			_room_walls(root, layout, shells, place, room)
		var hidden := 0
		if not opened.has(place):
			_threshold_floor(root, layout, shells, place)
			hidden = _hide_leaf(layout.depiction.art if layout.depiction != null else [], regions[0])
		opened[place] = level
		changed = true
		print("[shells] door %s opened for place %s (%s): %d art colliders, %d occluders off, %d art meshes hidden"
			% [str(layout.door_of(place)[2]), place, "passage and room" if level == 2 else "passage",
			counts[0], counts[1], hidden])
	return changed


## The art drawn wholly inside the passage box -- a closed door's leaf, its glazing, its reveal linings --
## hidden (red team C1 on #854, D-UP-3: a body must not walk through a drawn leaf, `no interpenetration`).
## Containment, never intersection: the frontage's mass, which runs far past the box, is untouched, and
## so is anything proud of the façade (the architrave, the step). Only the depiction's own art is looked
## at (`SliceDepiction.art`): no person, shell, furniture or object. Restored by `forget`.
func _hide_leaf(art: Array, box: AABB) -> int:
	var hidden := 0
	var within := box.grow(INSET)
	for top in art:
		if not is_instance_valid(top):
			continue
		var stack: Array[Node] = [top]
		while not stack.is_empty():
			var n: Node = stack.pop_back()
			stack.append_array(n.get_children())
			var mi := n as MeshInstance3D
			if mi == null or not mi.visible or mi.mesh == null:
				continue
			if within.encloses(mi.global_transform * mi.get_aabb()):
				mi.visible = false
				hidden_meshes.append(mi)
				hidden += 1
	return hidden


## The art drawn in `room` (`cleared`) is cut out of its meshes. Only the depiction's own art is looked at, as in `_hide_leaf`;
## undone by `forget`.
func _clear_room(art: Array, room: AABB) -> void:
	var hole := cleared(room)
	for top in art:
		if not is_instance_valid(top):
			continue
		for n: MeshInstance3D in ([top] if top is MeshInstance3D else []) + top.find_children("*", "MeshInstance3D", true, false):
			if n.mesh == null or not hole.intersects(n.global_transform * n.get_aabb()):
				continue
			var rest := SliceCutMesh.without(n.mesh, n.global_transform, hole)
			if rest != null:
				if not cut_meshes.has(n):
					cut_meshes[n] = n.mesh
				_give(n, rest)


## What is cut for `room`: to the sides a little past its edge, since a frontage's mass may begin exactly there and then
## its face closes the doorway; the ground under it stays.
static func cleared(room: AABB) -> AABB:
	var box := room.grow(INSET)
	box.position.y = room.position.y + FLOOR_SKIN
	box.size.y = room.size.y - FLOOR_SKIN
	return box


## Another mesh for `n`, whose materials stay its own.
static func _give(n: MeshInstance3D, mesh: Mesh) -> void:
	var own := range(n.get_surface_override_material_count()).map(func(s: int) -> Material:
		return n.get_surface_override_material(s))
	n.mesh = mesh
	for s in own.size():
		n.set_surface_override_material(s, own[s])


## Colliders for the drawn walls of `place`'s `room`, on the art's layer (#976). The art's solid mass, which is taken
## out of the room, also stood behind the front's windows, and those are holes in the front's collider: without the
## walls, the camera and the pointing ray went through them. Each wall is cut as it is drawn (`SliceShells`) and
## disclosed (`SliceClientBodies`): at the doorways that open in that wall and in no other, however near a corner
## they are (#1034), as wide as the disclosed colliders leave them. A place whose style draws no walls gets none.
func _room_walls(root: Node3D, layout: SliceLayout, shells: SliceShells, place: String, room: AABB) -> void:
	if shells.style_for(layout.tags.get(place, []))["wall"] == null:
		return
	var doors := []
	for p in layout.passages.get(place, []):
		doors.append(SliceShells._m(p["here"]))
	var node := Node3D.new()
	node.name = "ShellWalls_%s" % place.validate_node_name()
	root.add_child(node)
	var walls := shells.depths(layout, place)
	var origin := layout.to_scene(place, {"x": 0, "y": 0})
	for edge in SliceShells.EDGES:
		var along := Vector3.AXIS_X if edge.x == 0.0 else Vector3.AXIS_Z
		var across := Vector3.AXIS_Z if along == Vector3.AXIS_X else Vector3.AXIS_X
		var outward := SliceLayout._across(edge)
		var line: float = (room.end if outward[across] > 0.0 else room.position)[across]
		var thick := float(walls[edge])
		# the walls along x fill the corners, those along z stand between them
		var west := float(walls[Vector2(-1, 0)]) if along == Vector3.AXIS_X else 0.0
		var east := float(walls[Vector2(1, 0)]) if along == Vector3.AXIS_X else 0.0
		var centres := DoorwayGap.openings(layout.shapes[place], doors, edge).map(func(at: float) -> float:
			return origin.x + at if along == Vector3.AXIS_X else origin.z - at)
		for piece in SliceSpans.split(room.position[along] - west, room.end[along] + east, centres,
				SliceClientBodies.DOOR_GAP):
			var box := AABB(room.position, room.size)
			box.position[along] = piece[0]
			box.size[along] = piece[1] - piece[0]
			box.position[across] = line - (thick if outward[across] < 0.0 else 0.0)
			box.size[across] = thick
			Build.box_blocker(node, node.to_local(box.get_center()), box.size)
	_walls.append(node)


## The ground through the door's reveal (runs `t2-b` … `t2-e`, 2026-12-13): a closed door's art has no floor
## in its reveal, and the step drawn in front of it is walked onto from the street only, so a body leaving
## the shell stopped in the reveal, still reported in the shell, and the server held it there. A threshold
## is drawn as `Build.step` draws one: from the sill to the room's inner face (the door's depth), as wide as
## the passage, its top at the drawn ground just outside the sill (measured down on `Build.LAYER_WORLD`,
## else the room's floor), walked onto from the room's floor by the step's own walk aid. Its look is the
## shell's floor style.
func _threshold_floor(root: Node3D, layout: SliceLayout, shells: SliceShells, place: String) -> void:
	var door := layout.door_of(place)
	var sill: Vector3 = door[0]
	var outward := Vector3(sin(float(door[1])), 0.0, cos(float(door[1])))
	var depth: float = door[4] if door.size() > 4 else 0.0
	var low := SliceLayout.in_point(door).y
	var top := maxf(low, _ground_at(root, sill + outward * 0.05, low))
	if depth <= 0.0:
		return
	var node := Node3D.new()
	node.name = "ShellDoorFloor_%s" % place.validate_node_name()
	root.add_child(node)
	var mat := shells.floor_material(layout.tags.get(place, [])) if shells != null else null
	# down to a slab's thickness below the room's floor, so no gap shows under it
	var thick := top - low + SliceShells.FLOOR_T
	var centre := node.to_local(sill - outward * depth * 0.5 + Vector3(0.0, top - thick * 0.5 - sill.y, 0.0))
	# the step's local +z is the outward normal, so the room side it is walked onto from is its -z face
	Build.step(node, centre, Vector3(SliceClientBodies.DOOR_GAP, thick, depth), mat, -1,
		node.to_local(Vector3(0.0, low, 0.0)).y, float(door[1]))
	_floors.append(node)
	print("[shells] place %s: a threshold through the door's reveal, %.2f m deep, its top %.3f m (the room's floor %.3f m)"
		% [place, depth, top, low])


## The height of the drawn ground (`Build.LAYER_WORLD`) under scene point `p`, or `fallback` when none is
## within a metre above or below.
static func _ground_at(root: Node3D, p: Vector3, fallback: float) -> float:
	if not root.is_inside_tree():
		return fallback
	var q := PhysicsRayQueryParameters3D.create(p + Vector3(0.0, 1.0, 0.0), p - Vector3(0.0, 1.0, 0.0),
		Build.LAYER_WORLD)
	var hit := root.get_world_3d().direct_space_state.intersect_ray(q)
	return (hit["position"] as Vector3).y if not hit.is_empty() else fallback


## The passage through drawn door `door` (a `SliceDoors` row): from its sill to its in-point, the
## disclosed gap wide and the disclosed walls high, as a scene box.
static func passage(door: Array) -> AABB:
	var sill: Vector3 = door[0]
	var inner := SliceLayout.in_point(door)
	var yaw: float = door[1]
	var along := Vector3(cos(yaw), 0.0, -sin(yaw)) * (SliceClientBodies.DOOR_GAP * 0.5)
	var box := AABB(sill, Vector3.ZERO)
	for p in [sill + along, sill - along, inner + along, inner - along]:
		box = box.expand(p)
		box = box.expand(p + Vector3(0.0, SliceClientBodies.WALL_TALL, 0.0))
	return box


## Whether art collider or occluder `box` meets one of `regions` (each pulled in by INSET).
static func meets(box: AABB, regions: Array[AABB]) -> bool:
	for r in regions:
		if r.grow(-INSET).intersects(box):
			return true
	return false


## Switch on again everything switched off: the world instance changed (`ARC-45` point 2). Colliders at once,
## not deferred: the new world's first observation may come in the same frame, and `observe` skips a shape
## that is still off.
func forget() -> void:
	for cs in _shapes:
		if is_instance_valid(cs):
			cs.disabled = false
	for oi in _occluders:
		if is_instance_valid(oi):
			oi.visible = true
	for n in _floors:
		if is_instance_valid(n):
			n.queue_free()
	for n in _walls:
		if is_instance_valid(n):
			n.free()
	for mi in hidden_meshes:
		if is_instance_valid(mi):
			mi.visible = true
	for n in cut_meshes:
		if is_instance_valid(n):
			_give(n, cut_meshes[n])
	for cs in _rests:
		if is_instance_valid(cs):
			cs.free()
	_shapes.clear()
	_rests.clear()
	_occluders.clear()
	_floors.clear()
	_walls.clear()
	hidden_meshes.clear()
	cut_meshes.clear()
	opened.clear()


## [art colliders' shapes cut or switched off, occluders hidden] under `root`: those that meet `regions`,
## the first of which is the passage of a door facing `yaw`.
func _switch_off(root: Node, regions: Array[AABB], yaw: float) -> Array:
	var counts := [0, 0]
	var stack: Array[Node] = [root]
	while not stack.is_empty():
		var n: Node = stack.pop_back()
		stack.append_array(n.get_children())
		if n is CollisionShape3D:
			var cs := n as CollisionShape3D
			var body := cs.get_parent() as CollisionObject3D
			if body == null or body.collision_layer & Build.LAYER_ART == 0 or cs.disabled or cs.shape == null:
				continue
			if meets(cs.global_transform * cs.shape.get_debug_mesh().get_aabb(), regions):
				_leave_rest(cs, body, regions, yaw)
				# at once, not deferred: another door opened now may cut the same wall
				cs.disabled = true
				_shapes.append(cs)
				counts[0] += 1
		elif n is OccluderInstance3D:
			var oi := n as OccluderInstance3D
			if not oi.visible or oi.occluder == null:
				continue
			if meets(oi.global_transform * _occluder_box(oi.occluder), regions):
				oi.visible = false
				_occluders.append(oi)
				counts[1] += 1
	return counts


## Gives `body` the boxes that are left of its box shape `cs` once `regions` are cut out of it.
func _leave_rest(cs: CollisionShape3D, body: CollisionObject3D, regions: Array[AABB], yaw: float) -> void:
	var shape := cs.shape as BoxShape3D
	if shape == null or not _square(cs.global_basis) or not _square(Basis(Vector3.UP, yaw)):
		return
	var box := cs.global_transform * AABB(-shape.size * 0.5, shape.size)
	var normal := Vector3.AXIS_X if absf(sin(yaw)) > 0.5 else Vector3.AXIS_Z
	var through := regions[0]
	through.position[normal] = minf(through.position[normal], box.position[normal])
	through.size[normal] = maxf(regions[0].end[normal], box.end[normal]) - through.position[normal]
	var holes: Array[AABB] = [through]
	holes.append_array(regions.slice(1))
	for piece in rest_of(box, holes):
		var rest := CollisionShape3D.new()
		rest.shape = BoxShape3D.new()
		(rest.shape as BoxShape3D).size = piece.size
		rest.transform = body.global_transform.affine_inverse() * Transform3D(Basis.IDENTITY, piece.get_center())
		body.add_child(rest)
		_rests.append(rest)


## What is left of `box` with `holes` cut out: boxes that together cover the rest and do not overlap; a
## piece thinner than INSET is dropped.
static func rest_of(box: AABB, holes: Array[AABB]) -> Array[AABB]:
	var left: Array[AABB] = [box]
	for hole in holes:
		var next: Array[AABB] = []
		for b in left:
			if not hole.grow(-INSET).intersects(b):
				next.append(b)
				continue
			for axis in 3:
				var low := b
				low.size[axis] = hole.position[axis] - b.position[axis]
				if low.size[axis] >= INSET:
					next.append(low)
				var high := b
				high.position[axis] = hole.end[axis]
				high.size[axis] = b.end[axis] - hole.end[axis]
				if high.size[axis] >= INSET:
					next.append(high)
				# the slab between them is cut along the next axis
				var from := maxf(b.position[axis], hole.position[axis])
				b.size[axis] = minf(b.end[axis], hole.end[axis]) - from
				b.position[axis] = from
		left = next
	return left


## Whether `basis` only turns by right angles, to within about 2.5 degrees, and does not scale, so a box stays
## (nearly) a box of the scene's axes.
static func _square(basis: Basis) -> bool:
	for i in 3:
		var c := basis[i].abs()
		if absf(c[c.max_axis_index()] - 1.0) > 1e-3 or c.length_squared() - 1.0 > 1e-3:
			return false
	return true


static func _occluder_box(o: Occluder3D) -> AABB:
	var vs := o.get_vertices()
	if vs.is_empty():
		return AABB()
	var box := AABB(vs[0], Vector3.ZERO)
	for v in vs:
		box = box.expand(v)
	return box
