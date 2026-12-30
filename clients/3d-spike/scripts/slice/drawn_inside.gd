## Is a point inside a drawn thing? The generalized winding number (A. Jacobson, L. Kavan, O. Sorkine-Hornung, "Robust
## Inside-Outside Segmentation using Generalized Winding Numbers", ACM Trans. Graph. 32(4), 2013): the solid angle that
## all its triangles take up seen from the point, over 4 pi. Inside: over INSIDE. The one rule of this client's checks.
## The character pipeline has the same rule from libigl (`tools/character_pipeline/mwcast/contact.py`).
##
## The number is taken for each drawn thing on its own, never for a scene: two things that stand side by side do not add
## up. The caller gives all triangles of a thing; a thing cut off at some reach is another thing, and open there.
##
## What it says:
##   - a closed surface: 1 inside, 0 outside. Parts of one thing that overlap: 2 where they do, so inside.
##   - a surface with an opening (a box without its bottom): over a half inside it, falling to about a half in the
##     opening. Such a thing has an inside, and its edge lies near the opening.
##   - one flat open sheet (a leaf, a wall drawn as one face): under a half at any point, so nothing is ever inside it. A
##     body that goes through it is not found by this rule.
##   - several open sheets that face one way, close behind each other, in one thing: their numbers add up, so close behind them
##     the rule says inside where nothing is (two sheets of 1 m, 1 cm apart: 0.92 at 5 cm). The caller must know that a thing
##     is drawn so.
##   - a bent open sheet (a cloth, two faces of a corner): over a half close in its fold, on the side its faces turn
##     their backs to, and under it further out. What is counted there is a matter of the bend, not of a body it has.
##   - a surface turned inside out, or drawn twice with both faces: -1 or 0, so nothing is inside.
##
## A thing of many triangles is summed with G. Barill, N. Dickson, R. Schmidt, D. Levin, A. Jacobson, "Fast Winding
## Numbers for Soups and Clouds", ACM Trans. Graph. 37(4), 2018: a group of triangles further away than FAR times its
## radius counts as one dipole, its summed area vectors at their middle; what is nearer is summed exactly. Where that sum
## is within CLOSE of INSIDE, it is taken again with groups CAREFUL times further, so the answer never hangs on the short cut.
##
## Many points are asked about the same thing, so the answer is kept by cell. The number jumps by one through a face and
## changes otherwise only through openings: moved by `h` at a distance of 2 `h` from a straight open edge, by a twelfth
## at the most. So a cell whose middle has no face within twice its half diagonal, and whose number there is further than
## SETTLED from INSIDE, has one answer. In every other cell each point is asked by itself.
class_name SliceDrawnInside
extends RefCounted

const INSIDE := 0.5
## The paper's beta.
const FAR := 2.0
const CLOSE := 0.15
const CAREFUL := 4.0
## The cells' edge, metres, and how far from INSIDE the number in a cell's middle must be to hold for the whole cell.
const CELL_M := 0.02
const SETTLED := 0.25
## Triangles in a group that is not divided further.
const LEAF := 8
enum { OUT, IN, MIXED }

## All triangles, three corners each, sorted into the groups of the tree.
var faces := PackedVector3Array()
var box := AABB()
# the tree, one entry per group: its triangles [_from, _to), its second half (its first follows it; 0: not divided)
var _from := PackedInt32Array()
var _to := PackedInt32Array()
var _second := PackedInt32Array()
# the area vectors' sum, where it acts, and the square of its radius
var _area := PackedVector3Array()
var _middle := PackedVector3Array()
var _radius2 := PackedFloat32Array()
# cell -> OUT, IN or MIXED
var _cells := {}


## Of the triangles `of`, three corners each, clockwise seen from outside (Godot's front faces, `Mesh.get_faces()`).
func _init(of: PackedVector3Array) -> void:
	var count := of.size() / 3
	if count == 0:
		return
	var middles := PackedVector3Array()
	var order := []
	box = AABB(of[0], Vector3.ZERO)
	for t in count:
		middles.append((of[t * 3] + of[t * 3 + 1] + of[t * 3 + 2]) / 3.0)
		order.append(t)
		for k in 3:
			box = box.expand(of[t * 3 + k])
	_group(of, middles, order)


## A drawn mesh's triangles where it stands, front faces outward, a mirrored one's too.
static func triangles(mi: MeshInstance3D) -> PackedVector3Array:
	var out := mi.global_transform * mi.mesh.get_faces()
	if mi.global_transform.basis.determinant() < 0.0:
		for k in range(0, out.size(), 3):
			var b := out[k + 1]
			out[k + 1] = out[k + 2]
			out[k + 2] = b
	return out


