## The lower body's joint angles from the clinical zero, read by geometry on a posed skeleton against its rest (the
## retargeted rest is the standard humanoid's: legs straight down, feet forward, trunk upright; `docs/HUMANOID_PROFILE.md`).
## One measurement for the sitting-clip gate (`tools/sit_gates.gd`, PR S34-f C3) and for the client's own seat cut
## (`Human.seat_cut`, PR S34-f §5.4): the same function reads the same frame the same way in both.
##
## The ranges these angles are judged against are data, not code: `res://assets/characters/sit_joint_ranges.json`
## (each row with its source; `scripts/check_cast.py` CC-14 checks it equals the gate's table).
class_name JointAngles
extends RefCounted

const RANGES := "res://assets/characters/sit_joint_ranges.json"

static var _ranges: Dictionary = {}


## The cited ranges, `{ joint -> [min, max] }` degrees, read once from [constant RANGES]. Empty (and an error) when
## the file is missing or malformed: a caller that needs a bound then has none, and says so.
## G-13's seat-contact bound, metres (`seat_contact.bound_mm` of the ranges file; PR S34-f §15 session 14, R2: one
## source for every reader); -1.0 when the file has none.
static func seat_contact_m() -> float:
	var doc: Variant = JSON.parse_string(FileAccess.get_file_as_string(RANGES))
	if typeof(doc) != TYPE_DICTIONARY or typeof((doc as Dictionary).get("seat_contact")) != TYPE_DICTIONARY:
		return -1.0
	return float(doc["seat_contact"].get("bound_mm", -1000.0)) / 1000.0


static func ranges() -> Dictionary:
	if not _ranges.is_empty():
		return _ranges
	var doc: Variant = JSON.parse_string(FileAccess.get_file_as_string(RANGES))
	if typeof(doc) != TYPE_DICTIONARY or int((doc as Dictionary).get("format", 0)) != 1 \
			or typeof((doc as Dictionary).get("ranges_deg")) != TYPE_DICTIONARY:
		push_error("joint_angles.gd: %s is not format 1 with ranges_deg" % RANGES)
		return {}
	var out := {}
	var rows: Dictionary = doc["ranges_deg"]
	for joint: String in rows:
		out[joint] = [float(rows[joint]["min"]), float(rows[joint]["max"])]
	_ranges = out
	return out


## The skeleton's own axes: +1 when the body's left is +x and its front is +z (Godot's humanoid profile), from the
## rest itself, so a mirrored import is read the right way round.
static func axes(sk: Skeleton3D) -> Vector2:
	var left := signf(sk.get_bone_global_rest(sk.find_bone("LeftUpperLeg")).origin.x
		- sk.get_bone_global_rest(sk.find_bone("RightUpperLeg")).origin.x)
	var front := signf(sk.get_bone_global_rest(sk.find_bone("LeftToes")).origin.z
		- sk.get_bone_global_rest(sk.find_bone("LeftFoot")).origin.z)
	return Vector2(left, front)


static func _turn(sk: Skeleton3D, bone: String) -> Basis:
	var i := sk.find_bone(bone)
	return sk.get_bone_global_pose(i).basis.orthonormalized() * sk.get_bone_global_rest(i).basis.orthonormalized().inverse()


static func _at(sk: Skeleton3D, bone: String, rest := false) -> Vector3:
	var i := sk.find_bone(bone)
	return (sk.get_bone_global_rest(i) if rest else sk.get_bone_global_pose(i)).origin


## The thigh's direction in the pelvis's frame (the pelvis's own turn from the rest taken out), body axes:
## x to the side named by `m` (+1 left, -1 right: outward), y up, z forward.
static func _thigh(sk: Skeleton3D, side: String, rest: bool, ax: Vector2) -> Vector3:
	var d := (_at(sk, side + "LowerLeg", rest) - _at(sk, side + "UpperLeg", rest)).normalized()
	if not rest:
		d = _turn(sk, "Hips").inverse() * d
	var m := 1.0 if side == "Left" else -1.0
	return Vector3(d.x * ax.x * m, d.y, d.z * ax.y)


## Hip flexion (+) / extension (-) of one side, degrees from the clinical zero: the thigh's sagittal angle in the
## pelvis's frame, posed less rest.
static func hip_flexion(sk: Skeleton3D, side: String, ax: Vector2) -> float:
	var d := _thigh(sk, side, false, ax)
	var d0 := _thigh(sk, side, true, ax)
	return rad_to_deg(atan2(d.z, -d.y) - atan2(d0.z, -d0.y))


