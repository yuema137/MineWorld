## The relaxed human hand, as measured joint angles: the one hand every body uses when it is not doing anything with
## its fingers (standing, sitting) and the protagonist's strap grip.
##
## Source: M. Neff and H.-P. Seidel, "Modeling Relaxed Hand Shape for Character Animation", AMDO 2006 (LNCS 4069),
## Appendix, Table 2. `REST` is the column "Angle", the relaxed hand held so that the plane of finger flexion is
## horizontal (no deflection by gravity). `HANGING` is "Angle" + "Deviation" for the fingers, the same relaxed hand
## hung straight down, which is how it hangs beside a standing body; the paper measured the thumb's deviation with
## the palm vertical and the arm horizontal instead, so the thumb keeps its rest angles in both. Degrees of flexion.
##
## Only flexion is applied. Finger spread (MCP abduction, 0 to 1.5 degrees in the table) is left at the body's rest,
## and so is the thumb's carpometacarpal joint, whose rest the import's humanoid profile already sets.
##
## Axis: the import's rest fixer (`overwrite_axis`) gives every bone the `SkeletonProfileHumanoid` frame, in which
## "+X rotation bends the joint like a muscle contracting" (Godot docs, *Retargeting 3D skeletons*). So flexion is a
## rotation about the bone's +X, on both sides.
##
## The hanging hand waited for the standing arms to clear the body (step-26 F-S26-15); PR S26-ac's arm clearance is
## baked with it in place (`arm_clearance.gd`; this file is one of the bake's inputs).
class_name HandPose
extends RefCounted

## [MCP, PIP, DIP] per finger; the thumb is [MCP, IP] (profile bones `ThumbProximal`, `ThumbDistal`).
const REST := {
	"Index": [40.0, 50.0, 35.0],
	"Middle": [42.0, 50.0, 38.0],
	"Ring": [42.0, 50.0, 38.0],
	"Little": [29.0, 42.0, 40.0],
	"Thumb": [36.0, 24.0],
}
const HANGING := {
	"Index": [19.0, 20.0, 1.0],
	"Middle": [21.0, 25.0, 3.0],
	"Ring": [21.0, 25.0, 3.0],
	"Little": [15.0, 18.0, 12.0],
	"Thumb": [36.0, 24.0],
}
const JOINTS := ["Proximal", "Intermediate", "Distal"]
const THUMB_JOINTS := ["Proximal", "Distal"]


## Profile bone name -> flexion in degrees, for one hand (`side` "Left" or "Right") of a table above.
static func flexion(table: Dictionary, side: String) -> Dictionary:
	var out := {}
	for finger: String in table:
		var joints: Array = THUMB_JOINTS if finger == "Thumb" else JOINTS
		var angles: Array = table[finger]
		for k in joints.size():
			out["%s%s%s" % [side, finger, joints[k]]] = float(angles[k])
	return out


## The local pose rotation of a bone flexed `degrees` from its rest.
static func flexed(sk: Skeleton3D, bone: int, degrees: float) -> Quaternion:
	return sk.get_bone_rest(bone).basis.get_rotation_quaternion() * Quaternion(Vector3.RIGHT, deg_to_rad(degrees))
