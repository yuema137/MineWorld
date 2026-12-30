extends SceneTree

## The player put somewhere by the world stands on the ground drawn there in the very frame it is put (#1180), headless:
##
##   godot --headless --path clients/3d-spike --script res://scripts/checks/player_placed_check.gd
##
## In each world of WORLDS, begun on its street, the real link puts the real player (`SliceLink._put_body`) at every seat's
## sit point, at every doorway, all over the street (its carriageway lies 0.14 m below its floor) and, in Lakeside, all over
## the places outdoors (the shore falls a metre to the water) and the rooms people live in. The player's node is then at
## most LIFT_M above the ground straight below it, and never under it by more than SUNK_M.
##
## Prints `[FAIL] …` lines and `player_placed_check: PASS|FAIL`; exits non-zero on a failure.

## World -> the tags of the places whose whole floor is tried, as the street's is, besides every seat.
const WORLDS := {"social-cafe": [], "lakeside": ["outdoor", "residential"]}
const LIFT_M := 0.05
const SUNK_M := 0.01
const GRID_M := 1.0
## Half a body's width.
const BODY_MM := 250.0

var fails := 0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	for world: String in WORLDS:
		await _world(world, WORLDS[world])
	print("player_placed_check: %s" % ("PASS" if fails == 0 else "FAIL"))
	await SliceQuit.when_drained(self, 0 if fails == 0 else 1)


func _world(world: String, everywhere: Array) -> void:
	var w := RecordedWorld.draw(world, root)
	var layout := SliceLayout.new()
	layout.depiction = w.depiction
	for o in w.seen:
		if o.place() == w.layout.street:
			layout.learn(o)
	for i in w.seen.size():
		for o in w.seen:
			layout.learn(o)
	var player := SlicePlayer.new()
	player.look_enabled = false
	player.scripted_look = true
	w.stage.add_child(player)
	var link := SliceLink.new()
	link.player = player
	link.world_root = w.drawn
	link.layout = layout
	await physics_frame
	await physics_frame
	var tried := 0
	for o in w.seen:
		var place := o.place()
		var points: Array = w.furnishings.sit_points.get(place, []).map(func(p: Dictionary) -> Dictionary: return p["at"])
		points.append_array(layout.passages[place].map(func(p: Dictionary) -> Dictionary: return p["here"]))
		if place == layout.street or everywhere.any(func(t: String) -> bool: return o.entity(place)["tags"].has(t)):
			points.append_array(_floor_of(o.component_value(place, "place-shape")))
		for at: Dictionary in points:
			link._put_body(place, at)
			_measure("%s, place %s, %s" % [world, place, at], player)
			tried += 1
	print("%s: %d points" % [world, tried])
	if tried == 0:
		_fail("%s: no point was tried" % world)
	link.free()
	w.stage.free()
	await process_frame


## Points GRID_M apart on the floor of a place's `shape`, none in or beside a solid.
func _floor_of(shape: Dictionary) -> Array:
	var floor_mm: Dictionary = shape["floor"]
	var solids: Array = shape.get("solids", []).map(func(s: Dictionary) -> Rect2:
		var least := Vector2(s["min"]["x"], s["min"]["y"])
		return Rect2(least, Vector2(s["max"]["x"], s["max"]["y"]) - least).grow(BODY_MM))
	var out := []
	var step := GRID_M * 1000.0
	var x := float(floor_mm["min"]["x"]) + step
	while x < float(floor_mm["max"]["x"]):
		var y := float(floor_mm["min"]["y"]) + step
		while y < float(floor_mm["max"]["y"]):
			if not solids.any(func(s: Rect2) -> bool: return s.has_point(Vector2(x, y))):
				out.append({"x": x, "y": y})
			y += step
		x += step
	return out


func _measure(what: String, player: SlicePlayer) -> void:
	var at := player.global_position
	var query := PhysicsRayQueryParameters3D.create(at + Vector3.UP, at + Vector3.DOWN, Build.LAYER_WORLD | Build.LAYER_WALK_AID)
	query.exclude = [player.get_rid()]
	var hit := player.get_world_3d().direct_space_state.intersect_ray(query)
	var off: float = INF if hit.is_empty() else at.y - hit["position"].y
	if off > LIFT_M or off < -SUNK_M:
		_fail("%s: the player is put %.0f mm above the ground" % [what, off * 1000.0])


func _fail(why: String) -> void:
	fails += 1
	print("[FAIL] ", why)
