## `--slice-shell-door` (3D-UP T-2 and T-3, `.structured-coding/plans/mvp0/pr-3d-undrawn-seat-place.md` §5): a
## place behind a closed drawn door is drawn as a shell, and the door is a passage. On the real controller
## against a real server, never teleported, and naming no place: the doors walked are every closed drawn door
## the layout bound a shell behind, found from the street's own disclosed passages.
##
##   T-2  out onto the street if the seat is elsewhere; for each such door: the passage holds no art collider
##        and no occluder (C1, M-4); in through the door; the server's place becomes the shell's; the body
##        crossed the door's plane, past the façade skin (a body pressed against the door is a FAIL); the
##        shell is drawn from its disclosure, and its room holds no art collider and no occluder; out again
##   T-3  the shell's doorway lands on the door by the plan's doorway rule (0.40 m past the inner face,
##        held here, not taken from `SliceLayout`); no drawn piece of the shell stands in front of the façade
##        (it would pierce the frontage); every disclosed solid is drawn where the disclosure has it; the far
##        field is drawn (I-4)
##
## Prints `all shell-door checks pass` or `<n> SHELL-DOOR CHECKS FAILED` (`ci_godot.py`'s verdict form).
class_name SliceProbeShell
extends SliceProbeWorld

const SHELL_MODES := ["shell-door"]
## The plan's doorway rule (step-11 SD-D3): a doorway point stands 0.40 m in front of its door, on each side.
const PLAN_INSET := 0.40
## The project's scene-against-world tolerance (`SliceLayout.DOOR_MATCH`, the geometry probe's 150 mm).
const AGREE := 0.15
## How far in front of the façade's plane a drawn shell piece may reach: none (a millimetre for rounding).
const FACADE_SLACK := 0.001

var _shell_fails := 0


static func requested() -> bool:
	return requested_of(SHELL_MODES) != ""


func _modes() -> Array:
	return SHELL_MODES


func _run(mode: String) -> void:
	match mode:
		"shell-door": await _shell_door_check()
		_: await super(mode)


func _shell_door_check() -> void:
	print("== 3D-UP -- a place behind a closed drawn door, drawn as a shell and walked into ==\n")
	var link := slice.link
	if link == null:
		print("FAIL: no --server= given")
		return
	var waited := 0.0
	while waited < 20.0 and not link.is_placed():
		await get_tree().process_frame
		waited += get_process_delta_time()
	if not link.is_placed():
		print("FAIL: no first view after 20 s (%s)" % _where(link))
		return
	await _hold(0.8)
	var lay := link.layout
	print("seated   observer %s in %s; street %s" % [link.client.observer, _where(link), lay.street])
	if lay.street == "" or (link.here != lay.street and not await _cross(link, lay.street)):
		_fail("T-2", "could not step out onto the street (%s)" % _where(link))
		await _shell_verdict(link)
		return
	await _hold(0.5)
	var behind := []
	for p in lay.passages.get(lay.street, []):
		var to: String = p["to"]
		if lay.drawn_as.get(to, "") == SliceLayout.SHELL and int(lay.doors.get(to, -1)) >= 0:
			behind.append(to)
	print("bound    %s" % JSON.stringify(lay.drawn_as))
	print("behind   closed drawn doors with a shell behind them: %s" % [behind])
	if behind.is_empty():
		_fail("T-2", "no closed drawn door has a place bound behind it as a shell (R-1)")
	for place in behind:
		await _walk_in(link, place)
		if link.here == place and not await _walk_out(link, place):
			_fail("T-2", "could not walk back out of %s onto the street (%s)" % [place, _where(link)])
			break
	print("places   the server's place, as observed: %s" % [link.place_changes])
	await _shell_verdict(link)


