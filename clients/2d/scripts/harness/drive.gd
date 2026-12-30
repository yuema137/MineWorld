extends Node

## The scripted checks (`./mineworld-2d --drive[=scenario]`): drive the real client against a real or
## stub server, print what happened, assert what step-13 §14.2 decided before measuring, exit
## non-zero on any failure. Headless by default; `--capture` (windowed) also writes stills.
##
## Output, one line each, for a person and for the Rust tests that read it:
## ```text
## REQUEST {token, request}      every request the client sent, as sent (the AC-W10 transcript)
## RESULT {token, result}        every answer; {token, refused} for a request the server refused before the world saw it
## PLACE <id> <tags>             the observer's place changed
## EVIDENCE {…}                  a measured fact a test compares against its own oracle
## SHOWN {…}                     what the client draws, as data (places, doorways as drawn, people,
##                               loose objects, each menu's offers)
## IDENTITY_WORLD {…}            instance, revision, people by id and name, EventIds seen (AC-15)
## [PASS] / [FAIL] what  detail  an assertion, with a fixed bound from the requirement (ARC-23)
## drive complete: PASS|FAIL
## ```
##
## Scenarios: `seated` (default), `walk`, `street`, `keys`, `clip` (with `--capture`), `strides`, `idle`, `click`, `home`, and 13b's
## `steps` and `panels` (`harness/interact.gd`, which adds `MENU`, `PANELS`, `TOAST`, `STEP` lines), and
## S20's `settings` and `display` (`harness/settings.gd`; `--marker` adds the marker-catalog walk,
## `--apply=<language>,<clock>,<W>x<H>` applies through the menu), and RL-e0's `farfield`
## (`harness/far_field_2d_check.gd`: the clear colour is never on screen; windowed), PR 13e's
## `join`, `blink`, `listen` and `town` (`harness/many.gd`, which adds `JOIN`, `JOIN_SCREEN`,
## `REFUSED`, `ENDED`, `SEAT`, `BUBBLE`, `NOTICE`, `SKIPPED`, `EVENTS` lines; started without `--seat`,
## any scenario first chooses through the join screen), and S29-f's `station`
## (`harness/station.gd`: into the station, its ticket office and its platform, by tag), and `plain-answers`,
## `held-walks`, `other-walk` and `refused-walk` (`harness/answers.gd`: answers a server seldom gives).
## Arguments: `--strides=n`, `--hold=seconds`, `--frame` (print the first observation as a `FRAME`
## line), `--steps=<file>`, `--requests=<file>`, `--sync=<dir>`, `--drop-doorway=<from>,<to>` (leave
## that doorway out of the drawn scene: the parity test's negative case). No scenario names a world's
## coordinates: every waypoint is derived from the disclosed passages.

const Capture := preload("res://scripts/harness/capture.gd")
const Interact := preload("res://scripts/harness/interact.gd")
const SettingsScenario := preload("res://scripts/harness/settings.gd")
const FarField2DCheck := preload("res://scripts/harness/far_field_2d_check.gd")
const StationScenario := preload("res://scripts/harness/station.gd")
const Many := preload("res://scripts/harness/many.gd")
const Answers := preload("res://scripts/harness/answers.gd")

## Fixed bounds, from the requirements, never from the quantity under test (ARC-23).
const POSITION_BOUND_M := 0.001
const DOOR_BOUND_PX := 2.0
const HEIGHT_BOUND_PX := 2.0
const CUTAWAY_BOUND_S := 1.0
const SETTLE_S := 1.2
## A figure does not turn and turn back within one pace of the gait (`people.gd` STRIDE_M).
const TURN_BACK_BOUND_M := 0.72
const TIMEOUT_S := 90.0

var app: Node
var _fails := 0
var _place := ""
var _place_changes := 0
var _place_changed_at := 0.0
var _results: Array = []
var _requests: Array = []
var _capture: Node = null
## Seconds from the latest place change to the first frame its façade was fully lifted, or -1.
var _lift_s := -1.0
var _disconnects := 0
var _observed_since_seated := false
var _interact: Node = null
## Every fact this client learned, by `EventId`, in arrival order (`IDENTITY_WORLD`).
var _events_seen: Array = []
## PR 13e's seat lines and scenarios (`harness/many.gd`).
var _many: Node = null


## A reconciliation being timed: where the world put the body, and frames drawn since.
var _reconcile: Dictionary = {}


func _on_reconciled(place: String, plan: Vector2) -> void:
	_reconcile = {"place": place, "plan": plan, "frames": 0}


## The walker's last accepted position, as of the frame before.
var _accepted := Vector2.INF


func _process(_delta: float) -> void:
	_accepted = app.walker.accepted_plan
	if not _reconcile.is_empty():
		var drawn: Variant = app.people.drawn_plan(app.people.observer)
		if drawn != null and (drawn as Vector2).distance_to(_reconcile["plan"]) <= POSITION_BOUND_M:
			print("EVIDENCE ", JSON.stringify({"reconciled": {"frames": _reconcile["frames"],
				"local": app.town.local_in(_reconcile["place"], _reconcile["plan"])}}))
			_reconcile = {}
		else:
			_reconcile["frames"] += 1
	if _lift_s < 0.0 and _place_changes > 0 and app.places.facade_alpha(_place) <= 0.01 \
			and app.places.facade_anchor(_place).size() > 0:
		_lift_s = _now() - _place_changed_at


