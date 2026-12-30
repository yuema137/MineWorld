extends SceneTree

## Two people on neighbouring seats keep their arms to themselves, and nobody's arm jumps (#1159, `seated_arms.gd`).
##
##   godot --headless --path clients/3d-spike --fixed-fps 60 --script res://scripts/checks/seated_arms_check.gd
##
## Four bodies of the cast, among them the reference body and one that takes the seat in one frame (`cut`), on seats
## [constant APART] apart. For each pair, frame by frame:
## - alone, and beside a seat 1.6 m away or one that faces the other way, no arm moves;
## - with the next seat taken, the two arms between the two people come in, and only those;
## - they come in until the two reaches fit between the seats, or all the way, and no further;
## - a made-up pair that fits exactly is brought in the same wherever it sits, and both the same if one is turned a little;
## - brought in all the way, the hand is where the table puts it on the thigh, and the elbow further in than recorded;
## - no arm changes faster than [member SeatedArms.TURN_DEG_PER_S], also while a neighbour sits down and gets up, and the
##   arm follows its own body's course while that body moves;
## - when the neighbour has gone, the arm is as recorded again.
## The surfaces themselves, all bodies and every pair, are measured by `cast.py seated-arms`; `scripts/check_cast.py`
## holds the pairs that still meet. Prints `[FAIL] ...` per breach and `seated_arms_check: PASS` only when none.

## What a turned elbow comes in by, at the least, in metres for each degree. The cast's own is about 1 mm.
const ELBOW_IN_PER_DEG := 0.0005
const APART := 0.60
const SEAT := 0.45
const PAIRS := [["bob-achterberg", "otto-brandt"], ["vera-lindgren", "wes-calloway"], ["elin-berg", "bob-achterberg"]]

var _fails := 0
var _stage: Node3D
## Every body on the stage, and its arms' last weights: the change per frame is looked at in every frame.
var _last := {}
var _fastest := 0.0


func _init() -> void:
	_run.call_deferred()


func _fail(why: String) -> void:
	_fails += 1
	print("[FAIL] %s" % why)


func _run() -> void:
	_stage = Node3D.new()
	root.add_child(_stage)
	var ground := StaticBody3D.new()
	ground.collision_layer = Build.LAYER_WORLD
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(20.0, 1.0, 20.0)
	shape.shape = box
	shape.position.y = -0.5
	ground.add_child(shape)
	_stage.add_child(ground)
	process_frame.connect(_look)
	for pair: Array in PAIRS:
		await _pair(pair[0], pair[1])
	print("seated_arms_check: the fastest change of an arm was %.2f degrees in a frame" % _fastest)
	print("seated_arms_check: %s" % ("PASS" if _fails == 0 else "FAIL (%d)" % _fails))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


func _person(id: String, at: Vector3) -> NPC:
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(id)
	var n: NPC
	if id == ArmClearance.reference_id():
		n = NPC.make(rng, NPC.Pose.STAND, Human.CANONICAL_HEIGHT, true)
	else:
		n = NPC.make_body(rng, NPC.Pose.STAND, 0.0, SliceCast.load_pack(SlicePack.select().dir).body_for(id))
	_stage.add_child(n)
	n.global_position = at
	n.set_meta("id", id)
	if n.body.seated_arms == null:
		_fail("%s has no seated-arms table" % id)
	return n


## Every frame, every arm: how far its correction has turned since the last one.
func _look() -> void:
	for n: Node in _stage.get_children():
		if n is not NPC or n.body.seated_arms == null or n.body.seat.measuring:
			_last.erase(n)
			continue
		var arms: SeatedArms = n.body.seated_arms
		for side: String in arms.weight:
			var turned: float = float(arms.weight[side]) * float(arms.arms[side]["correction_deg"])
			if _last.has(n) and _last[n].has(side) and n.has_meta("settled"):
				var step := absf(turned - float(_last[n][side]))
				_fastest = maxf(_fastest, step)
				if step > SeatedArms.TURN_DEG_PER_S / 60.0 + 0.01:
					_fail("%s's %s arm turns %.2f degrees in one frame" % [n.get_meta("id"), side, step])
			if not _last.has(n):
				_last[n] = {}
			_last[n][side] = turned


