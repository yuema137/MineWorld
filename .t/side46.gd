extends SceneTree
const ONLY := ["alba-ferreira|table-2.1|L", "alice-moreau|table-1.2|R", "alice-moreau|table-3.2|R", "bob-achterberg|table-3.2|R", "bruno-lindqvist|table-3.2|R", "dario-russo|table-3.2|R", "felix-okafor|table-1.2|L", "felix-okafor|table-1.2|R", "felix-okafor|table-3.2|R", "finn-halvorsen|table-1.2|L", "finn-halvorsen|table-1.2|R", "finn-halvorsen|table-2.1|L", "finn-halvorsen|table-3.2|L", "finn-halvorsen|table-3.2|R", "greta-novak|table-2.1|L", "hana-sato|table-1.2|R", "hana-sato|table-3.1|L", "hana-sato|table-3.2|R", "nils-aaltonen|table-1.2|L", "nils-aaltonen|table-1.2|R", "nils-aaltonen|table-3.2|R", "otto-brandt|table-1.2|R", "otto-brandt|table-3.2|R", "vera-lindgren|table-1.1|L", "vera-lindgren|table-2.2|L", "vera-lindgren|table-3.1|L", "wes-calloway|table-1.2|L", "wes-calloway|table-1.2|R", "wes-calloway|table-2.1|L", "wes-calloway|table-3.2|L", "wes-calloway|table-3.2|R"]
## Scratch: parts of seated bodies inside the tables of the café, by SliceDrawnInside. -- DELTAS (degrees, comma separated)
const PARTS := {"thigh": ["UpperLeg"], "foot": ["Foot", "Toes"], "shin": ["LowerLeg"], "arm": ["UpperArm", "LowerArm"],
	"hand": ["Hand", "Metacarpal", "Proximal", "Intermediate", "Distal"]}
const WORLD := "social-cafe"
const CELL := 0.05

func _init() -> void:
	_run.call_deferred()

func part_of(bone: String) -> String:
	for name: String in PARTS:
		if (PARTS[name] as Array).any(func(end: String) -> bool: return bone.ends_with(end)):
			return name
	return "trunk"

