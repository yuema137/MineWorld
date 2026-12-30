## One arm's movement, for every correction that moves an arm (#1159, #1207): the wrist goes to a given place, the upper
## and the lower arm follow by a two-bone solve that keeps the elbow on its side, and, when asked, the elbow turns about
## the line from shoulder to wrist and the hand takes a given turn. Where the numbers come from is the caller's:
## `ArmClearance` (standing, walking, jogging) and `SeatedArms` (beside a taken seat). It knows no clip and no weight.
## `tools/character_pipeline/mwcast/seated_arms.py` and `arm_bake.py` solve the same way when they bake.
class_name ArmReach
extends RefCounted

## The longest reach a solve may ask for, as a share of the arm's length: a fully straight arm has no elbow side.
const LONGEST := 0.998


## The wrist of the arm `b` ([UpperArm, LowerArm, Hand] bone indices) moved to `target` (skeleton space). `turn_deg` then
## turns the elbow about the line from shoulder to wrist, toward `inward`. `hand`, when given, is the hand's turn in
## skeleton space; otherwise the hand turns with the lower arm. False, and nothing is moved, where the arm does not reach.
static func place(sk: Skeleton3D, b: Array, target: Vector3, turn_deg := 0.0, inward := Vector3.ZERO,
		hand: Variant = null) -> bool:
	var s := sk.get_bone_global_pose(b[0]).origin
	var e := sk.get_bone_global_pose(b[1]).origin
	var wr := sk.get_bone_global_pose(b[2]).origin
	var a := (e - s).length()
	var c := (wr - e).length()
	var to := target - s
	var d := to.length()
	if d >= a + c or d <= absf(a - c) or d < 1e-6:
		return false
	var u := to / d
	var pole := e - s
	var side_v := pole - u * pole.dot(u)
	if side_v.length() < 1e-6:
		return false
	side_v = side_v.normalized()
	var along := (a * a - c * c + d * d) / (2.0 * d)
	var new_e := s + u * along + side_v * sqrt(maxf(a * a - along * along, 0.0))
	if turn_deg != 0.0:
		var arm := new_e - s
		var way := 1.0 if (Basis(u, deg_to_rad(5.0)) * arm).dot(inward) > arm.dot(inward) else -1.0
		new_e = s + Basis(u, way * deg_to_rad(turn_deg)) * arm
	var r1 := between(e - s, new_e - s)
	var up_pose := sk.get_bone_global_pose(b[0])
	up_pose.basis = r1 * up_pose.basis
	sk.set_bone_global_pose(b[0], up_pose)
	var lo_pose := sk.get_bone_global_pose(b[1])
	var r2 := between(r1 * (wr - e), target - new_e)
	lo_pose.basis = r2 * lo_pose.basis
	sk.set_bone_global_pose(b[1], lo_pose)
	if hand != null:
		var hand_pose := sk.get_bone_global_pose(b[2])
		hand_pose.basis = hand
		sk.set_bone_global_pose(b[2], hand_pose)
	return true


## `target`, brought back onto the line from the shoulder where the arm `b` would not reach it.
static func within(sk: Skeleton3D, b: Array, target: Vector3) -> Vector3:
	var s := sk.get_bone_global_pose(b[0]).origin
	var e := sk.get_bone_global_pose(b[1]).origin
	var wr := sk.get_bone_global_pose(b[2]).origin
	return s + (target - s).limit_length(LONGEST * ((e - s).length() + (wr - e).length()))


## The smallest rotation taking direction `a` to direction `b`.
static func between(a: Vector3, b: Vector3) -> Basis:
	var ua := a.normalized()
	var ub := b.normalized()
	var axis := ua.cross(ub)
	if axis.length() < 1e-9:
		return Basis()
	return Basis(axis.normalized(), atan2(axis.length(), ua.dot(ub)))
