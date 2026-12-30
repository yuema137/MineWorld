## Who this client draws seated, and how (S33-f; `ARC-145`): the shared decision, `MineWorldSitRule`
## (`clients/shared/sitting/`), drawn with the world's sit-point depictions
## (`<pack>/sit_points/<world>.yaml`, step-34 sec.8.2).
##
## A person the rule seats at a point is drawn with the pelvis at the point's `at` moved by the
## depiction's `seat_offset_m` against its facing (positive: back onto a bench; negative: forward onto
## a chair, Q-S34c-2), facing the way the point faces, the body's own seat on the depiction's
## `seat_height_m` (`Human.sit_on`). The point's `at` and facing are the world's where it discloses its
## sit points, else a depiction's optional fallback (no shipped depiction file carries one since S34-c2,
## `ARC-172`: every shipped world with sit points discloses them). Nothing here decides who sits; it
## names no world, place or point.
class_name SliceSeating
extends RefCounted

var rule: MineWorldSitRule
## id -> the point key the person is drawn seated at, from the last observation.
var seated := {}


func _init(pack_dir: String, world_key: String) -> void:
	rule = MineWorldSitRule.load_for(pack_dir, world_key)


## The decision for one observation, drawn on `figures` (null: decided, not drawn -- the checks). `ground` puts a scene
## point on the ground drawn there (`SliceLink.on_drawn_ground`), where the seat stands and the player sits too.
func observe(obs, figures: SliceFigures, layout: SliceLayout, ground: Callable) -> Dictionary:
	seated = rule.decide_observed(obs)
	if figures == null or layout == null:
		return seated
	var here: String = obs.place()
	var tags := MineWorldSitRule.tags_of(obs)
	for id in figures.nodes.keys():
		if not seated.has(id):
			figures.unseat(id)
			continue
		var pose := pose_of(tags, MineWorldSitRule.disclosed_of(obs), String(seated[id]))
		if pose.is_empty():
			figures.unseat(id)
			continue
		var at: Vector3 = ground.call(layout.to_scene(here, {"x": pose["pelvis"].x, "y": pose["pelvis"].y}))
		var point: Vector3 = ground.call(layout.to_scene(here, {"x": pose["at"].x, "y": pose["at"].y}))
		# a facing as a figure's yaw, as `SliceLink` turns a disclosed facing
		var yaw := MineWorldSpace.yaw_to_3d_radians({"yaw": pose["facing"]}) + PI
		figures.seat(id, at, yaw, float(pose["seat_height_m"]), point, slide_of(pose))
	return seated


## The distinct seat heights of this world's depiction file, metres (what a body is measured for before it first
## sits, `SliceFigures._premeasure`).
func heights() -> Array:
	var out: Array = []
	for p: Dictionary in rule.points:
		var h := float(p.get("seat_height_m", 0.45))
		if not out.has(h):
			out.append(h)
	return out


## How far the pelvis sits behind the sit point's `at` along the point's facing, metres (S34-f SD-34f-4): positive
## for a bench or a stool whose seat is behind the point, negative for a chair in front of it (Q-S34c-2), where
## sitting down would slide through the chair's back, so no clip is played (`cut`, Q-S34f-1, #1221).
static func depth_of(pose: Dictionary) -> float:
	var yaw := deg_to_rad(float(pose["facing"]) / 1000.0)
	var d: Vector2 = pose["at"] - pose["pelvis"]
	return d.dot(Vector2(sin(yaw), cos(yaw))) / 1000.0


## How far the pelvis lies to the side of the sit point's facing line, metres (unsigned).
static func side_of(pose: Dictionary) -> float:
	var yaw := deg_to_rad(float(pose["facing"]) / 1000.0)
	var d: Vector2 = pose["pelvis"] - pose["at"]
	return absf(d.x * cos(yaw) - d.y * sin(yaw)) / 1000.0


## The depth the recorded slide is played over (S34-f SD-34f-4, I-34f-7 (b)), or 0 where it cannot carry the body
## from the point onto the seat, so the seat is `cut` (no clip is played, the body goes there as its pose
## changes: Q-S34f-1, D-s6-2, #1221): the pelvis not behind the
## point ([method depth_of] <= 0), or off the point's facing line by more than the takes' own sideways travel
## ([method side_travel]). The fit only scales the take's root path along the facing (I-34f-7 (b)); a pelvis to the
## side of the point (a chair approached from its side) would be reached by a sideways jump no take records.
static func slide_of(pose: Dictionary) -> float:
	var depth := depth_of(pose)
	if side_of(pose) > side_travel():
		return 0.0
	return depth


static var _side_travel := -1.0


## The most the recorded sitting-down or getting-up slide moves the hips sideways, metres in the performers' own
## size: over every set's `SitDown` and `StandUp` (the sidecar's `hips_path`, lateral, in rest hips heights), the
## span of the lateral times the take's `rest_hips_height_m`. Data of the takes; no number typed.
static func side_travel() -> float:
	if _side_travel >= 0.0:
		return _side_travel
	_side_travel = 0.0
	for kind: String in Human.SIT_SETS:
		var data := Human.sit_data(kind)
		var h := float(data.get("rest_hips_height_m", 0.0))
		for clip: String in ["SitDown", "StandUp"]:
			var path: Array = data.get("actions", {}).get(clip, {}).get("hips_path", [])
			if path.is_empty():
				continue
			var lo := INF
			var hi := -INF
			for p: Array in path:
				lo = minf(lo, float(p[1]))
				hi = maxf(hi, float(p[1]))
			_side_travel = maxf(_side_travel, (hi - lo) * h)
	return _side_travel


## Where a person seated at `point` is drawn: { pelvis: Vector2 (mm, the place's frame), facing (mdeg),
## seat_height_m, prop }, or {} when the point has no depiction or no position. The pose is the shared
## `MineWorldSitRule.pose_of` (S34-e, I-e-2); this client draws only a depicted seat, as before.
func pose_of(tags: PackedStringArray, disclosed: Variant, point: String) -> Dictionary:
	var pose := rule.pose_of(tags, disclosed, point)
	if not pose.get("depicted", false):
		return {}
	return {"pelvis": pose["pelvis"], "at": pose["at"], "facing": pose["facing"],
		"seat_height_m": pose["seat_height_m"], "prop": pose["prop"]}
