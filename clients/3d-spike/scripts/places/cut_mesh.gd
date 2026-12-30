## A drawn mesh with a box cut out of it: what of its faces lies in the box is gone, and the rest is drawn as before.
## Levels of detail, shadow meshes, bones, blend shapes and custom channels are not carried over; the houses' art has none.
class_name SliceCutMesh
extends RefCounted

## A piece this thin, in metres, counts as nothing.
const THIN_M := 0.0005


## `mesh`, drawn at `at`, without what lies in `hole` (a box of the scene's axes); null when nothing does. `lid`: where the
## mesh goes on over the hole, it is closed from below at the hole's top (#1150, C-6), else one looks up into it.
static func without(mesh: Mesh, at: Transform3D, hole: AABB, lid := false) -> ArrayMesh:
	var out := ArrayMesh.new()
	var cut := false
	for s in mesh.get_surface_count():
		var arrays := mesh.surface_get_arrays(s)
		var kept := _surface_without(arrays, at, hole)
		if not kept.is_empty():
			cut = true
			if lid:
				_close(arrays, kept, at, hole)
			arrays = kept
		if (arrays[Mesh.ARRAY_VERTEX] as PackedVector3Array).is_empty():
			# An empty surface keeps the numbers of the ones after it, which name their materials.
			arrays = _speck(mesh.surface_get_arrays(s))
		out.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
		out.surface_set_material(s, mesh.surface_get_material(s))
	return out if cut else null


## The arrays of a surface without what lies in `hole`; [] when nothing does.
static func _surface_without(arrays: Array, at: Transform3D, hole: AABB) -> Array:
	var points: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	var index: PackedInt32Array = arrays[Mesh.ARRAY_INDEX] if arrays[Mesh.ARRAY_INDEX] != null else PackedInt32Array()
	if index.is_empty():
		index = PackedInt32Array(range(points.size()))
	# Each corner of what is drawn: the three corners of its face and their shares.
	var corners: Array = []
	var cut := false
	for i in range(0, index.size(), 3):
		var face := [index[i], index[i + 1], index[i + 2]]
		var where: Array[Vector3] = [at * points[face[0]], at * points[face[1]], at * points[face[2]]]
		var whole: Array[Vector3] = [Vector3.RIGHT, Vector3.UP, Vector3.BACK]
		# most faces are nowhere near the box: their own box says so at once
		var pieces := _outside(whole, where, hole) if hole.intersects(_box(where)) else [whole]
		if pieces.size() == 1 and pieces[0] == whole:
			for share in whole:
				corners.append([face, share])
			continue
		cut = true
		for piece: Array[Vector3] in pieces:
			for k in range(1, piece.size() - 1):
				for share: Vector3 in [piece[0], piece[k], piece[k + 1]]:
					corners.append([face, share])
	return _mixed(arrays, corners, points.size()) if cut else []


static func _box(where: Array[Vector3]) -> AABB:
	return AABB(where[0], Vector3.ZERO).expand(where[1]).expand(where[2]).grow(THIN_M)


static func _point(share: Vector3, where: Array[Vector3]) -> Vector3:
	return where[0] * share.x + where[1] * share.y + where[2] * share.z


## The pieces of the face `whole` that are outside `hole`: the face itself when it does not reach into it.
static func _outside(whole: Array[Vector3], where: Array[Vector3], hole: AABB) -> Array:
	var pieces := []
	var inside := whole
	for axis in 3:
		for low: bool in [true, false]:
			var plane := hole.position[axis] if low else hole.end[axis]
			var far := func(share: Vector3) -> float:
				var over: float = _point(share, where)[axis] - plane
				return -over if low else over
			var beyond: Array[Vector3] = []
			var within: Array[Vector3] = []
			for k in inside.size():
				var a := inside[k]
				var b := inside[(k + 1) % inside.size()]
				var da: float = far.call(a)
				var db: float = far.call(b)
				if da >= -THIN_M:
					beyond.append(a)
				if da <= THIN_M:
					within.append(a)
				if (da > THIN_M and db < -THIN_M) or (da < -THIN_M and db > THIN_M):
					var between := a.lerp(b, da / (da - db))
					beyond.append(between)
					within.append(between)
			var reaches := within.any(func(share: Vector3) -> bool: return far.call(share) < -THIN_M)
			if not reaches:
				return [whole]
			if beyond.any(func(share: Vector3) -> bool: return far.call(share) > THIN_M):
				pieces.append(beyond)
			inside = within
	return pieces


