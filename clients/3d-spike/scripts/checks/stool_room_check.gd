extends SceneTree

## Whoever sits on a stool of the Social Café has room at the drinks ledge (#1169), headless:
##
##   godot --headless --fixed-fps 60 --path clients/3d-spike --script res://scripts/checks/stool_room_check.gd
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
## Every body then gets up and sits down again, as a resident does (`SliceFigures`) and as the player (`SlicePlayerSeat`).
## Both ways the legs' height goes with the body's: in every drawn frame the legs are out of the slab and no foot is higher
## than it hangs seated (within SWAY_M), and the hips move no further than HIPS_M in one frame. The body once stood at once while its legs
## were still bent: the feet hung up to 53 cm up and came down through the ledge.
##
## Prints `[FAIL] …` lines and `stool_room_check: PASS|FAIL`; exits non-zero on a failure.

const WORLD := "social-cafe"
const STOOLS := "stool.bar"
const TURNED_MD := 45000
const LEGS: PackedStringArray = ["LeftUpperLeg", "RightUpperLeg", "LeftLowerLeg", "RightLowerLeg"]
const FEET: PackedStringArray = ["LeftFoot", "RightFoot", "LeftToes", "RightToes"]
const SAME_M := 0.002
## A seated body breathes, and the bent legs go with the hips for a moment: 5 mm at the most over the 23 bodies. The fault
## was 140 mm and more.
const SWAY_M := 0.01
## As `sit_jumps_check`'s HIPS_MM.
const HIPS_M := 0.04
## Frames read of each way: the cross-fade is 12, at 60 a second.
const FRAMES := 16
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
	var world := RecordedWorld.draw(WORLD, root)
	var seating := SliceSeating.new(SlicePack.select().dir, SliceWorlds.key())
	var seats := []
	var ledge := AABB()
	for o in world.seen:
		seats = _stools(o, world.layout, seating)
		if not seats.is_empty():
			ledge = _ledge(o, world.layout, seats[0])
			break
	if seats.is_empty():
		_fail("no stool with a place to sit was found")
	else:
		var art: Array = world.depiction.models.placed.map(func(m: Dictionary) -> Node3D: return m["root"])
		await _sit_all(seats[0], world.stage, art, ledge, _drawn_ledge(ledge, art))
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


## Compares the slab drawn at `ledge` with it, and what stands on the slab with the slab. The slab, or an empty box.
func _drawn_ledge(ledge: AABB, art: Array) -> AABB:
	if not ledge.has_volume():
		_fail("the world has no solid over the knees of a person on a stool")
		return AABB()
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
		return AABB()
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
	return slab


func _sit_all(seat: Dictionary, stage: Node3D, art: Array, ledge: AABB, slab: AABB) -> void:
	var under := slab.position.y if slab.has_volume() else INF
	var at: Vector3 = seat["at"]
	var got := SliceProbeSeat.requested_bodies(SliceCast.load_pack(SlicePack.select().dir), PackedStringArray())
	# a checkout with some of the cast's files judges those; `SKIP` is for one with none (`tools/cli/tests/godot2d/mod.rs`)
	if not got["missing"].is_empty():
		var without := ", ".join(got["missing"].map(func(m: Array) -> String: return m[0]))
		print("%s: %s" % ["not judged, no files" if got["bodies"].size() > 1 else "SKIP the whole cast, no files", without])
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
		for player in [false, true]:
			await _up_and_down(npc.body, "%s, %s" % [b[0], "the player" if player else "a resident"], player,
				float(seat["height"]), slab, at.y)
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


## The body gets up from the seat it is on and sits down again; every drawn frame of both is read.
func _up_and_down(h: Human, who: String, player: bool, height: float, slab: AABB, floor_y: float) -> void:
	var hung := (await _frame(h, slab))["foot"] as float
	h.stand(player)
	await _read(h, "%s getting up" % who, slab, hung, floor_y)
	if h.is_sitting():
		_fail("%s has not got up after %d frames" % [who, FRAMES])
	await h.sit_on(height, player)
	await _read(h, "%s sitting down" % who, slab, hung, floor_y)
	await h.seat_settled_pose()


func _read(h: Human, what: String, slab: AABB, hung: float, floor_y: float) -> void:
	var foot := -INF
	var inside := 0
	var step := 0.0
	var last := {}
	for i in FRAMES:
		var now := await _frame(h, slab)
		foot = maxf(foot, now["foot"])
		inside = maxi(inside, now["inside"])
		if not last.is_empty():
			step = maxf(step, (now["hips"] as Vector3).distance_to(last["hips"]))
		last = now
	print("WAY %s: the lower foot up to %.0f mm over the floor (%.0f mm seated), %d vertices in the ledge, the hips %.0f mm in one frame" % [
		what, (foot - floor_y) * 1000.0, (hung - floor_y) * 1000.0, inside, step * 1000.0])
	if foot > hung + SWAY_M:
		_fail("%s: the feet hang %.0f mm higher than seated" % [what, (foot - hung) * 1000.0])
	if inside > 0:
		_fail("%s: %d vertices of the legs are in the ledge in one frame" % [what, inside])
	if step > HIPS_M:
		_fail("%s: the hips go %.0f mm in one frame" % [what, step * 1000.0])


## The body as this frame draws it: its lowest foot, the vertices of legs and feet inside `slab`, and its hips.
func _frame(h: Human, slab: AABB) -> Dictionary:
	var foot := INF
	var inside := 0
	for v in await SliceClipContact.skin_now(h, LEGS + FEET):
		foot = minf(foot, v.y)
		inside += int(slab.has_volume() and slab.has_point(v))
	var sk := h.skeleton
	return {"foot": foot, "inside": inside, "hips": sk.global_transform * sk.get_bone_global_pose(sk.find_bone("Hips")).origin}
