## The slice's evidence harness for walls (S15 PR 12e, step-11 §22 SD-E14,
## GE-1 … GE-5): the scene's colliders and the server's disclosed geometry agree
## within 150 mm, checked in both directions, in every drawn place the observer
## can stand in.
##
##   --slice-geometry   in the café, on the street (walked out on foot) and in
##                      the store (walked into on foot):
##                      DISCLOSED -> SCENE  along every disclosed solid face and
##                        floor edge, every 100 mm, a thin box spanning the
##                        face's own heights (the floor to the solid's height,
##                        or to the capsule's top at an edge), swept from 0.3 m
##                        on the walkable side toward the face against the scene
##                        only (`SCENE_MASK`: ground and art), must meet a collider within
##                        150 mm of the face's plane -- except in a doorway's gap
##                        (two fixed-height rays until 2026-10-17: X12e-22);
##                      SCENE -> DISCLOSED  every scene collider that meets the
##                        floor and the capsule's height band, its footprint
##                        sampled every 50 mm, lies within 150 mm of a disclosed
##                        solid or of the floor's edge.
##                      Every row printed with its place, face or node, distance.
##
## A place drawn plainly (`SliceShells`: a pack without art for it, #985) has no scene colliders: only the disclosed
## ones stop the body there. Its DRAWN walls and solids are measured instead, both ways, through a collider put on each
## for the length of the check. So are the walls of the other places drawn plainly, against the floor of this one
## (#1026): a wall of a neighbour must not stand in it. A world drawn plainly names no door, so it is walked by its
## disclosed doorways.
## It is expected only with `--expect-plain`: a pack that lost its depiction file is drawn plainly without a word, and
## its grey boxes would pass for its art.
##
## The instrument masks the scene only: measuring against the disclosed
## colliders (`SliceClientBodies`) would pass by construction (M-E7). Expected
## values are the plan's literals and the disclosure's own numbers; the
## tolerance is never widened after a measurement. The two exemptions are named
## once, here, by the footprints 12d authored (step-11 QD-3): the café's and the
## florist's open door leaves, diagonal boards held by their axis-aligned boxes.
## A sibling of `slice_probe_town.gd`, as each S14/S15 PR splits its modes off.
class_name SliceProbeGeometry
extends SliceProbeTown

const GEOMETRY_MODES := ["geometry"]
## Says that this run's pack draws the world without art (the greybox).
const EXPECT_PLAIN := "--expect-plain"
## The scene the instrument measures: the ground and the art (16f-b, `ARC-52`). Art no longer stops
## the body where a place discloses its walls, so this probe is what holds art to the disclosure.
const SCENE_MASK := Build.LAYER_WORLD | Build.LAYER_ART
## The plan's bound (step-11 §22.4), held here, not taken from the code under test.
const AGREE_MM := 150.0
## Disclosed -> scene: sample spacing, ray start on the walkable side, how far
## past the face the ray looks.
const FACE_STEP_MM := 100.0
const RAY_BACK_MM := 300.0
const RAY_PAST_MM := 500.0
## The swept box's thickness, metres: a probe's size, its half added back to the distance.
const SWEEP_THICK := 0.01
## Scene -> disclosed: footprint sample spacing; the capsule's height band.
const FOOT_STEP_MM := 50.0
const BAND_LOW := 0.05
const BAND_HIGH := 1.72
## The plan's doorway gap (step-11 §22.3.1): DOOR_GAP wide at a doorway within
## DOOR_EDGE of an edge.
const PLAN_DOOR_GAP_MM := 2000.0
const PLAN_DOOR_EDGE_MM := 500.0
## The exemptions, by name: [place tag, footprint min, footprint max, name].
## Tags, written with `SliceDepiction.tag()` (S33-c check (d)).
static var EXEMPT := [
	[SliceDepiction.tag("cafe"), Vector2(751, 0), Vector2(1153, 746), "the café's open door leaf"],
	[SliceDepiction.tag("store"), Vector2(199, 0), Vector2(593, 864), "the florist's open door leaf"],
]

var _geo_fails := 0
var _geo_rows := 0


static func requested() -> bool:
	return requested_of(GEOMETRY_MODES) != ""


func _modes() -> Array:
	return GEOMETRY_MODES


func _run(mode: String) -> void:
	match mode:
		"geometry": await _geometry_check()
		_: await super(mode)


func _geometry_check() -> void:
	print("== step-11 §22.4 GE -- the scene's walls against the server's ==\n")
	if not await _walk_places(_place_rows):
		return
	# the summary on a line of its own, in the form CI's probe verdict reads (ci_godot.py)
	print("\n%d rows" % _geo_rows)
	print("all geometry checks pass" if _geo_fails == 0 else "%d GEOMETRY CHECKS FAILED" % _geo_fails)
	slice.link.client.disconnect_from_world("probe done")
	await _hold(0.2)


