## The world's perceived people, drawn and moved between observations
## (step-15 §4.6, §8.6, D-16c-8).
##
## Each observation gives a person's position; a figure no longer jumps there.
## It walks toward the newest observed position at the speed the world walks
## them — their disclosed `walking.speed_mm_s` × the time scale (`ARC-391`), the
## honest picture of a fast-forwarded world — else at the speed they were
## observed to move (capped at the player's jog, `Player.JOG_SPEED`), with the
## gait the player's own body uses (`NPC.step`, its cycle at the drawn speed),
## facing its motion, and turns to the observed facing when it arrives. It goes by way of every
## position it was given and has not reached, so it follows the world round a corner. A figure first
## seen, or more than PLACE_GAP behind its observed position (a crossing into
## view, a long correction), is PLACED there instead. A person who leaves view
## walks the last metres into the bound door nearest where they were last seen,
## if one lies within DOOR_WALK, and is then removed; otherwise they are removed
## at once.
##
## Presentation only. Nothing here decides where anyone may be: a figure moves
## only toward a position the world stated, or into a door the world's
## doorways are bound to (`SliceLayout`), and nothing is pathfound -- a navmesh
## would be the client deciding where people can walk (§8.6). The person
## collider -- what the targeting ray meets and, since S15 PR 12e, what stops
## the player's body -- is each figure's child, so it moves with what is drawn.
class_name SliceFigures
extends Node

## A figure further than this from its observed position is placed, not walked.
const PLACE_GAP := 4.0
## How far a person who leaves view may be from a bound door and still be
## walked into it: longer than any one crossing stride.
const DOOR_WALK := 2.5
## A figure never falls further behind its observed position than about this
## long at the person's observed speed: past it, it walks faster to catch up
## (never faster than a jog). Long enough that a person walking in strides is
## drawn walking steadily, not dashing and waiting (E16c-5).
const CATCH_UP := 2.0
## The observed speed is a stride over the time since the previous one, that
## time taken as at least STEP_GAP_SHORTEST and at most STEP_GAP_LONGEST: a
## first stride after standing is not read as a crawl, nor two observations
## close together as a dash.
const STEP_GAP_SHORTEST := 0.1
const STEP_GAP_LONGEST := 1.0
## Closer than this to its goal, a figure stands on it.
const ON_GOAL := 0.01

var world_root: Node3D
## World seconds in a wall second (`SliceLink`): a figure's legs show a time-lapse walk by it, never a jog.
var time_scale := 1
var layout: SliceLayout
## The pack's cast binding: which body draws a person, from the look the world
## disclosed (ARC-92). Null draws every person as a town figure.
var cast: SliceCast = null
## EntityId string -> the NPC drawn for every person perceived now. The link
## shares this dictionary as `SliceLink.figures`; it is mutated, never replaced.
var nodes := {}
## Every placement, in order: { id, gap (metres; 0 on first sight), first, at }
var placements: Array = []
## Every removal of a person who left view, in order:
## { id, at (where the figure was removed), door (label or ""), walked }
var leaves: Array = []

## id -> { at, yaw, speed, changed } -- the newest observed position and facing,
## the observed speed, and when the observed position last changed (seconds)
var _goal := {}
## id -> the observed positions the figure has not reached yet, the oldest first. A figure that starts late (it turned
## round first, or got up) goes the way the world went, not straight through what stands beside it (#1170).
var _way := {}
## id -> { node, way, door, speed } -- a person out of view, walking into a door
var _going := {}
## id -> { at (the pelvis point), yaw, height, point (the sit point's `at`), depth, state } -- a person drawn
## seated (`SliceSeating`): held on the seat, not walked. `state`: "approach" (walking to the point, then turning to
## the seat's facing), "seated", or "rising" (getting up; walking resumes when it has ended). `cut`: no recorded clip leads
## to the seat or away from it; `goes`: the body goes between the point and the seat as its pose changes ([method _shift]).
var _seated := {}
## The ids that came into view in the latest observation: a person first seen seated was seated before we looked,
## and is drawn seated at once (SD-34f-4).
var _fresh := {}


