extends SceneTree

## Nobody stands in a seat (#1221), headless:
##
##   godot --headless --fixed-fps 60 --path clients/3d-spike --script res://scripts/checks/seat_exit_check.gd [-- <body>,… [<kind>,…]]
##
## The world has a seated person at the sit point, on free floor. A seat that no recorded clip leads to or from (a chair or
## stool with its point behind or beside it, or any seat for a body the clips do not fit) was taken and left at once, and
## who got up stood with the legs in it for three to four seconds. Now the body goes between the point and the seat while its
## pose changes.
##
## Every kind of seat drawn in the recorded worlds, once for each shape and each way its point lies (`SKIP` for the cast's bodies without
## files). A resident (`SliceFigures`) and the player (`SlicePlayerSeat`) sit down and get up again. For each way:
##
## 1. CLEAR_S after the pose has begun to change the body is where it belongs: the hips over the seat, or the body on the
##    sit point, within NEAR_M.
## 2. Up, no vertex of the trunk or the legs is in the seat from then on: under its top between its outermost parts, or in
##    its backrest, further than when they stood on the sit point before they sat: where the world has them is not the way's
##    affair (long feet reach 17 mm under a chair whose point lies 0.5 m beside it), and is said, up to STOOD_M. `IN` lines
##    say how many frames there are before.
## 3. The hips go no further than HIPS_M in one frame.
##
## On the first seat judged, the first body as a resident also gets up and walks off in the same moment, away from the seat:
## in view, and out of view through a door. Rules 2 and 3 hold there too.
##
## Prints `[FAIL] …` lines and `seat_exit_check: PASS|FAIL`; exits non-zero on a failure.

const CLEAR_S := 0.3
const NEAR_M := 0.05
## The longest way is 0.65 m in a cross-fade of 12 frames, 54 mm a frame at an even pace; the rise comes on top.
const HIPS_M := 0.09
const FRAMES := 60
## Whoever walks off turns to where they go first, at 125 degrees a second: half round takes 1.4 s.
const WALK_FRAMES := 180
## This far from the sit point (a seat lies 0.6 m off it at most) they have left the seat, and no more is judged: at the door the figure is gone.
const LEFT_M := 1.0
const PARTS: PackedStringArray = ["Hips", "Spine", "Chest", "UpperChest", "LeftUpperLeg", "RightUpperLeg", "LeftLowerLeg",
	"RightLowerLeg", "LeftFoot", "RightFoot", "LeftToes", "RightToes"]
## What belongs to the seat: within AROUND_M of the pelvis point, off the floor by FLOOR_M.
const AROUND_M := 0.42
const FLOOR_M := 0.02
## In the seat is deeper than this.
const DEEP_M := 0.01
## Whoever merely stands on the sit point is in the seat by no more than this: 17 mm was measured. More is a point drawn in
## the seat, or a body in its backrest.
const STOOD_M := 0.025
## How far off the sit point somebody walks who walks off at once; a door this far is walked into (`SliceFigures.DOOR_WALK`).
const WALK_OFF_M := 2.2
const SLICE_M := 0.03
const WHO := "check-person"
## The reference figure, the longest legs, a skirt and a rucksack: every body goes the same way, and four times ten seats twice
## take minutes.
const BODIES: PackedStringArray = ["town-figure", "nils-aaltonen", "hana-sato", "vera-lindgren"]

var _fails := 0
var _walked_off := false


## Answers the seat as the link does.
class Link extends SliceLink:
	func _ready() -> void:
		pass

	func _process(_delta: float) -> void:
		pass

	func _physics_process(_delta: float) -> void:
		pass

	func adopt_server_position() -> void:
		pass

	func keep_drawn_position() -> void:
		pass