## One side's lower-body angles, degrees from the clinical zero (each the posed value less the rest's):
## hip flexion (+) / extension (-) in the sagittal plane; hip abduction (+) / adduction (-), the thigh's angle out of
## the sagittal plane; hip rotation, the thigh's twist about its own axis from the rest (internal and external
## alike bounded, so its sign is not read); knee flexion (+) / hyperextension (-), signed about the pelvis's lateral
## axis; ankle dorsiflexion (+) / plantarflexion (-), the change of the angle between the shin and the foot; and the
## shoulder girdle's clavicle elevation ([method clavicle_elevation]).
static func angles(sk: Skeleton3D, side: String) -> Dictionary:
	var ax := axes(sk)
	var d := _thigh(sk, side, false, ax)
	var d0 := _thigh(sk, side, true, ax)
	var out := {}
	out["hip_flexion"] = hip_flexion(sk, side, ax)
	out["hip_abduction"] = rad_to_deg(asin(clampf(d.x, -1.0, 1.0)) - asin(clampf(d0.x, -1.0, 1.0)))
	out["hip_rotation"] = _twist(_rel(sk, side + "UpperLeg"), Vector3.UP)
	out["knee_flexion"] = _knee(sk, side, false, ax) - _knee(sk, side, true, ax)
	out["ankle_dorsiflexion"] = _shin_foot(sk, side, true) - _shin_foot(sk, side, false)
	out["clavicle_elevation"] = clavicle_elevation(sk, side)
	return out


## Clavicle elevation (+, a shrug) / depression (-) of one side, degrees from the skeleton's rest (the rig's T-pose
## clavicle, NOT the relaxed standing pose: a body's standing loop holds it about 8-10 deg lower, PR S34-f §15 session
## 13; the sit gate therefore reads it less the body's own standing loop, `tools/sit_gates.gd`): the clavicle -- the
## shoulder bone's joint to the upper arm's -- against the thorax's transverse plane, the thorax's up axis being the
## chest joint to the neck joint; posed less rest (PR S34-f, session "shoulders": a rig's own clavicle angle at rest
## differs between bodies by up to 15 deg, so only the change from the rest is read).
static func clavicle_elevation(sk: Skeleton3D, side: String) -> float:
	return _clavicle(sk, side, false) - _clavicle(sk, side, true)


static func _clavicle(sk: Skeleton3D, side: String, rest: bool) -> float:
	var up := (_at(sk, "Neck", rest) - _at(sk, "Chest", rest)).normalized()
	var clav := (_at(sk, side + "UpperArm", rest) - _at(sk, side + "Shoulder", rest)).normalized()
	return rad_to_deg(asin(clampf(clav.dot(up), -1.0, 1.0)))


static func _knee(sk: Skeleton3D, side: String, rest: bool, ax: Vector2) -> float:
	var hip := _at(sk, side + "UpperLeg", rest)
	var knee := _at(sk, side + "LowerLeg", rest)
	var ankle := _at(sk, side + "Foot", rest)
	var t := knee - hip
	var s := ankle - knee
	# the body's left, in skeleton space: the pelvis's turn applied to the rest's left
	var left := Vector3(ax.x, 0.0, 0.0)
	if not rest:
		left = _turn(sk, "Hips") * left
	# with the body facing front, a shin swung backward from the thigh gives t x s along the body's left
	return rad_to_deg(atan2(t.cross(s).dot(left) * ax.y, t.dot(s)))


static func _shin_foot(sk: Skeleton3D, side: String, rest: bool) -> float:
	var ankle := _at(sk, side + "Foot", rest)
	var shin := _at(sk, side + "LowerLeg", rest) - ankle
	var foot := _at(sk, side + "Toes", rest) - ankle
	return rad_to_deg(shin.angle_to(foot))


## Trunk flexion (+) / extension (-): the upper chest's up axis, in the pelvis's frame, tilted forward.
static func spine_flexion(sk: Skeleton3D) -> float:
	var ax := axes(sk)
	var r := _turn(sk, "Hips").inverse() * _turn(sk, "UpperChest")
	var up := r * Vector3.UP
	return rad_to_deg(atan2(up.z * ax.y, up.y))


## A bone's rotation from its rest, in its parent's frame (as `stand_gates.gd` `_rel`).
static func _rel(sk: Skeleton3D, bone: String) -> Quaternion:
	var i := sk.find_bone(bone)
	var p := sk.get_bone_parent(i)
	var parent_pose := sk.get_bone_global_pose(p) if p >= 0 else Transform3D.IDENTITY
	var parent_rest := sk.get_bone_global_rest(p) if p >= 0 else Transform3D.IDENTITY
	var local_pose := parent_pose.basis.orthonormalized().inverse() * sk.get_bone_global_pose(i).basis.orthonormalized()
	var local_rest := parent_rest.basis.orthonormalized().inverse() * sk.get_bone_global_rest(i).basis.orthonormalized()
	return (local_rest.get_rotation_quaternion().inverse() * local_pose.get_rotation_quaternion()).normalized()


## Twist (degrees) of a rotation about a unit axis (swing-twist decomposition, as `stand_gates.gd` `_twist`).
static func _twist(q: Quaternion, axis: Vector3) -> float:
	var p := Vector3(q.x, q.y, q.z).dot(axis)
	var t := Quaternion(axis.x * p, axis.y * p, axis.z * p, q.w)
	if t.length() < 1e-9:
		return 0.0
	t = t.normalized()
	return rad_to_deg(wrapf(2.0 * atan2(Vector3(t.x, t.y, t.z).dot(axis), t.w), -PI, PI))
