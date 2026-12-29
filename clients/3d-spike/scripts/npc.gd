## Ordinary people: where they walk and how they stand.
##
## This file used to build the body too, out of capsules and spheres, because
## `DEP-8`'s research had found no CC0 library shipping clothed, rigged,
## realistically proportioned modern people. One does -- see
## `docs/CHARACTER_ASSET_AUDIT.md` -- so the body moved to `human.gd` and this
## file kept what it was always really about: paths, poses and gait.
##
## `ARC-4` still governs the result. `04_character_closeup.png` is authoritative
## for body proportions, everyday clothing and how a person sits in the scene,
## and explicitly NOT for facial fidelity. The CC0 character has a real face,
## which `ARC-4` permits but does not require; what `ARC-4` rules out is making
## that face a *standard*. It costs nothing here because the face arrived with
## the asset rather than being budgeted for.
##
## FACING CONVENTION, and read this before attaching a body to anything:
## the body is authored facing its own local **+Z**, not Godot's -Z. That is the
## convention the walk code steers by (`rotation.y = atan2(facing.x, facing.z)`)
## and the one town.gd's hand-placed yaws are written against. A consumer that
## uses Godot's forward -- the player controller does -- has to turn the body
## 180 degrees when it attaches it, and player.gd says so at that line. Get it
## wrong and the character walks through the town backwards. `--drive` prints
## the resulting world-space facing and what each camera therefore sees, so the
## mistake is one line of output rather than a squint at a screenshot.
##
## The convention survived the swap to a rigged character unchanged: Godot's
## `SkeletonProfileHumanoid` also defines its reference pose facing +Z.
##
## This is presentation only. An NPC here knows where it walks. It knows
## nothing about what is allowed in the world.
class_name NPC
extends Node3D

## PUPPET is a body whose position and gait are driven from outside -- the
## player character (see `player.gd`), which is this same body moved by the
## real controller instead of along a path.
enum Pose { WALK, STAND, SIT, LEAN, PUPPET }
## How fast the legs follow a change of speed, the share of the difference in a second (`Player`, `SliceFigures`).
const GAIT_PER_S := 8.0

## Skin is a *tint over one photographic albedo* (`ARC-22`), and a tint changes
## colour and nothing else: the facial structure, the hair geometry and the way
## light behaves in the skin all stay whatever the CC0 asset was. So a tint far
## from the source does not make a person of a different ethnicity — it makes
## the *same* person painted a different colour, and it reads as that.
##
## The palette therefore stays inside the range this one albedo carries,
## broadly fair European through East Asian. The previous entry at
## `Color(0.63, 0.49, 0.39)` was well outside it, against the comment sitting
## directly above it.
##
## **This is not a finding that a wider cast is expensive.** The cost is asset
## production — a second albedo, a second head, matching grooms — and once a
## second texture set exists, widening this is a palette change needing no new
## decision. Do not widen it before then, and do not cite `ARC-22` as a reason
## a wider cast is hard.
const SKINS := [
	Color(1.00, 0.96, 0.92), Color(0.94, 0.86, 0.78), Color(1.00, 0.90, 0.82),
	Color(0.88, 0.78, 0.69), Color(0.93, 0.84, 0.75), Color(0.85, 0.73, 0.62),
]
## Matched to the skins above, and to the same limit: one hair card atlas and
## one groom, tinted. The pale blond at `Color(0.58, 0.46, 0.28)` and the grey
## are kept — those are within what a warm-brown strand map carries — but the
## range narrows with the skins so a head and its hair do not disagree.
const HAIRS := [
	Color(0.14, 0.10, 0.08), Color(0.26, 0.16, 0.09), Color(0.38, 0.25, 0.14),
	Color(0.52, 0.41, 0.25), Color(0.20, 0.13, 0.10), Color(0.62, 0.60, 0.57),
]
const TOPS := [
	Color(0.46, 0.20, 0.19), Color(0.30, 0.35, 0.29), Color(0.85, 0.83, 0.77),
	Color(0.23, 0.29, 0.38), Color(0.55, 0.52, 0.47), Color(0.36, 0.30, 0.26),
	Color(0.62, 0.58, 0.44), Color(0.28, 0.32, 0.36),
]
const LEGS := [
	Color(0.27, 0.32, 0.42), Color(0.21, 0.24, 0.31), Color(0.35, 0.33, 0.30),
	Color(0.18, 0.20, 0.24), Color(0.44, 0.40, 0.34),
]

