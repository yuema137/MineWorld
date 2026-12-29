## `--slice-seat` (S33-f AC-f-2, AC-f-3; step-33 AC-S33-3, X-4): every sit point of the world's sit-point
## depiction file, with every body this client can draw, seats the body's own seat on the DRAWN seat
## within G-13's `seat_contact` of `sit_joint_ranges.json` (`_seat_mm`).
##
## Connected, like `--slice-link`: the probe walks the depiction's probe route on the real controller,
## and in each place it reaches, once the place's furnishings are drawn from the disclosure, for every
## point the depiction file binds to the place's disclosed tags:
##   - the drawn seat: a vertical ray at the pelvis' plan position (the point's `at` moved by
##     `seat_offset_m` against its facing, `SliceSeating.pelvis`) against the triangles of the drawn
##     furnishings, the highest hit no higher than `seat_height_m` + WINDOW above the floor;
##   - each body: built as the client draws a person (`NPC.make_body`), stood at the pelvis, seated with
##     `Human.sit_on(seat_height_m)` (the depiction's placement, the one every seated person gets), and
##     its lowest seat vertex measured (`SeatContact.lowest`);
##   - the row: the contact's height against the drawn seat's, within `_seat_mm` (G-13, `seat_contact`).
## A requested character whose body this checkout cannot build (no manifest, a Git LFS pointer) FAILS by name
## (`requested_bodies`); a subset is only ever the explicit `--slice-seat-bodies=`. Verdict: `all seat checks pass` or
## `<n> SEAT CHECKS FAILED`, each failure naming the point and the body. The bodies come from the pack's
## cast binding (its looks, its extras, its default) and the town figure.
##
## S34-f (SD-34f-7): in a place that discloses `sit-points` the points are the disclosed ones, and a disclosed point
## with no depiction fails naming world, place and key (item 1); the pelvis must lie over the drawn seat with
## MARGIN_M either way along the facing (item 2); a place the slice does not draw is `SKIP <place> not drawn` (item
## 5); a body for which the played clips would bend the hip past its cited range (`Human.seat_cut`) is reported `CUT`
## (one-frame placement) and its contact still judged. Each row names the foot grounding's state (`Human.ik_state`).
## Item 4, the no-clipping gate over the played clips (`SliceClipContact`), runs with `--slice-seat-clips=<cover>`.
class_name SliceProbeSeat
extends SliceProbeWorld

const SEAT_MODES := ["seat"]
## G-13's bound (S26 §6.1), millimetres: `sit_joint_ranges.json`'s `seat_contact`, read by `SliceClipContact` (one
## source, PR S34-f §15 session 14; I-34f-4); set by `_seat_check` before any row.
var _seat_mm := -1.0
## How far above `seat_height_m` the ray still takes a surface for the seat, metres: room for X-4's
## +0.05 plant, under any backrest or table top over the pelvis.
const WINDOW := 0.15
## A seat lower than this above the floor is the floor or a stretcher, not a seat, metres.
const LOWEST_SEAT := 0.2

## Item 2's margin: how far along the facing, either way, the drawn seat must still be under the pelvis, metres
## (PR S34-f SD-34f-7, the design's ±100 mm).
const MARGIN_M := 0.10

var _rows := 0
var _fails := 0
var _skips := 0
## Item 4's tallies and the groups already covered by every body.
var _clip_runs := 0
var _clip_cut := 0
var _clip_groups := {}
## Item 4's unmeasured plays (a processed frame that produced no skeleton update, `SliceClipContact.judge`): bodies
## running whose plays all stayed unmeasured, and whether item 4 stopped for the world (coordinator, 2026-12-05).
var _unmeasured_run := 0
var _clip_abort := false
## How many times one body is played at a seat when its play was unmeasured: the play and two more. A run policy, not a
## bound: an unmeasured body is never passed.
const CLIP_TRIES := 3
## Bodies running unmeasured after every play that stop item 4 for the world (fail fast, not the world's hour).
const UNMEASURED_ABORT := 3
## The processed frame of each play whose skeleton update the mutation drops (inside `SitDown`).
const SKIP_UPDATE_FRAME := 10
## What is drawn in the place being checked (its furnishings and place art), for the seated feet's floor.
var _drawn: Array = []
## Seated-feet rows not judged (the body beyond the IK's camera distance), never counted as passes.
var _feet_skips := 0
## Seated-feet rows of pairs `cut` because the body's legs do not reach the floor from the set the seat takes (D-s4-1),
## never passes.
var _feet_cuts := 0


static func requested() -> bool:
	return requested_of(SEAT_MODES) != ""


func _modes() -> Array:
	return SEAT_MODES


