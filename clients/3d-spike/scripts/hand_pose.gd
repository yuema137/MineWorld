## The relaxed human hand at rest, as measured joint angles: the protagonist's strap grip closes her hand to it.
##
## Source: M. Neff and H.-P. Seidel, "Modeling Relaxed Hand Shape for Character Animation", AMDO 2006 (LNCS 4069),
## Appendix, Table 2, column "Angle": the relaxed hand held so that the plane of finger flexion is horizontal (no
## deflection by gravity). Degrees of flexion. Only flexion is applied: finger spread (MCP abduction, 0 to 1.5 degrees
## in the table) and the thumb's carpometacarpal joint stay at the body's rest.
##
## Axis: the import's rest fixer (`overwrite_axis`) gives every bone the `SkeletonProfileHumanoid` frame, in which
## "+X rotation bends the joint like a muscle contracting" (Godot docs, *Retargeting 3D skeletons*). So flexion is a
## rotation about the bone's +X, on both sides.
##
## The standing and seated hands do not use this yet: a relaxed hanging hand reaches further into the thigh on some
## bodies, whose standing arms already cross it (step-26 F-S26-15, `pr-s26ac-arm-clearance.md`).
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
