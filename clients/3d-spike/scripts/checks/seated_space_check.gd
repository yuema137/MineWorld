extends SceneTree

## No part of a seated body is inside what is drawn round its seat, but for the known cases (#1196, #1206), headless:
##
##   godot --headless --fixed-fps 60 --path clients/3d-spike --script res://scripts/checks/seated_space_check.gd [-- --record]
##
## The worlds of WORLDS are drawn from their recorded observations. The town's figure and every body of the cast whose files
## are here (`SKIP` when none is) sit on the first seat of each kind, as a person who took it a while ago. Each is judged against
## everything drawn there by the one rule for what a seated body may touch, `SliceClipContact.judge_against`: no
## part deeper than `item.overlap.parts` in any drawn mesh; hips and thighs rest on the seat.
##
## What is wrong today stands in FIXTURE: one row per seat, body, part of the body and thing it is in, with the depth. A
## case without a row fails, one more than NEAR_MM deeper than its row, and a row that is gone or as much less deep: it is
## to be recorded again, or taken out. The list is no permission: every row is a fault to repair.
##
## A depth is the way to the nearest drawn face, so in a thin board at most half its thickness. What is drawn wholly lower
## than `SliceClipContact.LOWEST_SEAT` over the floor counts as floor, except furniture.
##
## Before that the figure sits among boxes that are drawn into its place one after the other (`_catches`): the rule must
## find each.
##
## Prints a `ROW` for each case as it is measured; with `--record` they are not compared. Prints `[FAIL] …` lines and `seated_space_check: PASS|FAIL`; exits non-zero on a
## failure.

const FIXTURE := "res://../../tools/cli/tests/fixtures/seated-space.json"
const NEAR_MM := 2.0
const SHELLS := "Shells"
## World -> its seats without a drawn seated pose: nobody is drawn sitting there. Market Town's seats are Social Café's.
const WORLDS := {"social-cafe": ["park-bench-east", "park-bench-west"], "lakeside": []}
## Part of the body -> how the names of its bones end, the first that fits.
const PARTS := {"thigh": ["UpperLeg"], "foot": ["Foot", "Toes"], "shin": ["LowerLeg"], "arm": ["UpperArm", "LowerArm"],
	"hand": ["Hand", "Metacarpal", "Proximal", "Intermediate", "Distal"]}
## Name -> a box in the way of a body: its size and where its middle is from the pelvis point on the seat's surface, across,
## up and ahead, metres.
const IN_THE_WAY := {
	"a block at the hips": [Vector3(0.1, 0.2, 0.1), Vector3(0.0, 0.1, 0.0)],
	"an armrest over the thighs": [Vector3(0.6, 0.05, 0.05), Vector3(0.0, 0.2, 0.0)],
	"a plate through the belly": [Vector3(0.5, 0.4, 0.02), Vector3(0.0, 0.22, 0.06)],
	"a plate through the back": [Vector3(0.5, 0.4, 0.02), Vector3(0.0, 0.22, -0.06)],
}

var _fails := 0
var _rows: Array[Dictionary] = []
## Whether the rule was tried on IN_THE_WAY.
var _caught := false
## Whether a place drawn as a shell stood round one of the seats.
var _shells := false
## The names of the places whose furniture is drawn.
var _furnished := []


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var got := SliceProbeSeat.requested_bodies(SliceCast.load_pack(SlicePack.select().dir), PackedStringArray())
	var missing: Array = got["missing"].map(func(m: Array) -> String: return m[0])
	if not missing.is_empty():
		# one body with its files is enough for a pull request's run (#720), so this is no `SKIP`; none is
		print("%sno files here for %s" % ["SKIP: " if got["bodies"].size() < 2 else "", ", ".join(missing)])
	var judged := 0
	for world: String in WORLDS:
		judged += await _world(world, got["bodies"])
	if judged == 0:
		_fail("no body was judged")
	if not _shells:
		_fail("no shell's walls were among what was judged")
	if not OS.get_cmdline_user_args().has("--record"):
		_compare(JSON.parse_string(FileAccess.get_file_as_string(FIXTURE))["known"], missing)
	print("seated_space_check: %s (%d bodies on seats, %d known cases)" % ["PASS" if _fails == 0 else "FAIL", judged,
		_rows.size()])
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


## Seats the `bodies` in `world`; how many were judged.
func _world(world: String, bodies: Array) -> int:
	var w := RecordedWorld.draw(world, root)
	for i in 3:
		await physics_frame
	var contact := SliceClipContact.new()
	var seats := _seats(world, w)
	var near := _roots(w.drawn)
	for seat in seats:
		seat["solid"] = contact.solids(near, seat["at"], (seat["at"] as Vector3).y, {}, near.filter(
			func(root: Node) -> bool: return root.name in _furnished))
		_shells = _shells or seat["solid"]["owner"].any(func(owner: String) -> bool: return owner.begins_with(SHELLS + "/"))
	var judged := 0
	for b: Array in bodies:
		var from := Time.get_ticks_msec()
		var rng := RandomNumberGenerator.new()
		rng.seed = 1
		var npc := NPC.make_body(rng, NPC.Pose.STAND, 1.72, b[1])
		w.stage.add_child(npc)
		for seat in seats:
			var at: Vector3 = seat["at"]
			npc.global_position = at
			npc.rotation.y = seat["yaw"]
			await npc.body.sit_on(seat["height"])
			await npc.body.seat_settled_pose()
			var found := await contact.judge_against(npc, seat["solid"], at, at.y, at.y + float(seat["height"]), b[0])
			_keep("%s %s" % [world, seat["key"]], b[0], found, contact.overlap_m * 1000.0)
			judged += 1
			if not _caught:
				await _catches(contact, npc, seat)
			npc.body.stand()
			# a seat out of the legs' reach is left over the pose's cross-fade
			for i in 600:
				await process_frame
				if not npc.body.is_sitting():
					break
		npc.queue_free()
		await process_frame
		print("%s: %s on %d seats, %.1f s" % [world, b[0], seats.size(), (Time.get_ticks_msec() - from) * 0.001])
	w.stage.free()
	await process_frame
	return judged