func _ready() -> void:
	app.link.submitted.connect(func(token: String, request: Dictionary) -> void:
		_requests.append(request)
		print("REQUEST ", JSON.stringify({"token": token, "request": request})))
	app.link.resolved.connect(func(token: String, _a: String, result: Dictionary) -> void:
		_results.append(result)
		print("RESULT ", JSON.stringify({"token": token, "result": result, "t_ms": Time.get_ticks_msec(),
			"unix_ms": Many.unix_ms()})))
	app.link.refused.connect(func(code: String, token: String, _detail: String) -> void:
		if token == "" and app.link.state != "seated":
			return  # a refused join; once seated, a frame whose token the server could not read
		_results.append({"refused": code})
		print("RESULT ", JSON.stringify({"token": token, "refused": code, "t_ms": Time.get_ticks_msec(),
			"unix_ms": Many.unix_ms()})))
	app.link.observed.connect(_on_observed)
	app.walker.reconciled.connect(_on_reconciled)
	app.link.state_changed.connect(func(state: String, reason: String) -> void:
		if state == "reconnecting":
			_disconnects += 1
		_observed_since_seated = false
		print("STATE %s %s" % [state, reason]))
	app.link.welcomed.connect(func(observer: String, world: Dictionary) -> void:
		print("EVIDENCE ", JSON.stringify({"welcome": {"observer": observer,
			"instance": world.get("instance", ""), "revision": world.get("revision"),
			"took_over": app.link.took_over()}})))
	_many = Many.new()
	_many.drive = self
	_many.app = app
	add_child(_many)
	if app.options.has("capture"):
		_capture = Capture.new()
		_capture.app = app
		add_child(_capture)
	print("EVIDENCE ", SettingsScenario.evidence(app))
	_interact = Interact.new()
	_interact.drive = self
	_interact.app = app
	add_child(_interact)
	_run.call_deferred()


func _on_observed(observation: MineWorldObservation) -> void:
	_observed_since_seated = true
	for event in observation.events():
		if typeof(event) == TYPE_DICTIONARY and event.has("id"):
			_events_seen.append(String(event["id"]))
	var place := observation.place()
	if place != _place:
		if _place != "":
			_place_changes += 1
		_place = place
		_place_changed_at = _now()
		_lift_s = -1.0
		print("PLACE %s %s" % [place, ",".join(PackedStringArray(observation.entity(place).get("tags", [])))])


func _run() -> void:
	var scenario := String(app.options.get("drive", ""))
	if scenario == "":
		scenario = "seated"
	print("drive: scenario %s, presentation %s, variant %s" % [scenario,
		"none" if app.presentation.is_plain() else app.presentation.directory, app.presentation.variant])
	if scenario == "join":
		# PR 13e: no seat yet; the scenario operates the join screen (harness/many.gd).
		await _many.join()
		return _finish()
	if not app.options.has("seat"):
		await _many.choose()
	if not await _until(func() -> bool: return app.walker.placed, TIMEOUT_S):
		_check(false, "seated", "no observation placed the player within %d s" % TIMEOUT_S)
		return _finish()
	if app.options.has("frame"):
		# The raw observation, for pinning a component's exact JSON before a reader is written.
		print("FRAME ", JSON.stringify(app.latest.frame))
	report_identity()
	if app.options.has("drop-doorway"):
		_drop_doorway()
	match scenario:
		"walk":
			await _walk()
		"strides":
			await _strides(int(app.options.get("strides", "5")))
		"street":
			await _street(int(app.options.get("strides", "12")))
		"keys":
			await _key_walk(float(app.options.get("hold", "3")))
		"clip":
			await _clip(float(app.options.get("hold", "12")))
		"idle":
			await _seconds(float(app.options.get("hold", "6")))
			_report_self()
		"cast":
			# PR S26-c1: where the seat starts, everyone in view drawn from their disclosed look; with
			# --capture, a wide and a close still around the player.
			await _seconds(SETTLE_S)
			_check_seated()
			if _capture != null:
				await _capture.shoot("cast_wide", 1.3, app.walker.body_plan)
				await _capture.shoot("cast_close", 2.3, app.walker.body_plan)
		"click":
			await _click()
		"blink":
			await _many.blink()
		"listen":
			await _many.listen()
		"town":
			await _many.town()
		"home":
			await _home(String(app.options.get("exit", "click")))
		"steps":
			await _interact.steps(String(app.options.get("steps", "")))
		"panels":
			await _interact.panels()
		"farfield":
			# RL-e0 sec.6.4: once the town is drawn, the clear colour is never on screen. The hub's
			# extent is learned from the street, so step out of the starting place first.
			if await _out_to_hub():
				await _seconds(SETTLE_S)
				var check: Node = FarField2DCheck.new()
				check.app = app
				add_child(check)
				_fails += await check.run()
		"station":
			# S29-f: to the station by its tag, into the hall, the ticket office and the platform.
			var station: Node = StationScenario.new()
			station.drive = self
			station.app = app
			add_child(station)
			await station.run()
		"plain-answers", "held-walks", "other-walk", "refused-walk":
			var answers: Node = Answers.new()
			answers.drive = self
			answers.app = app
			add_child(answers)
			if scenario == "plain-answers":
				await answers.plain()
			elif scenario == "other-walk":
				await answers.other_walk()
			elif scenario == "refused-walk":
				await answers.refused_walk()
			else:
				await answers.held()
		"settings", "display", "controls":
			var settings: Node = SettingsScenario.new()
			settings.drive = self
			settings.app = app
			add_child(settings)
			if scenario == "settings":
				await settings.run()
			elif scenario == "controls":
				await settings.controls()
			else:
				await settings.display()
		_:
			await _seconds(SETTLE_S)
			_check_seated()
	_finish()


## Whether `start` and `other` are the world's only places as disclosed: each has exactly one passage, and it
## leads to the other.
func _two_places(start: String, other: String) -> bool:
	var here: Array = app.town.passages.get(start, [])
	var there: Array = app.town.passages.get(other, [])
	return app.town.passages.size() == 2 and here.size() == 1 and there.size() == 1 \
		and here[0]["to"] == other and there[0]["to"] == start


