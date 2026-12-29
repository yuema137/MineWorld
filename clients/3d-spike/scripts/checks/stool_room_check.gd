extends SceneTree

## Whoever sits on a stool of the Social Café has room at the drinks ledge (#1169), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/stool_room_check.gd
##
## The ledge was 76 cm high and the stools' seats are 69 cm: seated upright, all 22 bodies had their legs inside the
## ledge. The café is drawn from its depiction and the recorded observations, and every body of the cast (`SKIP` without its
## files) and the town's figure sits on the first stool. No part of a body, its legs and arms among them, may be inside
## what the café itself draws: the ledge and the window bench (`SliceClipContact`, its tolerance). The three stools and the
## people on them are placed alike along one straight ledge.
##
## The ledge is data and drawing: the solid of the world's file stops what is thrown, the slab is what the player sees. The
## slab must have the solid's length, depth and top (within SAME_M), and each cup on it stands on it with its whole saucer.
## Between the slab and the highest leg under it stay at least LEG_ROOM_M: 42 mm were measured, over 0.898 m.
##
## The stool's low backrest is behind the person: every stool faces the way the person on it does, within TURNED_MD.
##
## Prints `[FAIL] …` lines and `stool_room_check: PASS|FAIL`; exits non-zero on a failure.

const WORLD := "social-cafe"
const RECORDED := "res://../../tests/fixtures/observations/layout/%s.json"
const STOOLS := "stool.bar"
const TURNED_MD := 45000
const LEGS: PackedStringArray = ["LeftUpperLeg", "RightUpperLeg", "LeftLowerLeg", "RightLowerLeg"]
const SAME_M := 0.002
const LEG_ROOM_M := 0.02
## The slab is looked for this far round the solid.
const NEAR_M := 0.12
## In front of the pelvis on a stool, what lies over the knees: a point of the ledge.
const KNEES_M := 0.50

var _fails := 0
## Bodies with a leg under the ledge.
var _under := 0


func _init() -> void:
	_run.call_deferred()


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)


func _run() -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	var depiction := SliceWorlds.open(WORLD) as SliceDataDepiction
	depiction.build(stage, MineWorldFarField.load_for(SlicePack.select().dir, depiction.far_field_key(), "3d"), true)
	var layout := SliceLayout.new()
	layout.depiction = depiction
	var seen: Array[MineWorldObservation] = []
	for frame: Dictionary in JSON.parse_string(FileAccess.get_file_as_string(RECORDED % WORLD)):
		seen.append(MineWorldObservation.new(frame))
	# A place is drawn once a neighbour's passage has told where it lies.
	for i in seen.size():
		for o in seen:
			layout.learn(o)
	var seating := SliceSeating.new(SlicePack.select().dir, SliceWorlds.key())
	var seats := []
	var ledge := AABB()
	for o in seen:
		seats = _stools(o, layout, seating)
		if not seats.is_empty():
			ledge = _ledge(o, layout, seats[0])
			break
	if seats.is_empty():
		_fail("no stool with a place to sit was found")
	else:
		var art := depiction.models.placed.map(func(m: Dictionary) -> Node3D: return m["root"])
		var under := _drawn_ledge(ledge, art)
		await _sit_all(seats[0], stage, art, ledge, under)
	print("stool_room_check: %s" % ("PASS" if _fails == 0 else "FAIL, %d" % _fails))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


## The seats of `o` on a stool: where the body is put, its turn and its height; and that each stool faces as its person.
func _stools(o: MineWorldObservation, layout: SliceLayout, seating: SliceSeating) -> Array:
	var out := []
	var disclosed: Variant = MineWorldSitRule.disclosed_of(o)
	if typeof(disclosed) != TYPE_ARRAY:
		return out
	var pieces := {}
	var shape: Variant = o.component_value(o.place(), "place-shape")
	for piece: Dictionary in shape.get("furnishings", []) if shape is Dictionary else []:
		pieces[piece["key"]] = piece
	var tags := MineWorldSitRule.tags_of(o)
	for point: Dictionary in disclosed:
		var pose := seating.pose_of(tags, disclosed, String(point["key"]))
		var piece: Dictionary = pieces.get(pose.get("prop", ""), {})
		if piece.get("kind", "") != STOOLS:
			continue
		var apart := absi(posmod(int(piece["facing"]) - int(pose["facing"]) + 180000, 360000) - 180000)
		if apart > TURNED_MD:
			_fail("%s faces %d and the person on it %d: they sit against its back" % [piece["key"], piece["facing"], pose["facing"]])
		out.append({"at": layout.to_scene(o.place(), {"x": pose["pelvis"].x, "y": pose["pelvis"].y}),
			"yaw": MineWorldSpace.yaw_to_3d_radians({"yaw": pose["facing"]}) + PI, "height": pose["seat_height_m"]})
	return out