## A body on its way to a seat or from it: what is asked of the client, and where the body is.
class Resident:
	var figures := SliceFigures.new()
	var npc: NPC
	var seat: Dictionary

	func _init(stage: Node3D, spec: Dictionary, on: Dictionary) -> void:
		seat = on
		var rng := RandomNumberGenerator.new()
		rng.seed = 1
		npc = NPC.make_body(rng, NPC.Pose.PUPPET, 0.0, spec)
		stage.add_child(npc)
		npc.global_position = on["point"]
		npc.rotation.y = on["yaw"] + PI
		figures.world_root = stage
		stage.add_child(figures)
		figures.nodes[WHO] = npc
		figures._goal[WHO] = {"at": on["point"], "yaw": on["yaw"] + PI, "speed": 0.0, "changed": 0.0}

	func body() -> Human:
		return npc.body

	func sit() -> void:
		figures.seat(WHO, seat["at"], seat["yaw"] + PI, seat["height"], seat["point"], seat["depth"])

	func rise() -> void:
		figures.unseat(WHO)

	## Gets up and walks away from the seat in the same moment; `through_door`: out of view, into a door on that side.
	func rise_and_walk(through_door: bool) -> void:
		var away: Vector3 = seat["point"] - seat["at"]
		away = Vector3(away.x, 0.0, away.z).normalized()
		var to: Vector3 = seat["point"] + away * WALK_OFF_M
		rise()
		if not through_door:
			figures._goal[WHO] = {"at": to, "yaw": npc.rotation.y, "speed": Player.WALK_SPEED, "changed": 0.0}
			return
		var rows := SliceDoors.rows
		SliceDoors.rows = [[to, atan2(-away.x, -away.z), "check-door", ""]]
		figures.layout = SliceLayout.new()
		figures.layout.doors = {"check-room": 0}
		figures._leave(WHO)
		SliceDoors.rows = rows

	func free_all() -> void:
		figures.queue_free()
		npc.queue_free()


class PlayerBody:
	var player := SlicePlayer.new()
	var link := Link.new()
	var seating := SlicePlayerSeat.new()
	var seat: Dictionary

	func _init(stage: Node3D, spec: Dictionary, on: Dictionary) -> void:
		seat = on
		player.look_enabled = false
		player.scripted_look = true
		stage.add_child(player)
		if not spec.is_empty():
			player.wear(spec, "check")
		player.place(on["point"], rad_to_deg(on["yaw"]), 0.0)
		link.player = player
		seating.link = link
		stage.add_child(seating)

	func body() -> Human:
		return player.body.body

	func sit() -> void:
		seating._seat = seat
		seating._depth = seat["depth"]
		seating._cut = body().seat_cut(seat["height"]) or seating._depth <= 0.0
		seating.seated_point = "x"
		seating.phase = "approach"
		player.hold()

	func rise() -> void:
		seating._rise()

	func free_all() -> void:
		seating.queue_free()
		player.queue_free()
		link.free()


func _init() -> void:
	_run.call_deferred()


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)


func _run() -> void:
	var args := OS.get_cmdline_user_args()
	var only: PackedStringArray = args[0].split(",", false) if args.size() > 0 else BODIES
	var kinds: PackedStringArray = args[1].split(",", false) if args.size() > 1 else PackedStringArray()
	var got := SliceProbeSeat.requested_bodies(SliceCast.load_pack(SlicePack.select().dir), only)
	if not got["missing"].is_empty():
		var without := ", ".join(got["missing"].map(func(m: Array) -> String: return m[0]))
		print("%s: %s" % ["not judged, no files" if got["bodies"].size() > 1 else "SKIP the whole cast, no files", without])
	var met := {}
	var cut := 0
	for name in RecordedWorld.all():
		var world := RecordedWorld.draw(name, root, RecordedWorld.PLAIN_FAR_FIELD)
		for i in 3:
			await physics_frame
		for seat in _seats(name, world, met, kinds):
			for b: Array in got["bodies"]:
				for as_player: bool in [false, true]:
					cut += int(await _case(world.stage, seat, b, as_player))
		world.stage.queue_free()
		await process_frame
	if cut == 0:
		_fail("no seat was taken without a clip: nothing was judged")
	print("seat_exit_check: %s" % ("PASS" if _fails == 0 else "FAIL, %d" % _fails))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


## The seats of `world` of a kind, or with a point on a side, not in `met` yet, and what is drawn of each.
func _seats(name: String, world: RecordedWorld, met: Dictionary, kinds: PackedStringArray) -> Array:
	var out := []
	var seating := SliceSeating.new(SlicePack.select().dir, SliceWorlds.open(name).far_field_key())
	var link := Link.new()
	link.world_root = world.stage
	for o in world.seen:
		var disclosed: Variant = MineWorldSitRule.disclosed_of(o)
		if typeof(disclosed) != TYPE_ARRAY or not world.layout.is_drawn(o.place()):
			continue
		var pieces := {}
		var shape: Variant = o.component_value(o.place(), "place-shape")
		for piece: Dictionary in shape.get("furnishings", []) if shape is Dictionary else []:
			pieces[piece["key"]] = piece["kind"]
		for p: Dictionary in disclosed:
			var pose := seating.pose_of(MineWorldSitRule.tags_of(o), disclosed, String(p["key"]))
			if pose.is_empty():
				continue
			var depth := SliceSeating.depth_of(pose)
			var side := "beside" if SliceSeating.side_of(pose) > absf(depth) else "behind" if depth < 0.0 else "in front"
			var kind := String(pieces.get(pose["prop"], "a seat of the place"))
			var what := "%s, its point %s" % [kind, side]
			if not (kinds.is_empty() or kind in kinds):
				continue
			var at := link.on_drawn_ground(world.layout.to_scene(o.place(), {"x": pose["pelvis"].x, "y": pose["pelvis"].y}))
			var seat := {"what": "%s (%s %s)" % [what, name, p["key"]], "at": at,
				"point": link.on_drawn_ground(world.layout.to_scene(o.place(), {"x": pose["at"].x, "y": pose["at"].y})),
				"yaw": MineWorldSpace.yaw_to_3d_radians({"yaw": pose["facing"]}), "height": float(pose["seat_height_m"]),
				"depth": SliceSeating.slide_of(pose)}
			seat.merge(_drawn_seat(world, o.place(), seat))
			var alike := "%s %s %d" % [what, (seat["legs"] as AABB).size.snappedf(0.02), seat["back"].size()]
			if not met.has(alike):
				met[alike] = true
				out.append(seat)
	link.free()
	return out