## The end of the walk in a two-place world: one place change, every stride accepted, the body steady and
## seated, with the same evidence line as the three-place walk.
func _walk_ends_in(place: String) -> void:
	var tags: Array = app.latest.entity(app.latest.place()).get("tags", [])
	print("EVIDENCE ", JSON.stringify({"entered": {"place": place, "tags": tags}}))
	var accepted := 0
	for result in _results:
		if result.has("accepted"):
			accepted += 1
	_check(accepted == _results.size() and accepted > 0, "every stride accepted", "%d of %d" % [accepted, _results.size()])
	_check(_place_changes == 1, "place changed once (two places)", "%d changes" % _place_changes)
	_check_facing_steady()
	_check_gait()
	print("EVIDENCE ", JSON.stringify({"walk": {"accepted": accepted, "results": _results.size(),
		"place_changes": _place_changes, "observer": app.latest.observer()}}))
	_check_seated()


## AC-W1's walk, with AC-W2 and AC-W12 checked on the way.
## Every waypoint is derived from the disclosed passages (12d moves the café's doorway, QD-11): out
## through the starting place's doorway and 1.5 m toward the middle of the street; to the nearest other
## doorway of the street (in market-town, the café's); and 2.5 m into the place behind it.
func _walk() -> void:
	var start: String = app.walker.body_place
	var exits: Array = app.town.passages.get(start, [])
	if exits.is_empty():
		_check(false, "walk", "the starting place discloses no doorway")
		return
	var street: String = exits[0]["to"]
	var exit_there: Vector2 = app.town.to_plan(street, {"x": exits[0]["there"].x, "y": exits[0]["there"].y})
	app.walker.walk_to(street, exit_there)
	if not await _walk_done("out onto the street"):
		return
	var centre: Vector2 = app.town.hub_extent().get_center()
	app.walker.walk_to(street, exit_there + (centre - exit_there).normalized() * 1.5)
	if not await _walk_done("into the street"):
		return
	await _seconds(SETTLE_S)
	# From the street, before the café: what the doorways read and how the façades are drawn (R-PK-1).
	_report_self()
	_check_facades()
	var door := Vector2i.ZERO
	var target := ""
	var nearest := INF
	for p in app.town.passages.get(street, []):
		var at: Vector2 = app.town.to_plan(street, {"x": p["here"].x, "y": p["here"].y})
		if p["to"] != start and at.distance_to(exit_there) < nearest:
			nearest = at.distance_to(exit_there)
			target = p["to"]
			door = p["here"]
	if target == "":
		# A world of two places joined by one doorway (the guide's Corner Shop: home and shop) has no street
		# beyond the first doorway: the walk out through it was the walk into the other place, so that is
		# where it ends (ON-c1, guide 6.4). Any other street with no second doorway is still refused.
		if _two_places(start, street):
			_walk_ends_in(street)
			return
		_check(false, "walk", "the street discloses no other doorway")
		return
	if _capture != null:
		await _capture.shoot("01_street_wide")
	var entry: Dictionary = app.town.passage(street, target)
	var in_dir: Vector2 = app.places.drawn[target]["in_dir"]
	# One walk, the server's route: round the shopfront's planters and terrace furniture and in through
	# the doorway (`walk-to`, ARC-75). The harness picks only the destination.
	var inside: Vector2 = app.town.to_plan(target, {"x": entry["there"].x, "y": entry["there"].y}) \
		+ in_dir * 2.5
	app.walker.walk_to(target, inside)
	if not await _walk_done("into the place behind %s" % door):
		return
	var tags: Array = app.latest.entity(app.latest.place()).get("tags", [])
	print("EVIDENCE ", JSON.stringify({"entered": {"place": target, "tags": tags}}))
	# Timed from the observation that changed the place to the first frame the façade is gone,
	# measured every frame by `_process`, not after the walk inside ends.
	_check(_lift_s >= 0.0 and _lift_s <= CUTAWAY_BOUND_S, "façade lifts on entering",
		"gone %.2f s after the place changed (bound %.1f s)" % [_lift_s, CUTAWAY_BOUND_S])
	await _seconds(SETTLE_S)
	var accepted := 0
	for result in _results:
		if result.has("accepted"):
			accepted += 1
	_check(accepted == _results.size() and accepted > 0, "every stride accepted", "%d of %d" % [accepted, _results.size()])
	_check(_place_changes == 2, "place changed twice", "%d changes" % _place_changes)
	_check_facing_steady()
	_check_gait()
	print("EVIDENCE ", JSON.stringify({"walk": {"accepted": accepted, "results": _results.size(),
		"place_changes": _place_changes, "observer": app.latest.observer()}}))
	_check_seated()
	if _capture != null:
		await _capture.shoot_interior()
		# Back out to the street, now that the café's tags are known, for its façade and terrace.
		var door_plan: Vector2 = app.town.to_plan(street, {"x": door.x, "y": door.y})
		var outward: Vector2 = (centre - door_plan).normalized()
		app.walker.walk_to(street, door_plan + outward * 4.5 + Vector2(outward.y, -outward.x) * 1.5)
		await _until(func() -> bool: return not app.walker.is_walking(), TIMEOUT_S)
		await _seconds(1.0)
		await _capture.shoot("02_cafe_door", 1.9, door_plan - outward * 1.5)


## A walk `1.9 × n` m east in the current place (the stub scenarios, AC-W5 … AC-W7), with how fast the
## body was drawn walking it.
func _strides(n: int) -> void:
	var from: Vector2 = app.walker.body_plan
	app.walker.walk_to(app.walker.body_place, from + Vector2(1.9 * n, 0.0))
	await _drawn_walk()
	await _seconds(SETTLE_S)
	_report_self()


## The longest frame, in seconds, that the client may draw short of its speed. It is written here and not read from
## `walker.gd`: a client with a wrong limit would otherwise choose which of its own frames are judged.
const LONGEST_FRAME_S := 1.0 / 30.0
## A frame longer than this, in seconds, is not compared with the engine's own time, nor is the one after it ([method _drawn_walk]).
const GAP_S := 0.1


