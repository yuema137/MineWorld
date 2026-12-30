## Each planted foot on its own ground: rays, one `TwoBoneIK3D` per leg, the sole turned to the slope (PR S36-P4,
## `.structured-coding/plans/mvp1/pr-s36-p4-foot-grounding.md`; `DEP-144`).
##
## Why it exists. `GroundContact` keeps the lowest sole on the floor by moving the `Hips`. A hips offset is one
## number, so it cannot put two feet on two heights: Bob at the kerb with his left foot on the pavement (0.14 m up)
## and his right foot on the road has the left foot 140 mm inside the kerb, or the right one 140 mm in the air.
##
## What it does, after the animation, `Posture` and `GroundContact`, and only in how the body is drawn:
##
## 1. Per foot, rays straight down through the foot's lowest support point and its toe, heel and edge extremes
##    ([method ray_points]), against `Build.LAYER_WORLD` only (the drawn floors; never the server's disclosed
##    solids, which are not floors, nor other bodies). The highest hit is the ground under that foot. No hit: the
##    floor node's `y = 0`, today's behaviour.
## 2. `GroundContact` gets both grounds and settles the hips on the lower one (`GroundContact.lift_for`).
## 3. A planted foot is moved by its leg's `TwoBoneIK3D` so its lowest support point lands on the ground under it
##    (raised onto higher ground, or lowered by at most `max_planted_lower_m` when the clip leaves it floating, as at
##    a touchdown or a lift-off; a body seated and still, on a seat whose take rests the feet on the floor, is lowered
##    onto it whole, S34-f), and
##    the foot is turned by the rotation that takes the vertical to the ground's normal (at most
##    `max_foot_tilt_deg`). The asset is still judged without it: S36-P2's G-4w measures bodies with grounding off
##    (F-P4-2), so the IK never hides an asset defect from the gate.
## 4. A foot is planted when its contact point drifts by at most `planted_drift_share` of the body's speed (G-8's
##    rule, read as S36-P2 reads it); standing, both are. Its IK influence moves toward 1 (planted) or 0 at
##    `influence_per_s`.
## 5. What is drawn follows the grounded pose no faster than a person can turn a joint (`max_joint_deg_per_s`), or than the
##    clip turns that joint in the same frame ([method _pace]): a foot whose ground changes at once, at a step's edge, goes
##    up over some frames, and a jogging leg is never held back behind its clip (#1020).
## 6. A foot that comes to a step is raised before it is there: the ground is also asked where each ray point will be when the
##    IK can hold it ([method _ground_ahead], #1020). A slope is not a step: only ground above the plane the foot is on
##    counts, and only in the direction the body goes: a standing foot that slips back a little is not on its way there.
##    A foot that is in a step all the same ([method _in_step]) is raised out of it, whether it stands or swings.
## 7. Beyond `ik_distance_m` from the active camera the IK and the rays stand down (`GroundContact` keeps working).
## 8. Two grounds more than `max_step_m` apart: the higher foot is not lifted, and the frame is `unreached`.
##
## Nothing here is per body: the bone names are the retargeted skeleton's, the support points are the body's own
## (measured by `GroundContact` at runtime), and every tunable is in `foot_grounding.json` with its reason. It
## sends nothing and writes no authoritative state (I-S36-6); the root's position is never changed (I-P4-1).
class_name FootGrounding
extends Node

const DATA := "res://assets/characters/foot_grounding.json"
const KEYS := ["ray_up_m", "ray_down_m", "max_step_m", "max_foot_tilt_deg", "planted_drift_share",
	"influence_per_s", "step_rise_per_s", "max_joint_deg_per_s", "ik_distance_m", "max_planted_lower_m",
	"step_deep_m", "leap_m"]
const SIDES := ["left", "right"]
## Hips nearer than this to where they belong are there.
const EASED_M := 0.0002
## Below this body speed a person is standing, and both feet are planted.
const STANDING_MPS := 0.05
## How far forward of the hip-ankle line the pole leans a knee whose animated bend is about this small (PR S36-P4b): a
## near-straight leg (the `Stand` loop's weight shift) has a bend direction that is noise, and a pole that follows it
## flips the knee, which the angular limit then holds for several frames with the foot inside a kerb. Knees bend
## forward; with the bend added to it, a bent knee keeps its animated plane.
const POLE_FORWARD_M := 0.05
## The most the next frame's raise carries of what the IK left under (or over) the ground.
const BIAS_MAX_M := 0.05
## Where the body goes, along the floor. Kept while it stands, because its legs still come after it for a moment.
var _heading := Vector3.ZERO
var _root_was := Vector3.INF
var _leapt := false
## Where the body was when the rays were cast, and the seconds drawn since.
var _cast_at := Vector3.ZERO
var _since_cast := 0.0
## The height of the lower ground in the world a frame ago, and how fast the hips still come to it, m/s ([method _ease_step]).
var _ground_was := INF
var _ease_mps := 0.0
## Whether a foot came to ground that is not the slope it was on, since the hips were last eased.
var _stepped := false
## Whether the body was put where it is and no ray has been cast there yet: ground found then is no step it took.
var _placed := true
## Rounding: ground this little higher is the same ground.
const AHEAD_MIN_M := 0.001

static var _tunables: Dictionary = {}