## Draw `id` seated (S34-f SD-34f-4): the pelvis over `at` (the floor under it), facing `yaw`, the body's own seat
## on a surface `height` above the floor. A person already in view walks to the sit point `point`, turns to the
## seat's facing and plays the recorded sitting-down clip from the point onto the seat (`Human.sit_on`, the clip's
## own path scaled to `depth`). A seat the recorded slide cannot carry the body onto (`depth` <= 0,
## `SliceSeating.slide_of`: the pelvis not behind its point, where the slide would pass through a chair's back, or off the
## point's facing line; `cut`, Q-S34f-1, D-s6-2) is taken from the point too, in step with the pose's cross-fade (#1221).
## Placed at once instead: a person first seen seated, and a seat without a point.
func seat(id: String, at: Vector3, yaw: float, height: float, point := Vector3.INF, depth := 0.0) -> void:
	var n: NPC = nodes.get(id)
	if n == null:
		return
	var was: Variant = _seated.get(id)
	if was != null and was["state"] != "rising" and (was["at"] as Vector3).is_equal_approx(at) \
			and is_equal_approx(was["height"], height):
		return
	# `cut` for this body: the played clips would bend its hip past the cited range, or its legs do not reach the floor
	# from the set the seat takes (`Human.seat_cut`; PR S34-f §5.4, D-s4-1, decision 2 of 2026-12-01)
	var cut := n.body != null and n.body.seat_cut(height)
	cut = cut or (depth <= 0.0 and point != Vector3.INF)
	var animate := not _fresh.has(id) and point != Vector3.INF and n.body != null
	_seated[id] = {"at": at, "yaw": yaw, "height": height, "point": point, "depth": depth,
		"state": "approach" if animate else "seated", "cut": cut, "goes": false}
	# one connection per body: a bound callable is not the plain one `is_connected` would compare
	if n.body != null and not n.body.has_meta("figures_settled"):
		n.body.set_meta("figures_settled", true)
		n.body.seat_settled.connect(_on_settled.bind(id))
	if cut and depth <= 0.0:
		print("[figures] CUT %s: no clip (the recorded slide cannot carry the body from the point onto the seat)" % id)
	elif cut and n.body.seat_unreached(height):
		print("[figures] CUT %s: no clip (on a %.3f m seat the legs do not reach the floor from its set)" % [id, height])
	elif cut:
		print("[figures] CUT %s: no clip (on a %.3f m seat the clips bend the hip to %.1f deg)"
			% [id, height, n.body.seat_flexion(height)])
	if not animate:
		_place(id, n, at)
		n.rotation.y = yaw
		if n.body != null:
			n.body.sit_on(height)


## Stand `id` again if it was drawn seated: the recorded getting-up clip, or the way back of a seat without one, out to the
## sit point; then walking resumes. At once when it never reached the seat, or no point of the seat is known.
func unseat(id: String) -> void:
	if not _seated.has(id):
		return
	var s: Dictionary = _seated[id]
	var n: NPC = nodes.get(id)
	if s["state"] == "rising":
		return
	if s["state"] == "seated" and n != null and n.body != null and s["point"] != Vector3.INF \
			and n.body.is_sitting() and not _fresh.has(id):
		s["state"] = "rising"
		s["goes"] = s["cut"]
		print("[figures] STAND_UP %s" % id)
		n.body.stand(true, 0.0 if s["cut"] else float(s["depth"]))
		return
	_seated.erase(id)
	if n != null and n.body != null:
		n.body.stand()


## Sitting down or getting up ended: after getting up, the node moves to where the body stands, and walking
## resumes from there.
func _on_settled(phase: String, offset: Vector3, id: String) -> void:
	var n: NPC = nodes.get(id)
	# a person that stood up on its way out (`_leave` while rising) is walking to its door: it stands where the clip
	# ended, as one still in view does (red team R1, PR S34-f §15 session 14)
	if n == null and _going.has(id):
		n = _going[id]["node"]
	if phase == "up":
		if n != null:
			n.global_position = _seated[id]["point"] if _seated.has(id) and _seated[id]["goes"] else n.global_position + offset
			n.set_meta("got_up", true)
		_seated.erase(id)
		print("[figures] STOOD %s" % id)
	elif phase == "down":
		print("[figures] SAT %s" % id)