func _wait(seconds: float) -> void:
	for i in roundi(seconds * 60.0):
		await process_frame


func _weights(n: NPC) -> Dictionary:
	return n.body.seated_arms.weight


func _still(n: NPC, sides: Array, why: String) -> void:
	for side: String in sides:
		if _weights(n)[side] != 0.0:
			_fail("%s's %s arm is brought in by %.2f %s" % [n.get_meta("id"), side, _weights(n)[side], why])


## `right` sits, `left` comes to sit on their left hand, and goes again.
func _pair(right_id: String, left_id: String) -> void:
	var a := _person(right_id, Vector3.ZERO)
	var b := _person(left_id, Vector3(1.6, 0.0, 0.0))
	if a.body.seated_arms == null or b.body.seated_arms == null:
		a.free()
		b.free()
		return
	await a.body.sit_on(SEAT)
	await b.body.sit_on(SEAT)
	await _wait(1.0)
	a.set_meta("settled", true)
	_still(a, ["Left", "Right"], "beside a seat 1.6 m away")
	b.body.stand()
	await b.body.sit_on(SEAT, true, SEAT)
	while b.body.seat.moving():
		await process_frame
		_still(a, ["Left", "Right"], "while somebody sits down 1.6 m away")
	b.global_position = Vector3(APART, 0.0, 0.0)
	b.rotation.y = PI
	await _wait(0.5)
	_still(a, ["Left", "Right"], "beside somebody who faces the other way")
	b.body.stand()
	b.rotation.y = 0.0
	await _wait(1.0)
	_still(a, ["Left", "Right"], "beside somebody who stands")
	b.set_meta("settled", true)

	await b.body.sit_on(SEAT, true, SEAT)
	var most := 0.0
	while b.body.seat.moving():
		await process_frame
		most = maxf(most, float(_weights(a)["Left"]))
		var over: float = float(_weights(b)["Right"]) - b.body.seated_arms.allowed("Right")
		if over > 0.1:
			_fail("%s's Right arm is %.2f further in than its own body allows, sitting down" % [left_id, over])
	if not b.body.seat_cut(SEAT) and most < 0.9:
		_fail("%s's Left arm is only brought in by %.2f while %s sits down beside" % [right_id, most, left_id])
	await _wait(4.0)
	_between_them(a, b)
	_fits_exactly(a, b)

	a.body.seated_arms.arms["Left"]["reach"] = _wider(a.body.seated_arms.arms["Left"]["reach"])
	await _wait(4.0)
	await _on_the_leg(a, "Left")
	await _on_the_leg(b, "Right")

	b.body.stand(true, SEAT)
	await _wait(6.0)
	_still(a, ["Left", "Right"], "when the neighbour has gone")
	_still(b, ["Left", "Right"], "standing")
	a.queue_free()
	b.queue_free()
	_last.clear()
	await process_frame


## Reaches of 300 mm each, 290 brought in, leave exactly the air between the seats at half way: so it is at every place and
## turn of the bench. With one of the two turned a little to either side both still go equally far.
func _fits_exactly(a: NPC, b: NPC) -> void:
	var rows := [a.body.seated_arms.arms["Left"], b.body.seated_arms.arms["Right"]]
	var kept := rows.map(func(row: Dictionary) -> PackedFloat32Array: return row["reach"])
	var sat := [a.body.transform, b.body.transform]
	for row: Dictionary in rows:
		row["reach"] = PackedFloat32Array([APART * 0.5, APART * 0.5 - SeatedArms.GAP])
	var odd := 0
	var apart := 0
	for turn in 24:
		for far in 8:
			var bench := Transform3D(Basis(Vector3.UP, turn * TAU / 24.0), Vector3(far * 5.3, 0.0, far * -3.1))
			for degrees: float in [-2.0, 0.0, 2.0]:
				a.body.global_transform = bench
				b.body.global_transform = bench * Transform3D(Basis(Vector3.UP, deg_to_rad(degrees)), Vector3(APART, 0.0, 0.0))
				var one := a.body.seated_arms.wanted("Left")
				var two := b.body.seated_arms.wanted("Right")
				apart += int(not is_equal_approx(one, two))
				odd += int(degrees == 0.0 and not is_equal_approx(one, 0.5))
	if odd > 0:
		_fail("a pair that fits exactly at half way is brought in otherwise at %d of 192 places" % odd)
	if apart > 0:
		_fail("a pair of whom one is turned a little goes unequally far at %d of 576 places" % apart)
	a.body.transform = sat[0]
	b.body.transform = sat[1]
	for i in rows.size():
		rows[i]["reach"] = kept[i]