## The walk every per-place check shares (S36-P5 reuses it for `--slice-props`): seated in the café,
## out through its door onto the street on foot, and into the store on foot. `visit(link, place,
## label)` runs in each place reached; a place not reached is a `_geo_fail`. Returns false when the
## walk could not start (no server, not seated).
func _walk_places(visit: Callable) -> bool:
	var link := slice.link
	if link == null:
		print("FAIL: no --server= given")
		return false
	if not await _seated(link):
		return false
	await _hold(0.8)
	var lay := link.layout
	var plain := SliceWorlds.current is SlicePlainDepiction
	if plain != (EXPECT_PLAIN in OS.get_cmdline_user_args()):
		_geo_fail("GE-0", "the world is drawn plainly, and its pack should have a depiction of it" if plain
			else "%s was asked for, and the world is drawn from %s" % [EXPECT_PLAIN, SliceWorlds.current])
		return true
	# a depiction that names a probe route is walked by it instead (S33-d C11)
	var route: Array = SliceWorlds.current.viewpoints().get("probe_route", []) \
		if SliceWorlds.current != null else []
	if not route.is_empty():
		await _route_geometry(link, route, visit)
		return true
	if plain:
		await _plain_places(link, visit)
		return true
	await visit.call(link, link.here, "GE-1 café")
	# out through the café's door onto the pavement, on foot
	await _walk_to_x(_anchor_sill().x)
	player.rotation.y = PI
	await _walk_dist(3.2, 6.0)
	await _until_place(link, lay.street)
	await _hold(0.8)
	if link.here == lay.street:
		await visit.call(link, link.here, "GE-2 street")
	else:
		_geo_fail("GE-2", "the server did not put the player on the street (%s)" % _where(link))
	# into the store, the 16c route (§20.4 L-2)
	var shop := lay.place_of_volume(str(_room(1).get("volume", "")))
	if shop == "":
		_geo_fail("GE-3", "no place's doorway is bound to The Flower Room's door")
	else:
		var door: Array = SliceDoors.rows[lay.doors[shop]]
		var sill: Vector3 = door[0]
		await _walk_to(_from_sill(door, 2.70), 8.0)
		await _walk_to(_from_sill(door, -1.40), 6.0)
		await _settled_report(link)
		await _until_place(link, shop)
		if link.here == shop:
			await visit.call(link, shop, "GE-3 store")
		else:
			_geo_fail("GE-3", "the server did not put the player in the store (%s)" % _where(link))
	return true


## The same three stops in a world drawn plainly: the place the seat is in, the place outside its first doorway, and
## the first other place from there, each entered on foot through the disclosed doorway.
func _plain_places(link: SliceLink, visit: Callable) -> void:
	await visit.call(link, link.here, "GE-1 start")
	var seen := [link.here]
	for label in ["GE-2 outside", "GE-3 beyond"]:
		var onward: Array = link.layout.passages.get(link.here, []).filter(func(p: Dictionary) -> bool:
			return not p["to"] in seen)
		if onward.is_empty():
			_geo_fail(label, "%s has no doorway to a place not yet seen" % _where(link))
			return
		# round the furniture to the doorway, then through it
		var shape: Variant = link.client.latest.component_value(link.here, "place-shape")
		var inward := -SliceShells.outward(shape, onward[0]["here"]) * 1000.0
		var at := _v2(onward[0]["here"]) + inward
		await _route_to(link, {"x": int(at.x), "y": int(at.y)}, 30.0, true)
		if not await _cross_doorway(link, onward[0]):
			_geo_fail(label, "the server did not put the player in %s (%s)" % [onward[0]["to"], _where(link)])
			return
		seen.append(link.here)
		await _hold(0.8)
		await visit.call(link, link.here, label)


## How far the body may stand off the drawn ground, and how many samples AC-d-4 asks for (S33-d).
const GROUND_AGREE_M := 0.05
const GROUND_SAMPLES := 20


## The town's people drawn where the probe walks (S33-e sec.5.1.1; the operator's no-interpenetration rule,
## 2026-10-19): every figure standing still in the observer's place, twice a second, is checked for ground
## contact (its origin within GROUND_AGREE_M of the drawn ground: a deck's surface or the terrain) and for
## interpenetration (`SliceProbeTown._in_wall`, S-4's capsule against every drawn collider but the ground).
## Rows are kept once per person and place.
var _people_seen := 0
var _people_off: Array = []
var _people_in: Array = []
var _people_checked := {}


