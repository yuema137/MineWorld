## Furnishings drawn by repeating a model (`repeat` in the pack's `furniture/furnishings.yaml`), in every bundled world, from
## its recorded observations: the copies fill the footprint of the solids the world gives the piece and stay on it, and every
## prop on them stands on a drawn board and in no upright (#1149: Lakeside's bread racks stood across their run and through the wall).
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/furniture_runs_check.gd
extends SceneTree

const WORLDS := ["bodies-yard", "lakeside", "market-town", "social-cafe"]
const RECORDED := "res://../../tests/fixtures/observations/layout/%s.json"
## A model may reach this far past its solid: the edge of a board, not a turned piece.
const OVER_M := 0.05
## A run may end this far short of its solid at either end: less than a model fits there.
const SHORT_M := 0.25
## A prop's underside this near to a board stands on it.
const ON_M := 0.01

var _fails := 0
var _runs := 0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var furnishings := SliceFurnishings.load_pack(SlicePack.select().dir)
	for world in WORLDS:
		for frame in JSON.parse_string(FileAccess.get_file_as_string(RECORDED % world)):
			var seen := MineWorldObservation.new(frame)
			await _place(world, seen.place(), seen.component_value(seen.place(), "place-shape"), furnishings)
	_check(_runs > 0, "a bundled world has a run of furniture", "none")
	print("furniture_runs_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _place(world: String, place: String, shape: Dictionary, furnishings: SliceFurnishings) -> void:
	for piece in shape.get("furnishings", []):
		var bound := furnishings.resolve(piece["kind"])
		if bound == "" or not bool(furnishings.kinds[bound].get("repeat", false)):
			continue
		_runs += 1
		var alone := shape.duplicate()
		alone["furnishings"] = [piece]
		var node := Node3D.new()
		root.add_child(node)
		var rows := furnishings.build(node, place, alone, Vector3.ZERO)
		await process_frame
		var label := "%s, place %s, %s" % [world, place, piece["key"]]
		var solid: Array = SliceFurnishings._solid_box(SliceFurnishings._named(shape["solids"], piece["key"])[0], Vector3.ZERO)
		var footprint := AABB(solid[0] - Vector3(solid[1], 0.0, solid[2]) * 0.5, Vector3(solid[1], solid[3], solid[2]))
		var props: Array = rows[0]["dressing"]
		# beside each model stands its hull for the camera, which is not drawn
		var nodes := node.get_children().filter(func(n: Node) -> bool: return not n is StaticBody3D)
		var copies := nodes.slice(0, nodes.size() - props.size())
		var drawn := SliceProps.placed_box(copies[0])
		for copy: Node3D in copies:
			drawn = drawn.merge(SliceProps.placed_box(copy))
		var over := maxf(maxf(footprint.position.x - drawn.position.x, drawn.end.x - footprint.end.x),
			maxf(footprint.position.z - drawn.position.z, drawn.end.z - footprint.end.z))
		_check(over <= OVER_M, "%s: %d copies stay on their footprint" % [label, copies.size()], "%.2f m past it" % over)
		var along := footprint.get_longest_axis_index()
		var short := maxf(drawn.position[along] - footprint.position[along], footprint.end[along] - drawn.end[along])
		_check(short <= SHORT_M, "%s: %d copies fill its length" % [label, copies.size()], "%.2f m bare at an end" % short)
		var faces := []
		for copy in copies:
			for mesh: MeshInstance3D in copy.find_children("*", "MeshInstance3D", true, false):
				var points := mesh.mesh.get_faces()
				for i in range(0, points.size(), 3):
					faces.append([mesh.global_transform * points[i], mesh.global_transform * points[i + 1], mesh.global_transform * points[i + 2]])
		for prop: Node3D in nodes.slice(copies.size()):
			_stands(label, prop, faces)
		node.free()


## `prop` stands on a drawn board, and nothing of `faces` is inside it.
func _stands(label: String, prop: Node3D, faces: Array) -> void:
	var box := SliceProps.true_box(prop)
	var middle := box.get_center()
	var below := INF
	var through := 0
	var body := AABB(box.position + Vector3(0.0, ON_M, 0.0), box.size - Vector3(0.0, ON_M, 0.0)).grow(-0.002)
	for face in faces:
		var hit: Variant = Geometry3D.ray_intersects_triangle(middle, Vector3.DOWN, face[0], face[1], face[2])
		if hit != null:
			below = minf(below, absf(box.position.y - hit.y))
		through += int(_reaches(face, body))
	_check(below <= ON_M, "%s: %s stands on a board" % [label, prop.name], "%.3f m from the nearest below" % below)
	_check(through == 0, "%s: %s stands in no upright" % [label, prop.name], "%d faces inside it" % through)


static func _reaches(face: Array, box: AABB) -> bool:
	var left := PackedVector3Array(face)
	for side: Plane in [Plane(Vector3.LEFT, -box.position.x), Plane(Vector3.RIGHT, box.end.x), Plane(Vector3.DOWN, -box.position.y),
			Plane(Vector3.UP, box.end.y), Plane(Vector3.FORWARD, -box.position.z), Plane(Vector3.BACK, box.end.z)]:
		if left.size() >= 3:
			left = Geometry3D.clip_polygon(left, side)
	return left.size() >= 3


func _check(ok: bool, what: String, found: String) -> void:
	if not ok:
		_fails += 1
	print("  ok: %s" % what if ok else "[FAIL] %s: %s" % [what, found])
