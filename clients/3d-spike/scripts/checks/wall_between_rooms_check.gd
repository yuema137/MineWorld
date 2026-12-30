extends SceneTree

## One wall stands between two plainly drawn rooms (#1026), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/wall_between_rooms_check.gd
##
## A made-up works: two halls side by side, a drying loft behind the second that leads back to the first out of line, and a loft
## whose doorway is in a wall of the same side as the first hall's. The doorway points lie 0.25 m, 0.9 m and 0.4 m inside
## their floors and the wall is 0.35 m thick, so no bundled world's distance passes here by habit.
##
## 1. Layout: joined floors are one wall apart, the doorway points opposite each other; a place keeps the origin it was
##    first drawn with; the doorways out of line are named with their distance.
## 2. Drawing: no wall stands in the open floor of another room, no two faces lie in one plane, a wall's opening is where
##    the doorway is, drawn and invisible, and there is ground all the way through.
## 3. Crossing, through the slice's own link with a made-up server that lets nobody stand nearer to an edge than a body's
##    radius: asked for at the near edge, once each way, reported on a floor always; refused, and turned round in the
##    strip; let across long before the new place is seen, it waits at the end of the strip; through a doorway out of line
##    the body is put where the server has it.
## 4. The bundled worlds, from their recorded places: the same as 2.
##
## Prints `[FAIL] …` lines and `wall_between_rooms_check: PASS|FAIL`; exits non-zero on a failure.

const THICK := 0.35
const SAME_M := 0.001
## One step of a walking body at 60 steps a second.
const STEP_M := 0.025
## The server tells what is seen at least every so many steps.
const SEEN_EVERY := 6
## Rooms whose floors the world's own data lays edge to edge, with no room for a wall between them, so that the wall of one
## stands in the other: world -> how many such pairs at most.
const LAID_OVER := {"lakeside without its art": 6}
## The made-up world: place -> [floor west, south, east, north; doorways (x, y, to, there x, there y)], mm.
const WORKS := {
	"press-hall": [0, 0, 7000, 5000, [6100, 2000, "paint-hall", 250, 3000], [2000, 4600, "drying-loft", 3000, 3600],
		[1500, 400, "loft", 1000, 400]],
	"paint-hall": [0, 0, 4000, 6000, [250, 3000, "press-hall", 6100, 2000], [2000, 5600, "drying-loft", 1000, 400]],
	"drying-loft": [0, 0, 5000, 4000, [1000, 400, "paint-hall", 2000, 5600], [3000, 3600, "press-hall", 2000, 4600]],
	"loft": [0, 0, 3000, 3000, [1000, 400, "press-hall", 1500, 400]],
}

