extends SceneTree

## The 2D walker with a real key held, at every time scale the host offers, against a stand-in server that keeps the
## published numbers: a stride of 2 m, and a budget of ten requests a second with little in hand (#1050). About 7 s.
##
##   godot --headless --path clients/2d --script res://scripts/harness/key_reports_check.gd
##
## The body has to walk on at the speed its strides can be reported at, and nothing it asks for may be refused on the way;
## nor may it ask too often at the wall where the street ends. (There the world stops the body short of what it accepted,
## so the client may be a stride ahead of it for a moment.)

const Town := preload("res://scripts/town.gd")
const PlainProjection := preload("res://scripts/projection.gd")
const Walker := preload("res://scripts/walker.gd")
const SCALES: Array[int] = [1, 8, 12, 24, 60]
const STANDIN_STRIDE_M := 2.0
const STANDIN_PER_S := 10.0
const STANDIN_BURST := 5.0
const HOLD_MS := 6000
const WALL_M := 60.0
const FREE_MS := 2500  ## at the fastest the wall is about 3.7 s away


class Seen:
	extends MineWorldObservation
	var local := {}

	func _init(at_local: Dictionary) -> void:
		super({})
		local = at_local

	func place() -> String:
		return "street"

	func self_location() -> Dictionary:
		return {"local": local}

	func acted_through() -> Variant:
		return "1"

	func own_component(_type: String) -> Dictionary:
		return {}


class Case:
	extends Node
	var walker: Node
	var town: Town
	var at := Vector2.ZERO
	var refused := PackedStringArray()
	var asked := 0
	var free_m := 0.0
	var _in_hand := STANDIN_BURST
	var _last_ms := Time.get_ticks_msec()
	var _waiting: Array = []

	func move(_to: String, local: Dictionary, _yaw: Variant) -> String:
		asked += 1
		_waiting.append(["t%d" % asked, town.to_plan("street", local)])
		return "t%d" % asked

	func see() -> void:
		walker.observe(Seen.new(town.local_in("street", at)))

	func _process(_delta: float) -> void:
		var now := Time.get_ticks_msec()
		_in_hand = minf(STANDIN_BURST, _in_hand + (now - _last_ms) / 1000.0 * STANDIN_PER_S)
		_last_ms = now
		while not _waiting.is_empty():
			var request: Array = _waiting.pop_front()
			var why := ""
			if _in_hand < 1.0:
				why = "rate_limited"
			elif at.distance_to(request[1]) > STANDIN_STRIDE_M:
				why = "too_far_away"
			if why == "":
				_in_hand -= 1.0
				at = (request[1] as Vector2).min(Vector2(WALL_M, INF))
			elif why == "rate_limited" or at.x < WALL_M:
				refused.append(why)
			walker.resolved(request[0], {"accepted": {}} if why == "" else {"rejected": why}, "1")
			see()


var _fails := 0


func _init() -> void:
	_run()


func _run() -> void:
	await process_frame
	for code in [KEY_W, KEY_A, KEY_S, KEY_D]:
		var action: String = {KEY_W: "move_up", KEY_A: "move_left", KEY_S: "move_down", KEY_D: "move_right"}[code]
		if not InputMap.has_action(action):
			InputMap.add_action(action)
	var cases := {}
	for scale in SCALES:
		cases[scale] = _case(scale)
	await process_frame
	Input.action_press("move_right")
	var began := Time.get_ticks_msec()
	while Time.get_ticks_msec() - began < FREE_MS:
		await process_frame
	var free_s := (Time.get_ticks_msec() - began) / 1000.0
	for scale in SCALES:
		cases[scale].free_m = cases[scale].at.x
	while Time.get_ticks_msec() - began < HOLD_MS:
		await process_frame
	Input.action_release("move_right")
	for scale in SCALES:
		var case: Case = cases[scale]
		var speed := minf(case.walker.drawn_speed(), MineWorldKeyReports.STRIDE_M * MineWorldKeyReports.PER_S)
		print("KEYS x%d: %.1f m in %.1f s, %d asked, %d refused" % [scale, case.free_m, free_s, case.asked,
			case.refused.size()])
		_check(case.refused.is_empty(), "x%d: refused %s" % [scale, case.refused])
		_check(case.free_m >= 0.8 * speed * free_s, "x%d: %.1f m in %.1f s" % [scale, case.free_m, free_s])
	print("key_reports_check: ", "PASS" if _fails == 0 else "FAIL")
	quit(1 if _fails else 0)


func _case(scale: int) -> Case:
	var made := Case.new()
	made.town = Town.new()
	made.town.origins = {"street": Vector2i.ZERO}
	made.walker = Walker.new()
	made.walker.town = made.town
	made.walker.intents = made
	made.walker.projection = PlainProjection.new(PlainProjection.PLAN)
	made.walker.time_scale = scale
	root.add_child(made)
	root.add_child(made.walker)
	made.see()
	return made


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
		print("[FAIL] ", what)
