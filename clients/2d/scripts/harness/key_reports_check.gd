extends SceneTree

## The 2D walker with a real key held, at every time scale the host offers, against a stand-in server that keeps the
## published numbers: a stride of 2 m, and a budget of ten requests a second with little in hand (#1050). About 60 s.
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
##
## Then the budget itself, as published and smaller, with a key held and with two keys tapped in turn twelve times a second
## (#1158): a stride the budget refuses is held back. The body is never put back for it, nothing is asked before the server
## said it would admit a request, and once the keys are let go the world has the body where it is drawn, also when it is the
## last report that was refused.
##
## A place clicked while the budget is used up is walked to once it admits the request: the newest click, once, and without
## a message. A key pressed meanwhile replaces it.

const Town := preload("res://scripts/town.gd")
const PlainProjection := preload("res://scripts/projection.gd")
const Walker := preload("res://scripts/walker.gd")
const SCALES: Array[int] = [1, 8, 12, 24, 60]
const STANDIN_STRIDE_M := 2.0
const STANDIN_PER_S := 10.0
const STANDIN_BURST := 5.0
## Requests a second and at once: the server's default, and smaller ones.
const BUDGETS: Array[Vector2] = [Vector2(10, 20), Vector2(10, 5), Vector2(3, 3)]
const BUDGET_MS := 3000  ## at the fastest 48 m: short of the wall
const TAP_MS := 1000.0 / 12.0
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
	var per_s := STANDIN_PER_S
	var burst := STANDIN_BURST
	var put_back := 0
	var early := 0  ## asked before the time the server gave with a refusal
	var _admits_ms := 0
	var _in_hand := STANDIN_BURST
	var _last_ms := Time.get_ticks_msec()
	var _waiting: Array = []
	var delay_ms := 0  ## until a request is answered
	var walks: Array = []  ## the places the server let the body walk to
	var walks_refused := 0
	var said := 0  ## refusals by the budget that the walker leaves to a message

	func walk_to(destination: Dictionary) -> String:
		asked += 1
		early += int(Time.get_ticks_msec() < _admits_ms)
		var place: Dictionary = destination["place"]
		_waiting.append(["t%d" % asked, town.to_plan("street", place["local"]), Time.get_ticks_msec() + delay_ms, true])
		return "t%d" % asked

	func move(_to: String, local: Dictionary, _yaw: Variant) -> String:
		asked += 1
		least_gap_s = minf(least_gap_s, _clock_s - _asked_s)
		_asked_s = _clock_s
		early += int(Time.get_ticks_msec() < _admits_ms)
		_waiting.append(["t%d" % asked, town.to_plan("street", local), Time.get_ticks_msec() + delay_ms, false])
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
		_in_hand = minf(burst, _in_hand + (now - _last_ms) / 1000.0 * per_s)
		_last_ms = now
		while not _waiting.is_empty() and _waiting[0][2] <= now:
			var request: Array = _waiting.pop_front()
			var why := ""
			if _in_hand < 1.0:
				why = "rate_limited"
			elif not request[3] and at.distance_to(request[1]) > STANDIN_STRIDE_M:
				why = "too_far_away"
			if why == "":
				_in_hand -= 1.0
				let += 1
				if request[3]:
					walks.append((request[1] as Vector2).snappedf(0.01))
				else:
					at = (request[1] as Vector2).min(Vector2(WALL_M, INF))
			elif why == "rate_limited" or at.x < WALL_M:
				refused.append(why)
			if why == "rate_limited":
				walks_refused += int(request[3])
				var after_ms := ceili((1.0 - _in_hand) / per_s * 1000.0)
				_admits_ms = now + after_ms
				said += int(not walker.refused(request[0], why, after_ms))
			else:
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
	await _budgets()
	await _clicks()
	print("key_reports_check: ", "PASS" if _fails == 0 else "FAIL")
	quit(1 if _fails else 0)


func _budgets() -> void:
	var held: Array[Case] = []
	for budget: Vector2 in BUDGETS:
		for scale: int in [1, 8, 24]:
			var case := _case(scale)
			case.per_s = budget.x
			case.burst = budget.y
			case._in_hand = budget.y
			case.walker.reconciled.connect(func(_place: String, _plan: Vector2) -> void: case.put_back += 1)
			held.append(case)
	await process_frame
	Input.action_press("move_right")
	var began := Time.get_ticks_msec()
	while Time.get_ticks_msec() - began < BUDGET_MS:
		await process_frame
	Input.action_release("move_right")
	var held_s := (Time.get_ticks_msec() - began) / 1000.0
	await _rest(held, "a key held")
	for case in held:
		var speed := minf(case.walker.drawn_speed(), SAID_STRIDE_M * minf(case.per_s, 1.0 / (SAID_GAP_S + 1.0 / 30.0)))
		_check(case.at.x >= 0.7 * speed * held_s, "%s: %.1f m in %.1f s at %.1f m/s" % [_named(case), case.at.x, held_s, speed])
	began = Time.get_ticks_msec()
	var taps := 0
	while Time.get_ticks_msec() - began < BUDGET_MS:
		var action: String = ["move_left", "move_right"][taps % 2]
		Input.action_press(action)
		while Time.get_ticks_msec() - began < (taps + 0.5) * TAP_MS:
			await process_frame
		Input.action_release(action)
		taps += 1
		while Time.get_ticks_msec() - began < taps * TAP_MS:
			await process_frame
	await _rest(held, "tapping")
	var refused := 0
	for case in held:
		refused += case.refused.size()
	_check(refused > 0, "no budget refused anything, so nothing was tried")
	# the last report of a short press meets an empty budget; no key is held any more to send another
	var before: Array[int] = []
	Input.action_press("move_right")
	for frame in 3:
		await process_frame
	Input.action_release("move_right")
	for case in held:
		before.append(case.refused.size())
		case._in_hand = -1.0
	await _rest(held, "the last report refused")
	for i in held.size():
		_check(held[i].refused.size() > before[i], "%s: the last report was not refused, so nothing was tried" % _named(held[i]))