var _fails := 0
var _through := 0
var _steps := 0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	var usual := PlaceWall.thickness
	PlaceWall.thickness = THICK
	await _check_layout_and_drawing()
	await _check_crossing()
	await _check_refused()
	await _check_turned()
	await _check_not_seen_yet()
	await _check_out_of_line()
	PlaceWall.thickness = usual
	for world in RecordedWorld.all():
		await _check_world(world, false)
		await _check_world(world, true)
	var parts := 6 + RecordedWorld.all().size() * 2
	_check(_through == parts, "all %d parts of the check came to their end" % parts, "%d did" % _through)
	print("wall_between_rooms_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if _fails == 0 else 1)


# --- the made-up world ----------------------------------------------------------------------------

## What somebody standing at `at` (mm) in `place` perceives of it.
static func _seen(place: String, at := Vector2(1000, 1000), acted: Variant = null) -> MineWorldObservation:
	var row: Array = WORKS[place]
	var leads := row.slice(4).map(func(w: Array) -> Dictionary: return {"to": {"entity": w[2], "entity_type": "place"},
		"here": {"x": w[0], "y": w[1]}, "there": {"x": w[3], "y": w[4]}, "to_tags": [w[2]]})
	var shape := {"floor": {"min": {"x": row[0], "y": row[1]}, "max": {"x": row[2], "y": row[3]}}, "solids": []}
	return MineWorldObservation.new({"observer": "me", "at": 0, "events": [], "relations": [], "affordances": [],
		"self_location": {"place": {"entity": place, "entity_type": "place"}, "facing": null,
			"local": {"x": int(at.x), "y": int(at.y), "z": 0}},
		"entities": [{"id": place, "tags": [place], "components": [
			{"component_type": "passages", "entity": place, "schema_version": 1, "payload": {"leads_to": leads}},
			{"component_type": "place-shape", "entity": place, "schema_version": 1, "payload": shape}]}]}, acted)


func _check_layout_and_drawing() -> void:
	var stage := Node3D.new()
	root.add_child(stage)
	var layout := SliceLayout.new()
	layout.depiction = SlicePlainDepiction.new()
	var shells := SliceShells.new()
	var first := {}
	for place: String in ["press-hall", "paint-hall", "drying-loft", "press-hall", "loft", "drying-loft"]:
		var bound := layout.origins.duplicate()
		layout.learn(_seen(place))
		shells.observe(_seen(place), layout, stage)
		if first.has(place):
			_check(layout.origins[place] == first[place], "%s keeps the place it was first drawn in" % place, str(layout.origins[place]))
		first[place] = layout.origins[place]
		if place == "paint-hall":
			_check(bound.has(place) and bound[place] != first[place], "%s is moved once its own floor is known" % place, str(bound))
	_check_apart(layout, "press-hall", "paint-hall", true)
	_check_apart(layout, "paint-hall", "drying-loft", true)
	_check_apart(layout, "press-hall", "drying-loft", false)
	_check(layout.askew.has("press-hall>drying-loft") and float(layout.askew["press-hall>drying-loft"]["distance"]) > 1.0
		and layout.askew.has("drying-loft>press-hall"), "the second doorway into the drying loft is named with its distance", str(layout.askew))
	_check(layout.askew.has("loft>press-hall") and "do not face" in layout.askew["loft>press-hall"]["why"],
		"two doorways that do not face each other are named", str(layout.askew.keys()))
	_check(not layout.askew.has("press-hall>paint-hall"), "a doorway in line is not named", str(layout.askew))
	await _settle()
	var drawn := _drawn(shells, layout)
	for pair: Array in [["press-hall", "paint-hall"], ["paint-hall", "drying-loft"]]:
		var some := {}
		for place: String in pair:
			some[place] = drawn[place]
		_check_faces("%s and %s" % pair, some, _ground(stage))
		_check_inside("%s and %s" % pair, some, layout, 0)
		_check_way("%s and %s" % pair, some, layout, pair[0], pair[1])
		_check_way("%s and %s" % pair, some, layout, pair[1], pair[0])
	_check_ground(layout, "press-hall", "paint-hall", true)
	_check_ground(layout, "paint-hall", "drying-loft", true)
	stage.queue_free()
	await _settle()
	_through += 1


## The edges that face each other at the doorway from `a` to `b`, and the two doorway points.
func _check_apart(layout: SliceLayout, a: String, b: String, in_line: bool) -> void:
	var way := _way(a, b)
	var near := _edge(a, Vector2(way[0], way[1]))
	var far := _edge(b, Vector2(way[3], way[4]))
	var one: Vector3 = layout.to_scene(a, _mm(near[0]))
	var other: Vector3 = layout.to_scene(b, _mm(far[0]))
	var out := Vector3(near[1].x, 0.0, -near[1].y)
	var gap := (other - one).dot(out)
	var beside := absf((other - one).dot(out.cross(Vector3.UP)))
	_check((absf(gap - THICK) <= SAME_M and beside <= SAME_M) == in_line, "from %s to %s: the floors are %s" % [a, b,
		"one wall apart, the doorway points opposite" if in_line else "out of line"], "%.3f m apart, %.3f m beside" % [gap, beside])


# --- crossing -------------------------------------------------------------------------------------

## The server of the made-up world: one body, let through a doorway or not, and never nearer to an edge than its radius.
class Server extends MineWorldClient:
	var place := ""
	var at := Vector2.ZERO
	var closed := ""
	## [place before, place asked for, reported point (mm)]
	var moves: Array = []
	var open: Array = []
	var answered: Variant = null
	var waits := 0
	## How many steps the server's yes is ahead of the first look at the new place, and how many are left.
	var unseen_for := 0
	var unseen := 0

	func submit(_action: String, _target: Variant = null, payload: Variant = {}, _at: Variant = null) -> String:
		var to: Dictionary = payload["to"]
		moves.append([place, to["place"]["entity"], Vector2(to["local"]["x"], to["local"]["y"])])
		open.append("move-%d" % moves.size())
		submitted_request.emit(open[-1], {"action_type": SliceLink.MOVE_ACTION, "actor_location": to})
		return open[-1]

	func crossings() -> int:
		return moves.filter(func(m: Array) -> bool: return m[0] != m[1]).size()


func _begin(place: String, at: Vector2) -> Dictionary:
	var stage := Node3D.new()
	root.add_child(stage)
	var player := SlicePlayer.new()
	stage.add_child(player)
	player.set_physics_process(false)
	var link := SliceLink.new()
	link.player = player
	link.world_root = stage
	stage.add_child(link)
	link.start("ws://127.0.0.1:9", "visitor", "", "player")
	link.set_physics_process(false)
	link.client.set_process(false)
	var server := Server.new()
	stage.add_child(server)
	server.set_process(false)
	server.state = MineWorldClient.State.SEATED
	server.submitted_request.connect(link._on_submitted)
	link.client = server
	link.layout.depiction = SlicePlainDepiction.new()
	server.place = place
	server.at = at
	server.latest = _seen(place, at)
	link._on_observed(server.latest)
	return {"stage": stage, "player": player, "link": link, "server": server, "worst": 0.0, "asked_past": -INF}


## The server answers all it was asked, and tells where the body is.
func _answer(w: Dictionary) -> void:
	var server: Server = w["server"]
	var link: SliceLink = w["link"]
	var open := server.open.duplicate()
	server.open.clear()
	var last: Variant = server.answered
	for token: String in open:
		var asked: Array = server.moves[int(token.trim_prefix("move-")) - 1]
		var let: bool = asked[1] == server.place or asked[1] != server.closed
		last = "act-" + token
		if let:
			if asked[1] != server.place:
				server.unseen = server.unseen_for
			server.place = asked[1]
			server.at = _fits(asked[1], asked[2])
		link._on_resolved(token, last, {"accepted": {}} if let else {"rejected": "permission_denied"})
	server.answered = last
	if not open.is_empty() and server.unseen == 0:
		server.latest = _seen(server.place, server.at, last)
		link._on_observed(server.latest)


## The nearest point to `at` where a body fits in `place`, mm.
static func _fits(place: String, at: Vector2) -> Vector2:
	var row: Array = WORKS[place]
	var room := Player.CAPSULE_RADIUS * 1000.0
	return at.clamp(Vector2(row[0], row[1]) + Vector2.ONE * room, Vector2(row[2], row[3]) - Vector2.ONE * room)


## Walks `steps` steps along `way` (scene, a unit vector), the server answering `late` steps after it was asked. Returns
## where the body stood at every step.
func _walk(w: Dictionary, way: Vector3, steps: int, late := 4) -> Array[Vector3]:
	var player: SlicePlayer = w["player"]
	var link: SliceLink = w["link"]
	var server: Server = w["server"]
	var stood: Array[Vector3] = []
	for i in steps:
		_steps += 1
		player.end_glide()   # the drawing's own time does not run here
		player.wishes_to_move = true
		player.velocity = way * STEP_M * 60.0
		player.global_position += way * STEP_M
		link._physics_process(1.0 / 60.0)
		server.waits = server.waits + 1 if not server.open.is_empty() else 0
		if server.unseen > 0:
			server.unseen -= 1
			if server.unseen == 0:
				link._on_observed(_seen(server.place, server.at, server.answered))
		elif server.waits > late:
			_answer(w)
		elif _steps % SEEN_EVERY == 0:
			link._on_observed(_seen(server.place, server.at, server.answered))
		stood.append(player.global_position)
	return stood


func _off_floor(w: Dictionary) -> Array:
	return (w["server"] as Server).moves.filter(func(m: Array) -> bool:
		return m[2].distance_to(_fits(m[1], m[2])) > 1.0)


func _check_crossing() -> void:
	var w := _begin("press-hall", Vector2(6000, 2000))
	var link: SliceLink = w["link"]
	var server: Server = w["server"]
	var stood := _walk(w, Vector3.RIGHT, 100)
	_check(server.place == "paint-hall" and link.here == "paint-hall", "the body walks from one hall into the other", link.here)
	_check(server.crossings() == 1, "one crossing is asked for on the way there", "%d" % server.crossings())
	_check(_off_floor(w).is_empty(), "every report on the way there is a point where a body fits", str(_off_floor(w)))
	_check(link.correction.history.is_empty(), "no correction on the way there", str(link.correction.history))
	_check(stood[-1].x > 7.0 + THICK + 0.5 and _still(stood) <= 8, "it is held only for the answer", "%d steps, at %s" % [_still(stood), stood[-1]])
	stood = _walk(w, Vector3.LEFT, 100)
	_check(link.here == "press-hall" and server.crossings() == 2, "and back, with one more crossing", "%s, %d" % [link.here, server.crossings()])
	_check(_off_floor(w).is_empty() and link.correction.history.is_empty(), "and back: reported on a floor, no correction",
		"%s %s" % [_off_floor(w), link.correction.history])
	_check(stood[-1].x < 6.5 and _still(stood) <= 8, "and back: held only for the answer", "%d steps, at %s" % [_still(stood), stood[-1]])
	(w["stage"] as Node).queue_free()
	await _settle()
	_through += 1


## How many steps the body did not get on.
static func _still(stood: Array[Vector3]) -> int:
	var n := 0
	for i in range(1, stood.size()):
		n += 1 if stood[i].distance_to(stood[i - 1]) < STEP_M * 0.5 else 0
	return n


func _check_refused() -> void:
	var w := _begin("press-hall", Vector2(6000, 2000))
	(w["server"] as Server).closed = "paint-hall"
	var stood := _walk(w, Vector3.RIGHT, 80)
	_check(stood.all(func(p: Vector3) -> bool: return p.x <= 7.0 + SAME_M), "refused, the body never leaves its floor",
		"as far as %.3f" % stood.map(func(p: Vector3) -> float: return p.x).max())
	_check((w["server"] as Server).crossings() == 1, "the held key asks once", "%d" % (w["server"] as Server).crossings())
	(w["server"] as Server).closed = "press-hall"
	(w["link"] as SliceLink).player.wishes_to_move = false
	(w["link"] as SliceLink)._physics_process(1.0 / 60.0)
	_walk(w, Vector3.RIGHT, 80)
	_check((w["link"] as SliceLink).here == "paint-hall", "asked again once the door is open", (w["link"] as SliceLink).here)
	stood = _walk(w, Vector3.LEFT, 120)
	_check(stood.all(func(p: Vector3) -> bool: return p.x >= 7.0 + THICK - SAME_M), "refused on the way back, it never leaves the other floor",
		"as far as %.3f" % stood.map(func(p: Vector3) -> float: return p.x).min())
	(w["stage"] as Node).queue_free()
	await _settle()
	_through += 1


## Turned round in the strip: let back, it walks back; refused, it goes to the floor it belongs to.
func _check_turned() -> void:
	for closed in ["", "press-hall"]:
		var w := _begin("press-hall", Vector2(6000, 2000))
		var link: SliceLink = w["link"]
		var server: Server = w["server"]
		var guard := 0
		while link.player.global_position.x < 7.0 + THICK * 0.5 and guard < 200:
			_walk(w, Vector3.RIGHT, 1)
			guard += 1
		_check(guard < 200 and link.here == "paint-hall", "in the strip the body belongs to the hall it goes to", link.here)
		server.closed = closed
		var before := server.crossings()
		var stood := _walk(w, Vector3.LEFT, 40)
		_check(server.crossings() == before + 1, "turned round in the strip, one crossing back is asked for", "%d" % (server.crossings() - before))
		if closed == "":
			_check(link.here == "press-hall" and stood[-1].x < 7.0, "let back, it walks back", "%s at %s" % [link.here, stood[-1]])
		else:
			_check(link.here == "paint-hall" and stood[-1].x >= 7.0 + THICK, "refused, it stands on the floor it belongs to", "%s at %s" % [link.here, stood[-1]])
		_check(_off_floor(w).is_empty(), "turned round: every report is a point where a body fits", str(_off_floor(w)))
		(w["stage"] as Node).queue_free()
		await _settle()
	_through += 1


## Let across, but the new place is seen only half a second later: there is no floor to walk on to yet, so the body waits at
## the end of the strip, and walks on once it is seen.
func _check_not_seen_yet() -> void:
	var w := _begin("press-hall", Vector2(6000, 2000))
	var server: Server = w["server"]
	server.unseen_for = 30
	var guard := 0
	while server.unseen == 0 and guard < 200:
		_walk(w, Vector3.RIGHT, 1)
		guard += 1
	var stood := _walk(w, Vector3.RIGHT, 29)
	_check(guard < 200 and server.unseen == 1, "let across, the new place not seen yet", "%d steps, %d left" % [guard, server.unseen])
	_check(stood[-1].x > 7.0 + THICK * 0.5 and stood.all(func(p: Vector3) -> bool: return p.x <= 7.0 + THICK + SAME_M),
		"it walks through the strip and waits at its end", "at %s" % stood[-1])
	server.unseen_for = 0
	stood = _walk(w, Vector3.RIGHT, 40)
	_check((w["link"] as SliceLink).here == "paint-hall" and stood[-1].x > 7.0 + THICK + 0.5, "and walks on once it is seen",
		"%s at %s" % [(w["link"] as SliceLink).here, stood[-1]])
	_check(server.crossings() == 1 and _off_floor(w).is_empty() and (w["link"] as SliceLink).correction.history.is_empty(),
		"with one crossing and no correction", "%d %s %s" % [server.crossings(), _off_floor(w), (w["link"] as SliceLink).correction.history])
	(w["stage"] as Node).queue_free()
	await _settle()
	_through += 1


func _check_out_of_line() -> void:
	var w := _begin("press-hall", Vector2(6000, 2000))
	var link: SliceLink = w["link"]
	for place: String in ["paint-hall", "drying-loft"]:   # seen before, so that the drying loft has its place
		link.layout.learn(_seen(place))
	(w["server"] as Server).at = Vector2(2000, 4000)
	link._put_body("press-hall", {"x": 2000, "y": 4000, "z": 0})
	var stood := _walk(w, Vector3.FORWARD, 80)
	var at := link.layout.to_metres("drying-loft", link.player.global_position)
	_check(link.here == "drying-loft" and Rect2(0, 0, 5, 4).has_point(at), "through a doorway out of line the body is put on the other floor",
		"%s, %s of it" % [link.here, at])
	_check(stood.all(func(p: Vector3) -> bool: return p.z >= -5.0 - SAME_M or Rect2(0, 0, 5, 4).has_point(link.layout.to_metres("drying-loft", p))),
		"and stands on a floor at every step", str(stood[-1]))
	(w["stage"] as Node).queue_free()
	await _settle()
	_through += 1


# --- the bundled worlds --------------------------------------------------------------------------

## `plainly`: drawn from its disclosure alone, as a pack without art for it would.
func _check_world(world: String, plainly: bool) -> void:
	var w := RecordedWorld.draw(world, root, RecordedWorld.PLAIN_FAR_FIELD, SlicePlainDepiction.new() if plainly else null)
	if plainly:
		world += " without its art"
	await _settle()
	w.open_doors()
	await _settle()
	var drawn := _drawn(w.shells, w.layout)
	var laid_over := _check_inside(world, drawn, w.layout, int(LAID_OVER.get(world, 0)))
	_check_faces(world, drawn, _ground(w.drawn), laid_over)
	var ways := 0
	for place: String in w.layout.shapes:
		for g in w.layout.gaps(place):
			ways += 1
			_check(w.layout.in_line(place, g), "%s: the doorway from %s to %s is in line" % [world, place, g.to],
				str(w.layout.askew))
			_check_ground(w.layout, place, g.to, false)
			_check_way(world, drawn, w.layout, place, g.to, false)
	print("  %s: %d plainly drawn places, %d doorways with a wall between the floors" % [world, drawn.size(), ways])
	w.stage.queue_free()
	await _settle()
	_through += 1


# --- measuring -----------------------------------------------------------------------------------

## place -> the scene boxes of what is drawn of it.
func _drawn(shells: SliceShells, _layout: SliceLayout) -> Dictionary:
	var out := {}
	for place in shells.nodes:
		out[place] = _boxes(shells.nodes[place])
	return out


## The ground between the floors.
func _ground(stage: Node3D) -> Array:
	var node := stage.get_node_or_null(SliceShells.STRIPS_NAME)
	return _boxes(node) if node != null else []


static func _boxes(top: Node) -> Array:
	return top.find_children("*", "MeshInstance3D", true, false).map(func(n: MeshInstance3D) -> AABB:
		return n.global_transform * n.get_aabb())


## No wall of one place stands in the open floor of another, but for `allowed` pairs of places at most. Returns the pairs.
func _check_inside(label: String, drawn: Dictionary, layout: SliceLayout, allowed: int) -> Dictionary:
	var found := {}
	for place: String in drawn:
		for box: AABB in drawn[place]:
			if box.end.y - (layout.origins[place] as Vector3).y < 0.5:
				continue   # its floor
			for other: String in drawn:
				if other == place:
					continue
				var floor_d: Dictionary = layout.shapes[other]["floor"]
				var room := AABB(layout.to_scene(other, floor_d["min"]), Vector3.ZERO).expand(layout.to_scene(other, floor_d["max"]))
				room.size.y = 1.0
				if room.grow(-SAME_M * 2.0).intersects(box):
					found[[place, other]] = "a wall of %s in %s" % [layout.tags[place], layout.tags[other]]
	_check(found.size() <= allowed, "%s: walls of one room stand in another's floor in %d pairs of rooms, %d at most"
		% [label, found.size(), allowed], ", ".join(found.values()))
	if not found.is_empty():
		print("  %s: %s" % [label, ", ".join(found.values())])
	return found


## No face of one place's drawing lies in one plane with a face of another's, facing the same way, where the two overlap, but
## for the pairs `laid_over`.
func _check_faces(label: String, drawn: Dictionary, ground: Array, laid_over := {}) -> void:
	var all := []
	for place: String in drawn:
		for box: AABB in drawn[place]:
			all.append([place, box])
	for box: AABB in ground:
		all.append(["the ground between", box])
	var found := PackedStringArray()
	for i in all.size():
		for j in range(i + 1, all.size()):
			if all[i][0] == all[j][0] and all[i][0] != "the ground between":
				continue
			if laid_over.has([all[i][0], all[j][0]]) or laid_over.has([all[j][0], all[i][0]]):
				continue
			var a: AABB = all[i][1]
			var b: AABB = all[j][1]
			for axis in 3:
				var over := true
				for other in [(axis + 1) % 3, (axis + 2) % 3]:
					over = over and minf(a.end[other], b.end[other]) - maxf(a.position[other], b.position[other]) > SAME_M
				if over and (absf(a.position[axis] - b.position[axis]) < SAME_M or absf(a.end[axis] - b.end[axis]) < SAME_M):
					found.append("%s and %s across %s at %s" % [all[i][0], all[j][0], "xyz"[axis], a.intersection(b)])
	_check(found.is_empty(), "%s: no two faces lie in one plane" % label, "%d do: %s" % [found.size(), "; ".join(found.slice(0, 4))])


## From a step before the edge to a step behind the wall there is ground at every point.
func _check_ground(layout: SliceLayout, a: String, b: String, say: bool) -> void:
	for g in layout.gaps(a):
		if g.to != b:
			continue
		var space := root.world_3d.direct_space_state
		var holes := 0
		var points := 0
		for side in [-0.7, 0.0, 0.7]:
			for i in 21:
				var past := -0.3 + (PlaceWall.thickness + 0.6) * i / 20.0
				var at := g.here + g.out * (g.inside + past) + g._along() * float(side)
				var p := (layout.origins[a] as Vector3) + SliceLayout._across(at)
				var q := PhysicsRayQueryParameters3D.create(p + Vector3.UP * 1.0, p + Vector3.DOWN * 1.0, Build.LAYER_WORLD)
				var hit := space.intersect_ray(q)
				points += 1
				holes += 1 if hit.is_empty() or absf((hit["position"] as Vector3).y - p.y) > 0.2 else 0
		_check(holes == 0, "from %s to %s: ground at all %d points of the way" % [a, b, points], "%d have none" % holes, say)


## From 0.1 m before the edge to 0.1 m behind the wall, 1 m up, nothing stands across the way from `a` to `b`: neither what
## is drawn of the two places nor their invisible walls.
func _check_way(label: String, drawn: Dictionary, layout: SliceLayout, a: String, b: String, say := true) -> void:
	for g in layout.gaps(a):
		if g.to != b:
			continue
		var ends := []
		for past: float in [-0.1, PlaceWall.thickness + 0.1]:
			ends.append((layout.origins[a] as Vector3) + SliceLayout._across(g.here + g.out * (g.inside + past)) + Vector3.UP)
		var across := PackedStringArray()
		for place: String in [a, b]:
			for box: AABB in drawn.get(place, []):
				if box.intersects_segment(ends[0], ends[1]):
					across.append("drawn of %s at %s" % [layout.tags[place], box])
			for box: AABB in _unseen(place, layout):
				if box.intersects_segment(ends[0], ends[1]):
					across.append("an invisible wall of %s at %s" % [layout.tags[place], box])
		_check(across.is_empty(), "%s: the way from %s to %s is open" % [label, layout.tags[a], layout.tags[b]], "; ".join(across), say)


## The scene boxes that hold the body in `place`.
static func _unseen(place: String, layout: SliceLayout) -> Array:
	var node := SliceClientBodies.build(place, layout.shapes[place], layout.passages.get(place, []), layout)
	var out := []
	for body: StaticBody3D in node.get_children():
		if body.collision_layer == Build.LAYER_DISCLOSED:
			var size := ((body.get_child(0) as CollisionShape3D).shape as BoxShape3D).size
			out.append(AABB(body.position - size * 0.5, size))
	node.free()
	return out


static func _way(a: String, b: String) -> Array:
	return WORKS[a].slice(4).filter(func(w: Array) -> bool: return w[2] == b)[0]


## [the point of the floor's nearest edge beside `p` (mm), the edge's outward normal], by the plan's own numbers.
static func _edge(place: String, p: Vector2) -> Array:
	var row: Array = WORKS[place]
	var edges := [[Vector2(row[0], p.y), Vector2.LEFT], [Vector2(p.x, row[1]), Vector2(0, -1)], [Vector2(row[2], p.y), Vector2.RIGHT],
		[Vector2(p.x, row[3]), Vector2(0, 1)]]
	edges.sort_custom(func(x: Array, y: Array) -> bool: return p.distance_to(x[0]) < p.distance_to(y[0]))
	return edges[0]


static func _mm(v: Vector2) -> Dictionary:
	return {"x": v.x, "y": v.y}


func _settle() -> void:
	await physics_frame
	await physics_frame


func _check(ok: bool, what: String, detail := "", say := true) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] %s: %s" % [what, detail])
	elif say:
		print("  ok: %s" % what)