func _people_rows(link: SliceLink, data: SliceDataDepiction) -> void:
	for id in link.figures:
		var fig := link.figures[id] as Node3D
		if fig == null or not is_instance_valid(fig) or not fig.visible or not _standing(link, id):
			continue
		var key := "%s@%s" % [id, link.here]
		if _people_checked.has(key):
			continue
		_people_checked[key] = true
		_people_seen += 1
		var p := fig.global_position
		var off := p.y - data.ground_height(p.x, p.z)
		if absf(off) > GROUND_AGREE_M:
			_people_off.append("%s in %s at %s by %.3f m" % [id, link.here, p, off])
		var inside := _in_wall(fig)
		if inside != "":
			_people_in.append("%s in %s at %s: %s" % [id, link.here, p, inside])


## `--slice-geometry` for a depiction that names a probe route (S33-d C11, AC-d-3, AC-d-4): every place
## the route reaches, walked on foot as `_route_check` walks it, is checked both ways as the café is;
## and, when the depiction draws a terrain, the body's feet are sampled against the drawn ground's height
## twice a second while it walks on a floor (AC-d-4: within GROUND_AGREE_M at GROUND_SAMPLES points).
func _route_geometry(link: SliceLink, route: Array, visit: Callable) -> void:
	var lay := link.layout
	var data := SliceWorlds.current as SliceDataDepiction
	var ground := []
	var timer := Timer.new()
	timer.wait_time = 0.5
	add_child(timer)
	if data != null and data.terrain != null:
		timer.timeout.connect(func() -> void:
			if player.is_on_floor():
				var p := player.global_position
				ground.append([p, p.y - data.ground_height(p.x, p.z)])
			_people_rows(link, data))
		timer.start()
	var checked := {}
	await visit.call(link, link.here, "GE %s" % _where(link))
	checked[link.here] = true
	for step in route:
		var target := _place_of_entry(lay, _step_tags(step))
		if target == "":
			_geo_fail("GE", "no bound place is drawn as the entry tagged %s" % ",".join(_step_tags(step)))
			break
		if target != link.here and not await _cross(link, target):
			_geo_fail("GE", "the server did not move the player into %s" % target)
			break
		await _hold(0.8)
		if not checked.has(link.here):
			await visit.call(link, link.here, "GE %s" % _where(link))
			checked[link.here] = true
	timer.stop()
	if data != null and data.terrain != null:
		var off := ground.filter(func(g: Array) -> bool: return absf(g[1]) > GROUND_AGREE_M)
		print("ground   %d samples of the body's feet against the drawn terrain, %d off by more than %.2f m"
			% [ground.size(), off.size(), GROUND_AGREE_M])
		for g in off:
			print("         OFF at %s by %.3f m" % [g[0], g[1]])
		if ground.size() < GROUND_SAMPLES:
			_geo_fail("GROUND", "only %d samples on a floor (%d asked)" % [ground.size(), GROUND_SAMPLES])
		elif not off.is_empty():
			_geo_fail("GROUND", "%d samples off the drawn terrain by more than %.2f m" % [off.size(), GROUND_AGREE_M])
		print("people   %d samples of the town's people standing in the walked places: %d off the drawn ground by more than %.2f m, %d inside a collider"
			% [_people_seen, _people_off.size(), GROUND_AGREE_M, _people_in.size()])
		for row in _people_off:
			print("         OFF %s" % row)
		for row in _people_in:
			print("         IN  %s" % row)
		if not _people_off.is_empty():
			_geo_fail("PEOPLE", "%d people off the drawn ground by more than %.2f m" % [_people_off.size(), GROUND_AGREE_M])
		if not _people_in.is_empty():
			_geo_fail("PEOPLE", "%d people inside a drawn collider (S-4's capsule)" % _people_in.size())


func _seated(link: SliceLink) -> bool:
	var waited := 0.0
	while waited < 10.0 and not link.is_placed():
		await get_tree().process_frame
		waited += get_process_delta_time()
	if not link.client.is_seated():
		print("FAIL: not seated after 10 s")
		return false
	return true


func _until_place(link: SliceLink, place: String) -> void:
	var t := 0.0
	while t < 5.0 and link.here != place:
		await _hold(0.1)
		t += 0.1


func _geo_fail(id: String, why: String) -> void:
	_geo_fails += 1
	print("%s FAIL  %s" % [id, why])