func _run() -> void:
	var deltas := []
	for d in OS.get_cmdline_user_args()[0].split(","):
		deltas.append(Vector2(float(d.split(":")[0]), float(d.split(":")[1])))
	var got := SliceProbeSeat.requested_bodies(SliceCast.load_pack(SlicePack.select().dir), PackedStringArray())
	print("MISSING ", got["missing"].size(), " BODIES ", got["bodies"].size())
	var w := RecordedWorld.draw(WORLD, root)
	for i in 3:
		await physics_frame
	var overlap := SliceClipContact.new().overlap_m
	print("OVERLAP ", overlap)
	var tables := []
	for place: Node in w.drawn.get_node(NodePath(SliceFurnishings.NODE_NAME)).get_children():
		for piece: Dictionary in w.furnishings.rows.get(String(place.name), []):
			if not (String(piece["kind"]).begins_with("table") or String(piece["kind"]).contains("chair")):
				continue
			var node := place.get_node(NodePath(String(piece["key"]).validate_node_name())) as Node3D
			var faces := PackedVector3Array()
			var meshes := node.find_children("*", "MeshInstance3D", true, false)
			if node is MeshInstance3D:
				meshes.append(node)
			for mi: MeshInstance3D in meshes:
				if mi.mesh != null and mi.is_visible_in_tree():
					faces += SliceDrawnInside.triangles(mi)
			var thing := SliceDrawnInside.new(faces)
			var grid := {}
			for k in range(0, faces.size(), 3):
				var box := AABB(faces[k], Vector3.ZERO).expand(faces[k + 1]).expand(faces[k + 2])
				for cx in range(floori(box.position.x / CELL), floori(box.end.x / CELL) + 1):
					for cz in range(floori(box.position.z / CELL), floori(box.end.z / CELL) + 1):
						(grid.get_or_add(Vector2i(cx, cz), []) as Array).append(k / 3)
			var owner: Array[String] = []
			owner.resize(faces.size() / 3)
			owner.fill("table")
			tables.append({"key": piece["key"], "o": node.global_position, "thing": thing, "solid": {"faces": faces, "grid": grid, "owner": owner}})
			var line := ""
			for r: float in [0.0, 0.25]:
				for y in range(1, 16):
					line += " %.2f" % thing.winding(node.global_position + Vector3(r, y * 0.05, 0.013), INF)
				line += " |"
			print("TABLE %s %s %d tris box %s winding at radius 0 and 0.25, each 5 cm up:%s" % [piece["key"], piece["kind"], faces.size() / 3, thing.box, line])
	var seating := SliceSeating.new(SlicePack.select().dir, WORLD)
	var seats := []
	for o in w.seen:
		var points: Array = w.furnishings.sit_points.get(o.place(), [])
		for p: Dictionary in points:
			var key := String(p["key"])
			if not key.begins_with("table-"):
				continue
			var pose := seating.pose_of(MineWorldSitRule.tags_of(o), points, key)
			if pose.is_empty():
				print("NO POSE ", key)
				continue
			seats.append({"key": key, "at": w.layout.to_scene(o.place(), {"x": pose["pelvis"].x, "y": pose["pelvis"].y}),
				"yaw": MineWorldSpace.yaw_to_3d_radians({"yaw": pose["facing"]}) + PI, "height": pose["seat_height_m"]})
	print("SEATS ", seats)
	var few := int(OS.get_environment("FEW")) if OS.has_environment("FEW") else 999
	var third := int(OS.get_environment("THIRD"))
	for n in mini(few, got["bodies"].size()):
		if OS.has_environment("THIRD") and n % 3 != third:
			continue
		var b: Array = got["bodies"][n]
		var from := Time.get_ticks_msec()
		var rng := RandomNumberGenerator.new()
		rng.seed = 1
		var npc := NPC.make_body(rng, NPC.Pose.STAND, 1.72, b[1])
		w.stage.add_child(npc)
		var skin := SliceClipContact._skin_data(npc.body)
		if skin.has("unreadable"):
			print("UNREADABLE ", b[0])
		for seat: Dictionary in seats:
			if not ONLY.any(func(o: String) -> bool: return o.begins_with("%s|%s|" % [b[0], seat["key"]])):
				continue
			npc.global_position = seat["at"]
			npc.rotation.y = seat["yaw"]
			await npc.body.sit_on(seat["height"])
			await npc.body.seat_settled_pose()
			await npc.body.skeleton.skeleton_updated
			_judge(b[0], seat["key"], npc.body.skeleton, skin, tables, deltas, overlap, Basis(Vector3.UP, seat["yaw"]).z)
			npc.body.stand()
			for i in 600:
				await process_frame
				if not npc.body.is_sitting():
					break
		npc.queue_free()
		await process_frame
		print("DONE %s %.1f s" % [b[0], (Time.get_ticks_msec() - from) * 0.001])
	print("COUNT END")
	await SliceQuit.when_drained(self, 0)

## How the leg turns when its foot goes `back` metres back, level and as it stands: per stage a transform of the world.
## The toes stay level; the heel rises as far as the ankle needs to lean no more than ANKLE_DEG.
const ANKLE_DEG := 12.7
func _leg(sk: Skeleton3D, side: String, front: Vector3, go: Vector2) -> Array:
	var hip := _at(sk, side + "UpperLeg")
	var knee := _at(sk, side + "LowerLeg")
	var ankle := _at(sk, side + "Foot")
	var toe := _at(sk, side + "Toes")
	var level := Vector3(toe.x - ankle.x, 0.0, toe.z - ankle.z).normalized()
	var upper := hip.distance_to(knee)
	var lower := knee.distance_to(ankle)
	var toe_to := toe - front * go.x + Vector3.UP.cross(front) * go.y * (1.0 if side == "Left" else -1.0)
	var heel := 0
	while true:
		var foot := Basis((-level).cross(Vector3.UP).normalized(), deg_to_rad(heel))
		var to := toe_to + foot * (ankle - toe)
		var line := to - hip
		var far := clampf(line.length(), absf(upper - lower) + 0.001, upper + lower - 0.001)
		var way := line.normalized()
		var along := (upper * upper - lower * lower + far * far) / (2.0 * far)
		var pole := (knee - hip) - way * (knee - hip).dot(way)
		var bent := hip + way * along + pole.normalized() * sqrt(maxf(upper * upper - along * along, 0.0))
		var lean := rad_to_deg(atan2((bent - to).dot(level), (bent - to).y))
		if go != Vector2.ZERO and lean - heel > ANKLE_DEG and heel < 60:
			heel += 1
			continue
		var first := Basis(Quaternion((knee - hip).normalized(), (bent - hip).normalized()))
		var second := Basis(Quaternion((ankle - knee).normalized(), (to - bent).normalized()))
		return [Transform3D(first, hip - first * hip), Transform3D(second, bent - second * knee), Transform3D(foot, to - foot * ankle),
			Transform3D(Basis.IDENTITY, toe_to - toe), {"heel": heel, "lean": lean, "bend": rad_to_deg((bent - hip).angle_to(to - bent)), "rise": bent.y - knee.y}]
	return []