## T-2 and T-3 for the place behind one closed door.
func _walk_in(link: SliceLink, place: String) -> void:
	var lay := link.layout
	var door := lay.door_of(place)
	var label := str(door[2])
	var sill: Vector3 = door[0]
	var outward := Vector3(sin(float(door[1])), 0.0, cos(float(door[1])))
	var depth: float = door[4] if door.size() > 4 else 0.0
	print("\n-- %s, behind the door %s (sill %s, depth %.2f m)" % [place, label, sill, depth])
	var passage := SliceShellDoors.passage(door)
	var before: Array[AABB] = [passage]
	_clear("passage before walking in", before)
	_no_art_in(passage, label)
	# to the door by the world's own route round the street's solids, then in through it on foot
	await _route_to(link, link.to_world(lay.street, SliceLayout.out_point(door) + outward * 0.8), 30.0, true)
	if not await _through_door(link, place, true):
		_fail("T-2", "the server did not put the player in %s through %s (%s)" % [place, label, _where(link)])
		return
	await _hold(0.8)
	var past := (sill - player.global_position).dot(outward)
	print("T-2      server place %s; the body %.2f m behind the door's plane (the skin %.2f m)"
		% [link.here, past, depth])
	if past <= depth:
		_fail("T-2", "the body did not cross the door: %.2f m behind its plane, the façade skin is %.2f m" % [past, depth])
	if lay.drawn_as.get(place, "") != SliceLayout.SHELL or not link.shells.nodes.has(place):
		_fail("T-2", "%s is not drawn as a shell from its disclosure once stood in (%s)" % [place, _where(link)])
		return
	var inside: Array[AABB] = [passage, link.shells.interior(place)]
	_clear("passage and room", inside)
	_doorway_rule(link, place, sill, outward, depth)
	_behind_facade(link, place, sill, outward)
	_solids_drawn(link, place)
	var far := get_tree().root.find_children("FarField", "", true, false)
	var shown := far.filter(func(n: Node) -> bool: return n is Node3D and (n as Node3D).is_visible_in_tree())
	print("T-3      far field: %d drawn, %d visible" % [far.size(), shown.size()])
	if shown.is_empty():
		_fail("I-4", "no far field is drawn while standing in the shell")


## Out of `place` onto the street through its door, on foot, as a player walks out: from a metre inside
## the doorway in one leg past the door's out-point. The server holds a body a radius inside its floor until
## the client reports it on the far side (the door's reveal is in no volume, so nothing is reported there),
## so a report sent just short of the floor's edge is corrected back; a player then walks on, and so does
## this: a second attempt from where the body stands. Run 1 of 2026-12-13 (`t2-a`) was stopped so.
func _walk_out(link: SliceLink, place: String) -> bool:
	var lay := link.layout
	var door := lay.door_of(place)
	var outward := Vector3(sin(float(door[1])), 0.0, cos(float(door[1])))
	for attempt in 2:
		await _walk_to(SliceLayout.in_point(door) - outward * 1.0, 10.0)
		await _walk_to(SliceLayout.out_point(door) + outward * 1.2, 8.0)
		print("         what last stopped the body: %s" % (_last_block if _last_block != "" else "nothing"))
		var t := 0.0
		while t < 3.0 and link.here == place:
			await get_tree().process_frame
			t += get_process_delta_time()
		print("T-2      walking out of %s, attempt %d: server place %s; the body at %s in %s's frame, in volume %s"
			% [place, attempt + 1, _where(link), JSON.stringify(link.to_world(place, player.global_position)),
			place, SliceWorld.place_at(slice.world, player.global_position)])
		if link.here == lay.street:
			return true
	return false


## C1 / M-4: no art collider is enabled and no occluder is visible in any of `regions`.
func _clear(what: String, regions: Array[AABB]) -> void:
	var colliders := 0
	var occluders := 0
	for n in slice.world.find_children("*", "CollisionShape3D", true, false):
		var cs := n as CollisionShape3D
		var body := cs.get_parent() as CollisionObject3D
		if body != null and body.collision_layer & Build.LAYER_ART != 0 and not cs.disabled and cs.shape != null \
				and SliceShellDoors.meets(cs.global_transform * cs.shape.get_debug_mesh().get_aabb(), regions):
			colliders += 1
			if colliders <= 3:
				print("         art collider %s still stands in the %s" % [body.get_path(), what])
	for n in slice.world.find_children("*", "OccluderInstance3D", true, false):
		var oi := n as OccluderInstance3D
		if oi.is_visible_in_tree() and oi.occluder != null \
				and SliceShellDoors.meets(oi.global_transform * _box_of(oi.occluder.get_vertices()), regions):
			occluders += 1
	print("C1       %s: %d art colliders, %d occluders" % [what, colliders, occluders])
	if colliders + occluders > 0:
		_fail("T-2", "the door is not a passage: %d art colliders and %d occluders in the %s"
			% [colliders, occluders, what])