## Both directions in one place.
func _place_rows(link: SliceLink, place: String, label: String) -> void:
	var obs := link.client.latest
	var shape: Variant = obs.component_value(place, "place-shape")
	if typeof(shape) != TYPE_DICTIONARY:
		_geo_fail(label, "the place discloses no place-shape")
		return
	var tags: Array = link.layout.tags.get(place, [])
	var lo := _v2(shape["floor"]["min"])
	var hi := _v2(shape["floor"]["max"])
	var solids: Array = []
	for s in shape.get("solids", []):
		solids.append({"min": _v2(s["min"]), "max": _v2(s["max"]), "h": float(s["height"])})
	var doors: Array = []
	for p in link.layout.passages.get(place, []):
		doors.append(_v2(p["here"]))
	print("-- %s: place %s, floor %s..%s, %d solids, %d doorways" % [label, place, lo, hi, solids.size(),
		doors.size()])
	var shell := link.shells.nodes.get(place) as Node3D if link.layout.drawn_as.get(place, "") == SliceLayout.SHELL \
		else null
	var stand_ins: Node3D = await _drawn_colliders(shell) if shell != null else null
	# DISCLOSED -> SCENE
	_ramps.clear()
	for cs in _scene_shapes(slice.world):
		if (cs.shape is BoxShape3D and _ramp(cs)) or _step(cs):
			_ramps.append((cs.get_parent() as CollisionObject3D).get_rid())
	# a depiction's ramps are ground too (a deck's approach, ARC-178): walked on, never a wall
	for body in get_tree().get_nodes_in_group(GROUND_GROUP):
		for cs in body.get_children():
			if cs is CollisionShape3D and cs.shape is BoxShape3D and _ramp(cs):
				_ramps.append((body as CollisionObject3D).get_rid())
	var faces: Array = []
	var disclosed: Array = shape.get("solids", [])
	for i in range(solids.size()):
		var s: Dictionary = solids[i]
		# A furnishing's solids (ARC-307) are drawn from the same data and have no scene collider
		# to agree with: the scene draws the piece, the disclosed solid is the collider. Its mesh
		# against its solid is S36-P5's check (`--furnishings-dump`); only the shell is checked here.
		if String(disclosed[i].get("furnishing", "")) != "":
			continue
		var top: float = s["h"]
		var nm := "solid %d %s..%s h %d" % [i, s["min"], s["max"], s["h"]]
		var exempt := _exempt(tags, s["min"], s["max"])
		faces.append([nm + " south", Vector2(s["min"].x, s["min"].y), Vector2(s["max"].x, s["min"].y),
			Vector2(0, -1), top, exempt, false])
		faces.append([nm + " north", Vector2(s["min"].x, s["max"].y), Vector2(s["max"].x, s["max"].y),
			Vector2(0, 1), top, exempt, false])
		faces.append([nm + " west", Vector2(s["min"].x, s["min"].y), Vector2(s["min"].x, s["max"].y),
			Vector2(-1, 0), top, exempt, false])
		faces.append([nm + " east", Vector2(s["max"].x, s["min"].y), Vector2(s["max"].x, s["max"].y),
			Vector2(1, 0), top, exempt, false])
	# a style may draw no walls: a street's edges are the fronts of its neighbours (`SliceShells.style_for`)
	if shell != null and link.shells.style_for(tags)["wall"] == null:
		print("%s  the pack draws no walls here: the floor's edges are not measured" % label.split(" ")[0])
	else:
		faces.append_array(_edges(lo, hi))
	for f in faces:
		_face_row(link, place, label, f, lo, hi, solids, doors)
	# SCENE -> DISCLOSED
	var base := link.to_scene(place, {"x": 0, "y": 0}).y
	for cs in _scene_shapes(slice.world):
		_collider_row(link, place, label, cs, base, lo, hi, solids)
	if stand_ins != null:
		stand_ins.free()
	await _neighbour_rows(link, place, label, base, lo, hi, solids)


## What the other plainly drawn places put on this one's open floor (#1026): each of their drawn boxes against this
## place's disclosure. Measured last and alone, so that a neighbour's wall can never stand in for a missing one here.
func _neighbour_rows(link: SliceLink, place: String, label: String, base: float, lo: Vector2, hi: Vector2,
		solids: Array) -> void:
	for other: String in link.shells.nodes:
		if other == place or not is_instance_valid(link.shells.nodes[other]):
			continue
		var drawn: Node3D = await _drawn_colliders(link.shells.nodes[other], "drawn by place %s" % other)
		for cs in _scene_shapes(drawn):
			_collider_row(link, place, label, cs, base, lo, hi, solids)
		drawn.free()