## The body this grounds; its origin stands on the floor (the floor node of `GroundContact`).
var human: Node3D
var skeleton: Skeleton3D
var contact: GroundContact
## Off while seated (`Human.sit`).
var enabled := true
## The body's speed over the ground, m/s (`Human.set_gait`): 0 from the frame it stops, whatever its legs still do.
var body_speed := 0.0
## The speed the legs play, m/s (`Human.set_gait`). It follows `body_speed` at a start and a stop (`NPC.follow`).
var gait_speed := 0.0
## How many times faster than a real walk the gait is played (`Human.set_gait`; 1 at a time scale of 1). The two
## tunables that are rates (`influence_per_s`, `max_joint_deg_per_s`) are a real walk's, so they grow with it.
var time_lapse := 1.0
## False while the animation itself moves the legs of a body that stays put (a seat transition, `Human.sit_on`):
## like a body in motion, last frame's residual then belongs to another pose and is not carried.
var pose_still := true
## How far into the seat the body is this frame, 0 (standing) to 1 (seated): the seat fit's own blend
## (`HumanSeat._fit_seat`; 0 unless a seat clip plays). While it is above 0, a planted foot the IK raises onto the floor
## also steps forward along the floor ([method seat_advance]; S34-f SD-34f-2 fit 4, I-34f-7 (d), amended
## 2026-11-29): the take's seated feet, on this body's own leg proportions, reach below the floor.
var seat_share := 0.0
## How much of the step along the floor ([method seat_advance]) applies, 0..1: 1 while a seat clip plays, entering
## and leaving over the engine's own cross-fade into and out of the clips (`HumanSeat._fit_seat`). Gated on `seat_share`
## leaving 0 instead, the step came in whole in one frame: the take's raise there (24-35 mm on vera-lindgren) became an
## 80-120 mm jump of the target, and a foot dipped 7 mm under the floor (PR S34-f D-s6 fix (3), §15 session 7).
var seat_advance_weight := 0.0
## Whether the playing seat set's take rests the feet on the floor (`Human.SIT_FEET_ON_FLOOR`): then a body seated and
## still has its planted feet lowered onto the floor whole, not by a swing foot's clearance only.
var seat_feet_on_floor := false
## Whether the ground is the floor node's own plane (y = 0, level) under both feet, at any camera distance, instead of
## what the rays meet: set by `Human` while it measures itself hidden on a seat height (the set's reach, the grounded
## hips-over-seat, the hip flexion over the played clips). A body's measurement of a seat then depends on the body
## and the seat only -- the surroundings the seat gate measures in (`tools/sit_gates.gd`: a level floor at y = 0) --
## not on the kerb, the step or the camera where a figure happens to be measured (PR S34-f §15 session 8: a look
## measured on a 0.14 m kerb read 138.7° hip flexion where the gate reads 116.5°, and was drawn `cut`).
var reference_floor := false
## Seated on a seat this body's legs do not reach the floor from (`HumanSeat.seat_unreached`): the feet hang. The legs
## then keep the pose they have on an ordinary chair: they are raised to a level plane `hang_y` over the floor node (in
## its own frame), where that chair's floor would be (#1169).
var hanging := false
var hang_y := 0.0
## The seconds between two drawn poses while a measurement steps the body by hand (`HumanSeat._each_step`); below 0, the
## frame's own.
var step_s := -1.0

## Per side: the ground under the foot in the floor node's frame (`y`, the hit point `p`, the normal `n`), whether a
## ray hit, whether the foot is planted, its IK influence, whether its ground is out of reach, and the last raise.
var feet := {}
var near := true
var _ik := {}
var _target := {}
var _pole := {}
var _tilt: FootTilt
var _legs: LegPace
## Per leg bone: the clip's rotation in this frame, how far the clip turned it since the last, and the rotation drawn last.
var _clip := {}
var _clip_turn := {}
var _drawn := {}
## How far each leg is still behind its grounded pose as drawn ([method _pace]): the largest turn left in a joint, radians.
var behind := {"left": 0.0, "right": 0.0}
var _bones := {}
var _pre_basis := {}
var _rot := {}


## The tunables, read once; an unknown or a missing key is refused by name (I-P4-2).
static func tunables() -> Dictionary:
	if not _tunables.is_empty():
		return _tunables
	var doc: Variant = JSON.parse_string(FileAccess.get_file_as_string(DATA))
	assert(typeof(doc) == TYPE_DICTIONARY and int(doc.get("format", 0)) == 1, "foot_grounding.json: format 1")
	var rows: Dictionary = doc["tunables"]
	var out := {}
	for key: String in rows:
		assert(key in KEYS, "foot_grounding.json: unknown key '%s'" % key)
		out[key] = float(rows[key]["value"])
	for key: String in KEYS:
		assert(out.has(key), "foot_grounding.json: missing key '%s'" % key)
	_tunables = out
	return out


## A refusal that works in a release build too (where `assert` is stripped): the message names the key.
static func check(doc: Variant) -> String:
	if typeof(doc) != TYPE_DICTIONARY or int((doc as Dictionary).get("format", 0)) != 1:
		return "foot_grounding.json: not format 1"
	var rows: Variant = (doc as Dictionary).get("tunables")
	if typeof(rows) != TYPE_DICTIONARY:
		return "foot_grounding.json: no tunables"
	for key: String in rows:
		if not key in KEYS:
			return "foot_grounding.json: unknown key '%s'" % key
	for key: String in KEYS:
		if not (rows as Dictionary).has(key):
			return "foot_grounding.json: missing key '%s'" % key
	return ""