## A key is let go with the budget used up, and places are clicked while the last report still waits.
func _clicks() -> void:
	const A := Vector2(3, 3)
	const B := Vector2(4, 1)
	# how long after the key the first click comes, what follows it at once or once the server has been asked for that
	# walk, and where the body is let walk in the end
	for row: Array in [["a click", 0, "", [A]], ["a click 60 ms later", 60, "", [A]], ["a click 150 ms later", 150, "", [A]],
			["a second click", 0, "click", [B]], ["a key", 0, "key", []]]:
		for delay_ms: int in [0, 60]:
			var cases: Array[Case] = []
			for budget: Vector2 in BUDGETS:
				cases.append(_budget_case(budget, delay_ms))
			await _empty_at_release(cases)
			await create_timer(row[1] / 1000.0).timeout
			for case in cases:
				case.walker.walk_to("street", A)
				if row[2] == "click":
					case.walker.walk_to("street", B)
			if row[2] == "key":
				await _tap("move_left")
			await _walked(cases, "%s, answers after %d ms" % [row[0], delay_ms], row[3])
	# The same once the server has been asked for the first walk, and before it refuses it.
	for budget: Vector2 in BUDGETS:
		for key: bool in [false, true]:
			var case := _budget_case(budget, 120)
			await _empty_at_release([case])
			case.walker.walk_to("street", A)
			var until := Time.get_ticks_msec() + 3000
			while not case._waiting.any(func(request: Array) -> bool: return request[3]) and Time.get_ticks_msec() < until:
				await process_frame
			case._in_hand = -1.0
			if key:
				await _tap("move_left")
			else:
				case.walker.walk_to("street", B)
			var what := "a %s while the walk is asked for" % ("key" if key else "second click")
			await _walked([case], what, [] if key else [B])


func _budget_case(budget: Vector2, delay_ms: int) -> Case:
	var case := _case(1)
	case.per_s = budget.x
	case.burst = budget.y
	case.delay_ms = delay_ms
	return case


func _empty_at_release(cases: Array[Case]) -> void:
	await process_frame
	await _tap("move_right")
	for case in cases:
		case._in_hand = -1.0


## Where the server has let the bodies walk in the end.
func _walked(cases: Array[Case], what: String, expected: Array) -> void:
	await create_timer(2.5).timeout
	for case in cases:
		var named := "%d/%d, %s" % [case.per_s, case.burst, what]
		_check(not case.refused.is_empty(), "%s: nothing was refused, so nothing was tried" % named)
		_check(cases.size() > 1 or case.walks_refused > 0, "%s: no walk was refused, so nothing was tried" % named)
		_check(case.walks == expected, "%s: walked to %s" % [named, case.walks])
		_check(case.said == 0, "%s: %d messages" % [named, case.said])
		_check(case.early == 0, "%s: asked %d times before the server would admit it" % [named, case.early])
		case.walker.queue_free()
		case.queue_free()


func _tap(action: String) -> void:
	Input.action_press(action)
	for frame in 3:
		await process_frame
	Input.action_release(action)


## The keys are let go: soon after, the world has every body where it is drawn, and none was put back.
func _rest(cases: Array[Case], what: String) -> void:
	await create_timer(1.0).timeout
	for case in cases:
		var named := "%s, %s" % [_named(case), what]
		print("BUDGET %s: %d asked, %d held back by the budget" % [named, case.asked, case.refused.size()])
		_check(case.refused.count("rate_limited") == case.refused.size(), "%s: refused %s" % [named, case.refused])
		_check(case.put_back == 0, "%s: the body was put back %d times" % [named, case.put_back])
		_check(case.early == 0, "%s: asked %d times before the server would admit it" % [named, case.early])
		_check(case.at.distance_to(case.walker.body_plan) < 0.01, "%s: the world has the body %.2f m from where it is drawn" % [
			named, case.at.distance_to(case.walker.body_plan)])


func _named(case: Case) -> String:
	return "%d/%d x%d" % [case.per_s, case.burst, case.walker.time_scale]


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