## One frame of a person walking to their sit point and turning to the seat; then sitting down.
func _approach(id: String, n: NPC, s: Dictionary, delta: float) -> void:
	if not _walk(n, _way_to(id, s["point"]), maxf(float(_goal[id]["speed"]) if _goal.has(id) else 0.0, Player.WALK_SPEED),
			delta, s["yaw"]):
		return
	if not is_zero_approx(angle_difference(n.rotation.y, float(s["yaw"]))):
		return
	s["state"] = "seated"
	s["goes"] = s["cut"]
	_place(id, n, s["point"] if s["cut"] else s["at"])
	n.rotation.y = s["yaw"]
	print("[figures] SIT_DOWN %s" % id)
	n.body.sit_on(float(s["height"]), true, 0.0 if s["cut"] else float(s["depth"]))


## The body between the sit point, where the world has the person all the while, and the seat no clip leads to: as far as its
## pose is seated (#1221).
func _shift(n: NPC, s: Dictionary) -> void:
	if s["goes"]:
		n.global_position = n.body.seat.on_the_way(s["point"], s["at"])


## One observation of the observer's place. `seen`: id -> { at: scene point,
## yaw: the observed facing as a node yaw, label: text }. Returns the ids that
## came into view and the ids that left it.
func observe(seen: Dictionary) -> Dictionary:
	var now := Time.get_ticks_msec() / 1000.0
	var arrived := []
	_fresh.clear()
	for id in seen:
		var s: Dictionary = seen[id]
		var at: Vector3 = s["at"]
		var n: NPC = nodes.get(id)
		if n == null and _going.has(id):
			# back in view on the way to the door: the same figure walks on from where it is drawn (#1078)
			n = _going[id]["node"]
			nodes[id] = n
			_goal[id] = {"at": at, "yaw": s["yaw"], "speed": _going[id]["speed"], "changed": now}
			_going.erase(id)
			arrived.append(id)
		if n == null:
			n = _build(id, s)
			nodes[id] = n
			n.global_position = at
			n.rotation.y = s["yaw"]
			_premeasure(id, String(n.get_meta("character", "")), at)
			_goal[id] = {"at": at, "yaw": s["yaw"], "speed": 0.0, "changed": now}
			placements.append({"id": id, "gap": 0.0, "first": true, "at": at})
			arrived.append(id)
			_fresh[id] = true
			continue
		var label := n.get_node_or_null("Label") as Label3D
		if label != null:
			label.text = s["label"]
		var gap := _flat(at - n.global_position).length()
		var drawn := float(s.get("drawn_speed", 0.0))
		if gap > maxf(PLACE_GAP, drawn * CATCH_UP) and not _seated.has(id):
			_place(id, n, at)
			placements.append({"id": id, "gap": gap, "first": false, "at": at})
		var g: Dictionary = _goal[id]
		var moved := _flat(at - (g["at"] as Vector3)).length()
		var speed: float = g["speed"]
		var changed: float = g["changed"]
		if moved > 0.0005:
			# The stride that ends a walk arrives with the `walking` record already gone: it is drawn at the
			# walk's speed, not at an observed one capped at a jog (`ARC-391`).
			if not (drawn <= 0.0 and g.get("on_walk", false)):
				speed = minf(moved / clampf(now - changed, STEP_GAP_SHORTEST, STEP_GAP_LONGEST), Player.JOG_SPEED)
			changed = now
			_way_to(id, at)
		if drawn > 0.0:
			speed = drawn
		_goal[id] = {"at": at, "yaw": s["yaw"], "speed": speed, "changed": changed, "on_walk": drawn > 0.0}
	var left := []
	for id in nodes.keys():
		if not seen.has(id):
			left.append(id)
			_leave(id)
	return {"arrived": arrived, "left": left}