## Ground `h` (its skeleton and its `GroundContact`). Adds the IK and tilt modifiers after the contact.
static func for_body(h: Node3D, sk: Skeleton3D, gc: GroundContact) -> FootGrounding:
	var problem := check(JSON.parse_string(FileAccess.get_file_as_string(DATA)))
	if problem != "":
		push_error(problem)
		return null
	var fg := FootGrounding.new()
	fg.name = "FootGrounding"
	fg.human = h
	fg.skeleton = sk
	fg.contact = gc
	for side: String in SIDES:
		fg.feet[side] = {"hit": false, "y": 0.0, "p": Vector3.ZERO, "n": Vector3.UP, "planted": true,
			"influence": 0.0, "unreached": false, "raise": 0.0, "need": 0.0, "last": Vector3.INF}
		var pre := "Left" if side == "left" else "Right"
		fg._bones[side] = [sk.find_bone(pre + "UpperLeg"), sk.find_bone(pre + "LowerLeg"), sk.find_bone(pre + "Foot")]
	if fg._bones["left"].has(-1) or fg._bones["right"].has(-1):
		return null
	h.add_child(fg)
	fg._build_modifiers()
	gc.settled = fg._on_settled
	gc.grounds = fg._on_grounds
	return fg


func _build_modifiers() -> void:
	for side: String in SIDES:
		var pre := "Left" if side == "left" else "Right"
		var target := Node3D.new()
		target.name = pre + "FootTarget"
		skeleton.add_child(target)
		var pole := Node3D.new()
		pole.name = pre + "KneePole"
		skeleton.add_child(pole)
		var ik := TwoBoneIK3D.new()
		ik.name = pre + "LegIK"
		skeleton.add_child(ik)
		ik.setting_count = 1
		ik.set_root_bone_name(0, pre + "UpperLeg")
		ik.set_middle_bone_name(0, pre + "LowerLeg")
		ik.set_end_bone_name(0, pre + "Foot")
		ik.set_target_node(0, NodePath("../" + target.name))
		ik.set_pole_node(0, NodePath("../" + pole.name))
		ik.influence = 0.0
		_ik[side] = ik
		_target[side] = target
		_pole[side] = pole
	_tilt = FootTilt.new()
	_tilt.name = "FootTilt"
	_tilt.grounding = self
	skeleton.add_child(_tilt)
	_legs = LegPace.new()
	_legs.name = "LegPace"
	_legs.grounding = self
	skeleton.add_child(_legs)


## Switch grounding on or off with `GroundContact` (seated, the seat is the contact).
func set_enabled(on: bool) -> void:
	enabled = on
	for side: String in SIDES:
		(_ik[side] as SkeletonModifier3D).active = on
	_tilt.active = on
	_legs.active = on
	if not on:
		contact.ground_left = 0.0
		contact.ground_right = 0.0
		_no_step()
		# what was carried belongs to the pose drawn before; it must not act on the next one
		for side: String in SIDES:
			feet[side]["bias"] = 0.0
		_clip.clear()
		_drawn.clear()


## The support points a foot's rays go through: its lowest, and its extremes in eight horizontal directions (the
## toe, the heel, both edges and the corners), indices into `GroundContact.last_points[side]`. A foot rests on the highest thing
## under any of them, so a foot half over a kerb's edge stands on the kerb, as a real one would.
static func ray_points(pts: PackedVector3Array) -> PackedInt32Array:
	var out := PackedInt32Array()
	if pts.is_empty():
		return out
	# the lowest, then the extremes in eight horizontal directions (forward, back, both sides and the diagonals)
	var best := [0, 0, 0, 0, 0, 0, 0, 0, 0]
	var dirs: Array[Vector2] = []
	for k in 8:
		dirs.append(Vector2.RIGHT.rotated(k * PI / 4.0))
	for i in pts.size():
		var p := pts[i]
		if p.y < pts[best[0]].y:
			best[0] = i
		for k in 8:
			var q := pts[best[k + 1]]
			if Vector2(p.x, p.z).dot(dirs[k]) > Vector2(q.x, q.z).dot(dirs[k]):
				best[k + 1] = i
	for i: int in best:
		if not out.has(i):
			out.append(i)
	return out


func _physics_process(_delta: float) -> void:
	find_ground()