## The floor's four edges as faces, seen from the floor.
static func _edges(lo: Vector2, hi: Vector2) -> Array:
	var faces := []
	faces.append(["floor edge south", Vector2(lo.x, lo.y), Vector2(hi.x, lo.y), Vector2(0, 1), BAND_HIGH * 1000.0, "", true])
	faces.append(["floor edge north", Vector2(lo.x, hi.y), Vector2(hi.x, hi.y), Vector2(0, -1), BAND_HIGH * 1000.0, "", true])
	faces.append(["floor edge west", Vector2(lo.x, lo.y), Vector2(lo.x, hi.y), Vector2(1, 0), BAND_HIGH * 1000.0, "", true])
	faces.append(["floor edge east", Vector2(hi.x, lo.y), Vector2(hi.x, hi.y), Vector2(-1, 0), BAND_HIGH * 1000.0, "", true])
	return faces


## A box collider on every drawn box of a shell, on the art's layer, under a node of the scene the caller frees.
func _drawn_colliders(shell: Node3D, called := "drawn") -> Node3D:
	var root := Node3D.new()
	root.name = "DrawnShellColliders"
	slice.world.add_child(root)
	for n in shell.find_children("*", "MeshInstance3D", true, false):
		var mi := n as MeshInstance3D
		if mi.mesh == null or not mi.is_visible_in_tree():
			continue
		var body := StaticBody3D.new()
		body.name = called.validate_node_name()
		body.collision_layer = Build.LAYER_ART
		body.collision_mask = 0
		var cs := CollisionShape3D.new()
		var box := BoxShape3D.new()
		var bounds := mi.mesh.get_aabb()
		box.size = bounds.size
		cs.shape = box
		body.add_child(cs)
		root.add_child(body)
		body.global_transform = mi.global_transform * Transform3D(Basis(), bounds.get_center())
	await get_tree().physics_frame
	await get_tree().physics_frame
	return root


func _face_row(link: SliceLink, place: String, label: String, f: Array, lo: Vector2, hi: Vector2,
		solids: Array, doors: Array) -> void:
	var a: Vector2 = f[1]
	var b: Vector2 = f[2]
	var n: Vector2 = f[3]
	var tall: float = f[4]
	var length := a.distance_to(b)
	var along := (b - a) / maxf(length, 1.0)
	var worst := 0.0
	var worst_at := Vector2.ZERO
	var over := 0
	var samples := 0
	var spans: Array = []          # [from, to] along the face, mm, where a sample is over
	var worst_met := ""
	var space := player.get_world_3d().direct_space_state
	var base := link.to_scene(place, {"x": 0, "y": 0}).y
	var t := FACE_STEP_MM * 0.5
	while t < length:
		var q := a + along * t
		var at := t
		t += FACE_STEP_MM
		var from := q + n * RAY_BACK_MM
		if not _walkable(from, lo, hi, solids):
			continue
		if bool(f[6]) and _in_gap(q, n, doors):
			continue
		# another disclosed solid between the walkable side and the face (a bollard
		# against a planter): the face is not exposed there, and the sweep would meet
		# the other one -- that solid's own faces are measured on their own
		if _approach_blocked(from, q, solids):
			continue
		var dev := _sweep(space, link, place, base, from, n, tall)
		if dev > worst:
			worst = dev
			worst_at = q
			worst_met = _last_met
		if dev > AGREE_MM:
			over += 1
			if not spans.is_empty() and at - float(spans.back()[1]) <= FACE_STEP_MM * 1.5:
				spans.back()[1] = at
			else:
				spans.append([at, at])
		samples += 1
	if samples == 0:
		return
	var where := ""
	for sp in spans:
		var p0: Vector2 = a + along * float(sp[0])
		var p1: Vector2 = a + along * float(sp[1])
		where += " (%d, %d)..(%d, %d)" % [p0.x, p0.y, p1.x, p1.y]
	_row(label, "disclosed->scene", f[0], worst, f[5], "%d samples, %d over%s%s" % [samples, over,
		"; over at" + where if where != "" else "",
		"; the worst met %s" % worst_met if worst > AGREE_MM and worst_met != "" else ""])