## Every figure goes at once: the observer is now somewhere else.
func clear() -> void:
	for id in nodes:
		(nodes[id] as Node).queue_free()
	for id in _going:
		(_going[id]["node"] as Node).queue_free()
	nodes.clear()
	_going.clear()
	_goal.clear()
	_way.clear()
	_seated.clear()


## Whether a person who left view is still being drawn walking into a door.
func going(id: String) -> NPC:
	return _going[id]["node"] if _going.has(id) else null


func _process(delta: float) -> void:
	if delta <= 0.0:
		return
	for id in nodes:
		if _seated.has(id):
			if _seated[id]["state"] == "approach":
				_approach(id, nodes[id], _seated[id], delta)
			_shift(nodes[id], _seated[id])
			continue
		if nodes[id].body != null and nodes[id].body.is_sitting():
			continue   # still leaving a seat it left without a clip
		var g: Dictionary = _goal[id]
		_walk(nodes[id], _way_to(id, g["at"]), g["speed"], delta, g["yaw"])
	for id in _going.keys():
		var w: Dictionary = _going[id]
		var n: NPC = w["node"]
		# standing up first: a person leaving while its getting-up clip plays walks only once it has stood (SD-34f-4,
		# "standing up, then walking"; red team R1, PR S34-f §15 session 14)
		if n.body != null and n.body.is_sitting():
			if _seated.has(id):
				_shift(n, _seated[id])
			continue
		if _walk(n, w["way"], w["speed"], delta, null):
			leaves.append({"id": id, "at": n.global_position, "door": w["door"], "walked": true})
			n.queue_free()
			_going.erase(id)
	# names never cover one another: nearest first, a farther one lifted or faded (SliceLabelDeclutter)
	var drawn: Array = nodes.values()
	for id in _going:
		drawn.append(_going[id]["node"])
	SliceLabelDeclutter.settle(drawn, get_viewport().get_camera_3d(), delta)


## The places `id` still has to walk to, `to` the last of them.
func _way_to(id: String, to: Vector3) -> Array:
	var way: Array = _way.get_or_add(id, [])
	if way.is_empty() or _flat(to - way[-1]).length() > 0.0005:
		way.append(to)
	return way


## Put a figure somewhere at once: whatever way it was on is over.
func _place(id: String, n: NPC, at: Vector3) -> void:
	n.global_position = at
	n.set_meta("on_its_way", false)
	n.set_meta("got_up", false)
	_way.erase(id)


## One frame of walking along `way`; true once the figure stands at its end. Places it has reached are taken off it.
## `rest_yaw` (or null) is the facing it turns to when it stands there.
##
## A figure that stands turns as fast as a person does (`Player.TURN_DEG_PER_S`) before it sets off, and goes the way as
## far as it faces it (#1170); on its way it faces where it goes. Only the short step from where a getting-up clip ends
## onto the sit point (`got_up`) does not turn it.
func _walk(n: NPC, way: Array, speed: float, delta: float, rest_yaw: Variant) -> bool:
	while way.size() > 1 and _flat(way[0] - n.global_position).length() <= ON_GOAL:
		way.pop_front()
		n.set_meta("got_up", false)
	var d := _flat(way[0] - n.global_position)
	var dist := d.length()
	var scale := maxi(1, time_scale)
	var turn := deg_to_rad(Player.TURN_DEG_PER_S) * scale * delta
	if dist <= ON_GOAL:
		n.set_meta("on_its_way", false)
		n.global_position = way[0]
		if rest_yaw != null:
			n.rotation.y = rotate_toward(n.rotation.y, float(rest_yaw), turn)
		n.follow(delta, 0.0, float(scale))
		return true
	var left := dist
	for i in way.size() - 1:
		left += _flat(way[i + 1] - way[i]).length()
	var v := minf(maxf(Player.JOG_SPEED, speed), maxf(speed, left / CATCH_UP))
	var ahead := atan2(d.x, d.z)
	if n.get_meta("on_its_way", false):
		n.rotation.y = ahead
	elif not n.get_meta("got_up", false) or dist > Player.CAPSULE_RADIUS:
		n.set_meta("got_up", false)
		n.rotation.y = rotate_toward(n.rotation.y, ahead, turn)
		var off := angle_difference(n.rotation.y, ahead)
		n.set_meta("on_its_way", is_zero_approx(off))
		v *= maxf(0.0, cos(off))
	var m := minf(v * delta, left)
	var go := m
	while way.size() > 1 and go >= dist:
		go -= dist
		n.global_position = way.pop_front()
		dist = _flat(way[0] - n.global_position).length()
	var p := n.global_position + _flat(way[0] - n.global_position).limit_length(go)
	n.global_position = Vector3(p.x, way[0].y, p.z)
	n.follow(delta, m / delta, float(scale))
	return m >= left