## The world's solid over the knees of who sits on `seat`, in the scene.
func _ledge(o: MineWorldObservation, layout: SliceLayout, seat: Dictionary) -> AABB:
	var knees: Vector3 = seat["at"] + Basis(Vector3.UP, seat["yaw"]).z * KNEES_M
	var shape: Variant = o.component_value(o.place(), "place-shape")
	for solid: Dictionary in shape.get("solids", []) if shape is Dictionary else []:
		var box := AABB(layout.to_scene(o.place(), solid["min"]), Vector3.ZERO)
		box = box.expand(layout.to_scene(o.place(), solid["max"]))
		box.size.y = float(solid["height"]) / 1000.0
		if not solid.has("furnishing") and box.has_point(Vector3(knees.x, box.position.y, knees.z)):
			return box
	return AABB()


## Compares the slab drawn at `ledge` with it, and what stands on the slab with the slab. The slab's underside.
func _drawn_ledge(ledge: AABB, art: Array) -> float:
	if not ledge.has_volume():
		_fail("the world has no solid over the knees of a person on a stool")
		return INF
	var boxes: Array[AABB] = []
	# The exporter joins pieces of one material into one mesh, so the slab is the triangles there, not a mesh of its own.
	var near := ledge.grow(NEAR_M)
	var slab := AABB()
	for root_node: Node3D in art:
		for mi: MeshInstance3D in root_node.find_children("*", "MeshInstance3D", true, false):
			var box := mi.global_transform * mi.get_aabb()
			boxes.append(box)
			if mi.mesh == null or not box.intersects(near):
				continue
			var faces := mi.global_transform * mi.mesh.get_faces()
			for k in range(0, faces.size(), 3):
				var tri := AABB(faces[k], Vector3.ZERO).expand(faces[k + 1]).expand(faces[k + 2])
				if near.encloses(tri) and tri.position.y > ledge.end.y - NEAR_M and tri.end.y < ledge.end.y + SAME_M:
					slab = tri if slab == AABB() else slab.merge(tri)
	var off := (slab.position - ledge.position).abs().max((slab.end - ledge.end).abs())
	if slab == AABB() or maxf(off.x, off.z) > SAME_M or absf(slab.end.y - ledge.end.y) > SAME_M:
		_fail("the slab drawn at the ledge is %s, the world's solid %s" % [slab, ledge])
		return INF
	var stood := 0
	for box in boxes:
		var mid := box.get_center()
		if absf(box.position.y - slab.end.y) > 0.01 or not ledge.has_point(Vector3(mid.x, ledge.position.y, mid.z)):
			continue
		stood += 1
		if box.position.x < slab.position.x or box.end.x > slab.end.x or box.position.z < slab.position.z or box.end.z > slab.end.z:
			_fail("a thing on the ledge stands over its edge: %s on %s" % [box, slab])
	print("LEDGE top %.3f m, slab %.0f mm thick and %.0f mm deep, %d things stand on it" % [
		ledge.size.y, slab.size.y * 1000.0, slab.size.z * 1000.0, stood])
	if stood == 0:
		_fail("no cup stands on the ledge")
	return slab.position.y


func _sit_all(seat: Dictionary, stage: Node3D, art: Array, ledge: AABB, under: float) -> void:
	var at: Vector3 = seat["at"]
	var got := SliceProbeSeat.requested_bodies(SliceCast.load_pack(SlicePack.select().dir), PackedStringArray())
	for m: Array in got["missing"]:
		print("SKIP %s: %s" % m)
	var contact := SliceClipContact.new()
	for b: Array in got["bodies"]:
		var rng := RandomNumberGenerator.new()
		rng.seed = 1
		var npc := NPC.make_body(rng, NPC.Pose.STAND, 1.72, b[1])
		stage.add_child(npc)
		npc.global_position = at
		npc.rotation.y = seat["yaw"]
		await npc.body.sit_on(seat["height"])
		await npc.body.seat_settled_pose()
		var found := await contact.judge_at_rest(npc, at, at.y, at.y + float(seat["height"]), art, b[0])
		var top := await _highest_under(npc.body, ledge)
		_under += int(top > -INF)
		print("ROOM %s: %d vertices inside, the deepest %.1f mm; under the ledge %s" % [
			b[0], found["inside"], found["worst_mm"], "no leg" if top == -INF else
			"%.3f m high, %.0f mm free" % [top - at.y, (under - top) * 1000.0]])
		if under - top < LEG_ROOM_M:
			_fail("%s has %.0f mm between the legs and the ledge" % [b[0], (under - top) * 1000.0])
		for why: String in found["fails"]:
			_fail(why)
		npc.queue_free()
		await process_frame
	if _under == 0:
		_fail("no body had a leg under the ledge: the room there was not measured")


## The highest point of the body's legs over the floor the ledge covers; -INF where they end before it.
func _highest_under(h: Human, ledge: AABB) -> float:
	var top := -INF
	for v in await SliceClipContact.skin_now(h, LEGS):
		if v.x > ledge.position.x and v.x < ledge.end.x and v.z > ledge.position.z and v.z < ledge.end.z:
			top = maxf(top, v.y)
	return top
