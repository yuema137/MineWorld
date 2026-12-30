## A lamp of the houses' art that hangs indoors, as the one behind each closed shop's window, throws no shadow (a pack's
## models say so), so it shone through the wall into a plainly drawn room next to it (#1150, C-10). It reaches only as far as
## the nearest such room, and one that hangs in what became such a room is out, as the art around it is cut away.
##
## Indoors is: a level surface of the art lies over the lamp and AROUND_M to each side of it, wider than its own shade. A
## street lantern has only its hood and at most a tree's crown over it, and keeps its light on the street; what of that passes
## a wall still does.
class_name SliceWindowLamps
extends RefCounted

const AROUND_M := 0.4
## Two points of a level surface differ in height by less than this.
const LEVEL_M := 0.02
## The lamp's own range, and whether it hangs indoors, kept on it.
const OWN := "own_range"
const INDOORS := "indoors"


## Gives every shadowless lamp of `art` that hangs indoors its own range, or less: up to the nearest of `rooms` (scene boxes).
static func limit(art: Array, rooms: Array[AABB]) -> void:
	for lamp in of(art):
		if not lamp.has_meta(OWN):
			lamp.set_meta(OWN, lamp.omni_range)
		var own: float = lamp.get_meta(OWN)
		var at := lamp.global_position
		var range_m := own
		for room in rooms:
			range_m = minf(range_m, at.distance_to(at.clamp(room.position, room.end)))
		if range_m < own and not lamp.has_meta(INDOORS):
			lamp.set_meta(INDOORS, _roofed(at, art))
		if not lamp.get_meta(INDOORS, true):
			continue
		lamp.omni_range = range_m
		lamp.visible = range_m > 0.0


## The lamps of `art` that throw no shadow.
static func of(art: Array) -> Array[OmniLight3D]:
	var out: Array[OmniLight3D] = []
	for top: Variant in art:
		if is_instance_valid(top):
			for lamp: OmniLight3D in (top as Node).find_children("*", "OmniLight3D", true, false):
				if not lamp.shadow_enabled:
					out.append(lamp)
	return out


static func _roofed(at: Vector3, art: Array) -> bool:
	var points := [at, at + Vector3.RIGHT * AROUND_M, at + Vector3.LEFT * AROUND_M, at + Vector3.BACK * AROUND_M, at + Vector3.FORWARD * AROUND_M]
	var over: Array = points.map(func(_p: Vector3) -> Array: return [])
	for top: Variant in art:
		if not is_instance_valid(top):
			continue
		for mi: MeshInstance3D in (top as Node).find_children("*", "MeshInstance3D", true, false):
			if mi.mesh == null:
				continue
			var box := (mi.global_transform * mi.get_aabb()).grow(AROUND_M)
			if at.x < box.position.x or at.x > box.end.x or at.z < box.position.z or at.z > box.end.z or at.y > box.end.y:
				continue
			var to := mi.global_transform.affine_inverse()
			var faces := mi.mesh.get_faces()
			for i in range(0, faces.size(), 3):
				for k in points.size():
					var hit: Variant = Geometry3D.ray_intersects_triangle(to * points[k], to.basis * Vector3.UP, faces[i], faces[i + 1], faces[i + 2])
					if hit != null:
						over[k].append((mi.global_transform * (hit as Vector3)).y)
	return over[0].any(func(y: float) -> bool:
		return over.all(func(ys: Array) -> bool: return ys.any(func(other: float) -> bool: return absf(other - y) < LEVEL_M)))
