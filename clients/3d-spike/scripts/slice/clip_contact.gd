## The no-clipping gate over the played clips (PR S34-f SD-34f-7 item 4; I-34f-3).
##
## One body plays the recorded sitting-down clip, the seated loop and the getting-up clip at one seat with the fit
## of SD-34f-2 applied, exactly as a drawn person does (`Human.sit_on(height, true, depth)`, then
## `Human.stand(true, depth)`). While it plays, the skeleton's pose is recorded on every update (cheap); afterwards
## the pose is taken every 1/SAMPLE_HZ s of play time and every skinned vertex is placed on the CPU as the GPU does
## (Σ w · pose(bone) · bind, `SeatContact`'s skinning, `SkinArrays`' checked read-back), then judged against the
## drawn triangles near the seat (the place's furnishings and place art):
##
##   - inside a drawn solid (the first drawn triangle straight above the vertex faces up, so it is seen from behind:
##     `_inside`) and deeper than
##     `item.overlap.parts` (the distance to the nearest drawn triangle, searched within DEPTH_SEARCH_M; deeper is
##     reported as "beyond" it) fails, naming the bone, the clip, the frame and the furnishing met -- unless the
##     triangle above it is the seat surface under the pelvis (horizontal, within `seat_m` of the drawn seat) and
##     the vertex belongs to the hips or a thigh: that contact is the seat's, judged by G-13;
##   - a foot whose support points (`GroundContact`, the cast pipeline's step-26 G-4 measure, as C3's clip gate reads
##     them) sink below the floor by more than `floor.sink.foot` fails, naming the side; any other part below the
##     floor by more than that fails, naming the bone.
##
## The floor's own triangles (any drawn triangle wholly lower than LOWEST_SEAT over the floor that does not look down:
## cobbles, a kerb) and
## what hangs beyond AROUND_M over it (open awnings and leaf cards) are left out of the solids; the floor is judged by
## its own bound.
##
## The pose is recorded in the skeleton's update of each processed frame (`Skeleton3D.skeleton_updated`, Godot 4.7:
## "emitted when the final pose has been calculated will be applied to the skin ... all SkeletonModifier3D processing is
## complete"; `skeleton_3d.cpp` emits it after `_process_modifiers()` and before the skins are set from the same global
## poses, then restores the unmodified ones): the bones as the skin is drawn from them, the foot IK included, and the
## node's transform after the frame's scripts (the fit moves it in `_process`, before the deferred update). No drawn
## frame is needed, so the gate runs headless (PR S34-f §15 session 14: a window macOS stopped drawing left item 4
## unmeasured). Every processed frame must have produced an update, or the play is unmeasured. Both bounds are read from `tools/character_pipeline/contact_tolerances.json`; none is
## written here. The drawn triangles are binned on a plan grid of CELL_M, so each vertical ray and each depth
## search reads only the triangles near it; the rays are exact (Geometry3D), with no physics body involved.
class_name SliceClipContact
extends RefCounted

## The design's sampling rate (SD-34f-7 item 4).
const SAMPLE_HZ := 30.0
## How long the seated loop plays between the two clips, seconds: one pass of the judged frames, not a bound.
const IDLE_S := 1.0
## How far around the seat drawn triangles are taken, metres: the clips' reach (a body's height) plus the slide.
const AROUND_M := 2.0
## A drawn surface wholly lower than this above the floor is the floor (cobbles, a kerb, a manhole) unless it is an
## underside, not a solid to
## clip: the seat probe's LOWEST_SEAT, its own line between a floor and a seat. The floor is judged by its own bound.
const LOWEST_SEAT := SliceProbeSeat.LOWEST_SEAT
## The repository's tolerance file, from the Godot project (`clients/3d-spike`).
const TOLERANCES := "../../tools/character_pipeline/contact_tolerances.json"
## The plan grid the drawn triangles are binned on, metres: a few centimetres, a slat's width.
const CELL_M := 0.05
## How far the depth search looks for the nearest drawn triangle, metres (a finding deeper is "beyond" this).
const DEPTH_SEARCH_M := 0.25
## A second look up this far beside a point: a single line can slip through the seam between two faces and then sees the
## far side of a table's top from below. What is truly inside, by more than the least depth that counts, is inside there too.
const BESIDE := Vector3(0.0008, 0.0, 0.0006)
const FOOT_BONES := ["LeftFoot", "RightFoot", "LeftToes", "RightToes"]