func _run(mode: String) -> void:
	match mode:
		"seat": await _seat_check()
		_: await super(mode)


func _seat_check() -> void:
	var bounds := SliceClipContact.new()
	if bounds.problem != "":
		_fails += 1
		print("FAIL: the seat checks have no bound: %s" % bounds.problem)
		return
	_seat_mm = bounds.seat_m * 1000.0
	print("== S33-f -- every sit point holds every body within %d mm of the drawn seat ==\n" % int(_seat_mm))
	var link := slice.link
	if link == null:
		print("FAIL: no --server= given")
		return
	var waited := 0.0
	while waited < 10.0 and (not link.client.is_seated() or link.here == "" or link._reconcile):
		await get_tree().process_frame
		waited += get_process_delta_time()
	if not link.client.is_seated():
		print("FAIL: not seated after 10 s")
		return
	await _hold(0.8)
	var rule := link.seating.rule
	print("depictions %d points from %s%s" % [rule.points.size(), rule.path,
		"" if rule.problem == "" else " (%s)" % rule.problem])
	if rule.points.is_empty():
		_fails += 1
		print("FAIL: the world has no sit-point depictions")
	var bodies := _bodies(link.cast)
	var done := {}
	var route: Array = SliceWorlds.current.viewpoints().get("probe_route", [])
	for step in route:
		var target := _place_of_entry(link.layout, _step_tags(step))
		if target == "":
			continue
		if target != link.here and not await _cross(link, target):
			_fails += 1
			print("FAIL: the server did not move the player into %s" % target)
			break
		if done.has(link.here):
			continue
		done[link.here] = true
		await _hold(1.0)
		await _place_rows(link, bodies)
	var unvisited := []
	for p in rule.points:
		if not p.has("_seen_in"):
			unvisited.append(p["point"])
	if not unvisited.is_empty():
		_fails += 1
		print("FAIL: points in no place the route reached: %s" % ", ".join(PackedStringArray(unvisited)))
	if _rows == 0:
		# a run that seated nobody proves nothing (a broken body script once printed a pass with no row)
		_fails += 1
		print("FAIL: no body was seated at any point")
	print("\nrows     %d" % _rows)
	print("skipped  %d places not drawn (never counted as passes)" % _skips)
	print("feet     %d seated-feet rows not judged, beyond the IK's camera distance (never counted as passes)" % _feet_skips)
	print("feet     %d seated-feet rows cut: the legs do not reach the floor from their set (never counted as passes)" % _feet_cuts)
	if _clips_cover() != "":
		print("clips    %d body runs (cover %s), %d points cut (never counted as passes)" % [_clip_runs,
			_clips_cover(), _clip_cut])
		if _clip_abort:
			print("clips    STOPPED: bodies running stayed unmeasured; the points after it were not judged (never counted as passes)")
		if _clip_runs == 0:
			_fails += 1
			print("FAIL: item 4 judged no clip")
	_seat_verdict()
	link.client.disconnect_from_world("probe done")
	await _hold(0.2)


## The gate's verdict: its summary line, and the mode's exit status (1 on any counted failure), so the status never
## rests on a `FAIL` line alone (red team R6 of the re-check of `0479b908`; `seat_bodies_check` drives it).
func _seat_verdict() -> int:
	print("%s" % ("all seat checks pass" if _fails == 0 else "%d SEAT CHECKS FAILED" % _fails))
	if _fails > 0:
		_exit_code = 1
	return _exit_code


## The bodies to seat: [[name, spec]] -- every character the cast binding names, and the town figure. A run wanting a
## subset says so (`--slice-seat-bodies=`, a partial run, never the gate); otherwise every named character is
## requested, and one with no buildable body (its files missing, or Git LFS pointers) FAILS by name: a gate that
## seated two of 22 bodies must not say all seat checks pass (CI lane's A/B, PR S34-f §15 session 14).
func _bodies(cast: SliceCast) -> Array:
	var only := _arg("--slice-seat-bodies=")
	var got := requested_bodies(cast, only.split(",", false))
	if only != "":
		# a local smoke run over some bodies only: said, so it is never read as the full gate
		print("FILTERED bodies to %s (a partial run, not the gate)" % only)
	for m: Array in got["missing"]:
		_fails += 1
		print("FAIL: %s has no body: %s; it was not judged (fetch the cast's files with `git lfs pull`)" % [m[0], m[1]])
	print("bodies   %s" % ", ".join(PackedStringArray((got["bodies"] as Array).map(func(b): return b[0]))))
	print("bodies   %d requested, %d not built (never counted as passes)" % [(got["bodies"] as Array).size()
		+ (got["missing"] as Array).size(), (got["missing"] as Array).size()])
	return got["bodies"]


