## A round table is a table to sit at, in any world (#1217): whatever model the pack binds to `table.round` leaves room for the
## knees under its top, has a top as wide as people are seated round, and the world's data alone says where it stands and which
## way it faces. The world here is none of the bundled ones, and neither is the second pack.
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/table_room_check.gd
extends SceneTree

const KIND := "table.round"
## Two tables of a tavern that no bundled world has: middle and facing as a world gives them (mm, millidegrees), and the
## solids it keeps free for them, of two sizes.
const TAVERN := {"furnishings": [
	{"key": "by-the-hearth", "kind": KIND, "at": {"x": -2350, "y": 6120}, "facing": 40000},
	{"key": "under-the-stairs", "kind": KIND + ".scrubbed", "at": {"x": 4980, "y": 1770}, "facing": 305000}], "solids": [
	{"furnishing": "by-the-hearth", "min": {"x": -2770, "y": 5700}, "max": {"x": -1930, "y": 6540}, "height": 760},
	{"furnishing": "under-the-stairs", "min": {"x": 4480, "y": 1320}, "max": {"x": 5480, "y": 2220}, "height": 760}]}
## Shins and knees of a seated person are between these heights over the floor, and nothing of the table may be there further
## than COLUMN_M from its middle, metres.
const KNEES := [0.15, 0.60]
const COLUMN_M := 0.20
## How far the middle of what is drawn may be from the middle the world gives, metres.
const NEAR_M := 0.03

var _fails := 0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var pack := SliceFurnishings.load_pack(SlicePack.select().dir)
	var bound: Dictionary = pack.kinds[pack.resolve(KIND)]
	await _tavern("the default pack", pack, String(bound["model"]), int(bound["front_md"]))
	# another pack: another model and another front, by data alone
	var other := SliceFurnishings.new()
	other.kinds = {"table": {"model": "round_wooden_table_02", "front_md": 77000}}
	await _tavern("another pack", other, "round_wooden_table_02", 77000, false)
	print("table_room_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _tavern(name: String, pack: SliceFurnishings, model: String, front_md: int, to_sit_at := true) -> void:
	var node := Node3D.new()
	root.add_child(node)
	var rows := pack.build(node, "tavern", TAVERN, Vector3.ZERO)
	await process_frame
	for i in rows.size():
		var piece: Dictionary = TAVERN["furnishings"][i]
		var label := "%s, %s" % [name, piece["key"]]
		var middle := MineWorldSpace.to_3d(piece["at"])
		_check(rows[i]["model"] == model, "%s: drawn by the pack's model" % label, rows[i]["model"])
		var yaw := deg_to_rad((front_md - int(piece["facing"])) / 1000.0)
		var drawn := node.get_node(String(piece["key"])) as Node3D
		_check(absf(angle_difference(drawn.global_rotation.y, yaw)) < 0.001, "%s: turned as world and pack say" % label,
			"%.3f, not %.3f" % [drawn.global_rotation.y, yaw])
		var box := SliceProps.placed_box(drawn)
		var off := Vector2(box.get_center().x - middle.x, box.get_center().z - middle.z).length()
		_check(off <= NEAR_M, "%s: stands where the world says" % label, "%.3f m away" % off)
		if to_sit_at:
			_room(label, drawn, middle, SliceFurnishings._named(TAVERN["solids"], String(piece["key"]))[0])
	node.free()


## Room for the knees, and a top no wider than the solid the world gives this table.
func _room(label: String, drawn: Node3D, middle: Vector3, solid: Dictionary) -> void:
	var out_to := 0.0
	var wide := 0.0
	for mesh: MeshInstance3D in drawn.find_children("*", "MeshInstance3D", true, false) \
			+ (([drawn] as Array[Node]) if drawn is MeshInstance3D else ([] as Array[Node])):
		var points := mesh.mesh.get_faces()
		for i in range(0, points.size(), 3):
			var face := PackedVector3Array()
			for k in 3:
				face.append(mesh.global_transform * points[i + k] - middle)
				wide = maxf(wide, Vector2(face[k].x, face[k].z).length() * 2.0)
			# what of the face is between the two heights: a long leg may have no corner there
			for side: Plane in [Plane(Vector3.DOWN, -KNEES[0]), Plane(Vector3.UP, KNEES[1])]:
				if face.size() >= 3:
					face = Geometry3D.clip_polygon(face, side)
			for p in face:
				out_to = maxf(out_to, Vector2(p.x, p.z).length())
	_check(wide > 0.0, "%s: something is drawn" % label, "nothing")
	_check(out_to <= COLUMN_M, "%s: room for the knees" % label, "it reaches %.2f m from the middle at their height" % out_to)
	var given: Array = SliceFurnishings._solid_box(solid, Vector3.ZERO)
	var free := minf(given[1], given[2])
	_check(wide <= free, "%s: its top is within the room the world gives it" % label, "%.3f m wide, not %.3f" % [wide, free])


func _check(ok: bool, what: String, found: String) -> void:
	if not ok:
		_fails += 1
	print("  ok: %s" % what if ok else "[FAIL] %s: %s" % [what, found])