var overlap_m := -1.0
var sink_m := -1.0
## How far a planted foot may float over the floor (`floor.float.planted`): the seat probe's seated-feet row.
var float_m := -1.0
var problem := ""
## G-13's bound (S26 §6.1), the sit gate's `sit_joint_ranges.json` `seat_contact` (`JointAngles.seat_contact_m`; one
## source, PR S34-f §15 session 14, R2): what "the seat surface" means in height, here and in the seat probe.
var seat_m := -1.0
## A planted mutation (`--slice-seat-skip-update=`): the skeleton update of this processed frame of the play (counted
## from 1) is not recorded, as if the frame had produced none; the play must end unmeasured. 0: none skipped.
var skip_update_at := 0


func _init() -> void:
	var path := ProjectSettings.globalize_path("res://").path_join(TOLERANCES).simplify_path()
	var text := FileAccess.get_file_as_string(path)
	var data: Variant = JSON.parse_string(text) if text != "" else null
	if typeof(data) != TYPE_DICTIONARY or typeof(data.get("regions")) != TYPE_DICTIONARY:
		problem = "no tolerance file at %s" % path
		return
	var regions: Dictionary = data["regions"]
	for pair in [["item.overlap.parts", "overlap_m"], ["floor.sink.foot", "sink_m"], ["floor.float.planted", "float_m"]]:
		var r: Variant = regions.get(pair[0])
		if typeof(r) != TYPE_DICTIONARY or not r.has("bound_mm"):
			problem = "no region %s in %s" % [pair[0], path]
			return
		set(pair[1], float(r["bound_mm"]) / 1000.0)
	seat_m = JointAngles.seat_contact_m()
	if seat_m <= 0.0:
		problem = "no seat_contact in %s" % JointAngles.RANGES