## The bodies a run asks for: `only` (names; empty = every character `cast` names, and the town figure) split into
## {bodies: [[name, spec]], missing: [[name, why]]}. A requested character with no buildable body is missing, never
## dropped: the caller fails it.
static func requested_bodies(cast: SliceCast, only: PackedStringArray) -> Dictionary:
	var names := {}
	if cast != null:
		for look in cast.looks:
			names[String(cast.looks[look])] = true
		for e in cast.extras:
			names[String(e)] = true
		if cast.default_character != "":
			names[cast.default_character] = true
	var keys: Array = ["town-figure"]
	var rest := names.keys()
	rest.sort()
	keys.append_array(rest)
	var out := {"bodies": [], "missing": []}
	if not only.is_empty():
		for o: String in only:
			if not o in keys:
				(out["missing"] as Array).append([o, "not a character this pack names"])
		keys = keys.filter(func(k: String) -> bool: return k in only)
	for c: String in keys:
		if c == "town-figure":
			(out["bodies"] as Array).append([c, {}])
			continue
		var spec: Dictionary = cast.body_for(c)
		if spec.is_empty():
			(out["missing"] as Array).append([c, cast.why_no_body(c)])
		else:
			(out["bodies"] as Array).append([c, spec])
	return out


## Every row of the place the body now stands in (S34-f SD-34f-7). Where the place discloses `sit-points`, the list
## is the DISCLOSED points: one with no depiction fails, naming world, place and key (item 1). Elsewhere (no
## disclosure) the depiction file's points bound to the place, as S33-f did. A place whose furnishings the slice
## does not draw is `SKIP <place> not drawn`, never a pass (item 5).
func _place_rows(link: SliceLink, bodies: Array) -> void:
	var obs := link.client.latest
	var tags := MineWorldSitRule.tags_of(obs)
	var disclosed: Variant = MineWorldSitRule.disclosed_of(obs)
	var furnished := link.furnishings.nodes.get(link.here) as Node3D
	var keys: Array = []
	if typeof(disclosed) == TYPE_ARRAY:
		for d in disclosed:
			if typeof(d) == TYPE_DICTIONARY:
				keys.append(String(d.get("key", "")))
		print("place    %s discloses %d sit points" % [link.here, keys.size()])
	else:
		for p in link.seating.rule.points:
			if MineWorldSitRule.binds(p, tags):
				keys.append(String(p["point"]))
	if furnished == null and not keys.is_empty():
		print("SKIP %s not drawn (%d points)" % [link.here, keys.size()])
		_skips += 1
		for key: String in keys:
			_mark_seen(link, tags, key)
		return
	# what is drawn here: the place's furnishings and the place art the depiction file places (a street's own
	# benches are art, not furnishings: PR S34-f C6)
	var drawn: Array = [furnished]
	var current := SliceWorlds.current as SliceDataDepiction
	if current != null and current.models != null:
		for m: Dictionary in current.models.placed:
			drawn.append(m["root"])
	_drawn = drawn
	var points := _arg("--slice-seat-points=")
	for key: String in keys:
		# a comma list of key prefixes
		if points != "" and not Array(points.split(",")).any(func(p: String) -> bool: return key.begins_with(p)):
			_mark_seen(link, tags, key)
			print("FILTERED %s (a partial run, not the gate)" % key)
			continue
		var dep := link.seating.rule.depiction(tags, key)
		if dep.is_empty():
			_fails += 1
			print("FAIL: %s %s %s: disclosed, no depiction" % [SliceWorlds.key(), link.here, key])
			continue
		dep["_seen_in"] = link.here
		var pose := link.seating.pose_of(tags, disclosed, key)
		if pose.is_empty():
			_fails += 1
			print("FAIL: %s has no position" % key)
			continue
		var at := link.on_drawn_ground(link.to_scene(link.here, {"x": pose["pelvis"].x, "y": pose["pelvis"].y}))
		var height: float = pose["seat_height_m"]
		var yaw := MineWorldSpace.yaw_to_3d_radians({"yaw": pose["facing"]}) + PI
		if key == _shot_key():
			await _shot(key, bodies, at, yaw, height)
		var top := _drawn_seat(drawn, at, height)
		if top == INF:
			_fails += 1
			print("FAIL: %s: no drawn seat under the pelvis at %s (prop %s)" % [key, at, pose["prop"]])
			continue
		if not _over_seat(drawn, at, yaw, height, top, key):
			continue
		print("seat     %s: drawn seat %.3f m above the floor, depiction %.3f m" % [key, top - at.y, height])
		# the bodies are judged as a viewer near the seat sees them: from the review view's place (the foot grounding
		# stands down beyond `ik_distance_m` from the active camera, and the probe's own body may stand further off --
		# the platform's north bench is 20.4-21.6 m from its door, PR S34-f D-s6 fix (1))
		var view := _view_near(at, yaw)
		for b in bodies:
			await _row(key, b[0], b[1], at, yaw, height, top)
		await _clip_rows(key, String(dep.get("group", key.rsplit(".", true, 1)[0])), bodies, at, yaw, height, top, drawn,
			pose)
		_view_back(view)


