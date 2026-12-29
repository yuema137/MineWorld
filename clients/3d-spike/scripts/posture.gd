## A constant corrective pose layered on top of whatever is animating.
##
## The retarget is faithful -- playing Quaternius's `A_TPose` on this character
## gives a textbook T-pose, which is the check that says the BoneMap, the axis
## overwrite and the silhouette fix are all correct. What it does not fix is
## *style*: the free Universal Animation Library is authored for an action game,
## so its idle stands with the feet wide and the arms held clear of the body,
## ready to swing a sword. A person waiting outside a cafe does not stand like
## that.
##
## So this is an art correction, not a bug fix, and it is deliberately small:
## a few degrees of adduction at the shoulders and hips. It is written against
## `SkeletonProfileHumanoid` bone names, which means it applies unchanged to any
## future character mapped to the profile -- which is the point of having
## standardised on one.
##
## It runs as a `SkeletonModifier3D` so it lands *after* the `AnimationTree` has
## written its poses; setting the same bones from `_process` would be overwritten
## on the next frame depending on order, which is the kind of bug that looks like
## a flicker and takes an afternoon.
class_name Posture
extends SkeletonModifier3D

## The reference body's upper arms, outward from the clip while moving (Z,
## degrees; the town body's stance uses +11 inward on the left).
## Was -4 (4 deg wider than the clip) while the pack's side panels still
## followed the arm; once they follow the spine (§8.9) that read as arms held
## out while walking, so it is now 4 deg in -- 7 deg less than the town body.
const ARM_OUT_D := 4.0
## How much of the locomotion clips' spine motion the reference body drops.
const SPINE_DAMP_D := 0.6
## The reference body's head steadying while moving, and its smoothing time.
const HEAD_STEADY_D := 0.9
const HEAD_TAU_D := 0.18

## Profile bone name -> local euler correction in degrees, post-multiplied onto
## whatever the animation produced.
var tweaks := {}

## Profile bone name -> local euler in degrees that *replaces* what the
## animation produced. Used to fold the legs of a seated person while the idle
## clip keeps driving the spine, arms and head, so a person on a bench still
## breathes and shifts instead of freezing into a mannequin.
var absolute := {}

## Profile bone name -> euler in degrees that replaces the animated pose as
## `rest * delta` -- the convention the `Stand` clip keys in, so the grip held
## here while walking is the same grip the clip holds standing.
var rest_relative := {}

## How much of `tweaks` applies, 0..1. Standing, the `Stand` clip is authored
## whole and the action-game corrections below only distort it; walking, the
## imported clip still holds the arms out and they are wanted. `human.gd` sets
## this from the gait. Finger curls are a grip, not a stance, and are exempt.
var tweak_weight := 1.0

## How much of `rest_relative` and of the finger curl applies, 0..1. The town
## body holds its grip at every speed; the reference body lets go while it
## moves (`human.gd`), because its strap passes under the hoodie's open edge
## and a fist held to it through the stride reads as floating in front of the
## cloth (CHARACTER_ROUTE_D_PLUS.md §8.7).
var grip_weight := 1.0

## Where `grip_weight` is going. The hand takes REACH_S for the whole way, whatever the speed does meanwhile: at a stop the
## speed's own share went from 0 to 1 in three frames, and the hand with it (#1020).
var grip_goal := 1.0
## Healthy adults reach for a glass, at a speed of their own choosing, in 1.01 s (SD 0.22; the 16 younger ones; PeerJ,
## 2023, table 2, https://pmc.ncbi.nlm.nih.gov/articles/PMC10740664/).
const REACH_S := 1.0
## How many times faster than a real walk the body is played (`Human.set_gait`): the hand is too.
var time_lapse := 1.0
## How far along its way the hand is, 0..1; `grip_weight` starts and ends it gently.
var _reached := 1.0

## Profile bone name -> 0..1, how far the animated rotation is pulled back
## toward the rest pose, scaled by `tweak_weight` (so standing is untouched).
## The reference body's pack is one surface with her back and rigid to the
## upper spine; the jog clip's torso twist stretched the hoodie below it into
## ridges and swung the pack off her back (CHARACTER_ROUTE_D_PLUS.md §8.7).
var damp := {}