## `arrays` drawn with `corners`, each value mixed from the three corners of its face.
static func _mixed(arrays: Array, corners: Array, count: int) -> Array:
	var out := []
	out.resize(Mesh.ARRAY_MAX)
	for kind in [Mesh.ARRAY_VERTEX, Mesh.ARRAY_NORMAL, Mesh.ARRAY_TANGENT, Mesh.ARRAY_COLOR, Mesh.ARRAY_TEX_UV, Mesh.ARRAY_TEX_UV2]:
		if arrays[kind] == null or arrays[kind].is_empty():
			continue
		var from: Variant = arrays[kind]
		var to: Variant = from.duplicate()
		var wide: int = from.size() / count
		to.resize(corners.size() * wide)
		for c in corners.size():
			var face: Array = corners[c][0]
			var share: Vector3 = corners[c][1]
			for w in wide:
				to[c * wide + w] = from[face[0] * wide + w] * share.x + from[face[1] * wide + w] * share.y \
					+ from[face[2] * wide + w] * share.z
		out[kind] = to
	return out


## Adds to `kept` faces that look down from the top of `hole`, wherever the surface `arrays` has a body there: its outlines at
## that height, those of its cavities taken out, as far as they lie over the hole. An outline that does not close is not a
## body's, and gets none.
static func _close(arrays: Array, kept: Array, at: Transform3D, hole: AABB) -> void:
	var points: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	var index: PackedInt32Array = arrays[Mesh.ARRAY_INDEX] if arrays[Mesh.ARRAY_INDEX] != null else PackedInt32Array()
	if index.is_empty():
		index = PackedInt32Array(range(points.size()))
	var top := hole.end.y
	var bodies: Array[PackedVector2Array] = []
	var cavities: Array[PackedVector2Array] = []
	for line in _outlines(points, index, at, top):
		# front faces are clockwise, so along a body's outline the body lies to the right, and a cavity's runs the other way
		(bodies if Geometry2D.is_polygon_clockwise(line) else cavities).append(line)
	var over := PackedVector2Array([Vector2(hole.position.x, hole.position.z), Vector2(hole.end.x, hole.position.z),
		Vector2(hole.end.x, hole.end.z), Vector2(hole.position.x, hole.end.z)])
	var back := at.affine_inverse()
	var down := (at.basis.transposed() * Vector3.DOWN).normalized()
	var turned := at.basis.determinant() < 0.0
	for body in bodies:
		var pieces: Array[PackedVector2Array] = Geometry2D.intersect_polygons(body, over)
		for cavity in cavities:
			var left: Array[PackedVector2Array] = []
			for piece in pieces:
				left.append_array(_minus(piece, cavity))
			pieces = left
		for piece in pieces:
			var of := Geometry2D.triangulate_polygon(piece)
			for t in range(0, of.size(), 3):
				var corners := [piece[of[t]], piece[of[t + 1]], piece[of[t + 2]]]
				if ((corners[1] - corners[0]).cross(corners[2] - corners[0]) > 0.0) != turned:
					corners.reverse()
				for c: Vector2 in corners:
					_add(kept, back * Vector3(c.x, top, c.y), down, c)


