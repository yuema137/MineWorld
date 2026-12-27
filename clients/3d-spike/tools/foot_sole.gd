## The drawn underside of a body's feet, for the walking course (`feet_course.gd`; #1002).
##
## The course reads a foot's clearance at its support points, the few vertices that can touch a flat floor. A kerb's edge
## crosses the shoe between them: the clearance at the nearest support point over the kerb is then not the clearance of
## the shoe at the edge. This class finds where a step in the ground crosses the mesh itself and reads the clearance
## there. It is a measurement only: nothing in the client uses it.
class_name FootSole
extends RefCounted

const BONES := ["Foot", "Toes"]
## A vertex this near the foot's lowest one, standing at rest, belongs to the underside (the sole and the toe's rise).
const BAND_M := 0.05
## Two neighbouring vertices whose grounds differ by this much have a step between them; the course's uneven patch rises
## less than that over a shoe's longest mesh edge.
const STEP_M := 0.02
## Halvings of a mesh edge toward the step: a 30 mm edge is resolved to 0.03 mm.
const HALVINGS := 10

var _h: Human
## side -> {"v": [[bind-space vertex, bones, weights, binds]], "edges": PackedInt32Array of vertex pairs}
var _sides := {}


static func of(h: Human) -> FootSole:
	var out := FootSole.new()
	out._h = h
	for side: String in ["left", "right"]:
		out._sides[side] = out._read(side.capitalize())
	return out


## Whether the mesh was found and read whole for both feet.
func measured() -> bool:
	return not (_sides["left"]["edges"] as PackedInt32Array).is_empty() \
		and not (_sides["right"]["edges"] as PackedInt32Array).is_empty()


## The least clearance of `side`'s underside above a step's edge that crosses it, `{"m": clearance, "at": world point,
## "ground": height}`; {} when no step crosses it. `ground` gives the drawn surface's height under a world point, or null.
func over_step(side: String, ground: Callable) -> Dictionary:
	var points := _skinned(side)
	var heights: Array = []
	for p in points:
		heights.append(ground.call(p))
	var best := {}
	var edges: PackedInt32Array = _sides[side]["edges"]
	for e in range(0, edges.size(), 2):
		var i := edges[e]
		var j := edges[e + 1]
		if heights[i] == null or heights[j] == null or absf(float(heights[i]) - float(heights[j])) < STEP_M:
			continue
		var low := points[i] if float(heights[i]) < float(heights[j]) else points[j]
		var high := points[j] if float(heights[i]) < float(heights[j]) else points[i]
		var low_y := minf(float(heights[i]), float(heights[j]))
		var high_y := maxf(float(heights[i]), float(heights[j]))
		for k in HALVINGS:
			var mid := (low + high) * 0.5
			var y: Variant = ground.call(mid)
			if y == null:
				break
			if float(y) > (low_y + high_y) * 0.5:
				high = mid
				high_y = float(y)
			else:
				low = mid
				low_y = float(y)
		if high_y - low_y >= STEP_M and high.y - high_y < float(best.get("m", INF)):
			best = {"m": high.y - high_y, "at": high, "ground": high_y}
	return best


func _skinned(side: String) -> PackedVector3Array:
	var sk := _h.skeleton
	var poses := {}
	var out := PackedVector3Array()
	for row: Array in _sides[side]["v"]:
		var p := Vector3.ZERO
		for k in (row[1] as PackedInt32Array).size():
			var b: int = row[1][k]
			if not poses.has(b):
				poses[b] = sk.global_transform * sk.get_bone_global_pose(b)
			p += ((poses[b] as Transform3D) * (row[3][k] as Transform3D) * (row[0] as Vector3)) * float(row[2][k])
		out.append(p)
	return out


func _read(prefix: String) -> Dictionary:
	var sk := _h.skeleton
	var wanted := BONES.map(func(b: String) -> int: return sk.find_bone(prefix + b))
	var rows: Array = []
	var pairs: Array = []
	var rest: Array[float] = []
	for mi: MeshInstance3D in sk.find_children("*", "MeshInstance3D", true, false):
		if not mi.visible or mi.skin == null or mi.mesh == null:
			continue
		var skin := mi.skin
		for s in mi.mesh.get_surface_count():
			var read := SkinArrays.read(mi.mesh, s, skin.get_bind_count(), "FootSole: %s" % mi.name)
			if read.has("unreadable"):
				return {"v": [], "edges": PackedInt32Array()}
			if not read.has("v"):
				continue
			var kept := {}
			for i in (read["v"] as PackedVector3Array).size():
				var row := _row(sk, skin, read, i)
				if row[4] in wanted:
					kept[i] = rows.size()
					rows.append(row)
					rest.append(row[5])
			var index: Variant = mi.mesh.surface_get_arrays(s)[Mesh.ARRAY_INDEX]
			var tris: PackedInt32Array = index if index != null else PackedInt32Array(range((read["v"] as PackedVector3Array).size()))
			for t in range(0, tris.size(), 3):
				for k in 3:
					var a := tris[t + k]
					var b := tris[t + (k + 1) % 3]
					if kept.has(a) and kept.has(b):
						pairs.append([mini(kept[a], kept[b]), maxi(kept[a], kept[b])])
	var lowest: float = rest.min() if not rest.is_empty() else 0.0
	var number := {}
	var out: Array = []
	for i in rows.size():
		if rest[i] <= lowest + BAND_M:
			number[i] = out.size()
			out.append(rows[i])
	var edges := {}
	for p: Array in pairs:
		if number.has(p[0]) and number.has(p[1]):
			edges[Vector2i(number[p[0]], number[p[1]])] = true
	var flat := PackedInt32Array()
	for e: Vector2i in edges:
		flat.append_array([e.x, e.y])
	return {"v": out, "edges": flat}


## One vertex: [bind-space vertex, bones, weights, binds, the bone that holds it most, its height at rest].
func _row(sk: Skeleton3D, skin: Skin, read: Dictionary, i: int) -> Array:
	var per: int = read["per"]
	var v: Vector3 = (read["v"] as PackedVector3Array)[i]
	var bones := PackedInt32Array()
	var weights := PackedFloat32Array()
	var binds: Array[Transform3D] = []
	var most := -1
	var most_w := 0.0
	var p := Vector3.ZERO
	for k in per:
		var w: float = read["bw"][i * per + k]
		if w <= 0.0:
			continue
		var b: int = read["bi"][i * per + k]
		var bone := skin.get_bind_bone(b)
		bone = bone if bone >= 0 else sk.find_bone(skin.get_bind_name(b))
		bones.append(bone)
		weights.append(w)
		binds.append(skin.get_bind_pose(b))
		p += (sk.get_bone_global_rest(bone) * skin.get_bind_pose(b) * v) * w
		if w > most_w:
			most_w = w
			most = bone
	return [v, bones, weights, binds, most, (_h.global_transform.affine_inverse() * sk.global_transform * p).y]