## Plays the three clips on `n` (already in the tree, standing at the pelvis point `at`, turned to `yaw`) onto a
## seat `height` above the floor `floor_y`, with the take's path scaled to `depth`; `seat_top` is the drawn seat's
## height (world y); `drawn` the root nodes whose meshes are the drawn solids; `names` maps a drawn mesh to the
## furnishing or asset it belongs to. Returns {samples, worst_mm, fails: [text]}.
func judge(probe: Node, n: NPC, at: Vector3, floor_y: float, height: float, depth: float, seat_top: float,
		drawn: Array, label: String) -> Dictionary:
	# `deepest`: the deepest finding of each kind, so the run names it whatever the order ({kind: [mm, text]})
	# `triangles`: how many drawn triangles were judged against; `inside`: vertex samples found inside them (the seat's
	# own contact included), so a run that judged nothing near the body says so
	var out := {"samples": 0, "worst_mm": 0.0, "fails": [], "deepest": {}, "triangles": 0, "inside": 0}
	if problem != "":
		out["fails"].append(problem)
		return out
	var h := n.body
	var sk := h.skeleton
	var poses: Array = []   # [time, skeleton global transform, [bone global poses]]
	var clock := {"t": 0.0, "clip": "SitDown"}
	# The bones as drawn are read inside the skeleton's update: outside it a skeleton's poses are the animation's,
	# before its modifiers (`GroundContact`, the foot IK) -- Godot restores them after `skeleton_updated`, and the skin
	# is drawn from the modified ones (session 3's feet "147 mm below the floor" read them outside). The node's
	# transform is read there too: the frame's fit has moved it in `_process`, before the deferred update. One pose per
	# processed frame (`updated`: the frames that produced one); a second update in the same frame replaces the first.
	var updated := {}
	var on_update := func() -> void:
		var frame := int(clock.get("frames", 0))
		if frame == skip_update_at:
			return
		var bones: Array[Transform3D] = []
		for b in sk.get_bone_count():
			bones.append(sk.get_bone_global_pose(b))
		# the feet against the floor by the cast pipeline's own measure (step-26 G-4, `GroundContact`'s support points,
		# as the clips' gate C3 reads them): metres above the body's floor, per side
		var low: Dictionary = h._ground.lowest_by_side() if h._ground != null else {}
		var pose := [clock["t"], clock["clip"], sk.global_transform, bones, low]
		if updated.has(frame):
			poses[-1] = pose
		else:
			poses.append(pose)
		updated[frame] = true
	var ticker := func(dt: float) -> void:
		clock["t"] = float(clock["t"]) + dt
		clock["frames"] = int(clock.get("frames", 0)) + 1
	var done := {"down": false, "up": false}
	# at the end of the getting-up clip the body comes back onto its node, and the drawer moves the node to where the
	# body stood, in the same call (`SliceFigures._on_settled`, the player's `adopt_server_position`), so no frame is
	# drawn between. The gate does the same: without it the frames after the clip judged a body standing at the pelvis
	# point, its shins through the seat's slab (session 11: the "calves into the front edge" at the end of `StandUp`,
	# exactly half each slab's thickness deep, on the last one or two frames)
	var settled := func(phase: String, offset: Vector3) -> void:
		done[phase] = true
		if phase == "up":
			n.global_position += offset
	h.seat_settled.connect(settled)
	# the poses are recorded from the first frame of the clip on: the measurements `sit_on` makes first play the clips
	# hidden on this body, and are not the drawn motion
	await h.sit_on(height, true, depth)
	sk.skeleton_updated.connect(on_update)
	if h.seat_cut(height):
		# a cut pair (the hip past its range, or legs that reach no floor; §5.4) is drawn in one frame: no clip plays,
		# so there is nothing to judge; reported `cut`, never a pass and never a miss
		out["cut"] = true
		_disconnect(sk, h, settled, on_update)
		return out
	var waited := 0.0
	while not done["down"] and waited < 20.0:
		await probe.get_tree().process_frame
		ticker.call(probe.get_process_delta_time())
		waited += probe.get_process_delta_time()
	clock["clip"] = "SitIdle"
	var idle := 0.0
	while idle < IDLE_S:
		await probe.get_tree().process_frame
		ticker.call(probe.get_process_delta_time())
		idle += probe.get_process_delta_time()
	clock["clip"] = "StandUp"
	h.stand(true, depth)
	waited = 0.0
	while not done["up"] and waited < 20.0:
		await probe.get_tree().process_frame
		ticker.call(probe.get_process_delta_time())
		waited += probe.get_process_delta_time()
	_disconnect(sk, h, settled, on_update)
	if not done["down"] or not done["up"]:
		out["fails"].append("%s: a clip did not end within 20 s (down %s, up %s)" % [label, done["down"], done["up"]])
	# every processed frame of the play must have produced a skeleton update, or the run judged a pose short of what was
	# drawn: fail closed. Frames 1 .. ticked - 1 (the play's own frames; the last one's update comes after the play is
	# read, the frame before the first is `sit_on`'s).
	var ticked := int(clock.get("frames", 0))
	var missing := 0
	for f in range(1, ticked):
		if not updated.has(f):
			missing += 1
	if missing > 0 or ticked < 2:
		out["unmeasured"] = true
		out["updated_of"] = [ticked - 1 - missing, ticked - 1]
		out["fails"].append("%s: %d of %d processed frames produced a skeleton update; unmeasured, not a pass" % [
			label, ticked - 1 - missing, ticked - 1])
	var solid := _solids(drawn, at, floor_y)
	# the seat's own surfaces are named by where they stand from the pelvis point along the body's facing (D-s6-1)
	var facing := n.global_transform.basis.z
	solid["at"] = at
	solid["fwd"] = Vector3(facing.x, 0.0, facing.z).normalized()
	out["triangles"] = (solid["faces"] as PackedVector3Array).size() / 3
	var hips := sk.find_bone("Hips")
	var skin := _skin_data(h)
	if skin.has("unreadable"):
		out["fails"].append("%s: its skin did not read back whole; unmeasured" % label)
		return out
	var next := 0.0
	var frame := {}
	for p: Array in poses:
		var t: float = p[0]
		if t + 1e-6 < next:
			continue
		next = t + 1.0 / SAMPLE_HZ
		var clip: String = p[1]
		frame[clip] = int(frame.get(clip, -1)) + 1
		out["samples"] = int(out["samples"]) + 1
		# how far the hips travel from the pelvis point along the floor (the slide the take's path scales)
		var hips_w: Vector3 = (p[2] as Transform3D) * ((p[3] as Array)[hips] as Transform3D).origin
		out["travel_m"] = maxf(float(out.get("travel_m", 0.0)), Vector2(hips_w.x - at.x, hips_w.z - at.z).length())
		var where := "%s %s frame %d" % [label, clip, frame[clip]]
		for side: String in (p[4] as Dictionary):
			var sunk := -float(p[4][side])
			if sunk > sink_m and sunk < INF:
				_find(out, "feet below the floor", sunk * 1000.0, "%s: the %s foot %.1f mm below the floor (floor.sink.foot %.0f mm)" % [
					where, side, sunk * 1000.0, sink_m * 1000.0])
		_judge_pose(solid, skin, p[2], p[3], floor_y, seat_top, where, out)
	return out