## Follows the walk under way to its end, sampling the drawn body every frame, and prints `EVIDENCE {"drawn_walk": …}`:
## the drawn speed in metres per second of the wall clock, beside the speed the world disclosed and the time scale
## (`pr-research-parity.md` §4.6: drawn speed = disclosed speed × time scale; `client_2d.rs` holds it to ±5 %).
##
## The speed is a product of two parts, because the engine's time for one frame is not the wall time between two reads of
## a clock here: the engine evens its frame times out and catches up later, so on an uneven machine a long step can meet a
## short reading. Over the whole walk the two agree.
## - The metres of the frames drawn whole, over the engine's time for just those frames. `process_frame` comes before the
##   nodes' `_process`, so the step seen here was drawn in the frame before, with that frame's time.
## - The engine's time over the wall clock's, for the whole walk: an engine that runs fast or slow is seen here. The engine
##   drops time in a frame over 0.13 s, and gives the rest of a long frame to the next one, so a frame over `GAP_S` and
##   the one after it are left out of this part; `client_2d.rs` fails when what is left is the smaller part of the walk.
## A frame longer than `LONGEST_FRAME_S` is drawn slower on purpose: those are left out of the first part and counted
## (`stalls`), and `client_2d.rs` fails when they are the larger part.
## What a long frame draws is judged by its step alone: no step, however long its frame, is longer than the speed allows in
## `LONGEST_FRAME_S` (`longest_m`). A client too fast in long frames only, or without that limit, is seen there.
func _drawn_walk() -> void:
	var metres := 0.0
	var drawn_s := 0.0
	var frames := 0
	var stalls := 0
	var longest := 0.0
	var engine_s := 0.0
	var wall_s := 0.0
	var gap_s := 0.0
	var after_gap := false
	var before := 0.0
	var world_speed := 0.0
	var last: Vector2 = app.walker.body_plan
	var last_us := Time.get_ticks_usec()
	var deadline := _now() + TIMEOUT_S
	while app.walker.is_walking() and _now() <= deadline:
		await get_tree().process_frame
		var here: Vector2 = app.walker.body_plan
		var now_us := Time.get_ticks_usec()
		var wall := float(now_us - last_us) / 1e6
		var step := get_process_delta_time()
		if wall > GAP_S or after_gap:
			gap_s += wall
		else:
			engine_s += step
			wall_s += wall
		after_gap = wall > GAP_S
		var moved := here.distance_to(last)
		# Shorter than the walker's own jump to a world far ahead (`Walker.JUMP_M`, or half a second of walking).
		if before > 0.0 and moved < maxf(3.0, app.walker.world_speed() * float(app.walker.time_scale) * 0.5):
			longest = maxf(longest, moved)
		# A frame whose step ended on the position the world gave (`move_toward` arrived) is short of a
		# whole frame of walking, and a jump is no walk: neither is a sample.
		if moved > 1e-6 and moved < 1.0 and before > 0.0 and here.distance_to(app.walker._goal) > 1e-4:
			if before <= LONGEST_FRAME_S:
				frames += 1
				metres += moved
				drawn_s += before
			else:
				stalls += 1
		if app.walker._pacing:
			world_speed = app.walker.world_speed()
		last = here
		before = step
		last_us = now_us
	var rate := engine_s / maxf(wall_s, 1e-6)
	print("EVIDENCE ", JSON.stringify({"drawn_walk": {"speed_m_s": metres / maxf(drawn_s, 1e-6) * rate,
		"seconds": drawn_s, "engine_per_wall": rate, "wall_s": wall_s, "gap_s": gap_s, "frames": frames, "stalls": stalls, "longest_m": longest,
		"world_speed_m_s": world_speed, "time_scale": app.walker.time_scale}}))


## Out onto the street and along it (AC-W4: a test restarts the server under this walk). If the
## connection dropped, waits for the client's own reconnect before reporting.
func _street(n: int) -> void:
	var start: String = app.walker.body_place
	var exits: Array = app.town.passages.get(start, [])
	if exits.is_empty():
		_check(false, "street", "the starting place discloses no doorway")
		return
	var street: String = exits[0]["to"]
	var exit_there: Vector2 = app.town.to_plan(street, {"x": exits[0]["there"].x, "y": exits[0]["there"].y})
	app.walker.walk_to(street, exit_there)
	await _until(func() -> bool: return not app.walker.is_walking(), TIMEOUT_S)
	var centre: Vector2 = app.town.hub_extent().get_center()
	app.walker.walk_to(street, exit_there + (centre - exit_there).normalized() * 1.5)
	await _until(func() -> bool: return not app.walker.is_walking(), TIMEOUT_S)
	await _seconds(0.4)
	_report_self()
	var from: Vector2 = app.walker.body_plan
	app.walker.walk_to(app.walker.body_place, from + Vector2(1.9 * n, 0.0))
	await _until(func() -> bool: return not app.walker.is_walking(), TIMEOUT_S)
	if _disconnects > 0:
		var back := await _until(func() -> bool: return app.link.state == "seated" and _observed_since_seated, float(app.options.get("hold", "30")))
		_check(back, "reconnected", "%d disconnect(s), state %s" % [_disconnects, app.link.state])
	await _seconds(SETTLE_S)
	_report_self()