func _at(sk: Skeleton3D, bone: String) -> Vector3:
	return (sk.global_transform * sk.get_bone_global_pose(sk.find_bone(bone))).origin

## 0 upper leg, 1 lower leg, 2 foot, 3 toes, with the side; -1 for no leg.
func _stage(sk: Skeleton3D, bone: int) -> Array:
	while bone >= 0:
		var n := sk.get_bone_name(bone)
		for side: String in ["Left", "Right"]:
			for i in 4:
				if n == side + ["UpperLeg", "LowerLeg", "Foot", "Toes"][i]:
					return [i, side]
		bone = sk.get_bone_parent(bone)
	return [-1, ""]

func _judge(body: String, seat: String, sk: Skeleton3D, skin: Dictionary, tables: Array, deltas: Array, overlap: float, front: Vector3) -> void:
	var worst := {}
	for d: Vector2 in deltas:
		var legs := {"Left": _leg(sk, "Left", front, d), "Right": _leg(sk, "Right", front, d)}
		for s: Dictionary in skin["surfaces"]:
			var mats: Array[Transform3D] = []
			for b in (s["bind_bone"] as Array).size():
				var m: Transform3D = sk.global_transform * sk.get_bone_global_pose(s["bind_bone"][b])
				var stage := _stage(sk, s["bind_bone"][b])
				if stage[0] >= 0:
					m = (legs[stage[1]][stage[0]] as Transform3D) * m
				mats.append(m * (s["bind_pose"][b] as Transform3D))
			var per: int = s["per"]
			for i in (s["bone"] as PackedStringArray).size():
				var part := part_of(s["bone"][i])
				if not ("%s|%s|%s" % [body, seat, String(s["bone"][i]).left(1)]) in ONLY:
					continue
				if not part in ["foot", "shin", "thigh"]:
					continue
				var p := Vector3.ZERO
				for k in per:
					p += mats[s["bi"][i * per + k]] * (s["v"][i] as Vector3) * float(s["bw"][i * per + k])
				for t: Dictionary in tables:
					if Vector2(p.x - t["o"].x, p.z - t["o"].z).length() > 0.8 or not (t["thing"] as SliceDrawnInside).has(p):
						continue
					var depth := minf(float(SliceClipContact._nearest(t["solid"], p, "table")["d"]), SliceClipContact.DEPTH_SEARCH_M)
					var key := "%s|%s|%s|%s" % [part, String(s["bone"][i]).left(1), t["key"], _name(d)]
					var was: Array = worst.get_or_add(key, [0.0, 0, 0, 0.0])
					was[1] += 1
					if depth > overlap:
						was[2] += 1
					if depth > was[0]:
						was[0] = depth
						was[3] = p.y - t["o"].y
		for side: String in ["Left", "Right"]:
			var a: Dictionary = legs[side][4]
			# knee flexion; lean of the shin; heel raised; ankle dorsiflexion; how far the knee rises, mm
			print("ANG %s|%s|%s|%s|%.1f|%.1f|%d|%.1f|%.1f" % [body, seat, side.left(1), _name(d), a["bend"], a["lean"], a["heel"],
				a["lean"] - a["heel"], a["rise"] * 1000.0])
	print("SAT %s|%s|0" % [body, seat])
	for key: String in worst:
		print("HIT %s|%s|%s|%.1f|%d|%d|%.3f" % [body, seat, key, worst[key][0] * 1000.0, worst[key][1], worst[key][2], worst[key][3]])

## back:outwards, mm
func _name(d: Vector2) -> String:
	return "%d:%d" % [roundi(d.x * 1000.0), roundi(d.y * 1000.0)]