## The body `n` as it is drawn now, at rest, against the triangles of `drawn`: what [method judge] asks of every frame of
## a clip, for a body that took its seat in one frame. `at`, `seat_top`, `drawn` and the answer are as there.
func judge_at_rest(n: NPC, at: Vector3, floor_y: float, seat_top: float, drawn: Array, label: String) -> Dictionary:
	return await judge_against(n, solids(drawn, at, floor_y), at, floor_y, seat_top, label)


## What is drawn round `at`, for [method judge_against]; taken once for all the bodies that are judged there. `others`:
## owner's name -> the triangles of something that is not in the tree as drawn (a neighbour's skin), three points each,
## clockwise seen from outside. `furniture`: those of `drawn` of which nothing is floor, however low: a table's flat foot.
func solids(drawn: Array, at: Vector3, floor_y: float, others := {}, furniture := []) -> Dictionary:
	return _solids(drawn, at, floor_y, others, furniture)


## [method judge_at_rest] against `solid` ([method solids]). `parts` in the answer: bone -> { owner -> how deep the part is
## inside it, mm }, for everything found inside but the seat's own contact, the allowed graze included. Hips and thighs
## rest on the drawn seat only: inside one of the `others` they count like any part.
func judge_against(n: NPC, solid: Dictionary, at: Vector3, floor_y: float, seat_top: float, label: String) -> Dictionary:
	var out := {"worst_mm": 0.0, "fails": [], "deepest": {}, "triangles": 0, "inside": 0, "parts": {}}
	var sk := n.body.skeleton
	var skin := _skin_data(n.body)
	out["triangles"] = (solid["faces"] as PackedVector3Array).size() / 3
	if problem != "" or skin.has("unreadable") or out["triangles"] == 0:
		out["fails"].append("%s: unmeasured: %s" % [label, problem if problem != "" else
			"its skin did not read back whole" if skin.has("unreadable") else "nothing is drawn there"])
		return out
	solid["at"] = at
	solid["fwd"] = n.global_transform.basis.z
	# the bones as drawn, after every modifier: read inside the skeleton's update
	await sk.skeleton_updated
	_judge_pose(solid, skin, sk.global_transform, range(sk.get_bone_count()).map(sk.get_bone_global_pose), floor_y,
		seat_top, label, out)
	return out


func _disconnect(sk: Skeleton3D, h: Human, settled: Callable, on_update: Callable) -> void:
	if sk.skeleton_updated.is_connected(on_update):
		sk.skeleton_updated.disconnect(on_update)
	if h.seat_settled.is_connected(settled):
		h.seat_settled.disconnect(settled)