## What is drawn of `seat`, in its own frame (z ahead): `legs`, the box round everything under its top, and `back`, per
## SLICE_M of height over it the rearmost and the foremost z.
func _drawn_seat(world: RecordedWorld, place: String, seat: Dictionary) -> Dictionary:
	var to_seat := Transform3D(Basis(Vector3.UP, seat["yaw"] + PI), seat["at"]).affine_inverse()
	var height: float = seat["height"]
	var points := PackedVector3Array()
	var roots: Array = [world.drawn, world.furnishings.nodes.get(place)]
	if world.depiction.models != null:
		roots.append_array(world.depiction.models.placed.map(func(m: Dictionary) -> Node3D: return m["root"]))
	for r: Variant in roots:
		if not r is Node3D:
			continue
		for mi: MeshInstance3D in (r as Node3D).find_children("*", "MeshInstance3D", true, false):
			var box := to_seat * mi.global_transform * mi.get_aabb()
			# a floor or a wall is no part of the seat
			var under := box.grow(0.05)
			if mi.mesh == null or maxf(box.size.x, box.size.z) > 3.0 or under.end.y < height * 0.5 or under.position.y > height \
					or not under.has_point(Vector3(0.0, clampf(height * 0.6, under.position.y, under.end.y - 0.001), 0.0)):
				continue
			points.append_array(to_seat * mi.global_transform * mi.mesh.get_faces())
	var legs := AABB()
	var back := {}
	for i in range(0, points.size(), 3):
		for a in 9:
			for b in 9 - a:
				var p := points[i] + (points[i + 1] - points[i]) * a / 8.0 + (points[i + 2] - points[i]) * b / 8.0
				if Vector2(p.x, p.z).length() > AROUND_M or p.y < FLOOR_M:
					continue
				if p.y < height - SLICE_M:
					legs = AABB(p, Vector3.ZERO) if legs == AABB() else legs.expand(p)
				elif p.y > height + 2.0 * SLICE_M and p.z < -0.1:
					var k := floori(p.y / SLICE_M)
					var span: Array = back.get_or_add(k, [p.z, p.z, p.x, p.x])
					back[k] = [minf(span[0], p.z), maxf(span[1], p.z), minf(span[2], p.x), maxf(span[3], p.x)]
	return {"to_seat": to_seat, "legs": legs.grow(-DEEP_M) if legs.has_volume() else AABB(), "back": back}


## How deep any vertex of `body`'s trunk and legs is in the seat, from its nearest side; 0 outside.
func _depth_in(body: Human, seat: Dictionary) -> float:
	var deep := 0.0
	var legs: AABB = seat["legs"]
	for v in await SliceClipContact.skin_now(body, PARTS):
		var p: Vector3 = (seat["to_seat"] as Transform3D) * v
		if legs.has_point(p):
			deep = maxf(deep, minf(minf(p.x - legs.position.x, legs.end.x - p.x), minf(p.z - legs.position.z, legs.end.z - p.z)))
		var b: Array = seat["back"].get(floori(p.y / SLICE_M), [])
		if not b.is_empty() and p.z > b[0] + DEEP_M and p.z < b[1] - DEEP_M and p.x > b[2] + DEEP_M and p.x < b[3] - DEEP_M:
			deep = maxf(deep, minf(minf(p.x - b[2], b[3] - p.x), minf(p.z - b[0], b[1] - p.z)) - DEEP_M)
	return deep