## A camera at the review view of a seat (in front and to one side, as [method _shot] frames it), made current; with
## the camera it replaced, for [method _view_back].
func _view_near(at: Vector3, yaw: float) -> Array:
	var was := get_viewport().get_camera_3d()
	var fwd := Vector3(sin(yaw), 0.0, cos(yaw))
	var side := Vector3(fwd.z, 0.0, -fwd.x)
	var cam := Camera3D.new()
	slice.link.world_root.add_child(cam)
	cam.global_position = at + fwd * 2.6 + side * 1.4 + Vector3(0, 1.35, 0)
	cam.look_at(at + Vector3(0, 0.55, 0), Vector3.UP)
	cam.make_current()
	return [cam, was]


func _view_back(view: Array) -> void:
	if view[1] != null and is_instance_valid(view[1]):
		(view[1] as Camera3D).make_current()
	(view[0] as Camera3D).queue_free()


## Item 4, the no-clipping gate over the played clips (`SliceClipContact`), asked for by `--slice-seat-clips=<cover>`:
##   all     every body at every point not cut;
##   groups  every body at the first point of each group (PR S34-f §13's mitigation of its cost), and one body (the
##           last in the list: the cast's own looks sort before the town figure is placed first) at the group's others.
## A point the recorded slide cannot carry the body onto (`SliceSeating.slide_of` 0: the pelvis not behind its point,
## Q-S34f-1, or off its facing line beyond the takes' sideways travel, D-s6-2) is `CUT`: no clip plays there, and it
## is never counted as a pass. Rows: `clips    <point> with <body>: <n> samples, deepest <d> mm` or a FAIL per finding.
## An unmeasured play is played again ([method _clip_play]: `RETRY` rows); UNMEASURED_ABORT bodies running unmeasured
## stop item 4 for the world (`FAIL: item 4 stopped`). The planted mutation `--slice-seat-skip-update=<body,...|all>`
## drops one skeleton update of each play of those bodies: they must end unmeasured.
func _clip_rows(key: String, group: String, bodies: Array, at: Vector3, yaw: float, height: float, top: float,
		drawn: Array, pose: Dictionary) -> void:
	var cover := _clips_cover()
	if cover == "":
		return
	var depth := SliceSeating.slide_of(pose)
	if depth <= 0.0:
		_clip_cut += 1
		print("CUT      %s: the recorded slide cannot carry the body onto the seat (depth %.3f m behind the point, %.3f m to the side of its line, the takes' sideways travel %.3f m); no clip plays (Q-S34f-1, D-s6-2), not a pass" % [
			key, SliceSeating.depth_of(pose), SliceSeating.side_of(pose), SliceSeating.side_travel()])
		return
	var which: Array = bodies
	if cover == "groups" and _clip_groups.has(group):
		which = [bodies[bodies.size() - 1]]
	_clip_groups[group] = true
	if _clip_abort:
		print("SKIP     clips at %s: item 4 stopped, bodies running unmeasured (never counted as a pass)" % key)
		return
	var gate := SliceClipContact.new()
	var skipped := _arg("--slice-seat-skip-update=").split(",", false)
	for b: Array in which:
		# the mutation drops the update of a frame well inside the sitting-down clip
		gate.skip_update_at = SKIP_UPDATE_FRAME if skipped.has(String(b[0])) or skipped.has("all") else 0
		var began := Time.get_ticks_msec()
		var r := await _clip_play(gate, key, b, at, yaw, height, depth, top, drawn)
		# a run whose bodies stay unmeasured is stopped here, not after the world's hour (coordinator, 2026-12-05)
		_unmeasured_run = _unmeasured_run + 1 if r.get("unmeasured", false) else 0
		if _unmeasured_run >= UNMEASURED_ABORT:
			_fails += 1
			_clip_abort = true
			print("FAIL: item 4 stopped in %s at %s: %d bodies running stayed unmeasured after %d plays each (a processed frame produced no skeleton update); not a pass" % [
				SliceWorlds.key(), key, _unmeasured_run, CLIP_TRIES])
		if r.get("cut", false):
			_clip_cut += 1
			print("CUT      %s with %s: the seat is cut for this body (one-frame placement, §5.4); no clip plays, not a pass"
				% [key, b[0]])
			continue
		_clip_runs += 1
		var fails: Array = r["fails"]
		if fails.is_empty() and int(r["samples"]) > 0:
			# grazes within item.overlap.parts on the seat's front edge or backrest are seat contact (D-s6-1)
			var grazes: Dictionary = r.get("grazes", {})
			print("clips    %s with %s: %d samples against %d drawn triangles, the hips %.2f m at most from the pelvis point, the lowest seat vertex %+.1f mm from the drawn seat, %d vertex samples inside (the seat's contact; front edge %d, backrest %d), deepest %.1f mm (%.1f s)" % [
				key, b[0], r["samples"], r["triangles"], float(r.get("travel_m", 0.0)), float(r.get("seat_low_mm", INF)),
				r["inside"], int(grazes.get("the seat's front edge", 0)), int(grazes.get("the backrest", 0)), r["worst_mm"],
				(Time.get_ticks_msec() - began) / 1000.0])
			continue
		_fails += 1
		if fails.is_empty():
			print("FAIL: %s with %s: no sample judged" % [key, b[0]])
		# the deepest finding of each kind names world, key, body, clip, frame and what was met; then the count
		var deepest: Dictionary = r["deepest"]
		for kind: String in deepest:
			print("FAIL: clips deepest %s: %s" % [kind, deepest[kind][1]])
		for f in fails.filter(func(x: String) -> bool: return deepest.values().all(func(d: Array) -> bool: return d[1] != x)).slice(0, 2):
			print("FAIL: clips %s" % f)
		print("FAIL: clips %d findings in all for %s with %s (%d samples)" % [fails.size(), key, b[0], r["samples"]])
		if _clip_abort:
			break