## The key path along the street (`pr-research-parity.md` §4.6 N2): out onto the street by the world's
## walk, then the arrow keys held for `hold` wall seconds along the street's longer side, toward its far
## end. The keys walk at the player's speed × the time scale and report a `move` every report distance
## (`MineWorldKeyReports`); `request_rate_2d.rs` reads the requests at scales 1 and 12.
func _key_walk(hold: float) -> void:
	var start: String = app.walker.body_place
	var exits: Array = app.town.passages.get(start, [])
	if exits.is_empty():
		_check(false, "keys", "the starting place discloses no doorway")
		return
	var street: String = exits[0]["to"]
	var exit_there: Vector2 = app.town.to_plan(street, {"x": exits[0]["there"].x, "y": exits[0]["there"].y})
	app.walker.walk_to(street, exit_there)
	await _until(func() -> bool: return not app.walker.is_walking(), TIMEOUT_S)
	var extent: Rect2 = app.town.hub_extent()
	var along := Vector2(1, 0) if extent.size.x >= extent.size.y else Vector2(0, 1)
	if (extent.get_center() - app.walker.body_plan).dot(along) < 0.0:
		along = -along
	var best: Array = []
	var best_dot := -2.0
	for combo in [["move_up"], ["move_down"], ["move_left"], ["move_right"]]:
		var screen: Vector2 = {"move_up": Vector2(0, -1), "move_down": Vector2(0, 1), "move_left": Vector2(-1, 0), "move_right": Vector2(1, 0)}[combo[0]]
		var d: float = app.projection.screen_dir_to_plan(screen).dot(along)
		if d > best_dot:
			best_dot = d
			best = combo
	print("EVIDENCE ", JSON.stringify({"keys": {"time_scale": app.walker.time_scale,
		"drawn_speed": app.walker.drawn_speed()}}))
	var seen := {"put_back": 0, "messages": 0}
	# a wall the body slides along also moves it, to somewhere new; a refused stride puts it back where it already was
	app.walker.reconciled.connect(func(_place: String, plan: Vector2) -> void:
		seen["put_back"] += int(plan.distance_to(_accepted) < 0.002))
	app.toasts.toasted.connect(func(_record: Dictionary) -> void: seen["messages"] += 1)
	var from: Vector2 = app.walker.body_plan
	var pressed := _now()
	for action in best:
		Input.action_press(action)
	await _seconds(hold)
	print("EVIDENCE ", JSON.stringify({"keys_walked": {"m": from.distance_to(app.walker.body_plan), "s": _now() - pressed}}))
	for action in best:
		Input.action_release(action)
	await _seconds(SETTLE_S)
	print("EVIDENCE ", JSON.stringify({"keys_seen": seen}))
	_report_self()


## A clip of the player's walk out onto the street and along it, with whoever else walks there (`--capture`, windowed;
## `pr-research-parity.md` §4.6): `hold` wall seconds recorded from the first `walk-to`, at the host's time scale.
func _clip(hold: float) -> void:
	await _seconds(SETTLE_S)
	if _capture == null:
		_check(false, "clip", "needs --capture")
		return
	var name := "walk_%dx" % app.walker.time_scale
	_capture.record(name, hold)
	await _street(int(app.options.get("strides", "20")))
	await _seconds(hold)


## The click path (AC-W10): clicking where a point is drawn asks to walk to that point.
## The player's own first minute, as `./mineworld-2d` starts it: seated at home, with only the room's
## one disclosed doorway known. Played through the real input path (a click on the screen, or the
## keys), never through the walker's API.
## 1. Click well past the room's far wall: the drawn floor must not change (F-9). The world may well
##    accept the walk — it discloses no extent for the room — and that is reported, not corrected.
## 2. Leave by the door, with a click on it (`--exit=click`) or by walking onto it with the keys
##    (`--exit=keys`): the observer's place must become the one the doorway leads to (F-10).
func _home(exit: String) -> void:
	await _seconds(SETTLE_S)
	var here: String = app.latest.place()
	var room: Dictionary = app.places.drawn.get(here, {})
	var doorways: Array = app.town.passages.get(here, [])
	if room.is_empty() or doorways.size() != 1:
		_check(false, "home", "not seated in a drawn room with one doorway: %s, %d doorway(s)" % [here, doorways.size()])
		return
	var p: Dictionary = doorways[0]
	var door: Vector2 = app.town.to_plan(here, {"x": p["here"].x, "y": p["here"].y})
	var floor_before: Rect2 = room["rect"]
	_check(app.places.has_method("door_drawn") and app.places.door_drawn(here, door), "the doorway is drawn", "at %s in %s" % [door, here])
	var in_dir: Vector2 = room["in_dir"]
	var beyond: Vector2 = door + in_dir * (floor_before.size.length() + 3.0)
	await _press_at(beyond)
	await _until(func() -> bool: return not app.walker.is_walking(), TIMEOUT_S)
	await _seconds(0.6)
	var floor_after: Rect2 = app.places.drawn.get(here, {}).get("rect", Rect2())
	_check(floor_after == floor_before, "the drawn floor stays put", "before %s, after %s" % [floor_before, floor_after])
	var body: Vector2 = app.walker.body_plan
	print("EVIDENCE ", JSON.stringify({"beyond_the_floor": {"place": app.latest.place(),
		"local": app.latest.self_location().get("local"), "outside_drawn_floor": not floor_before.has_point(body),
		"accepted": _results.filter(func(r: Dictionary) -> bool: return r.has("accepted")).size(),
		"results": _results.size()}}))
	if _capture != null:
		await _capture.shoot("07_home_interior", 1.6, floor_before.get_center())
	if exit == "keys":
		await _press_at(door + in_dir * 1.0)
		await _until(func() -> bool: return not app.walker.is_walking(), TIMEOUT_S)
		await _hold_keys_toward(door, p["to"])
	else:
		await _press_at(door)
	var out := await _until(func() -> bool: return app.latest.place() == p["to"] and not app.walker.is_walking(), 20.0)
	_check(out, "out through the door (%s)" % exit, "now in %s, the doorway leads to %s" % [app.latest.place(), p["to"]])
	await _seconds(SETTLE_S)
	_check(app.latest.place() == p["to"] and _place_changes == 1, "stays out (no bounce back)",
		"in %s after %d place change(s)" % [app.latest.place(), _place_changes])
	if _capture != null and out:
		await _seconds(SETTLE_S)
		await _capture.shoot("08_home_door", 1.6, door)
	_report_self()