## The ground under each foot, from the points of the pose last drawn.
func find_ground() -> void:
	if not enabled or contact == null or not contact.active:
		return
	var t := tunables()
	var cam := get_viewport().get_camera_3d() if is_inside_tree() else null
	near = reference_floor or cam == null \
		or cam.global_position.distance_to(human.global_position) <= t["ik_distance_m"]
	var space := human.get_world_3d().direct_space_state
	var to_world := human.global_transform
	var to_floor := to_world.affine_inverse()
	var up := (to_world.basis * Vector3.UP).normalized()
	for side: String in SIDES:
		var f: Dictionary = feet[side]
		var was: Variant = f.get("at")
		var was_n: Vector3 = f.get("at_n", Vector3.UP)
		f["hit"] = false
		f["y"] = 0.0
		f["n"] = Vector3.UP
		f["at"] = null
		var hits := {}
		var ahead := {}
		var pts: PackedVector3Array = contact.last_points[side]
		var drawn: PackedVector3Array = contact.last_points_world[side]
		if (reference_floor or (hanging and near)) and drawn.size() == pts.size():
			# the floor node's plane under every ray point, level ([member reference_floor]), or the hanging feet's
			var level := hang_y if hanging else 0.0
			f["y"] = level
			for i in ray_points(pts):
				var under := to_floor * drawn[i]
				hits[i] = [to_world * Vector3(under.x, level, under.z), up]
			f["hit"] = not hits.is_empty()
		elif near and drawn.size() == pts.size():
			var n_sum := Vector3.ZERO
			var top := -INF
			for i in ray_points(pts):
				# where the point was drawn, not where the body's frame has carried it since (it walks on)
				var at := drawn[i]
				var q := PhysicsRayQueryParameters3D.create(at + up * t["ray_up_m"], at - up * t["ray_down_m"],
					Build.LAYER_WORLD)
				var hit := space.intersect_ray(q)
				if hit.is_empty():
					continue
				var p := to_floor * (hit["position"] as Vector3)
				var n := (to_floor.basis * (hit["normal"] as Vector3)).normalized()
				# a ray that grazes a step's edge reports the riser's normal: not ground a sole can rest flat on
				if Vector3.UP.angle_to(n) > deg_to_rad(t["max_foot_tilt_deg"]):
					continue
				# seated (the seat fit acting), a surface more than a step above the floor the body sits on is the seat's
				# own frame -- a rail or a stretcher under it -- not the floor the fit keeps the feet on (S34-f §15,
				# Lakeside 2026-11-30): a body does not hold a foot higher than `max_step_m` (cited above)
				if seat_share > 0.0 and p.y > t["max_step_m"]:
					continue
				hits[i] = [hit["position"], hit["normal"]]
				n_sum += n
				if p.y > top:
					top = p.y
					f["at"] = hit["position"]
					f["at_n"] = n
			if seat_share <= 0.0:
				ahead = _ground_ahead(side, pts, drawn, hits, space, up)
			if not hits.is_empty():
				f["hit"] = true
				f["y"] = top
				f["n"] = n_sum.normalized()
		_stepped = _stepped or (was == null) != (f["at"] == null)
		if was != null and f["at"] != null:
			var off: Vector3 = to_floor.basis * ((f["at"] as Vector3) - (was as Vector3))
			_stepped = _stepped or absf(off.dot(was_n)) > AHEAD_MIN_M
		f["hits"] = hits
		f["ahead"] = ahead
	if _placed:
		_ground_was = INF
		_stepped = false
	_placed = false
	_cast_at = human.global_position
	_since_cast = 0.0
	_set_grounds()


## The height each foot's ground has over the floor node, where that is now: a body that has been put a step higher since
## the rays stands over the same ground. Over a slope a standing foot stays where its ground is, but for its own drift; a
## swinging one is taken as far along as the body: the hips settle on the lower ground, and one that swings ahead of the
## body at twice its pace would lift them off the foot that stands (#1164).
func _set_grounds() -> void:
	var to_floor := human.global_transform.affine_inverse()
	var t := tunables()
	for side: String in SIDES:
		if feet[side]["hit"] and feet[side].get("at") != null:
			var on := to_floor.basis * (_way(side) * _since_cast if feet[side]["planted"]
				else human.global_position - _cast_at)
			var n: Vector3 = feet[side]["at_n"]
			feet[side]["y"] = (to_floor * (feet[side]["at"] as Vector3)).y - (n.x * on.x + n.z * on.z) / n.y
	var gl: float = feet["left"]["y"]
	var gr: float = feet["right"]["y"]
	feet["left"]["unreached"] = gl - gr > t["max_step_m"]
	feet["right"]["unreached"] = gr - gl > t["max_step_m"]
	contact.ground_left = gl
	contact.ground_right = gr


## Which way a foot goes, metres a second in the world: the mean of its support points, as they went in the last frame.
func _way(side: String) -> Vector3:
	var sum := Vector3.ZERO
	var going: PackedVector3Array = feet[side].get("going", PackedVector3Array())
	for v in going:
		sum += v
	return sum / maxf(going.size(), 1.0)


func _on_grounds() -> void:
	if not enabled:
		return
	var delta := step_s if step_s > 0.0 else get_process_delta_time()
	_since_cast += delta
	_go(delta)
	if _leapt:
		_no_step()
	_set_grounds()
	_ease_step()


## Which way the body went since the last frame, and whether it was put somewhere else.
func _go(delta: float) -> void:
	var up := human.global_transform.basis.y.normalized()
	var went := human.global_position - _root_was
	went -= up * went.dot(up)
	_leapt = _root_was != Vector3.INF and went.length() > 2.0 * body_speed * delta + float(tunables()["leap_m"])
	if _leapt:
		_heading = Vector3.ZERO
	elif _root_was != Vector3.INF and delta > 0.0 and went.length() / delta > STANDING_MPS:
		_heading = went.normalized()
	_root_was = human.global_position