## One sample (step-11 §22.15 X12e-22, the primary session's ruling of 2026-10-17): from 300 mm on
## the walkable side, a thin vertical box spanning the face's own heights -- from just above the
## floor (BAND_LOW) to the solid's height, or to the capsule's top for a floor edge -- is swept toward
## the face against the scene only. It meets a slab, a low kerb or a full-height wall alike, wherever
## along those heights the scene's collider stands, which two fixed-height rays did not. Returns how
## far from the face's plane the scene's collider stands, in millimetres, or INF.
func _sweep(space: PhysicsDirectSpaceState3D, link: SliceLink, place: String, base: float, from: Vector2,
		n: Vector2, tall_mm: float) -> float:
	var top := minf(tall_mm / 1000.0, BAND_HIGH)
	if top <= BAND_LOW:
		top = BAND_LOW + 0.01
	var box := BoxShape3D.new()
	box.size = Vector3(SWEEP_THICK, top - BAND_LOW, SWEEP_THICK)
	var q := PhysicsShapeQueryParameters3D.new()
	q.shape = box
	var p0 := link.to_scene(place, {"x": int(from.x), "y": int(from.y)})
	p0.y = base + (BAND_LOW + top) * 0.5
	q.transform = Transform3D(Basis(), p0)
	q.motion = Vector3(-n.x, 0.0, n.y) * (RAY_BACK_MM + RAY_PAST_MM) / 1000.0
	q.collision_mask = SCENE_MASK
	q.exclude = _ramps
	var safe := space.cast_motion(q)
	_last_met = ""
	if safe.is_empty() or float(safe[0]) >= 1.0:
		return INF
	# what it met, for the row: the collider at the first unsafe point
	q.transform = Transform3D(Basis(), p0 + q.motion * float(safe[1]))
	for hit in space.intersect_shape(q, 1):
		var c: Variant = hit.get("collider")
		if c is Node:
			_last_met = String((c as Node).get_path()).replace("/root/Slice/Slice/", "")
	return absf(float(safe[0]) * (RAY_BACK_MM + RAY_PAST_MM) + SWEEP_THICK * 500.0 - RAY_BACK_MM)


## The scene collider the last sweep met first ("" if none).
var _last_met := ""
## The scene's ramps (a box tilted no steeper than the controller climbs) and drawn
## steps (`Build.step`, PR S36-P4b): floor to walk up, never a face, so the sweep
## passes them (X12e-22).
var _ramps: Array[RID] = []


## Whether a point on the walkable side is on the floor and in no solid.
static func _walkable(p: Vector2, lo: Vector2, hi: Vector2, solids: Array) -> bool:
	if p.x <= lo.x or p.x >= hi.x or p.y <= lo.y or p.y >= hi.y:
		return false
	for s in solids:
		if p.x >= s["min"].x and p.x <= s["max"].x and p.y >= s["min"].y and p.y <= s["max"].y:
			return false
	return true


## Whether the 300 mm approach from `from` to the face point `q` passes through
## a disclosed solid (sampled every 20 mm, the last 10 mm -- the face itself --
## excluded).
static func _approach_blocked(from: Vector2, q: Vector2, solids: Array) -> bool:
	var length := from.distance_to(q)
	var k := 0.0
	while k < length - 10.0:
		var p := from.lerp(q, k / length)
		for sd in solids:
			if p.x > sd["min"].x and p.x < sd["max"].x and p.y > sd["min"].y and p.y < sd["max"].y:
				return true
		k += 20.0
	return false


## Whether a floor-edge point lies in a doorway's gap (the plan's DOOR_GAP at a
## doorway within DOOR_EDGE of the edge).
static func _in_gap(q: Vector2, n: Vector2, doors: Array) -> bool:
	for d in doors:
		var off := absf((d - q).dot(n))
		var side := absf((d - q).dot(Vector2(n.y, -n.x)))
		if off <= PLAN_DOOR_EDGE_MM and side <= PLAN_DOOR_GAP_MM * 0.5:
			return true
	return false


func _exempt(tags: Array, a: Vector2, b: Vector2) -> String:
	for e in EXEMPT:
		if tags.has(e[0]) and a == e[1] and b == e[2]:
			return e[3]
	return ""


func _row(label: String, direction: String, what: String, mm: float, exempt: String, note: String) -> void:
	_geo_rows += 1
	var over := mm > AGREE_MM
	var verdict := "ok" if not over else ("EXEMPT (%s)" % exempt if exempt != "" else "FAIL")
	if over and exempt == "":
		_geo_fails += 1
	print("%s  %s  %-60s  %s mm  %s  %s" % [label.split(" ")[0], direction, what,
		"none within %d" % int(RAY_PAST_MM) if mm == INF else "%.1f" % mm, verdict, note])


## Every collision shape of a static body on the scene's layer under `root`.
## The group of a depiction's ground and boundary colliders -- its terrain and its air walls (S33-d,
## R-d-4): they decide where a body stands and keep the camera in, never where a wall is, so the probe
## leaves them out in both directions.
const GROUND_GROUP := "mw_depiction_ground"


func _scene_shapes(root: Node) -> Array:
	var out: Array = []
	for c in root.get_children():
		if c is CollisionShape3D and not (c as CollisionShape3D).disabled and c.get_parent() is StaticBody3D \
				and ((c.get_parent() as StaticBody3D).collision_layer & SCENE_MASK) != 0 \
				and not c.get_parent().is_in_group(GROUND_GROUP):
			out.append(c)
		out.append_array(_scene_shapes(c))
	return out