var pose := Pose.STAND
var path_a := Vector3.ZERO
var path_b := Vector3.ZERO
var speed := 1.3
var phase := 0.0

var body: Human
var _t := 0.0


## The person in `3D/references/04_character_closeup.png`, read fact by fact in
## `presentation/mineworld-default/3D/CHARACTER_IDENTITY.md`: an open burgundy
## zip hoodie with a hood, cream drawstrings and ribbed cuffs, a cream tee
## carrying a mountain-and-slogan print, worn mid-blue denim, and a warm
## mid-brown messy updo. `ARC-19` supersedes `ARC-4`'s facial-fidelity
## exclusion for this one character: identity is in scope, not approximated.
##
## The albedo *textures* carry the print, the denim weave and the freckles;
## these colours tint them, so changing one shifts the tone without losing the
## artwork (`Human._printed`).
## Warmer than the albedo as shipped: measured on a lit cheek in `P6_head`,
## preview 2 read 0.41/0.30/0.29 sRGB against the reference's 0.59/0.38/0.30 --
## darker, and cool where the reference is warm. Within the one albedo's range
## (`ARC-22`): a warmer tint of the same person, not a different skin.
const REF_SKIN := Color(1.10, 0.97, 0.84)
## Warm mid-brown, not near-black. Raised for the groomed cards (preview 3):
## the crown's mean colour measured 0.21/0.14/0.12 sRGB in `P6_head` against
## the reference's 0.42/0.29/0.21 at the same region.
const REF_HAIR := Color(0.40, 0.27, 0.18)
const REF_TEE := Color(1.0, 0.99, 0.97)     # the tee albedo is already cream
const REF_HOODIE := Color(0.44, 0.15, 0.14)
const REF_JEANS := Color(0.92, 0.95, 1.0)   # the denim albedo is already blue
const REF_SHOE := Color(0.30, 0.27, 0.24)
## Grey-green canvas. The bag is now part of the character mesh, skinned to
## Spine1/Spine2 like the clothes, rather than primitives hung off the node or
## off a `BoneAttachment3D` -- both of those floated it off her back, because a
## bone's frame after retargeting is not character space. Alpha 0 hides it for
## everyone else in town.
## Greyer and cooler than preview 3's 0.30/0.32/0.26, which the low warm sun
## turned khaki: the reference's canvas is a grey-green that reads grey-olive
## even in its own warm light (strap, lit: 0.33/0.27/0.24 sRGB).
## (0.21/0.23/0.22, tried next, made the lighter straps read slate-blue.)
const REF_PACK := Color(0.24, 0.25, 0.21, 1.0)


## `seat_y` is the height of the thing a SIT person sits on; the caller knows
## because the caller placed them there.
static func make(rng: RandomNumberGenerator, p_pose: Pose, height := 0.0,
		reference := false, seat_y := 0.45) -> NPC:
	var n := NPC.new()
	n.pose = p_pose
	var h: float = height if height > 0.0 else rng.randf_range(1.62, 1.83)
	if reference:
		# the default character has its own body slot; the town shares the other.
		# `--town-body` is a diagnostic: the same character on the town body, for
		# comparisons such as `--frametime`.
		var slot := Human.Body.TOWN if "--town-body" in OS.get_cmdline_user_args() \
			else Human.Body.REFERENCE
		n.body = Human.build(h, REF_SKIN, REF_HAIR, REF_TEE, REF_JEANS, REF_SHOE,
			REF_HOODIE, REF_PACK, slot)
	else:
		n.body = Human.build(
			h,
			NPC.SKINS[rng.randi() % NPC.SKINS.size()],
			NPC.HAIRS[rng.randi() % NPC.HAIRS.size()],
			NPC.TOPS[rng.randi() % NPC.TOPS.size()],
			NPC.LEGS[rng.randi() % NPC.LEGS.size()],
			Color(0.14, 0.13, 0.12) if rng.randf() < 0.6 else Color(0.86, 0.85, 0.82))
	return _settle(n, rng, p_pose, seat_y)


