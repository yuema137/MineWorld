## A drawn mesh with a box cut out of it: what of its faces lies in the box is gone, and the rest is drawn as before.
## Levels of detail, shadow meshes, bones, blend shapes and custom channels are not carried over; the houses' art has none.
class_name SliceCutMesh
extends RefCounted

## A piece this thin, in metres, counts as nothing.
const THIN_M := 0.0005


## `mesh`, drawn at `at`, without what lies in `hole` (a box of the scene's axes); null when nothing does.
static func without(mesh: Mesh, at: Transform3D, hole: AABB) -> ArrayMesh:
	var out := ArrayMesh.new()
	var cut := false
	for s in mesh.get_surface_count():
		var arrays := mesh.surface_get_arrays(s)
		var kept := _surface_without(arrays, at, hole)
		if not kept.is_empty():
			cut = true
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


## A face without a size, in the form of `arrays`.
static func _speck(arrays: Array) -> Array:
	return _mixed(arrays, [[[0, 0, 0], Vector3.RIGHT], [[0, 0, 0], Vector3.RIGHT], [[0, 0, 0], Vector3.RIGHT]],
		(arrays[Mesh.ARRAY_VERTEX] as PackedVector3Array).size())
