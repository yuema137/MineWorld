extends SceneTree

## The 2D walker with a real key held, at every time scale the host offers, against a stand-in server that keeps the
## published numbers: a stride of 2 m, and a budget of ten requests a second with little in hand (#1050). About 8 s.
##
##   godot --headless --path clients/2d --script res://scripts/harness/key_reports_check.gd
##
## It counts wall seconds, as the server does: run it without `--fixed-fps`, under which it fails whatever the walker does.
## `--max-fps` is fine.
##
## The body has to walk on at the speed its strides can be reported at, and nothing it asks for may be refused on the way;
## nor may it ask too often at the wall where the street ends. (There the world stops the body short of what it accepted,
## so the client may be a stride ahead of it for a moment.)
##
## The cadence itself is held to the numbers `server/PROTOCOL.md` §6.2 names, written here again and never read from
## `MineWorldKeyReports`: at x1 a report every 0.5 m; at x8 one every eighth of a second; never two within a tenth of a second,
## also when the keys change direction all the time; a held key never leaves the body
## standing for a frame; and the body is as fast as those numbers let it be.

const Town := preload("res://scripts/town.gd")
const PlainProjection := preload("res://scripts/projection.gd")
const Walker := preload("res://scripts/walker.gd")
const SCALES: Array[int] = [1, 8, 12, 24, 60]
const STANDIN_STRIDE_M := 2.0
const STANDIN_PER_S := 10.0
const STANDIN_BURST := 5.0
const HOLD_MS := 6000
const WALL_M := 60.0
const SAID_STRIDE_M := 1.9
const SAID_M := 0.5
const SAID_PER_S := 8.0
const SAID_GAP_S := 0.1
const WALKER_DT_S := 1.0 / 30.0  ## the walker steps no longer than this, so a slow frame slows the body
const TURNS_MS := 1500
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
	var let := 0
	var free_let := 0
	var longest_step_m := 0.0
	var may_m := 0.0  ## how far the published numbers let the body come
	var least_gap_s := INF
	var stood := 0
	var _clock_s := 0.0
	var _asked_s := -INF
	var _was := Vector2.INF
	var _in_hand := STANDIN_BURST
	var _last_ms := Time.get_ticks_msec()
	var _waiting: Array = []

	func move(_to: String, local: Dictionary, _yaw: Variant) -> String:
		asked += 1
		least_gap_s = minf(least_gap_s, _clock_s - _asked_s)
		_asked_s = _clock_s
		_waiting.append(["t%d" % asked, town.to_plan("street", local)])
		return "t%d" % asked

	func see() -> void:
		walker.observe(Seen.new(town.local_in("street", at)))

	func _process(delta: float) -> void:
		_clock_s += delta
		var dt := minf(delta, WALKER_DT_S)
		var step_m: float = minf(walker.drawn_speed(), SAID_STRIDE_M / (SAID_GAP_S + dt)) * dt
		may_m += step_m
		longest_step_m = maxf(longest_step_m, step_m)
		stood += int(walker.body_plan == _was)
		_was = walker.body_plan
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
				let += 1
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
	await process_frame
	await process_frame
	for scale in SCALES:
		cases[scale].stood = 0
		cases[scale].may_m = 0.0
	var began := Time.get_ticks_msec()
	while Time.get_ticks_msec() - began < FREE_MS:
		await process_frame
	var free_s := (Time.get_ticks_msec() - began) / 1000.0
	for scale in SCALES:
		cases[scale].free_m = cases[scale].at.x
		cases[scale].free_let = cases[scale].let
		# what it has not reported yet is less than a stride
		_check(cases[scale].free_m >= 0.97 * cases[scale].may_m - STANDIN_STRIDE_M,
			"x%d: %.1f m of %.1f" % [scale, cases[scale].free_m, cases[scale].may_m])
		_check(cases[scale].stood == 0, "x%d: the body stood for %d frames" % [scale, cases[scale].stood])
	while Time.get_ticks_msec() - began < HOLD_MS:
		await process_frame
	Input.action_release("move_right")
	began = Time.get_ticks_msec()
	while Time.get_ticks_msec() - began < TURNS_MS:
		for action: String in ["move_left", "move_up"]:
			Input.action_press(action)
			await process_frame
			await process_frame
			Input.action_release(action)
	for scale in SCALES:
		var case: Case = cases[scale]
		print("KEYS x%d: %.1f m in %.1f s with %d reports; %d in all, %.3f s apart at least, %d refused" % [scale,
			case.free_m, free_s, case.free_let, case.asked, case.least_gap_s, case.refused.size()])
		_check(case.refused.is_empty(), "x%d: refused %s" % [scale, case.refused])
		_check(case.least_gap_s >= SAID_GAP_S - 0.001, "x%d: two reports %.3f s apart" % [scale, case.least_gap_s])
	_check_every(cases[1], 1, SAID_M)
	_check_every(cases[8], 8, cases[8].walker.drawn_speed() / SAID_PER_S)
	print("key_reports_check: ", "PASS" if _fails == 0 else "FAIL")
	quit(1 if _fails else 0)


## The body reports every `said_m`: at the first frame from there on, so up to a step of the frame later.
func _check_every(case: Case, scale: int, said_m: float) -> void:
	# the first report tells the turn the body makes as it sets off
	var every_m := case.free_m / maxi(1, case.free_let - 1)
	_check(every_m > said_m - 0.02 and every_m < said_m + case.longest_step_m + 0.02,
		"x%d: a report every %.2f m, not %.2f" % [scale, every_m, said_m])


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