## Holds the arrow keys whose direction on the screen best points the body at `door`, until the
## observer is in `to` or ten seconds pass.
func _hold_keys_toward(door: Vector2, to: String) -> void:
	var want: Vector2 = (door - app.walker.body_plan).normalized()
	var best: Array = []
	var best_dot := -2.0
	for combo in [["move_up"], ["move_down"], ["move_left"], ["move_right"], ["move_up", "move_left"],
			["move_up", "move_right"], ["move_down", "move_left"], ["move_down", "move_right"]]:
		var screen := Vector2.ZERO
		for action in combo:
			screen += {"move_up": Vector2(0, -1), "move_down": Vector2(0, 1), "move_left": Vector2(-1, 0), "move_right": Vector2(1, 0)}[action]
		var d: float = app.projection.screen_dir_to_plan(screen).dot(want)
		if d > best_dot:
			best_dot = d
			best = combo
	for action in best:
		Input.action_press(action)
	await _until(func() -> bool: return app.latest.place() == to, 10.0)
	for action in best:
		Input.action_release(action)


## A left click on the screen point where `plan` is drawn, through the viewport's input path.
func _press_at(plan: Vector2) -> void:
	var screen: Vector2 = app.get_viewport().get_canvas_transform() * app.projection.to_screen(plan)
	var press := InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.pressed = true
	press.position = screen
	press.global_position = screen
	# In the viewport's own coordinates (`in_local_coords`), as the canvas transform gives them.
	app.get_viewport().push_input(press, true)
	await _seconds(0.2)


func _click() -> void:
	await _seconds(SETTLE_S)
	var target: Vector2 = app.walker.body_plan + Vector2(1.0, 0.5)
	var screen: Vector2 = app.get_viewport().get_canvas_transform() * app.projection.to_screen(target)
	await _press_at(target)
	var asked: Variant = null
	if not _requests.is_empty():
		var to: Dictionary = _requests[-1]["payload"]["payload"]["to"]
		asked = app.town.to_plan(String(to["place"]["entity"]), to["local"])
	var miss: float = INF if asked == null else (asked as Vector2).distance_to(target)
	print("EVIDENCE ", JSON.stringify({"click": {"target": [target.x, target.y], "screen": [screen.x, screen.y],
		"asked": null if asked == null else [asked.x, asked.y], "requests": _requests.size()}}))
	_check(miss <= POSITION_BOUND_M, "a click asks for the clicked point", "miss %.4f m (bound %.3f)" % [miss, POSITION_BOUND_M])
	await _until(func() -> bool: return not app.walker.is_walking(), TIMEOUT_S)


## AC-W2 and AC-W12, checked against the newest observation.
func _check_seated() -> void:
	var observation: MineWorldObservation = app.latest
	_check(app.link.instance != "", "welcomed into a world", "instance %s" % app.link.instance)
	var listed := {}
	for entity in observation.entities():
		if String(entity.get("entity_type", "")) == "person":
			listed[String(entity.get("id", ""))] = entity
	for id in app.people.drawn_ids():
		_check(listed.has(id), "drawn only if perceived", "person %s" % id)
	for id in listed:
		var where: Variant = app.town.to_plan(observation.place(), listed[id].get("location", {}).get("local"))
		var drawn: Variant = app.people.drawn_plan(id)
		var miss: float = INF if where == null or drawn == null else (where as Vector2).distance_to(drawn)
		_check(miss <= POSITION_BOUND_M, "drawn where the server says", "%s miss %.4f m" % [id, miss])
		var name := observation.display_name(id)
		var label: String = app.people.label_of(id)
		_check(name != "" and label == name and label != id, "labelled by name", "%s → %s" % [id, label])
		var height_m: Variant = app.people.intended_height_m(id)
		if height_m != null:
			var px: float = app.people.drawn_height_px(id)
			var want: float = float(height_m) * app.projection.ppm
			_check(absf(px - want) <= HEIGHT_BOUND_PX, "drawn at its height", "%s %.1f px, want %.1f ± %.0f" % [id, px, want, HEIGHT_BOUND_PX])
	_check_painters_order(listed.keys())
	var missing := PackedStringArray()
	for role in app.presentation.bound_roles():
		var loaded: bool = not app.presentation.sprite(role).is_empty() or not app.presentation.directional(role).is_empty()
		if not loaded:
			missing.append(role)
	_check(missing.is_empty() and app.presentation.errors.is_empty(), "every bound role resolves",
		"%d roles, missing %s, errors %s" % [app.presentation.bound_roles().size(), missing, app.presentation.errors])
	_report_self()


## AC-W12's painter's order: of the two drawn people furthest apart down the screen, the nearer one
## (further south, lower on the screen) is drawn in front of the other.
func _check_painters_order(ids: Array) -> void:
	var near := ""
	var far := ""
	for id in ids:
		var plan: Variant = app.people.drawn_plan(id)
		if plan == null:
			continue
		var depth: float = app.projection.to_screen(plan).y
		if near == "" or depth > app.projection.to_screen(app.people.drawn_plan(near)).y:
			near = id
		if far == "" or depth < app.projection.to_screen(app.people.drawn_plan(far)).y:
			far = id
	if near == far:
		return  # one person in view (the apartments): nothing to order
	_check(app.people.drawn_behind(far, near) and not app.people.drawn_behind(near, far),
		"painter's order", "%s drawn in front of %s" % [near, far])


func _check_facades() -> void:
	var checked := 0
	for place in app.places.drawn:
		var anchor: Dictionary = app.places.facade_anchor(place)
		if anchor.is_empty():
			continue
		checked += 1
		var miss: float = (anchor["drawn"] as Vector2).distance_to(anchor["doorway"])
		_check(miss <= DOOR_BOUND_PX, "façade on its doorway", "%s miss %.2f px" % [place, miss])
	print("EVIDENCE ", JSON.stringify({"facades_checked": checked}))