## Head steadying while moving, 0..1 (scaled by `tweak_weight`): how far the
## head's orientation in the body frame is pulled from the animated one toward
## facing the direction of travel, level, chin `HEAD_PITCH_DOWN` down. The rest
## of the clip's motion stays, so the head still counter-moves a little. And the
## head's local rotation is low-passed with time constant `head_tau` seconds,
## so starting and stopping turn the head over a natural fraction of a second
## instead of whipping it with the gait blend (CHARACTER_ROUTE_D_PLUS.md §8.8).
var head_steady := 0.0
var head_tau := 0.0
const HEAD_PITCH_DOWN := 12.0
var _head_q := Quaternion.IDENTITY
var _head_seen := false


static func natural_stance() -> Posture:
	var p := Posture.new()
	p.name = "Posture"
	p.tweaks = {
		# Arms in toward the body: the clip holds them about 12 degrees wide.
		"LeftUpperArm": Vector3(0, 0, 11.0),
		"RightUpperArm": Vector3(0, 0, -11.0),
		# A little elbow bend reads as relaxed rather than as a mannequin.
		"LeftLowerArm": Vector3(0, 0, 6.0),
		"RightLowerArm": Vector3(0, 0, -6.0),
		# Feet closer together than a combat stance.
		"LeftUpperLeg": Vector3(0, 0, -6.0),
		"RightUpperLeg": Vector3(0, 0, 6.0),
		# A slight glance off-axis. The reference character is looking away from
		# camera and it is a surprising amount of what makes her read as someone
		# rather than as a mannequin facing front. Kept small so it still looks
		# natural on a body that is walking.
		"Neck": Vector3(0, 7.0, 0),
		"Head": Vector3(0, 9.0, 0),
	}
	return p


## The reference character, who is holding her backpack strap.
##
## `CHARACTER_IDENTITY.md` §5 puts her **left** hand on the left strap at chest
## height, fingers over the webbing, and §6 lists that grip among the five
## things a viewer matches her by: "it fixes the pose and reads at any
## distance."
##
## The two arm angles are **solved, not authored** — `tools/solve_grip.gd`
## searches the real skeleton until the hand lands on the strap, with a second
## term that keeps the elbow hanging down and forward instead of behind the
## shoulder, which is where an unconstrained two-bone solution puts it. Re-run
## it if the strap moves; the hand lands within a millimetre of the webbing.
##
## They are `absolute`, not `tweaks`: a corrective offset would still let the
## walk cycle swing the arm, and a hand that swings through the strap it is
## supposed to be holding is worse than no grip at all. The right arm, the legs
## and the spine keep animating.
static func holding_strap(body := Human.Body.TOWN) -> Posture:
	var p := natural_stance()
	if body == Human.Body.REFERENCE:
		# Her pack's side panels stand out past her ribs, and the town body's
		# arms-in correction swung the sleeves through them on the back swing.
		# Here the arms hang a little wider than the clip's instead.
		p.tweaks["LeftUpperArm"] = Vector3(0, 0, ARM_OUT_D)
		p.tweaks["RightUpperArm"] = Vector3(0, 0, -ARM_OUT_D)
		for b in ["Spine", "Chest", "UpperChest"]:
			p.damp[b] = SPINE_DAMP_D
		# `--no-head-steady` is a diagnostic: the head as the clips and the
		# stance glance leave it, for before/after traces (`--headtrace`)
		if not "--no-head-steady" in OS.get_cmdline_user_args():
			p.head_steady = HEAD_STEADY_D
			p.head_tau = HEAD_TAU_D
			# no stance glance while moving: the steadied head faces her way
			p.tweaks.erase("Neck")
			p.tweaks.erase("Head")
	else:
		p.tweaks.erase("LeftUpperArm")
		p.tweaks.erase("LeftLowerArm")
	# solved inside the standing pose by tools/stand_pose.gd -- grip, per body
	var ga := Human.grip_angles(body)
	p.rest_relative["LeftUpperArm"] = ga[0]
	p.rest_relative["LeftLowerArm"] = ga[1]
	if ga.size() > 2:
		p.rest_relative["LeftHand"] = ga[2]
	# Fingers curled over the webbing, thumb behind it: the gripping hand is the relaxed hand at its measured rest
	# (`HandPose.REST`, the fingers' plane level, so gravity does not open it), flexed about the profile's bending
	# axis like the arm, rest-relative and released with the grip. The curl this layer used to add was authored and
	# turned each finger about its bone's Z axis, which after the import's `overwrite_axis` is the side-to-side axis,
	# not the bending one (X): the fingers swung across each other and the skin between them folded inside out (the
	# operator's 2026-11-29 hand review).
	var hand := HandPose.flexion(HandPose.REST, "Left")
	for bone: String in hand:
		p.rest_relative[bone] = Vector3(hand[bone], 0, 0)
	return p


