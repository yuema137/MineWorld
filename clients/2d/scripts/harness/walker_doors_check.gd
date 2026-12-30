extends SceneTree

## The 2D walker at a doorway, with a real key held and a stand-in server that answers after a delay (#858). About 16 s.
##
##   godot --headless --path clients/2d --script res://scripts/harness/walker_doors_check.gd
##
## The stand-in judges as the server does: a move at most 2 m from where it has the body, a crossing from at most
## 2 m of the doorway and only into a place with room. In one case its request budget refuses the first crossing (#1158):
## that says nothing about the door, so the key held on asks again as soon as the budget admits it. `-- --walker=<res path>` checks another walker (a mutant).

const Town := preload("res://scripts/town.gd")
const PlainProjection := preload("res://scripts/projection.gd")
const DOOR := Vector2(3.0, -0.4)
const STANDIN_STRIDE_M := 2.0
const HOLD_MS := 8000


class Seen:
	extends MineWorldObservation
	var in_place := ""
	var local := {}

	func _init(place_id: String, at_local: Dictionary) -> void:
		super({})
		in_place = place_id
		local = at_local

	func place() -> String:
		return in_place

	func self_location() -> Dictionary:
		return {"local": local}

	func acted_through() -> Variant:
		return "1"

	func own_component(_type: String) -> Dictionary:
		return {}


class Case:
	extends Node
	var label := ""
	var delay_ms := 0
	var room := false
	var at := Vector2.ZERO
	var place := "street"
	var town: Town
	var walker: Node
	var asked := 0
	var inside := false
	var beyond := -INF     ## how far past the doorway the body was drawn before it was let in
	var depth := -INF      ## how far into the shop's footprint it was drawn before it was let in
	var _waiting: Array = []
	var _sent := 0
	var budget_after_ms := 0  ## the first crossing is refused by the budget, which admits the next after this long
	var _held_back_ms := 0
	var in_after_ms := -1     ## from that refusal until it was let in

	func move(to: String, local: Dictionary, _yaw: Variant) -> String:
		_sent += 1
		if to != place and not inside:
			asked += 1
		_waiting.append([Time.get_ticks_msec() + delay_ms, "t%d" % _sent, to, town.to_plan(to, local)])
		return "t%d" % _sent

	func see() -> void:
		walker.observe(Seen.new(place, town.local_in(place, at)))

	func _process(_delta: float) -> void:
		if not inside:
			beyond = maxf(beyond, walker.body_plan.y - DOOR.y)
			depth = maxf(depth, walker.body_plan.y - (town.footprints["shop"] as Rect2).position.y)
		while not _waiting.is_empty() and _waiting[0][0] <= Time.get_ticks_msec():
			var request: Array = _waiting.pop_front()
			var crossing: bool = request[2] != place
			var why := ""
			if at.distance_to(DOOR if crossing else request[3]) > STANDIN_STRIDE_M:
				why = "too_far_away"
			elif crossing and not room:
				why = "full"
			if crossing and budget_after_ms > 0 and _held_back_ms == 0:
				_held_back_ms = Time.get_ticks_msec()
				walker.refused(request[1], "rate_limited", budget_after_ms)
				continue
			if crossing and why == "" and _held_back_ms > 0 and not inside:
				in_after_ms = Time.get_ticks_msec() - _held_back_ms
			if why == "":
				inside = inside or crossing
				place = request[2]
				at = request[3]
			walker.resolved(request[1], {"accepted": {}} if why == "" else {"rejected": why}, "1")
			see()


var _fails := 0


func _init() -> void:
	_run()