## What the client shows, as data (the "one world, two views" rule): every place it draws and why,
## every doorway it draws (read from the scene, not the layout model: a doorway the model knows and the
## scene does not draw is not listed), every person with their label and position, every loose object
## it draws, and the offers each menu would list (the observer's own, then each drawn person's). The
## parity test (16e's `shown_parity.rs`) compares it with the 3D client's report of the same world;
## which keys are presentation-only is declared once, in `clients/protocol/ADOPTION.md` ("What a
## client reports it shows").
func _report_shown() -> void:
	var observation: MineWorldObservation = app.latest
	var here := observation.place()
	var places := []
	for place in app.places.drawn:
		places.append({"place": place, "drawn_as": app.places.drawn[place]["kind"],
			"tags": app.town.tags.get(place, PackedStringArray())})
	# The hub is drawn too, as the paving under everything, but it is no entry of `places.drawn` (that
	# holds what stands at a doorway of the hub). Seen from the street, the hub is the observer's own
	# place, which the parity test compares (16e shown_parity, market-town-street).
	var hub: String = app.town.hub()
	if hub != "" and not app.places.drawn.has(hub):
		places.append({"place": hub, "drawn_as": "paving", "tags": app.town.tags.get(hub, PackedStringArray())})
	var people := []
	for id in app.people.drawn_ids():
		var drawn: Variant = app.people.drawn_plan(id)
		people.append({"id": id, "label": app.people.label_of(id), "activity": app.people.activity_of(id),
			"look": app.people.look_of(id), "role": app.people.role_of(id),
			"local": null if drawn == null else app.town.local_in(here, drawn)})
	var objects := []
	for id in app.objects.drawn_ids():
		objects.append({"id": id, "kind": app.objects.shape_of(id)})
	var affordances := _menu_report(observation, observation.observer())
	for id in app.people.drawn_ids():
		if id != observation.observer():
			affordances.append_array(_menu_report(observation, id))
	print("SHOWN ", JSON.stringify({"place": here, "places": places,
		"doorways": app.places.drawn_doorways(), "doorway_labels": app.places.door_labels(),
		"people": people, "objects": objects, "affordances": affordances,
		"named": [_named_in("en"), _named_in("zh_Hans")]}))
	report_identity()


## My place's I-panel label and the door labels of its doorways in `locale`, the language restored after
## (`ARC-363`, pr-pdn AC-PDN-5): the world's own forms are selected by the language, never translated.
func _named_in(locale: String) -> Dictionary:
	var start := MineWorldText.language()
	MineWorldText.set_language(locale)
	var out := {"language": locale, "here": app.readers.place(app.latest.place()),
		"doorway_labels": app.places.door_labels()}
	MineWorldText.set_language(start)
	return out


## One subject's menu as `open` would build it: each offer with the server's verdict, in the server's
## order. The "… at…" entries repeat an offer and are left out; labels and `enabled` are presentation.
func _menu_report(observation: MineWorldObservation, subject: String) -> Array:
	var out := []
	for entry in app.menu.entries_for(observation, subject):
		if entry["kind"] == "aim":
			continue
		out.append({"subject": subject, "action_type": entry["action_type"], "target": entry["target"],
			"about": entry["about"], "complete": entry["complete"], "available": entry["available"],
			"reason": entry["reason"]})
	return out


## The 2D side of `AC-15` (PR 13f §4.3): the world instance and persisted revision this client shows,
## every person it was told of by id and disclosed name, and the facts it learned by `EventId`, in
## arrival order. Printed once seated and again after every `SHOWN`; a test checks each field
## against `GET /status` and the save.
func report_identity() -> void:
	var observation: MineWorldObservation = app.latest
	var people := {}
	for entity in observation.entities():
		if String(entity.get("entity_type", "")) == "person":
			var id := String(entity.get("id", ""))
			people[id] = observation.display_name(id)
	var revision: Variant = app.link.client.revision if app.link.client != null else null
	print("IDENTITY_WORLD ", JSON.stringify({"instance": app.link.instance, "revision": revision,
		"people": people, "events_seen": _events_seen}))


## `--drop-doorway=<from>,<to>` (harness only, Q-PAR-3): leave that doorway out of the drawn scene, so
## the parity test's negative case is a standing run. The doorway may be learned later in the run (the
## street's doorways are disclosed once the street is reached); one the layout never learned by the end
## of the run fails the drive by name.
func _drop_doorway() -> void:
	var named := String(app.options.get("drop-doorway", "")).split(",", false)
	if named.size() != 2:
		_check(false, "drop-doorway", "expected <from>,<to>, got %s" % app.options.get("drop-doorway"))
		return
	app.places.hide_doorway(named[0], named[1])


func _check_dropped_doorway() -> void:
	var named := String(app.options.get("drop-doorway", "")).split(",", false)
	if named.size() != 2:
		return
	var known := false
	for p in app.town.passages.get(named[0], []):
		known = known or p["to"] == named[1]
	var listed := false
	for d in app.places.drawn_doorways():
		listed = listed or (d["from"] == named[0] and d["to"] == named[1])
	_check(known and not listed, "drop-doorway", "%s -> %s %s" % [named[0], named[1],
		"is no doorway this client learned" if not known else
		("still drawn" if listed else "left out of the drawing")])


