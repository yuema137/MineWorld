extends SceneTree

## `SliceDrawnInside` on shapes whose inside is known, headless, no world:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/drawn_inside_check.gd
##
## A closed box; a box without its bottom; two parts of one thing that overlap; a point under a table's top; a flat and a
## bent open sheet; a mirrored box; a box turned inside out. Then a thing of many triangles: the fast sum against the exact one, point by
## point, within half of CLOSE, and the same answer at every point. Prints `[FAIL] …` lines and `drawn_inside_check: PASS|FAIL`; exits non-zero on a failure.

## A probe this far from a face is still on its own side of it.
const NEAR_M := 0.001

var _fails := 0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var half := 0.5 - NEAR_M
	var closed := _of([_box(Vector3.ZERO, Vector3.ONE)])
	for side: Vector3 in [Vector3.UP, Vector3.DOWN, Vector3.LEFT, Vector3.RIGHT, Vector3.FORWARD, Vector3.BACK]:
		_is(closed, side * half, true, "a closed box, 1 mm inside its side %s" % side)
		_is(closed, side * (0.5 + NEAR_M), false, "a closed box, 1 mm outside its side %s" % side)
	_reads(closed, Vector3.ZERO, 1.0, "the middle of a closed box")

	var bottomless := _of([_box(Vector3.ZERO, Vector3.ONE, Vector3.DOWN)])
	_is(bottomless, Vector3.ZERO, true, "the middle of a box without its bottom")
	_is(bottomless, Vector3.UP * half, true, "under the lid of a box without its bottom")
	_is(bottomless, Vector3.DOWN * 0.6, false, "below a box without its bottom")
	_reads(bottomless, Vector3.ZERO, 5.0 / 6.0, "the middle of a box without one of six equal sides")

	# a post that goes 10 cm up into a slab: over a point low in the post, the next face is the slab's underside
	var post := _box(Vector3(0.0, 0.5, 0.0), Vector3(0.1, 1.0, 0.1))
	var slab := _box(Vector3(0.0, 0.95, 0.0), Vector3(1.0, 0.1, 1.0))
	var table := _of([post, slab])
	_is(table, Vector3(0.0, 0.3, 0.0), true, "in a table's post, under its top")
	_is(table, Vector3(0.0, 0.95, 0.0), true, "where a table's post and top overlap")
	_reads(table, Vector3(0.0, 0.95, 0.0), 2.0, "where two parts of one thing overlap")
	_is(table, Vector3(0.4, 0.95, 0.0), true, "in a table's top")
	_is(table, Vector3(0.4, 0.5, 0.0), false, "under a table's top, beside its post")
	_is(table, Vector3(0.4, 0.9 - NEAR_M, 0.0), false, "1 mm under a table's top")

	# turned, so that its box has room for the points beside it
	var turn := Basis(Vector3(1.0, 0.0, 1.0).normalized(), 0.6)
	var sheet := _of([Transform3D(turn, Vector3.ZERO) * _box(Vector3.ZERO, Vector3.ONE, Vector3.UP, true)])
	for y: float in [-0.1, -NEAR_M, NEAR_M, 0.1]:
		var beside := turn * Vector3(0.1, 0.5 + y, 0.1)
		_is(sheet, beside, false, "%.3f m from a flat open sheet" % y)
		if not sheet.box.has_point(beside):
			_fail("%.3f m from a flat open sheet: the point is not in its box, so the number is not asked" % y)
	var bent := _of([_box(Vector3.ZERO, Vector3.ONE, Vector3.UP, true), _box(Vector3.ZERO, Vector3.ONE, Vector3.RIGHT, true)])
	_is(bent, Vector3(0.45, 0.45, 0.0), true, "5 cm deep in the fold of a bent sheet")
	_is(bent, Vector3.ZERO, false, "half a metre out of the fold of a bent sheet")

	var mirrored := MeshInstance3D.new()
	mirrored.mesh = BoxMesh.new()
	root.add_child(mirrored)
	mirrored.global_transform = Transform3D(Basis.from_scale(Vector3(-1.0, 1.0, 1.0)), Vector3(2.0, 0.0, 0.0))
	_reads(SliceDrawnInside.new(SliceDrawnInside.triangles(mirrored)), Vector3(2.0, 0.0, 0.0), 1.0, "a mirrored box")
	var turned := _box(Vector3.ZERO, Vector3.ONE)
	turned.reverse()
	_is(_of([turned]), Vector3.ZERO, false, "a box turned inside out")
	_is(_of([]), Vector3.ZERO, false, "nothing drawn")
	_many()
	print("drawn_inside_check: %s" % ("PASS" if _fails == 0 else "FAIL, %d" % _fails))
	quit(0 if _fails == 0 else 1)