## A person no longer perceived: into the nearest drawn door bound to a place, if one is close,
## else gone now.
func _leave(id: String) -> void:
	unseat(id)
	var n: NPC = nodes[id]
	nodes.erase(id)
	var last: Vector3 = (_goal[id]["at"] as Vector3) if _goal.has(id) else n.global_position
	var speed: float = maxf(float(_goal[id]["speed"]) if _goal.has(id) else 0.0, Player.WALK_SPEED)
	_goal.erase(id)
	var way: Array = _way.get(id, [])
	_way.erase(id)
	var best := Vector3.INF
	var label := ""
	var bound: Dictionary = layout.doors if layout != null else {}
	for place in bound:
		var door := layout.door_of(place)
		if door.is_empty():
			continue   # bound to no drawn door: a street in its own frame, or a place drawn plainly (#1030)
		var points := [SliceLayout.out_point(door)]
		if door.size() > 3 and door[3] != "":
			points.append(SliceLayout.in_point(door))
		for q in points:
			if best == Vector3.INF or _flat(q - last).length() < _flat(best - last).length():
				best = q
				label = door[2]
	if best != Vector3.INF and _flat(best - last).length() <= DOOR_WALK:
		way.append(best)
		_going[id] = {"node": n, "way": way, "door": label, "speed": speed}
		return
	# a getting-up clip that `unseat` started ends with its figure: whoever comes back is not still rising (#1080)
	_seated.erase(id)
	leaves.append({"id": id, "at": n.global_position, "door": "", "walked": false})
	n.queue_free()


## A perceived person, drawn from the same stand-in mannequin as the street's
## figures. Which body draws it comes from the look the world disclosed, through
## the pack's cast binding (`SliceCast`); its label from the disclosed name.
func _build(id: String, s: Dictionary) -> NPC:
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(id)
	var look: String = s.get("look", "")
	var character := cast.character_for(look, id) if cast != null else ""
	var n := NPC.make_body(rng, NPC.Pose.STAND, 1.72, cast.body_for(character) if cast != null else {})
	n.name = "Person_" + id
	n.set_meta("entity_id", id)       # a string, never a number (ADOPTION.md sec.3.1)
	n.set_meta("look", look)
	n.set_meta("character", character)
	print("[link] figure %s  [name %s, look %s, character %s]" % [
		id, s.get("name", ""), look, character if character != "" else "(town figure)"])
	# what the targeting ray meets and the player's body is stopped by; it
	# rides the walking figure (step-11 §22 SD-E5). `--no-people-colliders`
	# builds none: the adversarial run in which the server alone keeps people
	# apart (X-2).
	if not no_people_colliders():
		n.add_child(SliceTargeting.person_collider())
	world_root.add_child(n)
	var label := overhead_label(s["label"], 2.05, 48)
	label.name = "Label"
	# A name or role the world disclosed: world content, never translated (SD-SET-a-9).
	MineWorldText.mark_world_text(label)
	n.add_child(label)
	return n


## The seat heights this world depicts (metres, distinct), set by the link from the depiction file
## (`SliceSeating.heights`): every body is measured for them before it first sits.
var seat_heights: Array = []


