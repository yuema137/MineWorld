extends SceneTree
## Scratch: what of a body is inside table or chair while it sits down, sits one loop and gets up. -- EVERY (frames)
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
		deltas.append(float(d))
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
				"yaw": MineWorldSpace.yaw_to_3d_radians({"yaw": pose["facing"]}) + PI, "height": pose["seat_height_m"], "slide": SliceSeating.slide_of(pose),
				"point": w.layout.to_scene(o.place(), {"x": pose["at"].x, "y": pose["at"].y})})
	print("SEATS ", seats)
	var few := int(OS.get_environment("FEW")) if OS.has_environment("FEW") else 999
	for b: Array in got["bodies"].slice(0, few):
		var from := Time.get_ticks_msec()
		var rng := RandomNumberGenerator.new()
		rng.seed = 1
		var npc := NPC.make_body(rng, NPC.Pose.STAND, 1.72, b[1])
		w.stage.add_child(npc)
		var skin := SliceClipContact._skin_data(npc.body)
		if skin.has("unreadable"):
			print("UNREADABLE ", b[0])
		var body := npc.body
		var sk := body.skeleton
		sk.skeleton_updated.connect(func() -> void: _posed = _pose_of(sk))
		for who: String in ["resident", "player"]:
			for seat: Dictionary in seats:
				await body.premeasure([seat["height"]])
				var case := "%s|%s|%s" % [b[0], seat["key"], who]
				var seen: bool = float(seat["slide"]) > 0.0 and not body.seat_cut(seat["height"])   # as SliceFigures.seat decides
				npc.global_position = seat["point"]
				npc.rotation.y = seat["yaw"]
				for i in 60:
					await process_frame
				var front := Basis(Vector3.UP, seat["yaw"]).z
				npc.global_position = seat["at"]
				await body.sit_on(seat["height"], seen, seat["slide"] if seen else 0.0)
				var frame := 0
				var phase := ""
				var in_phase := 0
				var up := false
				var since_up := 0
				while true:
					await process_frame
					var now := body.seat._seat_phase
					if now != phase:
						phase = now
						in_phase = 0
					if (up or who == "resident") and (in_phase % int(deltas[0]) == 0 or in_phase <= 12 or since_up in range(1, 13)) and (up or body.is_sitting() or phase in ["down", "idle", "up"]):
						_judge(case, "%s|%d" % [phase if not up else "up", in_phase if not up else since_up], skin, tables, overlap, front)
					frame += 1
					in_phase += 1
					if up:
						since_up += 1
					if phase == "idle" and not up and in_phase > ceili((Human._sit_clips(body.seat._seat_set)["SitIdle"] as Animation).length * 60.0):
						up = true
						if who == "player" or seen:
							body.stand(true, seat["slide"] if seen else 0.0)   # PlayerSeat.leave
						else:
							body.stand()   # SliceFigures.unseat
					if (up and not body.is_sitting() and since_up > 16) or frame > 2000:
						break
				print("SAT %s|%s|%d%s" % [case, "animated" if seen else "at once", frame, "" if frame <= 2000 else "|NOT DONE"])
				for i in 30:
					await process_frame
		npc.queue_free()
		await process_frame
		print("DONE %s %.1f s" % [b[0], (Time.get_ticks_msec() - from) * 0.001])
	print("COUNT END")
	await SliceQuit.when_drained(self, 0)


var _posed: Dictionary = {}

func _pose_of(sk: Skeleton3D) -> Dictionary:
	var all: Array[Transform3D] = []
	for b in sk.get_bone_count():
		all.append(sk.get_bone_global_pose(b))
	return {"sk": sk, "all": all}

## The pose as it was drawn, with every correction in it.
func _judge(case: String, when: String, skin: Dictionary, things: Array, overlap: float, _front: Vector3) -> void:
	var worst := {}
	var sk: Skeleton3D = _posed["sk"]
	var all: Array[Transform3D] = _posed["all"]
	var xf := sk.global_transform
	var lowest := INF
	for s: Dictionary in skin["surfaces"]:
		var mats: Array[Transform3D] = []
		for b in (s["bind_bone"] as Array).size():
			mats.append(xf * all[s["bind_bone"][b]] * (s["bind_pose"][b] as Transform3D))
		var per: int = s["per"]
		var bones: PackedStringArray = s["bone"]
		var near := []
		for t: Dictionary in things:
			if Vector2(xf.origin.x - t["o"].x, xf.origin.z - t["o"].z).length() < 1.6:
				near.append(t)
		for i in bones.size():
			var p := Vector3.ZERO
			for k in per:
				p += mats[s["bi"][i * per + k]] * (s["v"][i] as Vector3) * float(s["bw"][i * per + k])
			lowest = minf(lowest, p.y)
			for t: Dictionary in near:
				if not (t["thing"] as SliceDrawnInside).box.has_point(p) or not (t["thing"] as SliceDrawnInside).has(p):
					continue
				var depth := minf(float(SliceClipContact._nearest(t["solid"], p, "table")["d"]), SliceClipContact.DEPTH_SEARCH_M)
				if depth <= overlap:
					continue
				var key := "%s%s|%s" % [part_of(bones[i]), " L" if bones[i].begins_with("Left") else (" R" if bones[i].begins_with("Right") else ""), "chair" if "chair" in String(t["key"]) else "table"]
				var was: Array = worst.get_or_add(key, [0.0, 0])
				was[0] = maxf(was[0], depth)
				was[1] += 1
	var line := "AT %s|%s|low %.0f" % [case, when, lowest * 1000.0]
	for name: String in ["Hips", "LeftFoot", "RightFoot", "LeftLowerLeg", "RightLowerLeg"]:
		var o := (xf * all[sk.find_bone(name)]).origin
		line += "|%.3f %.3f %.3f" % [o.x, o.y, o.z]
	for key: String in worst:
		line += "|%s %.1f %d" % [key.replace("|", " in "), worst[key][0] * 1000.0, worst[key][1]]
	print(line)