## The hips do not go up or down a step in one frame. When the lower ground jumps, the jump is taken out of what is drawn
## and eased away as a critically damped spring does: Unreal's Foot Placement holds the hips on a spring while the capsule
## steps, Xonotic draws a player's model behind its stairs, by at most a step. A slope is followed at once. Where the body
## is does not change.
func _ease_step() -> void:
	var t := tunables()
	if reference_floor or step_s > 0.0 or seat_share > 0.0:
		_no_step()
		return
	var dt := get_process_delta_time()
	var ground := (human.global_transform * Vector3(0.0, minf(contact.ground_left, contact.ground_right), 0.0)).y
	var jump := (ground - _ground_was) / human.global_transform.basis.y.length() if _ground_was != INF else 0.0
	_ground_was = ground
	if _stepped:
		contact.ease = clampf(contact.ease - jump, -float(t["max_step_m"]), t["max_step_m"])
	_stepped = false
	var rate := float(t["step_rise_per_s"]) * time_lapse
	var pull := _ease_mps + rate * contact.ease
	contact.ease = (contact.ease + pull * dt) * exp(-rate * dt)
	_ease_mps = (_ease_mps - rate * pull * dt) * exp(-rate * dt)


func _no_step() -> void:
	contact.ease = 0.0
	_ease_mps = 0.0
	_ground_was = INF
	_placed = true


## The steps each ray point is coming to: what lies under it `look_s` further on in the body's direction, if that is
## higher than the ground it is on would be there (a slope goes on, a step does not). `look_s` is as long as the foot needs
## to be held on its ground, so a foot that goes over a step's edge is raised before it is in the step, as a person lifts
## it (#1020).
func _ground_ahead(side: String, pts: PackedVector3Array, drawn: PackedVector3Array, hits: Dictionary,
		space: PhysicsDirectSpaceState3D, up: Vector3) -> Dictionary:
	var t := tunables()
	var look_s: float = 1.0 / (t["influence_per_s"] * time_lapse) + 1.0 / Engine.physics_ticks_per_second
	var going: PackedVector3Array = feet[side].get("going", PackedVector3Array())
	var out := {}
	if going.size() != drawn.size():
		return out
	for i in ray_points(pts):
		if not hits.has(i):
			continue
		var way := _heading * maxf(going[i].dot(_heading), 0.0) * look_s
		var q := PhysicsRayQueryParameters3D.create(drawn[i] + way + up * t["ray_up_m"],
			drawn[i] + way - up * t["ray_down_m"], Build.LAYER_WORLD)
		var hit := space.intersect_ray(q)
		if hit.is_empty() or up.angle_to(hit["normal"]) > deg_to_rad(t["max_foot_tilt_deg"]):
			continue
		var n: Vector3 = hits[i][1]
		if up.dot(hit["position"] - hits[i][0]) + n.dot(way) / n.dot(up) > AHEAD_MIN_M:
			out[i] = hit["position"]
	return out


## How far the foot must rise to clear the step it is coming to ([method _ground_ahead]), at the height it has now. 0 when
## it clears it, or when that is higher than a step.
func _need_ahead(side: String) -> float:
	var pts: PackedVector3Array = contact.last_points_world[side]
	var to_floor := human.global_transform.affine_inverse()
	var ahead: Dictionary = feet[side].get("ahead", {})
	var need := 0.0
	for i: int in ahead:
		var ground := to_floor * (ahead[i] as Vector3)
		if ground.y - float(feet["right" if side == "left" else "left"]["y"]) <= tunables()["max_step_m"]:
			need = maxf(need, ground.y - (to_floor * pts[i]).y)
	return need


## Whether the foot was drawn in a step: deeper than `step_deep_m` under its ground, once the rise is taken off that the
## slope it is over has between the two feet. A step's top is level, so there is nothing to take off there.
func _in_step(side: String) -> bool:
	var f: Dictionary = feet[side]
	var n: Vector3 = f["n"]
	var apart := _middle(side) - _middle("right" if side == "left" else "left")
	var rise := -(n.x * apart.x + n.z * apart.z) / maxf(n.y, 0.1)
	return f["need"] - maxf(rise, 0.0) > float(tunables()["step_deep_m"])


func _middle(side: String) -> Vector3:
	var sum := Vector3.ZERO
	var pts: PackedVector3Array = contact.last_points[side]
	for p in pts:
		sum += p
	return sum / maxf(pts.size(), 1.0)