static func _quat(e: Vector3) -> Quaternion:
	return Quaternion(Basis.from_euler(Vector3(
		deg_to_rad(e.x), deg_to_rad(e.y), deg_to_rad(e.z))))


## Skeleton-space basis of a bone from the local poses (the cached global
## pose is not refreshed for every pose source, see shots.gd --headtrace).
static func _chain(sk: Skeleton3D, b: int, rest := false) -> Basis:
	var out := Basis.IDENTITY
	while b != -1:
		out = (sk.get_bone_rest(b).basis if rest else sk.get_bone_pose(b).basis) * out
		b = sk.get_bone_parent(b)
	return out


func _steady_head(sk: Skeleton3D, delta: float) -> void:
	var h := sk.find_bone("Head")
	var n := sk.find_bone("Neck")
	if h < 0 or n < 0:
		return
	var w := head_steady * tweak_weight
	# Everything happens to the head's orientation in skeleton space (the body
	# frame), and only then is it turned back into local rotations. The first
	# version low-passed the *local* rotations: the spine kept swinging at the
	# jog's cadence under a lagging neck, and the head swung more, not less.
	var cur := _chain(sk, h).get_rotation_quaternion()
	var goal := cur
	if w > 0.0:
		# where the head would face, level and ahead, chin a little down
		var want := (Basis(Vector3.RIGHT, deg_to_rad(HEAD_PITCH_DOWN)) * _chain(sk, h, true)
			).get_rotation_quaternion()
		goal = cur.slerp(want, w)
	if head_tau > 0.0:
		if _head_seen:
			goal = _head_q.slerp(goal, 1.0 - exp(-delta / head_tau))
		_head_q = goal
		_head_seen = true
	# split the correction between neck and head, half each
	var parent_n := _chain(sk, sk.get_bone_parent(n)).get_rotation_quaternion()
	var neck_g := _chain(sk, n).get_rotation_quaternion()
	var half := Quaternion.IDENTITY.slerp(goal * cur.inverse(), 0.5)
	var neck_new_g := half * neck_g
	sk.set_bone_pose_rotation(n, (parent_n.inverse() * neck_new_g).normalized())
	sk.set_bone_pose_rotation(h, (neck_new_g.inverse() * goal).normalized())


## On again after a seat had it off: the head starts from the pose it is in, not from the one before the seat.
func resume() -> void:
	_head_seen = false
	active = true


## `delta`: the animation's own time since the last pose, so the head lags the same in a run faster or slower than the
## clock (#699).
func _process_modification_with_delta(delta: float) -> void:
	var sk := get_skeleton()
	if sk == null:
		return
	_reached = move_toward(_reached, grip_goal, delta * time_lapse / REACH_S)
	grip_weight = smoothstep(0.0, 1.0, _reached)
	for bone: String in absolute:
		var i := sk.find_bone(bone)
		if i >= 0:
			sk.set_bone_pose_rotation(i, _quat(absolute[bone]))
	for bone: String in damp:
		var i := sk.find_bone(bone)
		if i >= 0:
			sk.set_bone_pose_rotation(i, sk.get_bone_pose_rotation(i).slerp(
				sk.get_bone_rest(i).basis.get_rotation_quaternion(), damp[bone] * tweak_weight))
	if head_steady > 0.0 or head_tau > 0.0:
		_steady_head(sk, delta)
	for bone: String in rest_relative:
		var i := sk.find_bone(bone)
		if i >= 0:
			var target := sk.get_bone_rest(i).basis.get_rotation_quaternion() * _quat(rest_relative[bone])
			sk.set_bone_pose_rotation(i, sk.get_bone_pose_rotation(i).slerp(target, grip_weight))
	for bone: String in tweaks:
		var i := sk.find_bone(bone)
		if i < 0:
			continue
		var q := _quat(tweaks[bone])
		if not ("Proximal" in bone or "Intermediate" in bone or "Distal" in bone):
			q = Quaternion.IDENTITY.slerp(q, tweak_weight)
		elif bone.begins_with("Left"):
			q = Quaternion.IDENTITY.slerp(q, grip_weight)
		sk.set_bone_pose_rotation(i, sk.get_bone_pose_rotation(i) * q)