## `spec` sits down on `seat` and gets up; true when no clip led there.
func _case(stage: Node3D, seat: Dictionary, spec: Array, as_player: bool) -> bool:
	var it: Variant = PlayerBody.new(stage, spec[1], seat) if as_player else Resident.new(stage, spec[1], seat)
	var who := "%s, %s, %s" % [seat["what"], spec[0], "the player" if as_player else "a resident"]
	await it.body().premeasure([seat["height"]])
	for i in 30:
		await process_frame
	var by_clip: bool = float(seat["depth"]) > 0.0 and not it.body().seat_cut(seat["height"])
	if not by_clip:
		if not (seat["legs"] as AABB).has_volume():
			_fail("%s: nothing is drawn under its top" % seat["what"])
		var stood := await _depth_in(it.body(), seat)
		if stood > 0.0:
			print("STANDS %s: %.0f mm in the seat on the sit point itself" % [who, stood * 1000.0])
		if stood > STOOD_M:
			_fail("%s: %.0f mm in the seat on the sit point itself, more than %.0f" % [who, stood * 1000.0, STOOD_M * 1000.0])
		it.sit()
		await _watch(it, who + ", sitting down", seat, true, stood)
		await it.body().seat_settled_pose()
		it.rise()
		await _watch(it, who + ", getting up", seat, false, stood)
		if not as_player and not _walked_off:
			_walked_off = true
			for through_door: bool in [false, true]:
				await _walk_off(stage, seat, spec, who, through_door, stood)
	it.free_all()
	await process_frame
	return not by_clip


func _walk_off(stage: Node3D, seat: Dictionary, spec: Array, who: String, through_door: bool, stood: float) -> void:
	var it := Resident.new(stage, spec[1], seat)
	await it.body().premeasure([seat["height"]])
	it.sit()
	for i in 600:
		if it.body().is_sitting() and not it.body().seat.measuring:
			break
		await process_frame
	await it.body().seat_settled_pose()
	it.rise_and_walk(through_door)
	var how := "through a door" if through_door else "in view"
	if through_door and it.figures.going(WHO) == null:
		_fail("%s: is not on the way to the door" % who)
	await _watch(it, "%s, walking off at once %s" % [who, how], seat, false, stood, true)
	var gone := Vector2(it.npc.global_position.x - seat["point"].x, it.npc.global_position.z - seat["point"].z).length()
	if gone < LEFT_M:
		_fail("%s, %s: has not walked off after %.1f s" % [who, how, WALK_FRAMES / 60.0])
	it.free_all()
	await process_frame


## `walks`: it is on its way elsewhere, so only the seat and the hips are judged, not where it stands.
func _watch(it: Variant, what: String, seat: Dictionary, down: bool, stood: float, walks := false) -> void:
	var body: Human = it.body()
	var hips := body.skeleton.find_bone("Hips")
	# the pose begins to change when the seat has the body
	for i in 600:
		if body.is_sitting() and not body.seat.measuring:
			break
		await process_frame
	var before := 0
	var after := 0
	var step := 0.0
	var last := Vector3.INF
	var off := INF
	var clear := roundi(CLEAR_S * 60.0)
	# sitting down, nothing is judged after `clear` but the hips, which are over the seat then
	for i in clear + 1 if down else WALK_FRAMES if walks else FRAMES:
		var deep := await _depth_in(body, seat)
		var into := deep > (stood + DEEP_M if stood > 0.0 else 0.0)
		var now := (body.skeleton.global_transform * body.skeleton.get_bone_global_pose(hips)).origin
		if last != Vector3.INF:
			step = maxf(step, now.distance_to(last))
		last = now
		if into and i < clear:
			before += 1
		elif into and not down:
			after += 1
		if walks and Vector2(body.global_position.x - seat["point"].x, body.global_position.z - seat["point"].z).length() > LEFT_M:
			break
		if i == clear:
			var goal: Vector3 = seat["at"] if down else seat["point"]
			var here := now if down else body.global_position
			off = Vector2(here.x - goal.x, here.z - goal.z).length()
	print("IN %s: %d frames in the seat in the first %.1f s, %d after; %.0f mm off then; the hips at most %.0f mm a frame" % [
		what, before, CLEAR_S, after, off * 1000.0, step * 1000.0])
	if after > 0:
		_fail("%s: stands in the seat %d frames after %.1f s" % [what, after, CLEAR_S])
	if not walks and off > (NEAR_M * 2.0 if down else NEAR_M):
		_fail("%s: %.0f mm from %s after %.1f s" % [what, off * 1000.0, "the seat" if down else "the sit point", CLEAR_S])
	if step > HIPS_M:
		_fail("%s: the hips go %.0f mm in one frame" % [what, step * 1000.0])