## A body so broad that the arm must come in all the way.
func _wider(row: PackedFloat32Array) -> PackedFloat32Array:
	var out := row.duplicate()
	for i in out.size():
		out[i] += 1.0
	return out


## The two arms between them, and only those; as far as the reaches need.
func _between_them(a: NPC, b: NPC) -> void:
	var name := "%s and %s" % [a.get_meta("id"), b.get_meta("id")]
	_still(a, ["Right"], "on the free side")
	_still(b, ["Left"], "on the free side")
	var w: float = _weights(a)["Left"]
	if not is_equal_approx(w, _weights(b)["Right"]):
		_fail("%s bring their arms in by %.2f and %.2f" % [name, w, _weights(b)["Right"]])
	var wide := SeatedArms.reach(a.body, "Left", w) + SeatedArms.reach(b.body, "Right", w)
	var recorded := SeatedArms.reach(a.body, "Left", 0.0) + SeatedArms.reach(b.body, "Right", 0.0)
	print("%s: brought in by %.2f, together %.0f mm wide (recorded %.0f)" % [name, w, wide * 1000.0, recorded * 1000.0])
	if wide > APART and w < 1.0:
		_fail("%s reach %.0f mm over %.0f and are not brought in further" % [name, wide * 1000.0, APART * 1000.0])
	if w > 0.0 and SeatedArms.reach(a.body, "Left", w - 0.1) + SeatedArms.reach(b.body, "Right", w - 0.1) \
			<= APART - SeatedArms.GAP - 0.001:
		_fail("%s are brought in further than they need" % name)


func _on_the_leg(n: NPC, side: String) -> void:
	var id: String = n.get_meta("id")
	var arms := n.body.seated_arms
	if not is_equal_approx(arms.weight[side], 1.0):
		_fail("%s's %s arm is brought in by %.2f, not all the way" % [id, side, arms.weight[side]])
	var drawn := await _drawn(n, side)
	var want: Vector3 = drawn["UpperLeg"] * (arms.arms[side]["place"] as Vector3)
	var off := want.distance_to(drawn["Hand"].origin)
	if off > 0.005:
		var arm: float = drawn["UpperArm"].origin.distance_to(drawn["LowerArm"].origin) \
			+ drawn["LowerArm"].origin.distance_to(drawn["Hand"].origin)
		_fail("%s's %s hand is %.0f mm from its place on the leg, %.0f mm from the shoulder with an arm of %.0f mm" % [
			id, side, off * 1000.0, want.distance_to(drawn["UpperArm"].origin) * 1000.0, arm * 1000.0])
	var row: Dictionary = arms.arms[side]
	if float(row["elbow_deg"]) < 4.0:
		return
	var turn: float = row["elbow_deg"]
	row["elbow_deg"] = 0.0
	var without := await _drawn(n, side)
	row["elbow_deg"] = turn
	var here := n.body.global_transform.affine_inverse()
	var inward := absf((here * (without["LowerArm"] as Transform3D).origin).x) \
		- absf((here * (drawn["LowerArm"] as Transform3D).origin).x)
	if inward < turn * ELBOW_IN_PER_DEG:
		_fail("%s's %s elbow is turned %.0f degrees and comes in by %.0f mm" % [id, side, turn, inward * 1000.0])


## The arm's and the thigh's bones as they are drawn, after every modifier, in world space.
func _drawn(n: NPC, side: String) -> Dictionary:
	var sk := n.body.skeleton
	var drawn := {}
	var read := func() -> void:
		for bone: String in ["UpperLeg", "UpperArm", "LowerArm", "Hand"]:
			drawn[bone] = sk.global_transform * sk.get_bone_global_pose(sk.find_bone(side + bone))
	sk.skeleton_updated.connect(read)
	await process_frame
	await process_frame
	sk.skeleton_updated.disconnect(read)
	return drawn