## T-3 (red team C1 on #854, M-10): no art mesh of the depiction is drawn wholly inside the passage box,
## so no body walks through a drawn leaf. The meshes the door's opening hid are named with their sizes, so
## a leaf merged into a larger mesh (nothing hidden) is visible in the evidence.
func _no_art_in(passage: AABB, label: String) -> void:
	var within := passage.grow(SliceShellDoors.INSET)
	var drawn := 0
	for top in SliceWorlds.current.art if SliceWorlds.current != null else []:
		if not is_instance_valid(top):
			continue
		var all: Array = (top as Node).find_children("*", "MeshInstance3D", true, false)
		all.append(top)
		for n in all:
			var mi := n as MeshInstance3D
			if mi != null and mi.is_visible_in_tree() and mi.mesh != null \
					and within.encloses(mi.global_transform * mi.get_aabb()):
				drawn += 1
	var hidden := slice.link.shell_doors.hidden_meshes.filter(func(m: MeshInstance3D) -> bool:
		return is_instance_valid(m) and within.encloses(m.global_transform * m.get_aabb()))
	var sizes := hidden.map(func(m: MeshInstance3D) -> String:
		var s := (m.global_transform * m.get_aabb()).size
		return "%.2fx%.2fx%.2f" % [s.x, s.y, s.z])
	print("T-3      door %s: %d art meshes drawn inside its passage; %d hidden %s" % [label, drawn, hidden.size(), sizes])
	if drawn > 0:
		_fail("T-3", "%d art meshes are drawn inside the passage of %s: a body walks through them" % [drawn, label])


## T-3: the shell's own doorway point, by the plan's rule, PLAN_INSET past the door's inner face.
func _doorway_rule(link: SliceLink, place: String, sill: Vector3, outward: Vector3, depth: float) -> void:
	var lay := link.layout
	for q in lay.passages.get(place, []):
		if q["to"] != lay.street:
			continue
		var at := lay.to_scene(place, q["here"])
		var want := sill - outward * (depth + PLAN_INSET)
		var off := Vector2(at.x - want.x, at.z - want.z).length()
		print("T-3      doorway of %s at %s, the plan's rule puts it at %s: %.3f m apart" % [place, at, want, off])
		if off > AGREE:
			_fail("T-3", "the shell's doorway is %.3f m from where the plan puts it (over %.2f m)" % [off, AGREE])
		return
	_fail("T-3", "%s discloses no doorway back to the street" % place)


## T-3: no drawn piece of the shell reaches in front of the façade's plane.
func _behind_facade(link: SliceLink, place: String, sill: Vector3, outward: Vector3) -> void:
	var worst := -INF
	for n in (link.shells.nodes[place] as Node).find_children("*", "MeshInstance3D", true, false):
		var mi := n as MeshInstance3D
		var box := mi.global_transform * mi.get_aabb()
		for i in 8:
			worst = maxf(worst, (box.get_endpoint(i) - sill).dot(outward))
	print("T-3      the shell's nearest piece stands %.3f m behind the façade's plane" % -worst)
	if worst > FACADE_SLACK:
		_fail("T-3", "a drawn piece of the shell stands %.3f m in front of the façade: it pierces the frontage"
			% worst)


## T-3: every disclosed solid that names no furnishing is drawn as a box where the disclosure has it.
func _solids_drawn(link: SliceLink, place: String) -> void:
	var shape: Variant = link.client.latest.component_value(place, "place-shape")
	if typeof(shape) != TYPE_DICTIONARY:
		_fail("T-3", "%s discloses no place-shape" % place)
		return
	var boxes := []
	for n in (link.shells.nodes[place] as Node).find_children("*", "MeshInstance3D", true, false):
		var mi := n as MeshInstance3D
		boxes.append(mi.global_transform * mi.get_aabb())
	for s in shape.get("solids", []):
		if typeof(s) != TYPE_DICTIONARY or s.has("furnishing"):
			continue
		var a := link.layout.to_scene(place, s["min"])
		var b := link.layout.to_scene(place, s["max"])
		var want := AABB(a, Vector3.ZERO).expand(b)
		var best := INF
		for box in boxes:
			var off := maxf(absf(box.position.x - want.position.x), absf(box.end.x - want.end.x))
			off = maxf(off, maxf(absf(box.position.z - want.position.z), absf(box.end.z - want.end.z)))
			best = minf(best, off)
		print("T-3      solid %s..%s drawn within %.3f m" % [s["min"], s["max"], best])
		if best > AGREE:
			_fail("T-3", "the solid %s..%s is not drawn where the disclosure has it" % [s["min"], s["max"]])


func _fail(id: String, why: String) -> void:
	_shell_fails += 1
	print("%s FAIL  %s" % [id, why])


func _shell_verdict(link: SliceLink) -> void:
	print("\n%s" % ("all shell-door checks pass" if _shell_fails == 0
		else "%d SHELL-DOOR CHECKS FAILED" % _shell_fails))
	if _shell_fails > 0:
		_exit_code = 1
	link.client.disconnect_from_world("probe done")
	await _hold(0.2)


static func _box_of(vs: PackedVector3Array) -> AABB:
	if vs.is_empty():
		return AABB()
	var box := AABB(vs[0], Vector3.ZERO)
	for v in vs:
		box = box.expand(v)
	return box