## The drawn triangles near the seat, the floor's left out, with each triangle's owner (the drawn node's name),
## binned by plan cell; after them, from triangle `others_from` on, those of `others`.
func _solids(drawn: Array, at: Vector3, floor_y: float, others := {}, furniture := []) -> Dictionary:
	# up to AROUND_M over the floor: what hangs higher (an awning, a canopy's leaf cards) is open and out of a seated
	# body's reach, and a sheet that faces up over a body would make everything below it "inside"
	var near := AABB(Vector3(at.x - AROUND_M, floor_y - 0.5, at.z - AROUND_M), Vector3(AROUND_M * 2.0, AROUND_M + 0.5,
		AROUND_M * 2.0))
	var faces := PackedVector3Array()
	var owner: Array[String] = []
	for root: Variant in drawn:
		if not (root is Node3D) or not is_instance_valid(root):
			continue
		var meshes := (root as Node3D).find_children("*", "MeshInstance3D", true, false)
		if root is MeshInstance3D:
			meshes.append(root)
		for mi: MeshInstance3D in meshes:
			if mi.mesh == null or not mi.is_visible_in_tree():
				continue
			var xf := mi.global_transform
			if not (xf * mi.get_aabb()).intersects(near):
				continue
			var f := mi.mesh.get_faces()
			var name := _owner_name(mi, root as Node3D)
			for k in range(0, f.size(), 3):
				var a := xf * f[k]
				var b := xf * f[k + 1]
				var c := xf * f[k + 2]
				if not near.intersects(AABB(a, Vector3.ZERO).expand(b).expand(c)):
					continue
				var nrm := (b - a).cross(c - a)
				if nrm.length_squared() < 1e-14:
					continue
				var top := maxf(a.y, maxf(b.y, c.y))
				if minf(a.y, minf(b.y, c.y)) > floor_y + AROUND_M:
					continue
				# the floor: judged by its own bound. A low face that looks down (nrm: counter-clockwise, so up) is the
				# underside of something, a table's shelf: without it whoever's feet are under the shelf would be inside
				if top - floor_y < LOWEST_SEAT and nrm.y <= 0.0 and not root in furniture:
					continue
				faces.append_array([a, b, c])
				owner.append(name)
	var others_from := owner.size()
	for name: String in others:
		faces.append_array(others[name])
		for k in (others[name] as PackedVector3Array).size() / 3:
			owner.append(name)
	var box := AABB(Vector3.INF, Vector3.ZERO) if faces.is_empty() else AABB(faces[0], Vector3.ZERO)
	for f in faces:
		box = box.expand(f)
	var grid := {}
	for k in range(0, faces.size(), 3):
		var lo := Vector2(minf(faces[k].x, minf(faces[k + 1].x, faces[k + 2].x)),
			minf(faces[k].z, minf(faces[k + 1].z, faces[k + 2].z)))
		var hi := Vector2(maxf(faces[k].x, maxf(faces[k + 1].x, faces[k + 2].x)),
			maxf(faces[k].z, maxf(faces[k + 1].z, faces[k + 2].z)))
		for cx in range(floori(lo.x / CELL_M), floori(hi.x / CELL_M) + 1):
			for cz in range(floori(lo.y / CELL_M), floori(hi.y / CELL_M) + 1):
				var key := Vector2i(cx, cz)
				# a plain Array: a packed array read out of a Dictionary is a copy, and appending to it left every cell
				# empty, so the inside test and the depth search met no triangle at all (session 4, `inside_test.gd`)
				if not grid.has(key):
					grid[key] = []
				(grid[key] as Array).append(k / 3)
	return {"faces": faces, "owner": owner, "grid": grid, "box": box, "others_from": others_from}


## A drawn mesh's furnishing or asset: the nearest named ancestor below the drawn root; the root's name where it is the mesh.
static func _owner_name(mi: Node, root: Node3D) -> String:
	if mi == root:
		return root.name
	var n: Node = mi
	while n.get_parent() != null and n.get_parent() != root:
		n = n.get_parent()
	return "%s/%s" % [root.name, n.name]


## Per skinned surface of `h`: its vertices, weights, bone of each bind, and each vertex's strongest bone's name.
static func _skin_data(h: Human) -> Dictionary:
	var sk := h.skeleton
	var surfaces: Array = []
	for mi: MeshInstance3D in sk.find_children("*", "MeshInstance3D", true, false):
		if not mi.visible or mi.skin == null or mi.mesh == null:
			continue
		var skin := mi.skin
		var bind_bone: Array[int] = []
		var bind_pose: Array[Transform3D] = []
		for b in skin.get_bind_count():
			var bone := skin.get_bind_bone(b)
			if bone < 0:
				bone = sk.find_bone(skin.get_bind_name(b))
			bind_bone.append(bone)
			bind_pose.append(skin.get_bind_pose(b))
		for s in mi.mesh.get_surface_count():
			var read := SkinArrays.read(mi.mesh, s, skin.get_bind_count(), "SliceClipContact: %s" % mi.name)
			if read.has("unreadable"):
				return {"unreadable": true}
			if not read.has("v"):
				continue
			var per: int = read["per"]
			var bi: PackedInt32Array = read["bi"]
			var bw: PackedFloat32Array = read["bw"]
			var strongest := PackedStringArray()
			strongest.resize((read["v"] as PackedVector3Array).size())
			for i in strongest.size():
				var best_w := -1.0
				var best_b := 0
				for k in per:
					if bw[i * per + k] > best_w:
						best_w = bw[i * per + k]
						best_b = bi[i * per + k]
				strongest[i] = sk.get_bone_name(bind_bone[best_b])
			surfaces.append({"v": read["v"], "bi": bi, "bw": bw, "per": per, "bind_bone": bind_bone,
				"bind_pose": bind_pose, "bone": strongest, "mi": mi, "surface": s})
	return {"surfaces": surfaces}