## One body's play at a seat for item 4 (`SliceClipContact.judge`); an unmeasured play is played again on a new body,
## CLIP_TRIES plays in all, each retry said. The last play's result is returned: still `unmeasured` (never a pass) when
## every play was.
func _clip_play(gate: SliceClipContact, key: String, b: Array, at: Vector3, yaw: float, height: float, depth: float,
		top: float, drawn: Array) -> Dictionary:
	var label := "%s %s %s" % [SliceWorlds.key(), key, b[0]]
	var r := {}
	for attempt in CLIP_TRIES:
		var rng := RandomNumberGenerator.new()
		rng.seed = hash(b[0])
		var n := NPC.make_body(rng, NPC.Pose.STAND, 1.72, b[1])
		slice.link.world_root.add_child(n)
		n.global_position = at
		n.rotation.y = yaw
		r = await gate.judge(self, n, at, at.y, height, depth, top, drawn, label)
		n.queue_free()
		await get_tree().process_frame
		if not r.get("unmeasured", false):
			return r
		if attempt + 1 < CLIP_TRIES:
			var of: Array = r.get("updated_of", [0, 0])
			print("RETRY    %s with %s: play %d of %d unmeasured (%d of %d processed frames updated); played again" % [
				key, b[0], attempt + 1, CLIP_TRIES, of[0], of[1]])
	return r


static func _clips_cover() -> String:
	return _arg("--slice-seat-clips=")


## The value of the user argument `prefix<value>`, or "".
static func _arg(prefix: String) -> String:
	for a in OS.get_cmdline_user_args():
		if a.begins_with(prefix):
			return a.trim_prefix(prefix)
	return ""


## Evidence stills (`--slice-seat-shot-key=<point> --slice-seat-shot-dir=<dir>`, PR S34-f C6): the point's
## seat with a cast body seated on it, photographed from in front and to one side, before any gate judges it,
## so the same still is taken over any art. "" when not asked.
static func _shot_key() -> String:
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--slice-seat-shot-key="):
			return a.trim_prefix("--slice-seat-shot-key=")
	return ""