## The loose objects as drawn and as listed (AC-13d-1): every drawn object's shape, drawn point and
## disclosed `at` (local mm), the listed ids of the newest observation, and every motion drawn so far.
func _report_objects() -> void:
	var observation: MineWorldObservation = app.latest
	var listed := []
	var listing: Variant = observation.component_value(observation.place(), "loose-objects")
	if typeof(listing) == TYPE_ARRAY:
		for entry in listing:
			if typeof(entry) == TYPE_DICTIONARY:
				listed.append(app.objects.id_of(entry.get("object")))
	var drawn := []
	for id in app.objects.drawn_ids():
		var at: Vector3i = app.objects.disclosed_at(id)
		drawn.append({"id": id, "shape": app.objects.shape_of(id), "local": app.objects.drawn_local(id),
			"at": {"x": at.x, "y": at.y, "z": at.z}, "moving": app.objects.moving(id)})
	print("EVIDENCE ", JSON.stringify({"objects": {"place": observation.place(), "listed": listed,
		"drawn": drawn, "motions": app.objects.motions}}))


func _report_self() -> void:
	_report_shown()
	var observation: MineWorldObservation = app.latest
	var me := observation.observer()
	var drawn: Variant = app.people.drawn_plan(me)
	print("EVIDENCE ", JSON.stringify({"self": {"place": observation.place(),
		"local": observation.self_location().get("local"),
		"drawn_local": null if drawn == null else app.town.local_in(observation.place(), drawn),
		"body_local": app.town.local_in(app.walker.body_place, app.walker.body_plan),
		"passages": app.town.passage_count(), "instance": app.link.instance,
		"stale_frames_ignored": app.walker.stale_ignored}}))


## Out through the starting place's doorway onto the place it opens to, unless the hub is already
## known (the first leg of `_walk`; every waypoint from the disclosed passages).
func _out_to_hub() -> bool:
	if app.town.hub() != "":
		return true
	var start: String = app.walker.body_place
	var exits: Array = app.town.passages.get(start, [])
	if exits.is_empty():
		_check(false, "farfield", "the starting place discloses no doorway")
		return false
	var street: String = exits[0]["to"]
	var there: Vector2 = app.town.to_plan(street, {"x": exits[0]["there"].x, "y": exits[0]["there"].y})
	app.walker.walk_to(street, there)
	if not await _walk_done("out onto the street"):
		return false
	# A world whose places have one doorway each has no hub; its extremes are its drawn places'.
	var known := await _until(func() -> bool: return app.town.hub() != "", SETTLE_S * 3.0)
	print("EVIDENCE ", JSON.stringify({"farfield_hub": app.town.hub() if known else ""}))
	return true


func _walk_done(what: String) -> bool:
	var ended := await _until(func() -> bool: return not app.walker.is_walking(), TIMEOUT_S)
	if not ended:
		_check(false, "walk " + what, "did not finish in %d s" % TIMEOUT_S)
		return false
	for result in _results:
		if not result.has("accepted"):
			_check(false, "walk " + what, "the world refused a stride: %s" % JSON.stringify(result))
			return false
	await _seconds(0.4)
	return true




## The walking figure never turns and turns back within one pace (TURN_BACK_BOUND_M): a turn undone
## that soon is a flicker, not a walk (the 2D walk mirrored itself at strides the world resolved
## short). Read from what the client drew: every turn of the observer's figure along the walk.
func _check_facing_steady() -> void:
	var turns: Array = app.people.turns_of(app.people.observer)
	var before := {"away": false, "side": 1.0, "view": 1}
	var flickers: Array = []
	for i in range(turns.size()):
		var turn: Dictionary = turns[i]
		if i + 1 < turns.size():
			var back: Dictionary = turns[i + 1]
			# `view` is the walk sheet's facing (eight facings); a two-frame set records only away/side
			if back["away"] == before["away"] and back["side"] == before["side"] \
					and back.get("view", 1) == before.get("view", 1) \
					and float(back["at"]) - float(turn["at"]) < TURN_BACK_BOUND_M:
				flickers.append("%.2f m %s→%s" % [float(turn["at"]), JSON.stringify(before), JSON.stringify(turn)])
		before = turn
	print("EVIDENCE ", JSON.stringify({"facing": {"turns": turns.size(), "turned_back": flickers.size()}}))
	_check(flickers.is_empty(), "facing is steady",
		"%d turns, %d undone within %.2f m: %s" % [turns.size(), flickers.size(), TURN_BACK_BOUND_M, flickers])


## A walk-sheet figure walks with its whole leg cycle (PR vf-2d-walk-cycle): over the walk it drew
## every one of the sheet's cycle frames (it walked more than one cycle), and now, stopped, it stands
## in the standing frame. Read from what the client drew. A set without a walk sheet is reported only.
func _check_gait() -> void:
	var gait: Dictionary = app.people.gait_of(app.people.observer)
	print("EVIDENCE ", JSON.stringify({"gait": gait}))
	if gait.is_empty():
		return
	var cycles := float(gait["walked_m"]) / float(gait["cycle_m"])
	_check(cycles < 1.0 or int(gait["distinct"]) == int(gait["frames_per_cycle"]), "walk draws the whole cycle",
		"%d of %d cycle frames over %.1f cycles" % [gait["distinct"], gait["frames_per_cycle"], cycles])
	_check(bool(gait["standing"]), "stands still in the standing frame", "standing %s" % gait["standing"])


func _check(ok: bool, what: String, detail: String) -> void:
	if not ok:
		_fails += 1
	print("  [%s] %-30s %s" % ["PASS" if ok else "FAIL", what, detail])


func _finish() -> void:
	if app.options.has("drop-doorway"):
		_check_dropped_doorway()
	print("drive complete: %s" % ("PASS" if _fails == 0 else "FAIL"))
	get_tree().quit(0 if _fails == 0 else 1)


func _until(condition: Callable, limit_s: float) -> bool:
	var deadline := _now() + limit_s
	while not condition.call():
		if _now() > deadline:
			return false
		await get_tree().process_frame
	return true


func _seconds(s: float) -> void:
	await get_tree().create_timer(s).timeout


func _now() -> float:
	return Time.get_ticks_msec() / 1000.0