## When a look is first drawn, a hidden copy of the same body (`NPC.make_body` with the same arguments) measures it on
## every depicted seat height (`Human.premeasure`), then is freed: the shown body of that look, and every later one,
## sits without hiding to measure (S34-f C4; §15, the hidden-body finding). The copy stands where the figure does, but
## measures on its own level floor plane, as the seat gate does (`FootGrounding.reference_floor`; §15 session 8: the
## kerb under it once made a look `cut`); it has no collider and is never shown.
func _premeasure(id: String, character: String, at: Vector3) -> void:
	await premeasure_look(id, nodes.get(id), cast.body_for(character) if cast != null else {}, 1.72, at)


## [method _premeasure] for any drawn body `n`, built by `spec` at `height`: the player's own too (#903).
func premeasure_look(id: String, n: NPC, spec: Dictionary, height: float, at: Vector3) -> void:
	if seat_heights.is_empty() or n == null or n.body == null or n.body.seats_measured(seat_heights):
		return
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(id)
	var copy := NPC.make_body(rng, NPC.Pose.STAND, height, spec)
	copy.name = "Measure_" + id
	copy.visible = false
	world_root.add_child(copy)
	copy.global_position = at
	if copy.body == null:
		copy.queue_free()
		return
	await copy.body.premeasure(seat_heights)
	if is_instance_valid(copy):
		copy.queue_free()


## OVERHEAD TEXT (names, the Zz). Godot's own screen-space label, not a world-sized sign: a world-
## sized name grows without bound as its person nears the camera (a person 1 m from a third-person
## camera wore a name a fifth of the frame tall) and two names a few metres apart along the view
## overlap at full size. `fixed_size` draws the text at one size on screen at any distance:
## LABEL_FRAME_FRACTION of the frame height, derived from the camera rig's own field of view, not
## copied (Godot sizes a fixed-size label as it would be 1 m from the camera, where the frame is
## 2 tan(fov / 2) metres tall).
##
## A constant-size name on a far person would be larger than the person it names, and the names of a
## crowd across a room pile into one another. So the text is shown only while its person stands at
## least LABEL_BODY_RATIO times the text's height on screen -- the name stays a caption of a person
## you can see, never a sign floating over a speck. That is a distance, from the person's height
## (PERSON_HEIGHT_M), the ratio and the field of view: h / (2 d tan(fov/2)) >= r f, so
## d <= h / (2 tan(fov/2) r f). Godot's visibility range hides it there and fades it over the last
## LABEL_FADE of that distance (Godot measures from the camera to the label's own AABB centre).
const LABEL_FRAME_FRACTION := 0.022
const LABEL_BODY_RATIO := 4.0
## A typical adult's standing height (the 3D client's mannequins are built to it).
const PERSON_HEIGHT_M := 1.70
const LABEL_FADE := 0.2


## A billboarded overhead text `height_m` above its parent's origin, sized and ranged as above.
static func overhead_label(text: String, height_m: float, font_size: int) -> Label3D:
	var tan_half := tan(deg_to_rad(CameraRig.FOV) * 0.5)
	var l := Label3D.new()
	l.text = text
	l.billboard = BaseMaterial3D.BILLBOARD_ENABLED
	l.fixed_size = true
	l.position = Vector3(0, height_m, 0)
	l.font_size = font_size
	l.pixel_size = LABEL_FRAME_FRACTION * 2.0 * tan_half / float(font_size)
	# a caption, not a sign in the room: a pendant lamp or a shelf between the camera and the head
	# cut the name in half. Drawn over the scene (transparent, so back to front: a nearer person's
	# name lies over a farther one's), and only for a person the world discloses as perceived.
	l.no_depth_test = true
	var shown := PERSON_HEIGHT_M / (2.0 * tan_half * LABEL_BODY_RATIO * LABEL_FRAME_FRACTION)
	l.visibility_range_end = shown
	l.visibility_range_end_margin = LABEL_FADE * shown
	l.visibility_range_fade_mode = GeometryInstance3D.VISIBILITY_RANGE_FADE_SELF
	return l


## `--no-people-colliders` on the command line (step-11 §22 X-2).
static func no_people_colliders() -> bool:
	return "--no-people-colliders" in OS.get_cmdline_user_args()


static func _flat(v: Vector3) -> Vector3:
	return Vector3(v.x, 0.0, v.z)