func _run() -> void:
	await process_frame
	for action in Controls2D.WALK:
		if not InputMap.has_action(action):
			InputMap.add_action(action)
		for code in Controls2D.WALK[action]:
			var bound := InputEventKey.new()
			bound.physical_keycode = code
			InputMap.action_add_event(action, bound)
	var room := _case("room", 50, 1, true, -2.9)
	var fast := _case("room, twelve times as fast", 20, 12, true, -2.9)
	var full := _case("full, a slow connection", 400, 1, false, -3.6)
	var full_fast := _case("full, eight times as fast", 20, 8, false, -2.3)
	var budget := _case("room, the first crossing over the budget", 50, 1, true, -2.9)
	budget.budget_after_ms = 400
	await process_frame
	await _held([KEY_S])
	for open: Case in [room, fast]:
		_check(open.inside and open.asked == 1, open, "let in at the first request")
	_check(budget.inside and budget.asked == 2 and budget.in_after_ms >= 400 and budget.in_after_ms < 700, budget,
		"let in at the first request the budget admits, after %d ms" % budget.in_after_ms)
	_check(budget.beyond < -0.25, budget, "waits before the doorway meanwhile")
	_check(not full.inside and full.asked in [1, 2], full, "asks every few seconds")
	_check(full.beyond < -0.25, full, "waits before the doorway while the answer is on its way")
	_check(full_fast.asked in [1, 2], full_fast, "asks every few seconds")
	# Slantwise past the doorway, as one arrow key leads in the slanted town view.
	var slant := _case("full, walking slantwise past it", 50, 1, false, -2.6, 2.2)
	await process_frame
	await _held([KEY_S, KEY_D])
	# The walk of one answer's time is allowed: a report may be on its way when the body reaches the wall.
	_check(slant.depth <= 0.15, slant, "not drawn inside the full shop, %.2f m" % slant.depth)
	# The key is let go while the budget still holds the crossing back: the body stays before the doorway.
	var let_go := _case("room, the key let go while the budget waits", 50, 1, true, -1.6)
	let_go.budget_after_ms = 400
	await process_frame
	_press(KEY_S, true)
	var until := Time.get_ticks_msec() + HOLD_MS
	while let_go._held_back_ms == 0 and Time.get_ticks_msec() < until:
		await process_frame
	_press(KEY_S, false)
	await create_timer(1.5).timeout
	_check(let_go._held_back_ms > 0 and not let_go.inside and let_go.asked == 1 and let_go.beyond < -0.25, let_go,
		"stays before the doorway")
	print("walker_doors_check: ", "PASS" if _fails == 0 else "FAIL")
	quit(1 if _fails else 0)


func _case(label: String, delay_ms: int, scale: int, room: bool, from_y: float, from_x := DOOR.x) -> Case:
	var made := Case.new()
	made.label = label
	made.delay_ms = delay_ms
	made.room = room
	made.at = Vector2(from_x, from_y)
	made.town = Town.new()
	made.town.origins = {"street": Vector2i.ZERO, "shop": Vector2i(0, -4200)}
	made.town.passages = {
		"street": [{"to": "shop", "here": Vector2i(3000, 400), "there": Vector2i(3000, 4600)},
			{"to": "park", "here": Vector2i(15000, 400), "there": Vector2i.ZERO}],
		"shop": [{"to": "street", "here": Vector2i(3000, 4600), "there": Vector2i(3000, 400)}]}
	made.town.footprints = {"shop": Rect2(0, -0.8, 6, 5)}
	var path := "res://scripts/walker.gd"
	for given in OS.get_cmdline_user_args():
		if given.begins_with("--walker="):
			path = given.trim_prefix("--walker=")
	made.walker = load(path).new()
	made.walker.town = made.town
	made.walker.intents = made
	made.walker.projection = PlainProjection.new(PlainProjection.PLAN)
	made.walker.time_scale = scale
	root.add_child(made)
	root.add_child(made.walker)
	made.see()
	return made


func _held(keys: Array) -> void:
	for key in keys:
		_press(key, true)
	var until := Time.get_ticks_msec() + HOLD_MS
	while Time.get_ticks_msec() < until:
		await process_frame
	for key in keys:
		_press(key, false)


func _press(key: Key, down: bool) -> void:
	var event := InputEventKey.new()
	event.keycode = key
	event.physical_keycode = key
	event.pressed = down
	Input.parse_input_event(event)
	Input.flush_buffered_events()


func _check(ok: bool, case: Case, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] %s: %s (asked %d, in %s, %.2f m past the doorway)" % [case.label, what, case.asked, case.inside,
			case.beyond])
