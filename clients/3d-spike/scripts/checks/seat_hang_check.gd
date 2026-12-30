extends SceneTree

## Nobody hangs over a seat (#1169).
##
##   godot --headless --fixed-fps 60 --path clients/3d-spike --script res://scripts/checks/seat_hang_check.gd
##
## On the Social Café's stools, which are higher than any body's legs reach, people were drawn half standing, up to 13 cm
## over the seat. The seat gate passed: it asks for the body's lowest seat vertex, and that was far down the sloping
## thigh, in front of the stool. So this check asks for the skin under the hips joint only: on every seat height the
## depiction files of all worlds give, and on two that no bundled world has, it must be on the seat within G-13's bound
## (`seat_contact` of the ranges file).
##
## A seat out of the legs' reach is taken in the lowest take: in the higher one, half standing, most of the cast hung
## 3 to 13 cm over the stool even with their feet raised, though not the town's figure and the one in trousers here. The feet then
## hang where an ordinary chair's floor would be, or higher. Back on its feet the body stands as high as before it sat.
##
## Bodies: the town's figure and three of the cast (those whose files are there; CI fetches the one in trousers only): one in
## trousers, one in a pleated skirt and one in a long apron. The hem hangs below the thighs, and taken for the skin under them it held those two 5 to 7 cm
## over every seat (#1186).

## How far in front of the hips joint the skin still counts as under it: half a thigh's thickness, no thigh's length.
const UNDER_HIPS_M := 0.05
const STANDING_M := 0.01
## The most a hem hangs below the skin under the hips: 7 cm were measured. Half standing the thighs go 15 to 19 cm down.
const HEM_M := 0.10
## Seat heights that no depiction file gives, metres: a high bench and a taller stool. A world may bring any height, so the
## seating must hold by the rule and not for the seats this repository happens to have.
const INVENTED_M := [0.55, 0.80]
const CAST_BODIES := ["nils-aaltonen", "hana-sato", "alba-ferreira"]

var _fails := 0
var _hung := 0
## The most the skin under the hips lay over the body's lowest seat vertex, metres: 0 if the two were one measure.
var _apart := 0.0
## How high the body's soles were before it sat.
var _stood := 0.0


func _init() -> void:
	_run.call_deferred()


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)


## Every seat height the depiction files give, each with one of its sit points.
func _heights() -> Dictionary:
	var out := {}
	var pack: String = SlicePack.select().dir
	for file in DirAccess.get_files_at(pack.path_join(MineWorldSitRule.DIR)):
		var rule := MineWorldSitRule.load_for(pack, file.get_basename())
		if rule.points.is_empty() or rule.problem != "":
			_fail("%s gives no seat: %s" % [file, rule.problem])
		for p: Dictionary in rule.points:
			out[p["seat_height_m"]] = "%s %s" % [file.get_basename(), p["point"]]
	return out


func _bodies() -> Array:
	var got := SliceProbeSeat.requested_bodies(SliceCast.load_pack(SlicePack.select().dir),
		PackedStringArray(["town-figure"] + CAST_BODIES))
	# a checkout with some of the cast's files judges those; `SKIP` is for one with none (`tools/cli/tests/godot2d/mod.rs`)
	if not got["missing"].is_empty():
		var without := ", ".join(got["missing"].map(func(m: Array) -> String: return m[0]))
		print("%s: %s" % ["not judged, no files" if got["bodies"].size() > 1 else "SKIP the cast, no files", without])
	return got["bodies"]


func _run() -> void:
	var bound := JointAngles.seat_contact_m()
	if bound <= 0.0:
		_fail("the ranges file gives no seat contact bound")
	var floor_body := StaticBody3D.new()
	floor_body.collision_layer = Build.LAYER_WORLD
	var shape := CollisionShape3D.new()
	shape.shape = WorldBoundaryShape3D.new()
	floor_body.add_child(shape)
	root.add_child(floor_body)
	var heights := _heights()
	for height: float in INVENTED_M:
		if heights.has(height):
			_fail("%.2f m is no invented height any more: a depiction file gives it" % height)
		heights[height] = "an invented seat"
	for b: Array in _bodies():
		var rng := RandomNumberGenerator.new()
		rng.seed = 1
		var npc := NPC.make_body(rng, NPC.Pose.STAND, 1.72, b[1])
		root.add_child(npc)
		for i in 40:
			await process_frame
		_stood = await _sole(npc.body)
		for height: float in heights:
			await _seat(npc.body, "%s, %s (%.4f m)" % [b[0], heights[height], height], height, bound)
		npc.queue_free()
	if _hung == 0:
		_fail("no seat was out of any body's reach: the hanging feet were not checked")
	if _apart < 0.001:
		_fail("the skin under the hips was never told from the lowest seat vertex: the check measured the thighs")
	print("seat_hang_check: %s" % ("PASS" if _fails == 0 else "FAIL, %d" % _fails))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _seat(h: Human, what: String, height: float, bound: float) -> void:
	await h.sit_on(height)
	await h.seat_settled_pose()
	var under := SeatContact.lowest(h, UNDER_HIPS_M)
	var over := under - height
	var hangs := under - SeatContact.lowest(h, SeatContact.AROUND_M)
	_apart = maxf(_apart, hangs)
	var sole := await _sole(h)
	print("SEAT %s: %s set, %.1f mm over the seat, thighs or hem down to %.1f mm under the hips' skin, soles %.3f m over the floor" % [
		what, h.seat_set(), over * 1000.0, hangs * 1000.0, sole])
	if hangs > HEM_M:
		_fail("%s: the thighs slope down to %.0f mm under the hips' skin, through the seat" % [what, hangs * 1000.0])
	if absf(over) > bound:
		_fail("%s: the skin under the hips is %.1f mm over the seat" % [what, over * 1000.0])
	if h.seat.seat_unreached(height):
		_hung += 1
		if h.seat_set() != HumanSeat.take_order()[0]:
			_fail("%s: out of reach, and seated as on a %s" % [what, h.seat_set()])
		if sole < height - HumanSeat.CHAIR_SEAT_M - STANDING_M:
			_fail("%s: the hanging feet are stretched to %.3f m over the floor" % [what, sole])
	h.stand()
	for i in 600:
		if not h.is_sitting():
			break
		await process_frame
	for i in 40:
		await process_frame
	sole = await _sole(h)
	if absf(sole - _stood) > STANDING_M:
		_fail("%s: back on its feet its soles are at %.3f m, before at %.3f m" % [what, sole, _stood])


## The lowest point of the feet as drawn, metres. Read while the skeleton is posed, after every correction of the legs:
## at any other moment the pose is the animation's own.
func _sole(h: Human) -> float:
	await h.skeleton.skeleton_updated
	return (h.global_transform * Vector3(0.0, h._ground.lowest(), 0.0)).y