## One scene collider against the disclosure: its footprint inside the floor, in
## the band, every sample within AGREE_MM of a disclosed solid or the floor's
## edge.
func _collider_row(link: SliceLink, place: String, label: String, cs: CollisionShape3D, base: float,
		lo: Vector2, hi: Vector2, solids: Array) -> void:
	# a drawn step is floor that is walked onto (`Build.step`, PR S36-P4b), not a solid to agree with
	if _step(cs):
		return
	var aabb := _shape_aabb(cs)
	if aabb.size == Vector3.ZERO:
		return
	if aabb.end.y <= base + BAND_LOW:
		_low_row(link, place, label, cs, aabb, lo, hi, solids)
		return
	if aabb.position.y >= base + BAND_HIGH:
		return
	# the AABB's corners in the place frame, clipped to the floor
	var c0 := _v2(link.to_world(place, aabb.position))
	var c1 := _v2(link.to_world(place, aabb.end))
	var x0 := maxf(minf(c0.x, c1.x), lo.x)
	var x1 := minf(maxf(c0.x, c1.x), hi.x)
	var y0 := maxf(minf(c0.y, c1.y), lo.y)
	var y1 := minf(maxf(c0.y, c1.y), hi.y)
	if x0 >= x1 or y0 >= y1:
		return
	var inv := cs.global_transform.affine_inverse()
	var exact := cs.shape is BoxShape3D or cs.shape is CylinderShape3D
	var worst := -1.0
	var worst_p := Vector2.ZERO
	var samples := 0
	var x := x0 + FOOT_STEP_MM * 0.5
	while x < x1:
		var y := y0 + FOOT_STEP_MM * 0.5
		while y < y1:
			var p := Vector2(x, y)
			y += FOOT_STEP_MM
			var sp := link.to_scene(place, {"x": int(p.x), "y": int(p.y)})
			sp.y = clampf(base + 0.9, aabb.position.y, aabb.end.y)
			if exact and not _inside(cs, inv * sp):
				continue
			# exact for a box: where it stands at this point (a tilted kerb ramp's top is the
			# pavement it leads to, below the band)
			if cs.shape is BoxShape3D and (_box_top(cs, sp) <= base + BAND_LOW or _ramp(cs)):
				continue
			samples += 1
			var dd := _to_disclosed(p, lo, hi, solids)
			if dd > worst:
				worst = dd
				worst_p = p
		x += FOOT_STEP_MM
	if samples == 0:
		return
	_row(label, "scene->disclosed", String(cs.get_parent().get_path()).replace("/root/", ""), worst, "",
		"%d samples%s; worst at (%d, %d)" % [samples, "" if exact else ", AABB (%s)" % cs.shape.get_class(),
		worst_p.x, worst_p.y])


## How far a foot may go into a drawn low piece, metres (`floor.sink.foot`, `mwcast`'s tolerances).
const FOOT_SINK := 0.005


## A piece too low to stop a body (a gutter course, a painted bar) is ground: a foot stands on it only when it is on the
## ground's layer. One drawn on the art's layer, above the ground beside it, is a floor the feet go through (#996).
## It sees only pieces with a collider, in the places walked to; `things_on_ground_check.gd` measures what is drawn, in
## every place (#1009).
func _low_row(link: SliceLink, place: String, label: String, cs: CollisionShape3D, aabb: AABB,
		lo: Vector2, hi: Vector2, solids: Array) -> void:
	if (cs.get_parent() as StaticBody3D).collision_layer & Build.LAYER_WORLD != 0:
		return
	var space := player.get_world_3d().direct_space_state
	var c := aabb.get_center()
	var worst := 0.0
	var bare := false
	for along in [0.1, 0.3, 0.5, 0.7, 0.9]:
		for p: Vector3 in [Vector3(lerpf(aabb.position.x, aabb.end.x, along), aabb.end.y, c.z),
				Vector3(c.x, aabb.end.y, lerpf(aabb.position.z, aabb.end.z, along))]:
			if not _inside(cs, cs.global_transform.affine_inverse() * p) \
					or not _walkable(_v2(link.to_world(place, p)), lo, hi, solids):
				continue
			var hit := space.intersect_ray(PhysicsRayQueryParameters3D.create(p + Vector3.UP * BAND_LOW,
				p - Vector3.UP * BAND_LOW, Build.LAYER_WORLD))
			if not hit.is_empty():
				worst = maxf(worst, p.y - (hit["position"] as Vector3).y)
			elif space.intersect_ray(PhysicsRayQueryParameters3D.create(p + Vector3.UP * BAND_HIGH, p,
					Build.LAYER_WORLD)).is_empty():
				bare = true      # nor does it lie under the ground
	if bare:
		_geo_fail(label, "no ground within %.0f mm of the top of %s: it is drawn as ground and is not on the ground's layer"
			% [BAND_LOW * 1000.0, String(cs.get_parent().get_path()).replace("/root/", "")])
	if worst > FOOT_SINK:
		_geo_fail(label, "feet go %.0f mm into %s: it is drawn as ground and is not on the ground's layer"
			% [worst * 1000.0, String(cs.get_parent().get_path()).replace("/root/", "")])