## A ring with a ball through its side, 8,000 triangles, with a tenth of them taken out.
func _many() -> void:
	var ring := TorusMesh.new()
	ring.inner_radius = 0.3
	ring.outer_radius = 0.5
	var ball := SphereMesh.new()
	ball.radius = 0.2
	ball.height = 0.4
	var faces := ring.get_faces()
	faces.append_array(Transform3D(Basis.IDENTITY, Vector3(0.45, 0.05, 0.0)) * ball.get_faces())
	var holed := PackedVector3Array()
	for t in faces.size() / 3:
		if t % 10 != 0:
			holed.append_array(faces.slice(t * 3, t * 3 + 3))
	var rng := RandomNumberGenerator.new()
	rng.seed = 1
	for of: PackedVector3Array in [faces, holed]:
		var thing := SliceDrawnInside.new(of)
		var worst := 0.0
		var inside := 0
		var other := 0
		for i in 400:
			var p := Vector3(rng.randf_range(-0.7, 0.7), rng.randf_range(-0.3, 0.3), rng.randf_range(-0.7, 0.7))
			var exact := thing.winding(p, true)
			worst = maxf(worst, absf(exact - thing.winding(p)))
			inside += int(exact > SliceDrawnInside.INSIDE)
			other += int(thing.has(p) != (exact > SliceDrawnInside.INSIDE))
		print("MANY %d triangles: %d of 400 points inside, the fast sum at most %.4f off" % [of.size() / 3, inside, worst])
		if worst > SliceDrawnInside.CLOSE / 2.0 or other > 0 or inside == 0:
			_fail("a thing of %d triangles: the fast sum is %.4f off, %d of %d points inside, %d answered otherwise" % [
				of.size() / 3, worst, inside, 400, other])


func _of(parts: Array) -> SliceDrawnInside:
	var all := PackedVector3Array()
	for part: PackedVector3Array in parts:
		all.append_array(part)
	return SliceDrawnInside.new(all)


## A box's triangles, without its side `without`, or that side `alone`.
func _box(middle: Vector3, size: Vector3, without := Vector3.ZERO, alone := false) -> PackedVector3Array:
	var mesh := BoxMesh.new()
	mesh.size = size
	var faces := mesh.get_faces()
	var out := PackedVector3Array()
	for t in range(0, faces.size(), 3):
		var out_of := (faces[t + 2] - faces[t]).cross(faces[t + 1] - faces[t]).normalized()
		if without == Vector3.ZERO or (out_of.dot(without) > 0.9) == alone:
			for k in 3:
				out.append(faces[t + k] + middle)
	return out


func _is(thing: SliceDrawnInside, p: Vector3, inside: bool, what: String) -> void:
	if thing.has(p) != inside:
		_fail("%s: %s, its winding number is %.3f" % [what, "outside" if inside else "inside", thing.winding(p)])


func _reads(thing: SliceDrawnInside, p: Vector3, number: float, what: String) -> void:
	if absf(thing.winding(p) - number) > 0.001:
		_fail("%s: its winding number is %.3f, not %.3f" % [what, thing.winding(p), number])


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)