func _shot(key: String, bodies: Array, at: Vector3, yaw: float, height: float) -> void:
	var dir := ""
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--slice-seat-shot-dir="):
			dir = a.trim_prefix("--slice-seat-shot-dir=")
	if dir == "" or bodies.is_empty():
		return
	var b: Array = bodies[bodies.size() - 1]
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(b[0])
	var n := NPC.make_body(rng, NPC.Pose.STAND, 1.72, b[1])
	slice.link.world_root.add_child(n)
	n.global_position = at
	n.rotation.y = yaw
	await n.body.sit_on(height)
	await n.body.seat_settled_pose()
	var fwd := Vector3(sin(yaw), 0.0, cos(yaw))
	var side := Vector3(fwd.z, 0.0, -fwd.x)
	var cam := Camera3D.new()
	cam.fov = 50.0
	slice.link.world_root.add_child(cam)
	var was := get_viewport().get_camera_3d()
	DirAccess.make_dir_recursive_absolute(dir)
	# the review view (in front and to one side), then an orthographic view from the side, level, 1.2 m tall from the
	# floor up: the floor is a line across it and the soles stand on that line or above it, whatever the lighting or the
	# perspective (a run at `--render-cost=low` draws no shadows, and a still from above reads a foot as floating)
	var views: Array = [["", at + fwd * 2.6 + side * 1.4 + Vector3(0, 1.35, 0), at + Vector3(0, 0.55, 0)],
			["-side", at + side * 3.0 + Vector3(0, 0.55, 0), at + Vector3(0, 0.55, 0)]]
	# `--slice-seat-shot-wide`: also the place round the seat, three-quarter from above (the same framing as the
	# review view, four times as far), for a still of the ground and furniture round a seat
	if OS.get_cmdline_user_args().has("--slice-seat-shot-wide"):
		views.append(["-wide", at + fwd * 10.4 + side * 5.6 + Vector3(0, 5.4, 0), at + Vector3(0, 0.55, 0)])
	for view: Array in views:
		cam.projection = Camera3D.PROJECTION_ORTHOGONAL if view[0] == "-side" else Camera3D.PROJECTION_PERSPECTIVE
		cam.size = 1.2
		# the side view sees only a slab 0.25 m either side of the body (the bench's standards and the street between
		# would hide the feet)
		cam.near = 2.75 if view[0] == "-side" else 0.05
		cam.far = 3.25 if view[0] == "-side" else 4000.0
		cam.global_position = view[1]
		cam.look_at(view[2], Vector3.UP)
		cam.make_current()
		await _hold(0.6)
		await RenderingServer.frame_post_draw
		var path := dir.path_join("%s-%s%s.png" % [SliceWorlds.key(), key, view[0]])
		get_viewport().get_texture().get_image().save_png(path)
		print("SHOT     %s with %s: %s" % [key, b[0], path])
	var feet := await _feet_on_drawn_floor(n, _drawn)
	print("SHOT     feet over the drawn floor (m) L %s R %s (%s)" % [feet["left"], feet["right"], n.body.ik_state()])
	if was != null:
		was.make_current()
	cam.queue_free()
	n.queue_free()
	await get_tree().process_frame


## The depiction point bound to `key` in this place, marked as reached.
func _mark_seen(link: SliceLink, tags: PackedStringArray, key: String) -> void:
	var dep := link.seating.rule.depiction(tags, key)
	if not dep.is_empty():
		dep["_seen_in"] = link.here


## Item 2: the pelvis lies over the drawn seat with margin -- rays down at the pelvis and MARGIN_M either way along
## the facing all meet a drawn surface within `_seat_mm` of the pelvis ray's. A depiction 0.20 m off (X-S34-6) puts one
## ray off the seat or onto the table.
func _over_seat(drawn: Array, at: Vector3, yaw: float, height: float, top: float, key: String) -> bool:
	var fwd := Vector3(sin(yaw), 0.0, cos(yaw))
	for s: float in [-MARGIN_M, MARGIN_M]:
		var y := _drawn_seat(drawn, at + fwd * s, height)
		if y == INF or absf(y - top) > _seat_mm / 1000.0:
			_fails += 1
			print("FAIL: %s: the pelvis is not over the drawn seat with margin: %+.0f mm along the facing meets %s"
				% [key, s * 1000.0, "no seat" if y == INF else "%.3f m (pelvis ray %.3f m)" % [y - at.y, top - at.y]])
			return false
	return true


## One body seated at one point, measured.
func _row(point: String, name: String, spec: Dictionary, at: Vector3, yaw: float, height: float,
		top: float) -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(name)
	var n := NPC.make_body(rng, NPC.Pose.STAND, 1.72, spec)
	slice.link.world_root.add_child(n)
	n.global_position = at
	n.rotation.y = yaw
	await n.body.sit_on(height)
	# read once the seated pose has settled (the foot grounding's IK ramps in and lifts the thighs, PR S34-f §15)
	await n.body.seat_settled_pose()
	# and at the seated loop's start, so every run mode reads the same instant of the loop (red team F2, session 14)
	var phased := await n.body.seat_loop_start()
	if n.body.seat_unreached(height):
		# drawn seated in one frame (D-s4-1): the legs do not reach the floor from the set the seat takes (decision 2 of
		# 2026-12-01); contact still judged below
		print("CUT      %s with %s: on a %.4f m seat the legs do not reach the floor from its set, %s (reach chair %.4f m, stool %.4f m; one-frame placement)" % [
			point, name, height, n.body.seat.set_for_surface(height), n.body.seat_reach("chair"), n.body.seat_reach("stool")])
	elif n.body.seat_cut(height):
		# drawn seated in one frame (PR S34-f §5.4): its contact is still judged below; no clip plays
		print("CUT      %s with %s: on a %.3f m seat the clips bend the hip to %.1f deg (one-frame placement)" % [
			point, name, height, n.body.seat_flexion(height)])
	var low := SeatContact.lowest(n.body)
	_rows += 1
	if not n.body.contact_measured():
		# a body whose skin did not read back whole has no sole and no contact (`SkinArrays`): named, never judged
		_fails += 1
		print("FAIL: %s with %s: its skin did not read back whole; the body is unmeasured" % [point, name])
	elif low == INF:
		_fails += 1
		print("FAIL: %s with %s: no seat vertex measured" % [point, name])
	else:
		var err := (low - top) * 1000.0
		var ok := absf(err) <= _seat_mm
		if not ok:
			_fails += 1
		print("%s %s with %s: contact %.3f m, drawn seat %.3f m, %+.1f mm (%s, %s)" % ["ok      " if ok else "FAIL:",
			point, name, low - at.y, top - at.y, err, n.body.ik_state(),
			"at the seated loop's start" if phased else "the loop did not wrap: read after the settle"])
		await _feet_row(point, name, n, height)
	n.queue_free()
	await get_tree().process_frame