## Distance (mm) from a floor point to the nearest disclosed solid footprint
## (0 inside one) or to the floor's edge.
static func _to_disclosed(p: Vector2, lo: Vector2, hi: Vector2, solids: Array) -> float:
	var best := minf(minf(p.x - lo.x, hi.x - p.x), minf(p.y - lo.y, hi.y - p.y))
	for s in solids:
		var dx := maxf(maxf(s["min"].x - p.x, 0.0), p.x - s["max"].x)
		var dy := maxf(maxf(s["min"].y - p.y, 0.0), p.y - s["max"].y)
		best = minf(best, Vector2(dx, dy).length())
	return best


## A box's top surface height above the scene point `p`'s (x, z): the highest of
## its upward faces' planes there (the lowest of them, the box being convex):
## for an upright box its top, for a tilted one (a ramp) the sloped face.
## Whether `cs` is a drawn step's collider (`Build.step`, in `Build.STEP_GROUP`).
static func _step(cs: CollisionShape3D) -> bool:
	return cs.get_parent() != null and cs.get_parent().is_in_group(Build.STEP_GROUP)


## Whether a box is a ramp: its top face tilted, but no steeper than the
## controller climbs (`Player.floor_max_angle`, 52°) -- a floor to walk up, not
## an obstacle.
static func _ramp(cs: CollisionShape3D) -> bool:
	var up := 0.0
	for axis in range(3):
		up = maxf(up, absf(cs.global_transform.basis[axis].normalized().y))
	return up < 0.9995 and up >= cos(deg_to_rad(52.0))


static func _box_top(cs: CollisionShape3D, p: Vector3) -> float:
	var e: Vector3 = (cs.shape as BoxShape3D).size * 0.5
	var xf := cs.global_transform
	var best := INF
	for axis in range(3):
		for s in [-1.0, 1.0]:
			var nrm: Vector3 = xf.basis[axis].normalized() * s
			if nrm.y < 0.2:
				continue
			var p0: Vector3 = xf.origin + xf.basis[axis] * e[axis] * s
			best = minf(best, p0.y - (nrm.x * (p.x - p0.x) + nrm.z * (p.z - p0.z)) / nrm.y)
	return best


static func _inside(cs: CollisionShape3D, local: Vector3) -> bool:
	if cs.shape is BoxShape3D:
		var e: Vector3 = (cs.shape as BoxShape3D).size * 0.5
		return absf(local.x) <= e.x + 0.001 and absf(local.z) <= e.z + 0.001
	if cs.shape is CylinderShape3D:
		var r: float = (cs.shape as CylinderShape3D).radius
		return Vector2(local.x, local.z).length() <= r + 0.001
	return true


static func _shape_aabb(cs: CollisionShape3D) -> AABB:
	if cs.shape == null:
		return AABB()
	var local := AABB()
	if cs.shape is BoxShape3D:
		var s: Vector3 = (cs.shape as BoxShape3D).size
		local = AABB(-s * 0.5, s)
	elif cs.shape is CylinderShape3D:
		var c := cs.shape as CylinderShape3D
		local = AABB(Vector3(-c.radius, -c.height * 0.5, -c.radius), Vector3(c.radius * 2, c.height, c.radius * 2))
	elif cs.shape is SphereShape3D:
		var r: float = (cs.shape as SphereShape3D).radius
		local = AABB(Vector3(-r, -r, -r), Vector3(r, r, r) * 2.0)
	elif cs.shape is CapsuleShape3D:
		var k := cs.shape as CapsuleShape3D
		local = AABB(Vector3(-k.radius, -k.height * 0.5, -k.radius), Vector3(k.radius * 2, k.height, k.radius * 2))
	else:
		var mesh := cs.shape.get_debug_mesh()
		if mesh == null:
			return AABB()
		local = mesh.get_aabb()
	return cs.global_transform * local


static func _v2(v: Variant) -> Vector2:
	if typeof(v) == TYPE_VECTOR3:
		return Vector2.ZERO
	if typeof(v) != TYPE_DICTIONARY:
		return Vector2.ZERO
	return Vector2(float(v.get("x", 0)), float(v.get("y", 0)))
