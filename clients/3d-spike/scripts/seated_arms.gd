## The arms of a person who sits beside somebody (#1159): on the side of a taken seat the hand lies on the thigh and the
## elbow turns in, so that neighbours do not reach into each other. The seats of a bench are 600 mm apart, and the
## recorded sitting people hold their elbows up to 400 mm out.
##
## The numbers are baked per body from its own surface (`cast.py seated-arms`, `mwcast/seated_arms.py`): per arm the
## hand's place and turn against the thigh bone, the elbow's turn, how far the arm then reaches to the side, and how much
## of it each moment of sitting down and getting up allows before the arm meets the person's own body. The hand is held
## to the thigh bone, so it lies on the leg on a lower and on a higher seat, and while the body goes down and rises.
## A hand that finds no place on the leg (an apron, a round belly) has the nearest free one, `kind` "free".
##
## An arm comes in no further than the two people need, both by the same share, and never faster than
## [constant TURN_DEG_PER_S]. While one of them sits down or gets up, both bring that arm in fully.
##
## Presentation only: the arms of what is drawn. Where people may sit is the world's, and nothing here is sent.
class_name SeatedArms
extends SkeletonModifier3D

const DIR := "res://assets/characters/seated_arms/"
const FORMAT := 1
const SIDES := ["Left", "Right"]
## Everybody who is drawn seated, or sits down or gets up now (`HumanSeat`).
const GROUP := "seated_bodies"
## The fastest an arm is brought in or let out, degrees a second. A hand that is laid down, not a jerk; half a degree in
## a frame at 60 frames a second.
const TURN_DEG_PER_S := 30.0
## Somebody this near to the side, metres, this little in front or behind and above or below, and facing within
## [constant SAME_WAY] of the same way, sits in the next seat. The shipped benches have 0.60 m from seat to seat.
const BESIDE := 0.85
const ABREAST := 0.25
const SAME_WAY := 0.8
## The air left between two neighbours, metres.
const GAP := 0.01
## The reaches are written to a tenth of a millimetre: half of one, so that a pair that fits exactly does so wherever it
## sits, and not by how the seats' places happen to round.
const ROUNDED := 0.00005
## How far a body without a table reaches to the side, metres: the plain town figure.
const PLAIN_HALF_WIDTH := 0.35

var human: Human
## The seat set (`Human.SIT_SETS`) the table was baked on; on another one the arms stay as recorded.
var seat_set := ""
## Per side: {place: Vector3, turn: Quaternion (both against the thigh bone), elbow_deg, correction_deg, kind,
## reach: metres to the side at evenly spaced shares 0..1, down, up: the share each moment of the clip allows}.
var arms := {}
## The moments a second of `down` and `up`.
var fps := 10.0
## How far each arm is brought in now, 0..1.
var weight := {"Left": 0.0, "Right": 0.0}
var _bones := {}
var _was_seated := false


## The modifier for the body `id`, or null when it has no table.
static func for_body(h: Human, sk: Skeleton3D, id: String) -> SeatedArms:
	var path := DIR + id + ".json"
	if id == "" or not FileAccess.file_exists(path):
		return null
	var doc: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	if typeof(doc) != TYPE_DICTIONARY or int((doc as Dictionary).get("format", 0)) != FORMAT:
		push_warning("SeatedArms: %s: not a format-%d table; not applied" % [id, FORMAT])
		return null
	var m := SeatedArms.new()
	m.name = "SeatedArms"
	m.human = h
	m.seat_set = String(doc["set"])
	m.fps = float(doc["fps"])
	for side: String in doc["arms"]:
		var row: Dictionary = doc["arms"][side]
		var p: Array = row["place_m"]
		var q: Array = row["turn_xyzw"]
		m.arms[side] = {"place": Vector3(p[0], p[1], p[2]), "turn": Quaternion(q[0], q[1], q[2], q[3]).normalized(),
			"elbow_deg": float(row["elbow_deg"]), "correction_deg": float(row["correction_deg"]), "kind": String(row["kind"]),
			"reach": PackedFloat32Array(row["reach_m"]), "down": PackedFloat32Array(row["down"]),
			"up": PackedFloat32Array(row["up"])}
		m._bones[side] = [sk.find_bone(side + "UpperArm"), sk.find_bone(side + "LowerArm"), sk.find_bone(side + "Hand"),
			sk.find_bone(side + "UpperLeg")]
		if (m._bones[side] as Array).has(-1):
			push_warning("SeatedArms: %s: no %s arm or leg; not applied" % [id, side])
			return null
	sk.add_child(m)
	return m