## Planted and influence, once per drawn frame (the animation advances once per frame, not once per physics tick,
## so a foot's speed is measured between frames). G-8's rule as S36-P2 reads it: the foot's **contact point** (its
## lowest support point, the same vertex compared across frames) drifts by at most `planted_drift_share` of the
## body's speed; standing, both feet are planted. While the legs play another speed than the body's by more than that
## share (it sets off or stops), a standing foot slides by the difference and no drift tells it from a swinging one:
## both are then planted, so neither is left in a step (#1016). (The `Foot` bone is not the contact: in stance the
## ankle rolls over the foot at 0.6-0.7 of the gait speed.)
## Up and down only the clip's own way counts: the hips' settling and a body put a step higher are not the foot's, and
## over uneven ground they made a standing foot look like a swinging one (#1164).
func _update_planted(delta: float) -> void:
	var t := tunables()
	var to_world := human.global_transform
	var up := to_world.basis.y.normalized()
	var tall := to_world.basis.y.length()
	var share := float(t["planted_drift_share"])
	var held := body_speed < STANDING_MPS or absf(gait_speed - body_speed) > share * body_speed
	for side: String in SIDES:
		var f: Dictionary = feet[side]
		var pts: PackedVector3Array = contact.last_points[side]
		var speed := 0.0
		var prev: PackedVector3Array = f.get("prev", PackedVector3Array())
		var world := PackedVector3Array()
		var low := 0
		for i in pts.size():
			world.append(to_world * pts[i])
			if pts[i].y < pts[low].y:
				low = i
		if prev.size() == world.size() and not world.is_empty() and delta > 0.0:
			var off := world[low] - prev[low]
			var rise := (pts[low].y - contact.last_lift - float(f["prev_own"][low])) * tall
			speed = (off + up * (rise - off.dot(up))).length() / delta
			speed = minf(speed, off.length() / delta)
		var going := PackedVector3Array()
		if _leapt:
			# it is not on its way anywhere, and what was found belongs to the place it left
			f["ahead"] = {}
			f["hits"] = {}
			f["hit"] = false
			f["need"] = 0.0
			f["at"] = null
		elif prev.size() == world.size() and delta > 0.0:
			for i in world.size():
				going.append((world[i] - prev[i]) / delta)
		f["going"] = going
		f["prev"] = world
		var own := PackedFloat32Array()
		for p in pts:
			own.append(p.y - contact.last_lift)
		f["prev_own"] = own
		f["planted"] = held or speed <= share * body_speed
		f["need_ahead"] = _need_ahead(side) if near else 0.0
		# once raised for a step, it is held up until it is over it; one that is in a step already is raised out of it,
		# also while it swings
		f["meets"] = near and (f["need_ahead"] > AHEAD_MIN_M or _in_step(side)
			or (f.get("meets", false) and f["need"] > AHEAD_MIN_M))
		var want := 1.0 if near and (f["planted"] or f["meets"]) and not f["unreached"] else 0.0
		f["influence"] = move_toward(f["influence"], want, t["influence_per_s"] * time_lapse * delta)
		(_ik[side] as SkeletonModifier3D).influence = f["influence"]


## Called by `GroundContact` once per modification, after the hips' lift: aims each leg's IK at its foot's own
## ground, before the IK nodes (which follow `GroundContact` in the skeleton's modifier order) run.
func _on_settled() -> void:
	if not enabled:
		return
	_update_planted(step_s if step_s > 0.0 else get_process_delta_time())
	_read_clip()
	var t := tunables()
	var to_world := human.global_transform
	var up_w := (to_world.basis * Vector3.UP).normalized()
	var fwd_w := (to_world.basis * Vector3.BACK).normalized()
	# the raise is measured in the body's own frame, which is drawn larger or smaller for a taller or shorter person
	var tall := to_world.basis.y.length()
	var max_tilt := deg_to_rad(t["max_foot_tilt_deg"])
	var sk_world := skeleton.global_transform
	for side: String in SIDES:
		var f: Dictionary = feet[side]
		var b: Array = _bones[side]
		# bone poses are in the skeleton's space, which sits below the floor node by the body's sole depth
		var hip := sk_world * skeleton.get_bone_global_pose(b[0]).origin
		var knee := sk_world * skeleton.get_bone_global_pose(b[1]).origin
		var foot_pose := skeleton.get_bone_global_pose(b[2])
		# where the foot belongs: the hips' way to a step's height is not the foot's
		var ankle := sk_world * foot_pose.origin - up_w * contact.ease * tall
		_pre_basis[side] = foot_pose.basis
		# the turn that takes the vertical to the ground's normal, capped; the foot keeps its animated roll on top
		var n: Vector3 = f["n"]
		var axis := Vector3.UP.cross(n)
		var angle := minf(Vector3.UP.angle_to(n), max_tilt)
		var rot := Basis() if axis.length() < 1e-6 else Basis(axis.normalized(), angle)
		_rot[side] = rot
		# the raise: the most any support point, turned with the foot, is under the ground near it (negative: the foot
		# floats, and is lowered onto the ground). A point's ground is the highest of the hit planes within half the
		# foot's own width of it (the nearest hit's when none is that close): a foot over a kerb's edge rests on the
		# kerb, as a rigid sole does, and on smooth uneven ground each point meets the surface beside it.
		var raise := 0.0
		var hits: Dictionary = f.get("hits", {})
		var pts: PackedVector3Array = contact.last_points[side]
		if f["hit"] and not f["unreached"]:
			var inv := to_world.affine_inverse()
			var a := inv * ankle
			var planes: Array = []
			for i: int in hits:
				planes.append([inv * (hits[i][0] as Vector3), (inv.basis * (hits[i][1] as Vector3)).normalized()])
			var half_width := _half_width(pts)
			f["planes"] = planes
			f["reach"] = half_width
			var need := _need(pts, rot, a, planes, half_width)
			# what the IK left under the ground last frame (the shin's skin moves with the knee as it bends)
			need += float(f.get("bias", 0.0))
			raise = need if need > -INF else 0.0
			f["need"] = raise
			# a foot that is leaving the ground (no longer planted) is never pulled back down while its influence
			# ramps out; it is only kept out of the ground
			if not f["planted"]:
				raise = maxf(raise, 0.0)
			raise = maxf(raise, f["need_ahead"]) if f["meets"] else raise
			# a foot higher than a swing foot's lowest clearance is swinging, whatever its drift says: never lowered more.
			# Not for a body seated and still (the seated loop: the seat fit wholly in, no transition playing) on a set
			# whose take rests the feet on the floor: its planted feet are not swinging, and the fit keeps them on the
			# floor (S34-f fit 3, I-34f-7 (c)); greta-novak's hung 6-16 mm over a 0.4475 m bench (session 4)
			if not (seat_share >= 1.0 and seat_feet_on_floor and pose_still and f["planted"]):
				raise = maxf(raise, -float(t["max_planted_lower_m"]))
		if not f["hit"] or f["unreached"] or f["influence"] <= 0.0:
			f["bias"] = 0.0
		if not f["hit"] or f["unreached"]:
			f["need"] = 0.0
		f["raise"] = raise
		# seated on a seat lower than the take's own: the raised planted foot also steps forward along the floor, so
		# the raise is shared between the shin tipping over the flat foot (ankle) and the knee rising (hip), in
		# proportion to the two segments' lengths (S34-f fit 4, h1)
		var advance := 0.0
		if seat_advance_weight > 0.0 and raise > 0.0 and f["planted"]:
			var inv_w := to_world.affine_inverse()
			var thigh := inv_w * knee - inv_w * hip
			advance = seat_advance(thigh, raise * thigh_share(thigh.length(), (ankle - knee).length())) \
				* minf(seat_advance_weight, 1.0)
		f["advance"] = advance
		var share := 1.0
		if absf(contact.ease) > EASED_M:
			share = f["influence"]
			(_ik[side] as SkeletonModifier3D).influence = 1.0
		(_target[side] as Node3D).global_position = ankle + (up_w * raise * share + fwd_w * advance) * tall
		if contact.ease > EASED_M:
			(_target[side] as Node3D).global_position = _within_reach((_target[side] as Node3D).global_position, hip,
				(knee - hip).length() + (sk_world * foot_pose.origin - knee).length(), up_w)
		# the pole: in front of the knee in the plane the animation bends it in, so a zero raise is the animated pose
		var line := ankle - hip
		var along := hip + line * clampf((knee - hip).dot(line) / maxf(line.length_squared(), 1e-6), 0.0, 1.0)
		var bend := knee - along
		var dir := (bend + fwd_w * POLE_FORWARD_M).normalized()
		(_pole[side] as Node3D).global_position = knee + dir * 0.5