## Whether `p` is inside the thing. What is outside its box is outside it.
func has(p: Vector3) -> bool:
	if _from.is_empty() or not box.has_point(p):
		return false
	var cell := Vector3i((p / CELL_M).floor())
	var known: Variant = _cells.get(cell)
	if known == null:
		known = _of_cell((Vector3(cell) + Vector3.ONE * 0.5) * CELL_M)
		_cells[cell] = known
	return _asked(p) > INSIDE if known == MIXED else known == IN


func _asked(p: Vector3) -> float:
	var number := winding(p)
	return winding(p, FAR * CAREFUL) if absf(number - INSIDE) < CLOSE else number


func _of_cell(middle: Vector3) -> int:
	if _near(middle, CELL_M * sqrt(3.0)):
		return MIXED
	var number := _asked(middle)
	return MIXED if absf(number - INSIDE) < SETTLED else IN if number > INSIDE else OUT


## Whether a face may be within `reach` of `p`: whether the box of one is.
func _near(p: Vector3, reach: float) -> bool:
	var todo := PackedInt32Array([0])
	while not todo.is_empty():
		var g := todo[-1]
		todo.resize(todo.size() - 1)
		var far := reach + sqrt(_radius2[g])
		if p.distance_squared_to(_middle[g]) > far * far:
			continue
		if _second[g] != 0:
			todo.append(g + 1)
			todo.append(_second[g])
			continue
		for t in range(_from[g] * 3, _to[g] * 3, 3):
			var face := AABB(faces[t], Vector3.ZERO).expand(faces[t + 1]).expand(faces[t + 2])
			if p.distance_squared_to(p.clamp(face.position, face.end)) <= reach * reach:
				return true
	return false


## Appends the group of the triangles `order` and, below it, its halves.
func _group(of: PackedVector3Array, middles: PackedVector3Array, order: Array) -> void:
	var at := _from.size()
	var bounds := AABB(middles[order[0]], Vector3.ZERO)
	var area := Vector3.ZERO
	var middle := Vector3.ZERO
	var weight := 0.0
	for t: int in order:
		bounds = bounds.expand(middles[t])
		var n := (of[t * 3 + 2] - of[t * 3]).cross(of[t * 3 + 1] - of[t * 3]) * 0.5
		area += n
		middle += middles[t] * n.length()
		weight += n.length()
	middle = middle / weight if weight > 0.0 else bounds.get_center()
	var radius2 := 0.0
	for t: int in order:
		for k in 3:
			radius2 = maxf(radius2, middle.distance_squared_to(of[t * 3 + k]))
	_from.append(faces.size() / 3)
	_to.append(0)
	_second.append(0)
	_area.append(area)
	_middle.append(middle)
	_radius2.append(radius2)
	if order.size() <= LEAF:
		for t: int in order:
			for k in 3:
				faces.append(of[t * 3 + k])
	else:
		var axis := bounds.get_longest_axis_index()
		order.sort_custom(func(a: int, b: int) -> bool: return middles[a][axis] < middles[b][axis])
		var half := order.size() / 2
		_group(of, middles, order.slice(0, half))
		_second[at] = _from.size()
		_group(of, middles, order.slice(half))
	_to[at] = faces.size() / 3


## The winding number at `p`, a group of triangles further than `far` times its radius counted as one; INF: none is.
func winding(p: Vector3, far := FAR) -> float:
	if _from.is_empty():
		return 0.0
	var sum := 0.0
	var far2 := far * far
	var todo := PackedInt32Array([0])
	while not todo.is_empty():
		var g := todo[-1]
		todo.resize(todo.size() - 1)
		var to := _middle[g] - p
		var d2 := to.length_squared()
		if d2 > _radius2[g] * far2:
			sum += _area[g].dot(to) / (d2 * sqrt(d2))
		elif _second[g] != 0:
			todo.append(g + 1)
			todo.append(_second[g])
		else:
			for t in range(_from[g] * 3, _to[g] * 3, 3):
				# A. van Oosterom, J. Strackee, "The Solid Angle of a Plane Triangle", 1983
				var a := faces[t] - p
				var b := faces[t + 1] - p
				var c := faces[t + 2] - p
				var la := a.length()
				var lb := b.length()
				var lc := c.length()
				sum += 2.0 * atan2(a.dot(c.cross(b)), la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb)
	return sum / (4.0 * PI)