## The seated feet's row (S34-f, 2026-11-30): seated on a take whose performer rests the feet on the floor (both,
## `Human.SIT_FEET_ON_FLOOR`), each foot rests on the floor under it -- the floor's collider, else the floor as drawn --
## no higher than `floor.float.planted` over it, no deeper than `floor.sink.foot` into it (both from
## `contact_tolerances.json`, read by `SliceClipContact`; none here). A foot with no floor under it fails. A body
## beyond the IK's camera distance is `SKIP`ped and counted, never passed; a pair `cut` because the legs do not reach
## the floor from the set the seat takes (D-s4-1, `Human.seat_unreached`) is `CUT` and counted, never passed.
func _feet_row(point: String, name: String, n: NPC, height: float) -> void:
	var bounds := SliceClipContact.new()
	if bounds.problem != "":
		_fails += 1
		print("FAIL: %s with %s: seated feet unjudged: %s" % [point, name, bounds.problem])
		return
	if not n.body.feet_near():
		# beyond the IK's camera distance (`ik_distance_m`, where a planted float is under half a pixel by its own
		# reason) the feet are not grounded and not judged: said, and counted, never a pass
		_feet_skips += 1
		print("SKIP     %s with %s: seated feet not judged (%s)" % [point, name, n.body.ik_state()])
		return
	if n.body.seat_unreached(height):
		_feet_cuts += 1
		print("CUT      %s with %s: seated feet not judged (the legs do not reach the floor from its set)" % [point, name])
		return
	if not bool(Human.SIT_FEET_ON_FLOOR.get(n.body.seat_set(), false)):
		# the high-stool take rests the feet on the stool's footrest, not on the floor: not judged against it, said
		_feet_skips += 1
		print("SKIP     %s with %s: seated feet not judged (the %s take rests them off the floor)" % [point, name,
			n.body.seat_set()])
		return
	var feet := await _feet_on_drawn_floor(n, _drawn)
	var bad := []
	var parts := []
	for side: String in ["left", "right"]:
		var f: Dictionary = feet[side]
		# the floor: the collider the feet's rays meet (the walkable floor, `LAYER_WORLD`), else the floor as drawn there
		# (a furnishing's low rail -- a chair's stretcher at 0.19 m -- is drawn under a foot too, and is not the floor)
		var drawn_y: float = f["drawn"]
		var floor_y: float = float(f["collider"]) if float(f["collider"]) < INF else drawn_y
		var gap: float = float(f["low"]) - floor_y if floor_y < INF else INF
		parts.append("%s %s (drawn floor %s, collider %s)" % [side[0].to_upper(),
			"no floor under it" if gap == INF else "%+.1f mm" % (gap * 1000.0),
			"-" if drawn_y == INF else "%+.0f mm" % (drawn_y * 1000.0),
			"-" if float(f["collider"]) == INF else "%+.0f mm" % (float(f["collider"]) * 1000.0)])
		if gap == INF or gap > bounds.float_m or gap < -bounds.sink_m:
			bad.append(side)
	if not bad.is_empty():
		_fails += 1
	print("%s %s with %s: seated feet over the floor %s (floor.float.planted %.0f mm, floor.sink.foot %.0f mm)" % [
		"ok      " if bad.is_empty() else "FAIL:", point, name, ", ".join(PackedStringArray(parts)),
		bounds.float_m * 1000.0, bounds.sink_m * 1000.0])