## `to`, or the point above it that a leg of length `leg` reaches from `hip`: while the hips are still above where they
## belong, a foot waits above its place. The IK alone would draw it towards the body, into the step beside it.
static func _within_reach(to: Vector3, hip: Vector3, leg: float, up: Vector3) -> Vector3:
	var down := (hip - to).dot(up)
	var aside := (hip - to - up * down).length()
	return to + up * maxf(down - sqrt(maxf(leg * leg - aside * aside, 0.0)), 0.0)


## The legs as the clip has them, before the IK.
func _read_clip() -> void:
	for side: String in SIDES:
		for i: int in _bones[side]:
			var now := skeleton.get_bone_pose_rotation(i)
			_clip_turn[i] = now.angle_to(_clip.get(i, now))
			_clip[i] = now


## After the IK and the tilt: each leg goes from the pose drawn last toward this frame's, by the largest share at which no
## joint of it turns further than a person can, or than the clip turns it. One share for the leg, so the foot stays on its
## way. The engine's `LimitAngularVelocityModifier3D` has one number for all its joints and does not know the clip. A
## measurement (`step_s`, `reference_floor`) reads the grounded pose itself.
func _pace() -> void:
	if not enabled:
		return
	var can := deg_to_rad(tunables()["max_joint_deg_per_s"]) * time_lapse * get_process_delta_time()
	for side: String in SIDES:
		var share := 1.0
		var most := 0.0
		for i: int in _bones[side]:
			if _drawn.has(i) and _clip_turn.has(i) and step_s <= 0.0 and not reference_floor:
				var turn: float = (_drawn[i] as Quaternion).angle_to(skeleton.get_bone_pose_rotation(i))
				most = maxf(most, turn)
				share = minf(share, maxf(can, _clip_turn[i]) / maxf(turn, 1e-6))
		behind[side] = most * (1.0 - share)
		for i: int in _bones[side]:
			if share < 1.0:
				skeleton.set_bone_pose_rotation(i, (_drawn[i] as Quaternion).slerp(skeleton.get_bone_pose_rotation(i), share))
			_drawn[i] = skeleton.get_bone_pose_rotation(i)