## Who sits in the next seat on `side` of `me`, or null.
static func beside(me: Human, side: String) -> Human:
	if not me.is_inside_tree():
		return null
	var here := me.global_transform.orthonormalized()
	var found: Human = null
	var near := BESIDE
	for other: Human in me.get_tree().get_nodes_in_group(GROUP):
		if other == me or other.seat.measuring:
			continue
		var there := other.global_transform.orthonormalized()
		var d := here.affine_inverse() * there.origin
		var out := d.x if side == "Left" else -d.x
		if out > ABREAST and out < near and absf(d.z) < ABREAST and absf(d.y) < ABREAST \
				and here.basis.z.dot(there.basis.z) > SAME_WAY:
			near = out
			found = other
	return found


## How far the arm on `side` of `h` reaches to the side, metres, when it is brought in by `share`.
static func reach(h: Human, side: String, share: float) -> float:
	if h.seated_arms == null or not h.seated_arms.arms.has(side):
		return PLAIN_HALF_WIDTH
	return _between(h.seated_arms.arms[side]["reach"], share)


## How far `other` is to the side of `of`, metres.
static func _aside(of: Human, other: Human) -> float:
	return absf((of.global_transform.orthonormalized().affine_inverse() * other.global_position).x)


## How far the arm on `side` should be brought in, 0..1: as little as leaves the two people [constant GAP] apart.
func wanted(side: String) -> float:
	var other := beside(human, side)
	if other == null:
		return 0.0
	if human.seat.moving() or other.seat.moving():
		return 1.0
	# turned a little, each sees the other a little nearer or farther: both go by the nearer view
	var room := minf(_aside(human, other), _aside(other, human)) - GAP + ROUNDED
	var facing: String = "Right" if side == "Left" else "Left"
	for k in 10:
		if reach(human, side, k * 0.1) + reach(other, facing, k * 0.1) <= room:
			return k * 0.1
	return 1.0


## The share the present moment allows before the arm meets the person's own body.
func allowed(side: String) -> float:
	var at := human.seat.clip_now()
	if at.is_empty() or human.seat_set() != seat_set:
		return 0.0
	if String(at["phase"]) == "idle":
		return 1.0
	var row: PackedFloat32Array = arms[side][at["phase"]]
	return _between(row, float(at["at"]) * fps / maxf(row.size() - 1, 1))


## `row`, evenly spaced over 0..1, at `x`.
static func _between(row: PackedFloat32Array, x: float) -> float:
	var f := clampf(x, 0.0, 1.0) * (row.size() - 1)
	var i := mini(int(f), row.size() - 1)
	return lerpf(row[i], row[mini(i + 1, row.size() - 1)], f - i)


func _process_modification_with_delta(delta: float) -> void:
	var sk := get_skeleton()
	if sk == null or human == null:
		return
	var seated := human.is_sitting() and not human.seat.measuring
	# placed on the seat in one frame, nobody saw the arms elsewhere: they are in place at once
	var at_once := seated and not _was_seated and not human.seat.moving()
	_was_seated = seated
	for side: String in arms:
		var goal := minf(wanted(side), allowed(side)) if seated else 0.0
		var step := TURN_DEG_PER_S / maxf(float(arms[side]["correction_deg"]), 1.0) * delta
		weight[side] = goal if at_once or human.seat.measuring else move_toward(weight[side], goal, step)
		if weight[side] > 0.0:
			_bring_in(sk, side, weight[side])


## The arm on `side` brought in by `share` of the way from the recorded pose to the hand's place on the leg.
func _bring_in(sk: Skeleton3D, side: String, share: float) -> void:
	var b: Array = _bones[side]
	var arm: Dictionary = arms[side]
	var leg := sk.get_bone_global_pose(b[3])
	var hand := sk.get_bone_global_pose(b[2])
	var target := hand.origin.lerp(leg * (arm["place"] as Vector3), share)
	var from := hand.basis.get_rotation_quaternion()
	var to := leg.basis.get_rotation_quaternion() * (arm["turn"] as Quaternion)
	var inward := Vector3.LEFT if side == "Left" else Vector3.RIGHT
	inward = sk.global_transform.basis.inverse() * (human.global_transform.basis * inward)
	ArmReach.place(sk, b, ArmReach.within(sk, b, target), float(arm["elbow_deg"]) * share, inward,
		Basis(from.slerp(to, share)).scaled_local(hand.basis.get_scale()))