## The world positions of the skin that follows one of `of` most, as the body `h` is drawn now, after every modifier; empty
## where the skin did not read back whole.
static func skin_now(h: Human, of: PackedStringArray) -> PackedVector3Array:
	var out := PackedVector3Array()
	var sk := h.skeleton
	await sk.skeleton_updated
	for s: Dictionary in _skin_data(h).get("surfaces", []):
		var mats: Array[Transform3D] = []
		for b in (s["bind_bone"] as Array).size():
			mats.append(sk.global_transform * sk.get_bone_global_pose(s["bind_bone"][b]) * (s["bind_pose"][b] as Transform3D))
		var per: int = s["per"]
		for i in (s["bone"] as PackedStringArray).size():
			if not s["bone"][i] in of:
				continue
			var p := Vector3.ZERO
			for k in per:
				p += mats[s["bi"][i * per + k]] * (s["v"][i] as Vector3) * float(s["bw"][i * per + k])
			out.append(p)
	return out


## Where a finding's vertex `p` is from the seat's pelvis point, along the seat's facing and to its side (metres), so a
## finding can be set against the measured zones a seat furnishing is drawn from (`sit_zones.json`, S34-f).
func _where_from_pelvis(solid: Dictionary, p: Vector3) -> String:
	var fwd: Vector3 = solid.get("fwd", Vector3.ZERO)
	if fwd.length() < 1e-6:
		return "no pelvis point"
	fwd = Vector3(fwd.x, 0.0, fwd.z).normalized()
	var rel := p - (solid.get("at", Vector3.ZERO) as Vector3)
	return "%.3f m forward of the pelvis point, %.3f m to its side" % [rel.dot(fwd), absf(rel.dot(fwd.cross(Vector3.UP)))]


func _judge_pose(solid: Dictionary, skin: Dictionary, skg: Transform3D,
		bones: Array, floor_y: float, seat_top: float, where: String, out: Dictionary) -> void:
	var box: AABB = solid["box"]
	var parts: Dictionary = out.get("parts", {})
	var worst_clip := {}   # bone -> [depth, owner]
	var worst_sink := {}   # bone -> depth
	for s: Dictionary in skin["surfaces"]:
		var mats: Array[Transform3D] = []
		for b in (s["bind_bone"] as Array).size():
			mats.append(skg * (bones[s["bind_bone"][b]] as Transform3D) * (s["bind_pose"][b] as Transform3D))
		var v: PackedVector3Array = s["v"]
		var bi: PackedInt32Array = s["bi"]
		var bw: PackedFloat32Array = s["bw"]
		var per: int = s["per"]
		var bone_of: PackedStringArray = s["bone"]
		for i in v.size():
			var p := Vector3.ZERO
			for k in per:
				var w := bw[i * per + k]
				if w > 0.0:
					p += (mats[bi[i * per + k]] * v[i]) * w
			if bone_of[i] in SeatContact.SEAT_BONES:
				out["seat_low_mm"] = minf(float(out.get("seat_low_mm", INF)), (p.y - seat_top) * 1000.0)
			var sink := floor_y - p.y
			# a foot is judged by its support points (above); any other part below the floor is a clip
			if sink > sink_m and not (bone_of[i] in FOOT_BONES):
				var bn := bone_of[i]
				worst_sink[bn] = maxf(float(worst_sink.get(bn, 0.0)), sink)
			if not box.has_point(p):
				continue
			var hit := _inside(solid, p)
			if hit.is_empty():
				continue
			out["inside"] = int(out["inside"]) + 1
			var bn2 := bone_of[i]
			var above: Vector3 = hit["position"]
			if int(hit["tri"]) < int(solid["others_from"]) and absf((hit["normal"] as Vector3).y) > 0.99 \
					and absf(above.y - seat_top) <= seat_m and bn2 in SeatContact.SEAT_BONES and (seat_top - p.y) <= seat_m:
				continue   # resting on the seat under the pelvis, within G-13's bound of its top: G-13's contact
			var near := _nearest(solid, p)
			var depth: float = near["d"]
			var owner := _owner_at(solid, int(near.get("tri", hit["tri"])))
			var met: Dictionary = parts.get_or_add(bn2, {})
			met[owner] = maxf(float(met.get(owner, 0.0)), minf(depth, DEPTH_SEARCH_M) * 1000.0)
			var surface := seat_surface(near, solid.get("at", Vector3.ZERO), solid.get("fwd", Vector3.ZERO), seat_top,
				seat_m)
			if depth > overlap_m:
				var was: Array = worst_clip.get(bn2, [0.0, Vector3.ZERO])
				if depth > float(was[0]):
					worst_clip[bn2] = [depth, above, p, int(hit["tri"]), surface]
			elif surface != "":
				# a graze on the seat's front edge or its backrest within item.overlap.parts: seat contact (D-s6-1)
				var grazes: Dictionary = out.get("grazes", {})
				grazes[surface] = int(grazes.get(surface, 0)) + 1
				out["grazes"] = grazes
			out["worst_mm"] = maxf(float(out["worst_mm"]), minf(depth, DEPTH_SEARCH_M) * 1000.0)
	for bn: String in worst_clip:
		var w: Array = worst_clip[bn]
		var named := String(w[4])
		_find(out, "inside drawn furniture" if named == "" else "inside %s" % named,
			minf(float(w[0]), DEPTH_SEARCH_M) * 1000.0, "%s: %s %s mm inside %s%s (item.overlap.parts %.0f mm; the vertex %.3f m over the floor, the face over it at %.3f m; %s)" % [
			where, bn, "%.1f" % (float(w[0]) * 1000.0) if float(w[0]) < INF else "beyond %.0f" % (DEPTH_SEARCH_M * 1000.0),
			"" if named == "" else named + ", ", _owner_at(solid, int(w[3])), overlap_m * 1000.0, (w[2] as Vector3).y - floor_y,
			(w[1] as Vector3).y - floor_y, _where_from_pelvis(solid, w[2])])
	for bn: String in worst_sink:
		_find(out, "a body part below the floor", float(worst_sink[bn]) * 1000.0,
			"%s: %s %.1f mm below the floor (floor.sink.foot %.0f mm; not a foot)" % [where, bn,
			float(worst_sink[bn]) * 1000.0, sink_m * 1000.0])