## How far forward along the floor a planted foot raised by `r` moves so the shin keeps its posed direction
## (S34-f SD-34f-2 fit 4): the knee then moves with the ankle by `r` up and `a` forward, and the thigh `t` (hip to
## knee, the floor node's frame: +y up, +z the body's front) keeps its length, `|t + (0, r, a)| = |t|`, so
## `a = -t.z + sqrt(t.z^2 - r (2 t.y + r))`, the root that is 0 at `r = 0`. Pure geometry of the posed leg and the
## raise: no typed number, no rotation. 0 where there is no real root.
static func seat_advance(t: Vector3, r: float) -> float:
	var disc := t.z * t.z - r * (2.0 * t.y + r)
	if r <= 0.0 or disc < 0.0:
		return 0.0
	return maxf(-t.z + sqrt(disc), 0.0)


## The part of a planted foot's raise the knee takes by rising (the hip flexing), the rest being taken by the shin
## tipping over the flat foot (the ankle dorsiflexing) (S34-f fit 4, h1, coordinator 2026-11-29): a small turn of
## either joint moves the knee by that turn times its own segment's length, the thigh's about the hip and the shin's
## about the ankle, so sharing the raise as `thigh / (thigh + shin)` turns both joints by the same angle. Pure body
## geometry: the two lengths are the posed bones'; no typed number. 0 for a degenerate leg.
static func thigh_share(thigh: float, shin: float) -> float:
	var leg := thigh + shin
	return thigh / leg if leg > 1e-6 else 0.0


## How far `pts` (turned by `rot` about `a`) must rise so that none is under the ground near it (negative: they float).
## A point's ground is the highest of the hit planes within `reach` of it, or the nearest hit's when none is.
static func _need(pts: PackedVector3Array, rot: Basis, a: Vector3, planes: Array, reach: float) -> float:
	var need := -INF
	for p: Vector3 in pts:
		var tilted := a + rot * (p - a)
		var here := -INF
		var nearest := INF
		var near_need := -INF
		for pl: Array in planes:
			var hp: Vector3 = pl[0]
			var hn: Vector3 = pl[1]
			var g := -(tilted - hp).dot(hn) / maxf(hn.y, 0.2)
			var dist := Vector2(tilted.x - hp.x, tilted.z - hp.z).length()
			if dist <= reach:
				here = maxf(here, g)
			if dist < nearest:
				nearest = dist
				near_need = g
		need = maxf(need, here if here > -INF else near_need)
	return need


## Half the foot's width: half its support points' extent across the body (its local x), measured on this body.
static func _half_width(pts: PackedVector3Array) -> float:
	var lo := INF
	var hi := -INF
	for p in pts:
		lo = minf(lo, p.x)
		hi = maxf(hi, p.x)
	return maxf((hi - lo) * 0.5, 0.0) if hi > lo else 0.0


## After the IK: each foot's global orientation is its animated one turned to the ground, by its influence. The
## IK's own rotation of the foot (it turns with the shin) is replaced, so a zero raise on flat ground changes nothing.
func _apply_tilt() -> void:
	if not enabled:
		return
	var to_floor_basis := (human.global_transform.affine_inverse() * skeleton.global_transform).basis
	for side: String in SIDES:
		var f: Dictionary = feet[side]
		var w: float = (_ik[side] as SkeletonModifier3D).influence
		if w <= 0.0 or not _pre_basis.has(side):
			continue
		var i: int = _bones[side][2]
		var pose := skeleton.get_bone_global_pose(i)
		# the turn is in the floor node's frame; the foot's basis is in the skeleton's
		var rot_sk: Basis = to_floor_basis.inverse() * (_rot[side] as Basis) * to_floor_basis
		var want: Basis = rot_sk * (_pre_basis[side] as Basis)
		var q := pose.basis.get_rotation_quaternion().slerp(want.get_rotation_quaternion(), w)
		pose.basis = Basis(q).scaled(pose.basis.get_scale())
		skeleton.set_bone_global_pose(i, pose)
	# the feet as drawn now: what is still under the ground is carried into the next frame's raise, so a standing
	# body's planted foot converges onto its ground within a frame or two
	var drawn := contact.points_by_side()
	for side: String in SIDES:
		var f: Dictionary = feet[side]
		if float(f["influence"]) <= 0.0 or not f.has("planes") or not f["hit"] or f["unreached"]:
			continue
		var left_under := _need(drawn[side], Basis(), Vector3.ZERO, f["planes"], f["reach"])
		# only for a body standing still: in motion last frame's residual belongs to another pose. And only for a foot that
		# was sent to its ground: one held up for the step it comes to, or lowered by no more than it may be, is over it
		# on purpose, and what is left there would press it into the step's top (#1164)
		if maxf(body_speed, gait_speed) >= STANDING_MPS or not pose_still or float(f["raise"]) > float(f["need"]) + AHEAD_MIN_M:
			f["bias"] = 0.0
		elif left_under > -INF and (f["planted"] or left_under > 0.0):
			f["bias"] = clampf(float(f.get("bias", 0.0)) + left_under, -BIAS_MAX_M, BIAS_MAX_M)


## The modifier that turns the feet after the IK (see [method FootGrounding._apply_tilt]).
class FootTilt:
	extends SkeletonModifier3D
	var grounding: FootGrounding

	func _process_modification() -> void:
		if grounding != null:
			grounding._apply_tilt()


## The modifier that draws the legs at a person's pace, after the feet are turned (see [method FootGrounding._pace]).
class LegPace:
	extends SkeletonModifier3D
	var grounding: FootGrounding

	func _process_modification() -> void:
		if grounding != null:
			grounding._pace()