## `npc`, seated on `seat`, is found inside each box of IN_THE_WAY.
func _catches(contact: SliceClipContact, npc: NPC, seat: Dictionary) -> void:
	_caught = true
	var at: Vector3 = seat["at"]
	var top := at.y + float(seat["height"])
	for what: String in IN_THE_WAY:
		var box := MeshInstance3D.new()
		var mesh := BoxMesh.new()
		mesh.size = IN_THE_WAY[what][0]
		box.mesh = mesh
		npc.get_parent().add_child(box)
		var off: Vector3 = IN_THE_WAY[what][1]
		box.global_transform = Transform3D(Basis(Vector3.UP, seat["yaw"]), Vector3(at.x, top, at.z)) * Transform3D(Basis.IDENTITY, off)
		var found := await contact.judge_against(npc, contact.solids([box], at, at.y), at, at.y, top, what)
		# not `fails`: that has a line too when nothing at all was judged
		if not found["parts"].values().any(func(met: Dictionary) -> bool: return met.values().max() > contact.overlap_m * 1000.0):
			_fail("%s is not found" % what)
		box.free()


## The first seat of each kind in `w` that somebody is drawn sitting on: { key, at, yaw, height }.
func _seats(world: String, w: RecordedWorld) -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	var seating := SliceSeating.new(SlicePack.select().dir, world)
	var kinds := {}
	var bare := {}
	for o in w.seen:
		var points: Array = w.furnishings.sit_points.get(o.place(), [])
		for p: Dictionary in points:
			var key := String(p["key"])
			var pose := seating.pose_of(MineWorldSitRule.tags_of(o), points, key)
			if pose.is_empty():
				bare[key.get_slice(".", 0)] = true
				continue
			var kind := key.get_slice(".", 0).trim_suffix("-north").trim_suffix("-south")
			for piece: Dictionary in w.furnishings.rows[o.place()]:
				if piece["key"] == pose["prop"]:
					kind = piece["kind"]
			if kinds.has(kind):
				continue
			kinds[kind] = true
			out.append({"key": key, "at": w.layout.to_scene(o.place(), {"x": pose["pelvis"].x, "y": pose["pelvis"].y}),
				"yaw": MineWorldSpace.yaw_to_3d_radians({"yaw": pose["facing"]}) + PI, "height": pose["seat_height_m"]})
	if bare.keys() != WORLDS[world]:
		_fail("%s: seats without a drawn seated pose are %s, WORLDS says %s" % [world, bare.keys(), WORLDS[world]])
	return out


## What is drawn under `drawn`: the furniture place by place, so that each piece is named, and everything else.
func _roots(drawn: Node3D) -> Array:
	var out := []
	for child in drawn.get_children():
		if child.name == SliceFurnishings.NODE_NAME:
			out.append_array(child.get_children())
			_furnished = child.get_children().map(func(place: Node) -> String: return place.name)
		else:
			out.append(child)
	return out


## What `owner` (the rule's name for a drawn thing: root, or root/child) is called in a row: a piece of furniture by its
## key, a place's shell as that, anything else by its root.
func _called(owner: String) -> String:
	var root := owner.get_slice("/", 0)
	var child := owner.trim_prefix(root + "/")
	return "the shell of %s" % child if root == SHELLS else child if root in _furnished else root


## Enters what `found` says of `body` on `seat`: the deepest of each part in each thing, where it is over `allowed` mm.
func _keep(seat: String, body: String, found: Dictionary, allowed: float) -> void:
	var deepest := {}
	for bone: String in found["parts"]:
		var part := "trunk"
		for name: String in PARTS:
			if (PARTS[name] as Array).any(func(end: String) -> bool: return bone.ends_with(end)):
				part = name
				break
		for thing: String in found["parts"][bone]:
			var of := _called(thing)
			var at: Dictionary = deepest.get_or_add(part, {})
			at[of] = maxf(float(at.get(of, 0.0)), found["parts"][bone][thing])
	for part: String in deepest:
		for thing: String in deepest[part]:
			if deepest[part][thing] > allowed:
				_rows.append({"seat": seat, "body": body, "part": part, "in": thing,
					"mm": snappedf(deepest[part][thing], 0.1)})
				print("ROW ", JSON.stringify(_rows[-1]))
	for why: String in found["fails"]:
		if not why.contains("inside"):
			_fail("%s: %s" % [seat, why])


func _compare(known: Array, missing: Array) -> void:
	var name_of := func(r: Dictionary) -> String: return "%s, %s: the %s in %s" % [r["seat"], r["body"], r["part"], r["in"]]
	var was := {}
	for r: Dictionary in known:
		if not r["body"] in missing:
			was[name_of.call(r)] = float(r["mm"])
	for r in _rows:
		var name: String = name_of.call(r)
		if not was.has(name):
			_fail("%s, %.1f mm deep, is new" % [name, r["mm"]])
		elif absf(float(r["mm"]) - was[name]) > NEAR_MM:
			_fail("%s is %.1f mm deep, was %.1f" % [name, r["mm"], was[name]])
		was.erase(name)
	for name: String in was:
		if was[name] > NEAR_MM * 2.0:
			_fail("%s, %.1f mm deep, is gone: take its row out" % [name, was[name]])


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] ", why)