## One finding: kept in `fails`, and as its kind's deepest when it is.
static func _find(out: Dictionary, kind: String, mm: float, text: String) -> void:
	out["fails"].append(text)
	var was: Array = out["deepest"].get(kind, [-1.0, ""])
	if mm > float(was[0]):
		out["deepest"][kind] = [mm, text]


## The drawn furnishing or asset of triangle `tri`.
static func _owner_at(solid: Dictionary, tri: int) -> String:
	return String(solid["owner"][tri]) if tri >= 0 else "?"


## The lowest drawn triangle straight above `p` ({position, normal, tri}) when `p` is inside the drawn solids, else {}.
## Inside: that triangle faces up (its outward normal, by Godot's clockwise front faces, has y > 0), so the ray from
## `p` meets it from behind. One triangle decides, so an unclosed mesh (a seat with no underside, a chair modelled as
## open shells) is judged, which the odd-crossings count it replaced could not be. (Session 3's miss of the café chair
## under X-34f-2 was the empty grid of `_solids`, fixed with it.) The winding was checked on `BoxMesh.get_faces()`:
## `(c - a) x (b - a)` points out on all 12 triangles; the test itself on a box at known points (session 4).
static func _inside(solid: Dictionary, p: Vector3) -> Dictionary:
	var above := _above(solid, p)
	return above if not above.is_empty() and not _above(solid, p + BESIDE).is_empty() else {}


## The first face straight above `p` when it looks up, else {}.
static func _above(solid: Dictionary, p: Vector3) -> Dictionary:
	var cell: Variant = solid["grid"].get(Vector2i(floori(p.x / CELL_M), floori(p.z / CELL_M)))
	if cell == null:
		return {}
	var faces: PackedVector3Array = solid["faces"]
	var first := {}
	for tri: int in cell:
		var a := faces[tri * 3]
		var b := faces[tri * 3 + 1]
		var c := faces[tri * 3 + 2]
		var hit: Variant = Geometry3D.ray_intersects_triangle(p, Vector3.UP, a, b, c)
		if hit == null:
			# the ray meets a triangle from either side: try it facing down as well
			hit = Geometry3D.ray_intersects_triangle(p, Vector3.UP, a, c, b)
		if hit == null:
			continue
		if first.is_empty() or (hit as Vector3).y < (first["position"] as Vector3).y:
			first = {"position": hit, "normal": (c - a).cross(b - a).normalized(), "tri": tri}
	return first if not first.is_empty() and (first["normal"] as Vector3).y > 0.0 else {}


