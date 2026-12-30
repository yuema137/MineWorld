extends SceneTree

## `SliceDrawnInside` on shapes whose inside is known, headless, no world:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/drawn_inside_check.gd
##
## A closed box; a box without its bottom, and just over and under its opening, where cells of the cache have both answers; two
## parts of one thing that overlap; a point under a table's top; a flat and a bent open sheet, and two sheets behind each
## other; a mirrored box; a box turned inside out. Points at the opening of a dome of many triangles, where the first fast
## sum answers otherwise than the exact one. A table's low foot plate as the clip gate takes it (`SliceClipContact.solids`),
## in both orders of its meshes, with the depth in it though a crate beside it is nearer, and a kerb, which is floor; a point
## whose nearest face lies in the next cell of the grid. Then a thing of many triangles: the fast sum against the exact one,
## point by point, within half of CLOSE, and the same answer at every point. Prints `[FAIL] …` lines and
## `drawn_inside_check: PASS|FAIL`; exits non-zero on a failure.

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

	# the number is a half in the opening; here the opening lies in the middle of a row of cells
	var moved := _of([_box(Vector3(0.01, 0.51, 0.01), Vector3.ONE, Vector3.DOWN)])
	_is(moved, Vector3(0.01, 0.014, 0.01), true, "4 mm over the opening of a box without its bottom")
	_is(moved, Vector3(0.01, 0.006, 0.01), false, "4 mm under it, in the same cell")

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

	var two := _of([_box(Vector3.ZERO, Vector3.ONE, Vector3.UP, true), _box(Vector3.DOWN * 0.01, Vector3.ONE, Vector3.UP, true)])
	_reads(two, Vector3(0.0, 0.45, 0.0), 0.919, "5 cm behind two open sheets of one thing (a known wrong answer)")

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
	_dome()
	await _plate()
	print("drawn_inside_check: %s" % ("PASS" if _fails == 0 else "FAIL, %d" % _fails))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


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
			var exact := thing.winding(p, INF)
			worst = maxf(worst, absf(exact - thing.winding(p)))
			inside += int(exact > SliceDrawnInside.INSIDE)
			other += int(thing.has(p) != (exact > SliceDrawnInside.INSIDE))
		print("MANY %d triangles: %d of 400 points inside, the fast sum at most %.4f off" % [of.size() / 3, inside, worst])
		if worst > SliceDrawnInside.CLOSE / 2.0 or other > 0 or inside == 0:
			_fail("a thing of %d triangles: the fast sum is %.4f off, %d of %d points inside, %d answered otherwise" % [
				of.size() / 3, worst, inside, 400, other])


## A dome without a floor, 2,240 triangles: at its opening the number is near a half, and the first sum errs to either side.
func _dome() -> void:
	var ball := SphereMesh.new()
	ball.is_hemisphere = true
	ball.radius = 0.5
	ball.height = 0.5
	var faces := ball.get_faces()
	var open := PackedVector3Array()
	for t in range(0, faces.size(), 3):
		if (faces[t + 2] - faces[t]).cross(faces[t + 1] - faces[t]).normalized().y > -0.99:
			open.append_array(faces.slice(t, t + 3))
	var dome := SliceDrawnInside.new(open)
	var rng := RandomNumberGenerator.new()
	rng.seed = 2
	var asked := 0
	var first := 0
	var other := 0
	for i in 4000:
		var p := Vector3(rng.randf_range(-0.4, 0.4), rng.randf_range(0.0, 0.05), rng.randf_range(-0.4, 0.4))
		var exact := dome.winding(p, INF)
		if absf(exact - 0.5) < 0.004 or absf(exact - 0.5) > 0.1:
			continue
		asked += 1
		first += int((dome.winding(p) > 0.5) != (exact > 0.5))
		other += int(dome.has(p) != (exact > 0.5))
	print("DOME %d triangles: %d points asked, the first sum wrong at %d, the answer at %d" % [open.size() / 3, asked, first, other])
	if other > 0 or first == 0:
		_fail("the opening of a dome: %d of %d answers are wrong, %d first sums" % [other, asked, first])


## A table whose foot plate, 4 cm high, is a mesh of its own, a kerb beside it, and a crate that stands on the plate 1.5 mm
## from the toe. A shelf whose side is 3 mm from a point and one cell further on.
func _plate() -> void:
	for plate_first: bool in [true, false]:
		var top := Node3D.new()
		root.add_child(top)
		var table := Node3D.new()
		table.name = "table"
		top.add_child(table)
		var kerb := Node3D.new()
		kerb.name = "kerb"
		top.add_child(kerb)
		var crate := Node3D.new()
		crate.name = "crate"
		top.add_child(crate)
		var shelf := Node3D.new()
		shelf.name = "shelf"
		top.add_child(shelf)
		var plate := [table, Vector3(0.0, 0.02, 0.0), Vector3(0.6, 0.04, 0.6)]
		var column := [table, Vector3(0.0, 0.4, 0.0), Vector3(0.1, 0.8, 0.1)]
		for part: Array in ([plate, column] if plate_first else [column, plate]) + [[kerb, Vector3(0.0, 0.06, 1.0), Vector3(2.0, 0.12, 0.2)],
				[crate, Vector3(0.3515, 0.25, 0.0), Vector3(0.3, 0.5, 0.3)], [shelf, Vector3(0.0015, 0.25, -1.02), Vector3(0.5, 0.5, 0.5)]]:
			var mi := MeshInstance3D.new()
			mi.mesh = BoxMesh.new()
			(mi.mesh as BoxMesh).size = part[2]
			(part[0] as Node3D).add_child(mi)
			mi.global_position = part[1]
		await process_frame
		var solid := SliceClipContact.solids([top], Vector3.ZERO, 0.0)
		var toe := Vector3(0.2, 0.037, 0.0)
		var name: String = "%s/table" % top.name
		var label := "a toe in a table's foot plate, its mesh %s" % ("first" if plate_first else "last")
		if (solid["things"] as Dictionary).keys() != [name, "%s/crate" % top.name, "%s/shelf" % top.name]:
			_fail("%s: judged are %s, not the table, the crate and the shelf" % [label, (solid["things"] as Dictionary).keys()])
		elif not (solid["things"][name] as SliceDrawnInside).has(toe):
			_fail("%s: outside" % label)
		elif absf(float(SliceClipContact._nearest(solid, toe, name)["d"]) - 0.003) > 1e-5:
			_fail("%s: %.4f m deep, not 0.003" % [label, SliceClipContact._nearest(solid, toe, name)["d"]])
		var next: float = SliceClipContact._nearest(solid, Vector3(0.2485, 0.1, -1.02), "%s/shelf" % top.name)["d"]
		if absf(next - 0.003) > 1e-5:
			_fail("a shelf's side in the next cell: %.4f m away, not 0.003" % next)
		top.queue_free()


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
