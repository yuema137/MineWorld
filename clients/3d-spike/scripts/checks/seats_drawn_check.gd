extends SceneTree

## Every seat of the fixture is drawn where it was measured (#1181), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/seats_drawn_check.gd [-- --record]
##
## `tools/cli/tests/fixtures/seat-surfaces.json` holds under `drawn` one row per seat: its world and point, the furnishing
## it belongs to, the place-local point a person's hips are drawn at (mm), and what is drawn there: the height of the
## surface above what the furnishing stands on, and how far the surface reaches from that point to the west, east, south
## and north (mm). The worlds are drawn from their recorded observations, as the running client draws them, and measured
## again. A row fails when the height is off by more than HEIGHT_MM or an extent by more than EXTENT_MM.
##
## So a change of the drawing code, of a model or of a binding fails here exactly when it moves a seat, and one that
## moves none (a bread rack, a departures board) does not.
##
## Every sit point of those worlds has a row. The exceptions are the benches of BENCHES, three seats each, which only the
## `--sit-points` gate of the running client measures; one that is gone, or has a row by now, fails too.
##
## `--record` prints the rows as measured, for the fixture. Prints `[FAIL] …` lines and `seats_drawn_check: PASS|FAIL`.

const FIXTURE := "res://../../tools/cli/tests/fixtures/seat-surfaces.json"
const HEIGHT_MM := 1.0
const EXTENT_MM := 6.0
## The surface goes on while the next point, STEP_M further, is no more than LEVEL_M higher or lower.
const STEP_M := 0.005
const LEVEL_M := 0.02
const LONGEST_M := 0.6
## The seat is looked for this far above and below its recorded height.
const WINDOW_M := 0.12
const BENCHES := {
	"social-cafe": ["park-bench-east", "park-bench-west", "street-bench-north", "street-bench-south"],
	"market-town": ["park-bench-east", "park-bench-west", "street-bench-north", "street-bench-south"],
}
const WAYS := {"west": Vector3.LEFT, "east": Vector3.RIGHT, "south": Vector3.BACK, "north": Vector3.FORWARD}


func _init() -> void:
	# Deferred: during _init the root is not yet in the tree.
	_run.call_deferred()


func _run() -> void:
	var rows: Array = JSON.parse_string(FileAccess.get_file_as_string(FIXTURE))["drawn"]
	var record := OS.get_cmdline_user_args().has("--record")
	var fails := 0
	var worlds := {}
	for row: Dictionary in rows:
		if not worlds.has(row["world"]):
			worlds[row["world"]] = RecordedWorld.draw(row["world"], root)
	for i in 2:
		await process_frame
	for row: Dictionary in rows:
		var found := _measure(worlds[row["world"]], row)
		if record:
			print("DRAWN ", JSON.stringify(row.merged(found, true)))
			continue
		var wrong := _wrong(row, found)
		if wrong != "":
			fails += 1
			print("[FAIL] %s %s (%s): %s" % [row["world"], row["point"], row["prop"], wrong])
	for world: String in worlds:
		var without := _without_row(worlds[world], rows.filter(func(r: Dictionary) -> bool: return r["world"] == world))
		var benches: Array = BENCHES.get(world, []).map(func(b: String) -> Array: return [b + ".1", b + ".2", b + ".3"])
		var named: Array = benches.reduce(func(all: Array, three: Array) -> Array: return all + three, [])
		for point: String in without.filter(func(k: String) -> bool: return k not in named):
			fails += 1
			print("[FAIL] %s %s: no row says where this seat is drawn" % [world, point])
		for point: String in named.filter(func(k: String) -> bool: return k not in without):
			fails += 1
			print("[FAIL] %s %s: named in BENCHES, but it has a row or is gone" % [world, point])
	print("seats_drawn_check: %s (%d seats)" % ["PASS" if fails == 0 and not rows.is_empty() else "FAIL", rows.size()])
	await SliceQuit.when_drained(self, 0 if fails == 0 and not rows.is_empty() else 1)


## The keys of the sit points `w` discloses that none of `rows` is about.
static func _without_row(w: RecordedWorld, rows: Array) -> Array:
	var out := []
	for place: String in w.furnishings.sit_points:
		for p: Dictionary in w.furnishings.sit_points[place]:
			if not rows.any(func(r: Dictionary) -> bool: return r["point"] == p["key"]):
				out.append(p["key"])
	return out


static func _wrong(row: Dictionary, found: Dictionary) -> String:
	if found.is_empty():
		return "no seat is drawn there"
	var out := PackedStringArray()
	for key: String in ["height_mm"] + WAYS.keys():
		if absf(float(found[key]) - float(row.get(key, INF))) > (HEIGHT_MM if key == "height_mm" else EXTENT_MM):
			out.append("%s %.1f, was %.1f" % [key, found[key], row.get(key, INF)])
	return ", ".join(out)


## The seat of `row` as `w` draws it: { height_mm, west, east, south, north }, or {} where none is drawn.
static func _measure(w: RecordedWorld, row: Dictionary) -> Dictionary:
	for place: String in w.furnishings.sit_points:
		if not w.furnishings.sit_points[place].any(func(p: Dictionary) -> bool: return p["key"] == row["point"]):
			continue
		for piece: Dictionary in w.furnishings.rows[place]:
			if piece["key"] != row["prop"]:
				continue
			var at: Vector3 = w.layout.to_scene(place, {"x": row["at_mm"][0], "y": row["at_mm"][1]})
			at.y = (piece["at"] as Vector3).y
			var seat := at + Vector3.UP * float(row["height_mm"]) * 0.001
			var faces := _faces(w.stage, AABB(seat, Vector3.ZERO).grow(LONGEST_M))
			var top := _top(faces, seat, WINDOW_M)
			if top == -INF:
				return {}
			var out := {"height_mm": snappedf((top - at.y) * 1000.0, 0.1)}
			for way: String in WAYS:
				var p := Vector3(at.x, top, at.z)
				var gone := 0.0
				while gone < LONGEST_M - STEP_M:
					var next := _top(faces, p + (WAYS[way] as Vector3) * STEP_M, LEVEL_M)
					if next == -INF:
						break
					p = Vector3(p.x, next, p.z) + (WAYS[way] as Vector3) * STEP_M
					gone += STEP_M
				out[way] = roundi(gone * 1000.0)
			return out
	return {}


## The drawn triangles that touch `box`, three points each, in the scene's space.
static func _faces(stage: Node3D, box: AABB) -> PackedVector3Array:
	var out := PackedVector3Array()
	for mesh: MeshInstance3D in stage.find_children("*", "MeshInstance3D", true, false):
		if mesh.mesh == null or not mesh.is_visible_in_tree() \
				or not (mesh.global_transform * mesh.get_aabb()).intersects(box):
			continue
		var points: PackedVector3Array = mesh.global_transform * mesh.mesh.get_faces()
		for k in range(0, points.size(), 3):
			if AABB(points[k], Vector3.ZERO).expand(points[k + 1]).expand(points[k + 2]).intersects(box):
				out.append_array(points.slice(k, k + 3))
	return out


## The height of the highest of `faces` straight over or under `p`, no further than `far` from it; -INF for none.
static func _top(faces: PackedVector3Array, p: Vector3, far: float) -> float:
	var best := -INF
	for k in range(0, faces.size(), 3):
		var hit: Variant = Geometry3D.ray_intersects_triangle(p + Vector3.UP * far, Vector3.DOWN,
			faces[k], faces[k + 1], faces[k + 2])
		if hit != null and p.y - (hit as Vector3).y <= far:
			best = maxf(best, (hit as Vector3).y)
	return best