## The seat's own surface a finding's nearest drawn point `near` ([method _nearest]) lies on, named by where it stands
## from the pelvis point `at` along the body's facing `fwd` (horizontal, unit) and from the drawn seat's top `seat_top`
## (operator ruling D-s6-1, 2026-11-30, strict reading; PR S34-f §5.7 item 4): "the seat's front edge" ahead of the
## pelvis point within G-13's band (`band`, `seat_m`) of the seat's top; "the backrest"
## behind the pelvis point and above that band. Anything else (a standard, a table, an armrest beside the body) is ""
## -- other furniture. The naming changes the classification only: the depth bound (`item.overlap.parts`) is the same
## for every surface. Derived from the seat as drawn; no furnishing, key or part name is read.
static func seat_surface(near: Dictionary, at: Vector3, fwd: Vector3, seat_top: float, band: float) -> String:
	if not near.has("q") or fwd == Vector3.ZERO:
		return ""
	var q: Vector3 = near["q"]
	var ahead := (q - at).dot(fwd)
	if ahead > 0.0 and absf(q.y - seat_top) <= band:
		return "the seat's front edge"
	if ahead < 0.0 and q.y > seat_top + band:
		return "the backrest"
	return ""


## How deep `p` is inside the drawn solids: the nearest drawn point within DEPTH_SEARCH_M, {d: its distance, q: the
## point, tri: its triangle}; {d: INF} when none is that near.
static func _nearest(solid: Dictionary, p: Vector3) -> Dictionary:
	var faces: PackedVector3Array = solid["faces"]
	var grid: Dictionary = solid["grid"]
	var rings := ceili(DEPTH_SEARCH_M / CELL_M)
	var cx := floori(p.x / CELL_M)
	var cz := floori(p.z / CELL_M)
	var seen := {}
	var best := {"d": INF}
	# ring by ring from the point's own cell: whatever only ring `r` holds is at least r - 1 cells away
	for r in rings + 1:
		if float(best["d"]) <= (r - 1) * CELL_M:
			break
		for dx in range(-r, r + 1):
			for dz in range(-r, r + 1) if absi(dx) == r else [-r, r]:
				var cell: Variant = grid.get(Vector2i(cx + dx, cz + dz))
				if cell == null:
					continue
				for tri: int in cell:
					if seen.has(tri):
						continue
					seen[tri] = true
					var q := _closest_on_triangle(p, faces[tri * 3], faces[tri * 3 + 1], faces[tri * 3 + 2])
					var d := p.distance_to(q)
					if d < float(best["d"]):
						best = {"d": d, "q": q, "tri": tri}
	return best if float(best["d"]) <= DEPTH_SEARCH_M else {"d": INF}


## The point of triangle abc nearest `p` (C. Ericson, Real-Time Collision Detection, 2005, §5.1.5).
static func _closest_on_triangle(p: Vector3, a: Vector3, b: Vector3, c: Vector3) -> Vector3:
	var ab := b - a
	var ac := c - a
	var ap := p - a
	var d1 := ab.dot(ap)
	var d2 := ac.dot(ap)
	if d1 <= 0.0 and d2 <= 0.0:
		return a
	var bp := p - b
	var d3 := ab.dot(bp)
	var d4 := ac.dot(bp)
	if d3 >= 0.0 and d4 <= d3:
		return b
	var vc := d1 * d4 - d3 * d2
	if vc <= 0.0 and d1 >= 0.0 and d3 <= 0.0:
		return a + ab * (d1 / (d1 - d3))
	var cp := p - c
	var d5 := ab.dot(cp)
	var d6 := ac.dot(cp)
	if d6 >= 0.0 and d5 <= d6:
		return c
	var vb := d5 * d2 - d1 * d6
	if vb <= 0.0 and d2 >= 0.0 and d6 <= 0.0:
		return a + ac * (d2 / (d2 - d6))
	var va := d3 * d6 - d5 * d4
	if va <= 0.0 and (d4 - d3) >= 0.0 and (d5 - d6) >= 0.0:
		return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)))
	var denom := 1.0 / (va + vb + vc)
	return a + ab * (vb * denom) + ac * (vc * denom)