## `piece` without `cavity`, in pieces that have no hole of their own: cut in two through the cavity first where it lies inside.
static func _minus(piece: PackedVector2Array, cavity: PackedVector2Array) -> Array[PackedVector2Array]:
	var left := Geometry2D.clip_polygons(piece, cavity)
	if not left.any(func(p: PackedVector2Array) -> bool: return Geometry2D.is_polygon_clockwise(p)):
		return left
	var box := Rect2(piece[0], Vector2.ZERO)
	for p in piece:
		box = box.expand(p)
	var middle := 0.0
	for p in cavity:
		middle += p.x / cavity.size()
	var out: Array[PackedVector2Array] = []
	for side: Rect2 in [Rect2(box.position, Vector2(middle - box.position.x, box.size.y)),
			Rect2(Vector2(middle, box.position.y), Vector2(box.end.x - middle, box.size.y))]:
		var half := PackedVector2Array([side.position, Vector2(side.end.x, side.position.y), side.end,
			Vector2(side.position.x, side.end.y)])
		for part in Geometry2D.intersect_polygons(piece, half):
			out.append_array(Geometry2D.clip_polygons(part, cavity))
	return out


## The closed outlines of the surface at the height `top`, as (x, z) in the scene.
static func _outlines(points: PackedVector3Array, index: PackedInt32Array, at: Transform3D, top: float) -> Array[PackedVector2Array]:
	var turned := at.basis.determinant() < 0.0
	var next := {}   # where a line begins -> where it ends, each point named by its place on a grid of THIN_M / 5
	var named := {}
	for i in range(0, index.size(), 3):
		var corner := [at * points[index[i]], at * points[index[i + 1]], at * points[index[i + 2]]]
		var up := Vector2.INF
		var down := Vector2.INF
		for k in 3:
			var a: Vector3 = corner[k]
			var b: Vector3 = corner[(k + 1) % 3]
			# a corner just on the plane counts as over it, for every face alike
			if (a.y >= top) == (b.y >= top):
				continue
			var low := a if a.y < top else b
			var high := b if a.y < top else a
			var p := low.lerp(high, (top - low.y) / (high.y - low.y))
			if a.y < top:
				up = Vector2(p.x, p.z)
			else:
				down = Vector2(p.x, p.z)
		if not up.is_finite() or not down.is_finite():
			continue
		var from := down if turned else up
		var to := up if turned else down
		var ends := [Vector2i((from / (THIN_M * 0.2)).round()), Vector2i((to / (THIN_M * 0.2)).round())]
		if ends[0] == ends[1]:
			continue
		named[ends[0]] = from
		named[ends[1]] = to
		if not next.has(ends[0]):
			next[ends[0]] = []
		next[ends[0]].append(ends[1])
	var out: Array[PackedVector2Array] = []
	while not next.is_empty():
		var first: Vector2i = next.keys()[0]
		var line := PackedVector2Array()
		var here := first
		while next.has(here):
			line.append(named[here])
			var on: Vector2i = next[here].pop_back()
			if next[here].is_empty():
				next.erase(here)
			here = on
			if here == first:
				break
		if here == first and line.size() >= 3:
			out.append(line)
	return out


## One corner more in `arrays`, looking along `normal`, with the picture laid flat in metres.
static func _add(arrays: Array, place: Vector3, normal: Vector3, flat: Vector2) -> void:
	for kind in [Mesh.ARRAY_VERTEX, Mesh.ARRAY_NORMAL, Mesh.ARRAY_TANGENT, Mesh.ARRAY_COLOR, Mesh.ARRAY_TEX_UV, Mesh.ARRAY_TEX_UV2]:
		if arrays[kind] == null:
			continue
		var values: Variant = arrays[kind]
		match kind:
			Mesh.ARRAY_VERTEX:
				values.append(place)
			Mesh.ARRAY_NORMAL:
				values.append(normal)
			Mesh.ARRAY_TANGENT:
				values.append_array([1.0, 0.0, 0.0, 1.0])
			Mesh.ARRAY_COLOR:
				values.append(values[0] if not values.is_empty() else Color.WHITE)
			_:
				values.append(flat)
		arrays[kind] = values


## A face without a size, in the form of `arrays`.
static func _speck(arrays: Array) -> Array:
	return _mixed(arrays, [[[0, 0, 0], Vector3.RIGHT], [[0, 0, 0], Vector3.RIGHT], [[0, 0, 0], Vector3.RIGHT]],
		(arrays[Mesh.ARRAY_VERTEX] as PackedVector3Array).size())