## Each foot of a seated body against the floor drawn under it (S34-f, the seated feet): per side, the foot's lowest
## support point (`GroundContact`'s, the cast pipeline's step-26 G-4 measure, read inside the skeleton's update, after
## every modifier, `low`) and, under it, the highest drawn floor triangle (the place's furnishings and place art, lower
## than LOWEST_SEAT over the body's floor; `drawn`) and the collider the IK's rays meet (`Build.LAYER_WORLD`;
## `collider`), both printed on the row. Each in metres over the body's floor (its node's height); INF for none.
func _feet_on_drawn_floor(n: NPC, drawn: Array) -> Dictionary:
	var h := n.body
	await h.skeleton.skeleton_updated
	var by: Dictionary = h._ground.points_by_side() if h._ground != null else {}
	var to_world := h.global_transform
	var floor_y := n.global_position.y
	var space := h.get_world_3d().direct_space_state
	var out := {}
	for side: String in ["left", "right"]:
		var pts: PackedVector3Array = by.get(side, PackedVector3Array())
		if pts.is_empty():
			out[side] = {"low": INF, "collider": INF, "drawn": INF}
			continue
		var low := pts[0]
		for p in pts:
			if p.y < low.y:
				low = p
		var w := to_world * low
		var ground := _drawn_floor(drawn, w, floor_y)
		var q := PhysicsRayQueryParameters3D.create(Vector3(w.x, floor_y + LOWEST_SEAT, w.z),
			Vector3(w.x, floor_y - LOWEST_SEAT, w.z), Build.LAYER_WORLD)
		var hit := space.intersect_ray(q)
		out[side] = {"low": w.y - floor_y,
			"collider": (hit["position"] as Vector3).y - floor_y if not hit.is_empty() else INF,
			"drawn": ground - floor_y if ground < INF else INF}
	return out


## The highest drawn triangle straight under `p`'s plan position lower than LOWEST_SEAT over `floor_y` (world y), INF
## for none: the floor as drawn there.
static func _drawn_floor(drawn: Array, p: Vector3, floor_y: float) -> float:
	var best := -INF
	var from := Vector3(p.x, floor_y + LOWEST_SEAT, p.z)
	for root: Variant in drawn:
		if not (root is Node3D) or not is_instance_valid(root):
			continue
		for mi: MeshInstance3D in (root as Node3D).find_children("*", "MeshInstance3D", true, false):
			if mi.mesh == null or not mi.is_visible_in_tree():
				continue
			var box := mi.global_transform * mi.get_aabb()
			if p.x < box.position.x or p.x > box.end.x or p.z < box.position.z or p.z > box.end.z:
				continue
			if box.position.y > floor_y + LOWEST_SEAT:
				continue
			var faces := mi.mesh.get_faces()
			var xf := mi.global_transform
			for k in range(0, faces.size(), 3):
				var hit: Variant = Geometry3D.ray_intersects_triangle(from, Vector3.DOWN, xf * faces[k],
					xf * faces[k + 1], xf * faces[k + 2])
				if hit == null:
					hit = Geometry3D.ray_intersects_triangle(from, Vector3.DOWN, xf * faces[k], xf * faces[k + 2],
						xf * faces[k + 1])
				if hit != null:
					best = maxf(best, (hit as Vector3).y)
	return best if best > -INF else INF


## The drawn seat's height (world y) under `at`: the highest triangle of the drawn furnishings and place art
## (`drawn`, root nodes) a vertical ray at `at` meets between LOWEST_SEAT and `height` + WINDOW above the floor;
## INF for none. A mesh whose bounds the ray misses is not read.
static func _drawn_seat(drawn: Array, at: Vector3, height: float) -> float:
	var best := INF
	var from := Vector3(at.x, at.y + height + WINDOW, at.z)
	var meshes: Array = []
	for root: Variant in drawn:
		if root is Node3D and is_instance_valid(root):
			meshes.append_array((root as Node3D).find_children("*", "MeshInstance3D", true, false))
	for mi: MeshInstance3D in meshes:
		if mi.mesh == null or not mi.is_visible_in_tree():
			continue
		var box := mi.global_transform * mi.get_aabb()
		if at.x < box.position.x or at.x > box.end.x or at.z < box.position.z or at.z > box.end.z:
			continue
		var faces := mi.mesh.get_faces()
		var xf := mi.global_transform
		for k in range(0, faces.size(), 3):
			var hit: Variant = Geometry3D.ray_intersects_triangle(from, Vector3.DOWN, xf * faces[k],
				xf * faces[k + 1], xf * faces[k + 2])
			if hit == null:
				continue
			var y := (hit as Vector3).y
			if y - at.y < LOWEST_SEAT:
				continue
			if best == INF or y > best:
				best = y
	return best