## A person drawn by the body a cast binding resolved (`SliceCast.body_for`): `{"kind": "cast",
## "manifest": {...}}` builds that character from its manifest at its own stature (`height` does not
## apply to it); `{"kind": "reference"}` the reference body; anything else the town figure.
static func make_body(rng: RandomNumberGenerator, p_pose: Pose, height: float, spec: Dictionary,
		seat_y := 0.45) -> NPC:
	if String(spec.get("kind", "")) != "cast":
		return make(rng, p_pose, height, String(spec.get("kind", "")) == "reference", seat_y)
	var n := NPC.new()
	n.pose = p_pose
	n.body = Human.build_character(spec["manifest"])
	return _settle(n, rng, p_pose, seat_y)


static func _settle(n: NPC, rng: RandomNumberGenerator, p_pose: Pose, seat_y: float) -> NPC:
	n.add_child(n.body)
	n.phase = rng.randf() * TAU
	# Idle and Walk are one blend space, so a standing person is simply a person
	# at zero ground speed. Giving each body a different start offset stops a
	# row of NPCs breathing in unison.
	n._t = n.phase
	if p_pose == Pose.SIT:
		n.body.sit(seat_y)
	else:
		n.body.set_gait(0.0)
	return n


## Drive a PUPPET body from a ground speed measured somewhere else. Unchanged
## contract from the mannequin version: the caller still owns the movement and
## this only decides what the legs do about it.
## `time_scale`: the world seconds in a wall second, by which the legs tell a time-lapse walk from a jog.
## `ground_mps`: the body's own speed where `speed_mps` is a smoothed one that only follows it (`Human.set_gait`).
func step(delta: float, speed_mps: float, time_scale := 1.0, ground_mps := -1.0) -> void:
	body.set_gait(speed_mps, time_scale, _share(delta, time_scale), ground_mps)


## [method step] for a body whose speed can jump in one frame (a figure that sets off or stops): the legs follow it as the
## player's do, so standing blends into walking and never switches in one frame.
func follow(delta: float, speed_mps: float, time_scale := 1.0) -> void:
	step(delta, lerpf(body._speed, speed_mps, _share(delta, time_scale)), time_scale, speed_mps)


## The share of a change of gait taken in this frame. A time-lapse plays it as many times faster, like the walk itself.
static func _share(delta: float, time_scale: float) -> float:
	return minf(1.0, delta * time_scale * GAIT_PER_S)


func _process(delta: float) -> void:
	if pose == Pose.WALK:
		_t += delta
		var seg := path_b - path_a
		var len_seg := seg.length()
		if len_seg < 0.1:
			return
		var u := fmod(_t * speed, len_seg * 2.0)
		var back := u > len_seg
		var f: float = (len_seg * 2.0 - u) if back else u
		var p := path_a + seg.normalized() * f
		global_position = Vector3(p.x, global_position.y, p.z)
		var facing := -seg.normalized() if back else seg.normalized()
		rotation.y = atan2(facing.x, facing.z)
		body.set_gait(speed)


## The standing heading drift, once per physics tick (`Engine.physics_ticks_per_second`), not once per drawn frame: per
## frame, it turned a person further the faster the client drew (PR S34-f §15 session 14, the frame-rate invariance
## check). The step is unchanged, now per tick (the engine's default 60 a second; `project.godot` sets none): what a
## 60 frames/s display drew before.
func _physics_process(delta: float) -> void:
	if pose == Pose.STAND or pose == Pose.LEAN:
		_t += delta
		# A person sitting, sitting down or getting up holds the seat's facing (PR S34-f §15 session 14): the drift
		# below turned a seated body on its seat, by a share that grew with the frame rate (32 deg at 240 frames/s
		# over a seat's measurement and clips), its shins into the bench's standards and front edge.
		if body != null and body.is_sitting():
			return
		# The Idle clip carries the weight shift now, so all that is left here is
		# a slow drift in heading -- people standing around do not hold a bearing.
		rotation.y += sin(_t * 0.35) * 0.0006
