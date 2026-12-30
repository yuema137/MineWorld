extends Node

## The player's body: a click becomes a `walk-to`, the keys become `move` requests, and the body follows
## the server.
##
## Acquisition, not rule (`ARC-47`). Going somewhere — a click on the floor or on a doorway, "Walk to
## <name>" — is one `walk-to` request: the server plans the route round the place's walls, furniture and
## loose objects and keeps it as the player's own `walking` record (`ARC-75`, step-11 SD-N12), and the
## world walks it, a stride a world second at the player's speed (`ARC-391`). This client plans no route,
## splits nothing and asks for no stride: while that record is disclosed it draws the body walking to each
## position the world gives, at the disclosed `speed_mm_s` × the time scale, and the walk is over when the
## record is gone (arrived, stalled, no route, replaced). A refused walk ends the walk, and the next
## observation puts the body where the world says (step-11 §7.1 rule 4). Nothing is retried.
##
## The keys are embodied input, not a walk: the body moves continuously at the player's own speed × the
## time scale (`pr-research-parity.md` Q-RP-2 A) and reports a `move` by the cadence both clients share
## (`MineWorldKeyReports`, `PROTOCOL.md` §6.2) or every REPORT_TURN_DEG, never running more than a stride ahead
## of the last accepted position. A `move` of the
## player's own ends any walk on the server, so the keys end the followed walk here too. On key release the
## body reports once. A doorway crossing the world refuses is not asked for again at every answer: held keys
## repeat it every few seconds (`MineWorldRefusedDoors`, #858), and the body is drawn on this side meanwhile.
##
## Positions are plan metres (`projection.gd`); requests are built in the place's own millimetres by
## `town.local_in` and sent by `intents.gd`, the only script that submits.

signal walk_ended(completed: bool)
## The walk keys were pressed (the first frame they are held): before the body moves, so a seated player can be
## stood up first (S34-e §5.5).
signal keys_pressed
## The walk keys were pressed while the world takes no step from the player: the body stays, and `reason` says why. Once a
## press.
signal kept_here(reason: Variant)
## The world put the body somewhere the client did not ask for, and the body followed (rule 4).
signal reconciled(place: String, plan: Vector2)

## The longest stride the keys run ahead of the last accepted position, in metres: under the server's
## MAX_STRIDE of 2 m (`PROTOCOL.md` §6.2).
const STRIDE_M := MineWorldKeyReports.STRIDE_M
## The world's walking speed when nothing discloses the player's own, metres per world second (movement's
## default, Weidmann 1993; `ARC-391`). Never a rule here: what the world walks is the world's.
const DEFAULT_SPEED := 1.34
## With the keys: report after this much turn too (the 3D slice's cadence).
const REPORT_TURN_DEG := 20.0
## Less than this travel since the last accepted position is no movement: nothing to report on release.
const MOVED_M := 0.002
## The server put the observer this far from the last accepted position: follow it (rule 4).
const RECONCILE_M := 0.15
## The body has reached the position it is drawn walking to (drawing only).
const ARRIVED_M := 0.02
## A frame computed before an accepted move: the old position to the millimetre, within this window.
const STALE_M := 0.002
const STALE_WINDOW_MS := 600
## A click this close to a disclosed doorway is a click on the door (it is drawn 1.1 m wide).
const DOOR_PICK_M := 0.8
## Walking with the keys this close to a doorway steps through it; doorways arm again once the body
## is DOOR_REARM_M from where it last crossed, so arriving through one does not bounce back.
const DOOR_STEP_M := 0.6
const DOOR_REARM_M := 1.0
## Input that passes this close to a doorway leads into it: at a doorway the body waits at or was refused, it is
## held only against such input (`body.default_radius`, 250 mm), so it can still walk by.
const DOOR_WAY_IN_M := 0.25
## A walk whose observations stop reflecting its `walk-to` is not followed blind: after this many wall
## milliseconds without one, the walk ends here.
const UNSEEN_PATIENCE_MS := 5000
## A position the world gives during a walk farther than this from the drawn body — or than half a second
## of drawn walking, when that is longer — is jumped to, not walked to: the world put the body there some
## other way.
const JUMP_M := 3.0

const Intents := preload("res://scripts/intents.gd")

var town
var intents: Node
var projection

## Where the body is drawn, and in which place's frame it stands.
var body_plan := Vector2.ZERO
var body_place := ""
## The last position the world confirmed: by an accepted request or by an observation.
var accepted_plan := Vector2.ZERO
var accepted_place := ""
var facing := Vector2(0, 1)
var placed := false
## World seconds per wall second, from the welcome and the `clock` frames (`ARC-69`): the app sets it.
var time_scale := 1
## A typed line is open: the letters typed are not steps. A walk already asked for goes on. Apart from the
## settings menu's stop of the whole walker, so that closing one does not free the other.
var typing := false

## The request in flight, if any (one at a time), and what it was: `{kind, place?, plan?, crossing?}`,
## kind "walk" (the walk asked for) or "stride" (a key-driven move).
var _token := ""
var _step: Dictionary = {}
## A walk asked for while a request was in flight: its `walk-to` destination, sent once that is answered.
var _wanted: Dictionary = {}
## Whether a `walk-to` was accepted and the world's walk is being followed.
var _pacing := false
## The action of the walk's `walk-to`: an observation reflects it once its `acted_through` has reached it
## (`PROTOCOL.md` §5).
var _awaited_action := ""
var _unseen_since_ms := -1
## Where the body is drawn walking to: the position the world last gave, or the keys' own point.
var _goal := Vector2.ZERO
var _reconcile_next := false
var _reported_facing := Vector2(0, 1)
## Wall seconds since the last `move` was sent.
var _since_report := 0.0
## Until when, in milliseconds of the engine's clock, the server's request budget admits no `move` (#1158).
var _held_back_until_ms := 0
## The facing last asked for: a crossing (where `here` and `there` are one point) keeps it.
var _asked_facing := Vector2(0, 1)
## Where the body stood before the last accepted move, and until when a frame showing exactly that
## is taken as computed before the move (see [method observe]).
## How many such frames were ignored (reported by the drive, so the race is seen when it happens).
var stale_ignored := 0
var _stale_place := ""
var _stale_plan := Vector2.ZERO
var _stale_until_ms := 0
## Whether walking onto a doorway with the keys steps through it (see DOOR_REARM_M).
var _doors_armed := true
var _crossed_at := Vector2.ZERO
## The doorways the world refused to the keys held now, and when each is asked for again.
var _refused := MineWorldRefusedDoors.new()
## How many crossings the keys asked for (reported by the drive).
var crossings_asked := 0
var _keys_held := false
var _report_on_release := false
## The newest observation: whether my own walk is disclosed, and where the world says I am.
var _latest: MineWorldObservation = null


## The world's word on where the observer is: placed on first sight, followed when it differs.
func observe(observation: MineWorldObservation) -> void:
	_latest = observation
	var place := observation.place()
	var plan: Variant = town.to_plan(place, observation.self_location().get("local"))
	if plan == null:
		return
	if _pacing and placed and not _reconcile_next:
		_follow_walk(observation, place, plan)
		return
	# An observation the server computed before applying the move it then accepted can arrive after
	# the result. It shows exactly the position the move started from; following it would snap the
	# body back. Such a frame is ignored for a short while after an accepted result — a real
	# displacement shows somewhere else, and is followed.
	if Time.get_ticks_msec() < _stale_until_ms and place == _stale_place \
			and (plan as Vector2).distance_to(_stale_plan) < STALE_M:
		stale_ignored += 1
		return
	if not placed or _reconcile_next or (_token == "" and (place != accepted_place
			or (plan as Vector2).distance_to(accepted_plan) > RECONCILE_M)):
		# Reconciliation on difference: one rule for a refusal, a nudge and a teleport. The body goes
		# where the world says; no request answers it.
		var was_placed := placed
		body_plan = plan
		_goal = plan
		body_place = place
		accepted_plan = plan
		accepted_place = place
		placed = true
		_reconcile_next = false
		if was_placed:
			reconciled.emit(place, plan)


## During a walk every position the world gives is where the walk has taken the body: it is drawn walking
## there. Frames computed before the walk's `walk-to` say nothing new and are skipped.
func _follow_walk(observation: MineWorldObservation, place: String, plan: Vector2) -> void:
	if not _reflects_last(observation):
		stale_ignored += 1
		return
	accepted_plan = plan
	accepted_place = place
	body_place = place
	_goal = plan
	if body_plan.distance_to(plan) > maxf(JUMP_M, drawn_speed() * 0.5):
		body_plan = plan
		reconciled.emit(place, plan)


## Whether `observation` was computed after the walk's last accepted request.
func _reflects_last(observation: MineWorldObservation) -> bool:
	var acted: Variant = observation.acted_through()
	return acted != null and String(acted).to_int() >= _awaited_action.to_int()


## Walks to a point the player clicked (plan metres), through doorways when it lies in another place.
## A click on a disclosed doorway of the place the body is in means "go through it" (F-10): the walk
## ends at the doorway's `there`, in the place it leads to.
func walk_to_plan(plan: Vector2) -> void:
	var door := _doorway_near(plan, DOOR_PICK_M)
	if not door.is_empty():
		walk_to(door["to"], town.to_plan(door["to"], {"x": door["there"].x, "y": door["there"].y}))
		return
	walk_to(town.place_at(plan, body_place), plan)


## Walks to a perceived person: the menu's "walk to" entry (D-b-3). The server takes the walk to within
## its own approach distance of them, and follows them if they move (`ARC-75`).
func approach(id: String) -> void:
	_ask_walk({"person": {"entity": id, "entity_type": "person"}})


## The disclosed doorway of the body's place whose `here` lies within `radius` of `plan`, or {}.
func _doorway_near(plan: Vector2, radius: float) -> Dictionary:
	for p in town.passages.get(body_place, []):
		var here: Variant = town.to_plan(body_place, {"x": p["here"].x, "y": p["here"].y})
		if here != null and town.to_plan(p["to"], {"x": p["there"].x, "y": p["there"].y}) != null \
				and (here as Vector2).distance_to(plan) <= radius:
			return p
	return {}


## Walks to `plan` in `place`: one `walk-to`; the server finds the way. Ends any walk in progress.
func walk_to(place: String, plan: Vector2) -> void:
	if place == "":
		return
	_ask_walk({"place": MineWorldSpace.location(place, town.local_in(place, plan))})


func _ask_walk(destination: Dictionary) -> void:
	_pacing = false
	_wanted = destination


func is_walking() -> bool:
	return _token != "" or _pacing or not _wanted.is_empty() \
		or body_plan.distance_to(_goal) > ARRIVED_M


## Stops following the walk after the request in flight, if any. The world is not asked to undo anything:
## its walk goes on; a `move` (the keys, or `stop` in the menu) is what ends it there.
func stop() -> void:
	forget_walk()
	_end_walk(true)


## A connection ended: abandon the walk, and do not replay what was in flight (§4.6 point 5).
func abandon() -> String:
	var unanswered := _token
	_wanted = {}
	_pacing = false
	_token = ""
	_step = {}
	_report_on_release = false
	_refused.forget()
	_reconcile_next = true
	return unanswered


## The world answered a request. Only the one in flight matters to the walker.
func resolved(token: String, result: Dictionary, action_id: String = "") -> void:
	if token != _token:
		return
	_token = ""
	var step := _step
	_step = {}
	var accepted := result.has("accepted")
	match String(step.get("kind", "")):
		"walk":
			if accepted and _wanted.is_empty():
				_pacing = true
				_awaited_action = action_id
				_unseen_since_ms = -1
			elif not accepted:
				_refused_walk()
		_:
			if accepted:
				_stale_place = accepted_place
				_stale_plan = accepted_plan
				_stale_until_ms = Time.get_ticks_msec() + STALE_WINDOW_MS
				accepted_plan = step["plan"]
				accepted_place = step["place"]
				body_place = accepted_place
				if step.get("crossing", false):
					_doors_armed = false
					_refused.forget()
					_crossed_at = accepted_plan
			else:
				_refused_stride(step)


## The walk asked for is not wanted any more: neither one still to be sent nor one that the budget refuses.
func forget_walk() -> void:
	_wanted = {}
	_step.erase("destination")


## The frame was refused (not a request at all): the walk ends the same way. Whether it is only held back: the request
## budget says when to ask again (`retry_after_ms`), and nothing about where the body may be or go.
func refused(token: String, code: String, retry_after_ms: int) -> bool:
	if token == "" or token != _token:
		return false
	_token = ""
	var step := _step
	_step = {}
	var walk := String(step.get("kind", "")) == "walk"
	if code == "rate_limited":
		_held_back_until_ms = Time.get_ticks_msec() + retry_after_ms
		if not walk:
			_hold_back()
		elif _wanted.is_empty():
			_wanted = step.get("destination", {})  # asked for again, unless a newer one is wanted or a key ended it
		return true
	if walk:
		_refused_walk()
	else:
		_refused_stride(step)
	return false


## The body stays where it is drawn, and where it is then is reported once the budget admits it.
func _hold_back() -> void:
	_goal = body_plan
	if not _keys_held:
		_report_on_release = true


## Whether a `move` may be sent now: none is unanswered, and neither the shared cadence nor the budget holds it back.
func _may_report() -> bool:
	return _token == "" and _since_report >= MineWorldKeyReports.GAP_S and not _is_held_back()


## Whether the request budget has said to wait and that time is not over.
func _is_held_back() -> bool:
	return Time.get_ticks_msec() < _held_back_until_ms


## A key-driven `move` was refused: the next observation puts the body where the world says (the last accepted
## position). A crossing refused to keys that were released since says nothing about the keys held now.
func _refused_stride(step: Dictionary) -> void:
	_reconcile_next = true
	if step.get("crossing", false) and not step.get("released", false):
		_refused.refused(step["place"], step["door"], [body_plan, accepted_plan], Time.get_ticks_msec())


## The walk in flight was refused. When the player has asked for another one meanwhile, that one is still to be walked:
## nothing they wait for has ended.
func _refused_walk() -> void:
	_reconcile_next = true
	if _wanted.is_empty():
		_end_walk(false)


func _end_walk(completed: bool) -> void:
	if not _pacing:
		if not completed:
			walk_ended.emit(false)
		return
	_pacing = false
	walk_ended.emit(completed)


func _process(delta: float) -> void:
	if not placed:
		return
	_since_report += delta
	var dt := minf(delta, 1.0 / 30.0)
	var keys := _keys()
	if keys != Vector2.ZERO:
		var why: Variant = Intents.why_not_move(_latest)
		if why != null:
			_keep_here(why)
			return
		if not _keys_held:
			keys_pressed.emit()
		# A move of my own ends the walk on the server; the keys stop following it here.
		forget_walk()
		_end_walk(true)
		_keys_held = true
		_walk_keys(keys, dt)
		return
	if _keys_held:
		_keys_held = false
		_refused.forget()
		if not _step.is_empty():
			_step["released"] = true
		_report_on_release = true
	if _report_on_release and _may_report():
		# Keys released: report where the body stopped, if it moved since the last accepted position.
		_report_on_release = false
		if body_plan.distance_to(accepted_plan) > MOVED_M:
			_reported_facing = facing
			_send_move({"place": body_place, "plan": body_plan, "crossing": false})
	# a walk starts from where the world has me: what is still to be reported goes first
	if _token == "" and not _report_on_release:
		if not _wanted.is_empty():
			if not _is_held_back():
				var destination := _wanted
				_wanted = {}
				_send({"kind": "walk", "destination": destination}, intents.walk_to(destination))
		elif _pacing:
			_follow()
	var next := body_plan.move_toward(_goal, drawn_speed() * dt)
	if next != body_plan:
		facing = (next - body_plan).normalized()
	body_plan = next


## A walk key is held and the world takes no step: the body goes back to where the world has it, and nothing is asked.
func _keep_here(why: Variant) -> void:
	if not _keys_held:
		kept_here.emit(why)
	_keys_held = true
	body_plan = accepted_plan
	_goal = accepted_plan
	_reconcile_next = _token != ""


## The world walks the walk (`ARC-391`); it is over when my own `walking` record is gone from an
## observation that reflects the `walk-to`.
func _follow() -> void:
	if _latest == null:
		return
	var now := Time.get_ticks_msec()
	if not _reflects_last(_latest):
		if _unseen_since_ms < 0:
			_unseen_since_ms = now
		elif now - _unseen_since_ms >= UNSEEN_PATIENCE_MS:
			_end_walk(false)
		return
	_unseen_since_ms = -1
	if _latest.own_component("walking").is_empty():
		_end_walk(true)


## The player's walking speed, metres per world second: the disclosed `speed_mm_s` of my own walk, else my
## `gait`, else the world default. Drawing only.
func world_speed() -> float:
	if _latest != null:
		for kind in ["walking", "gait"]:
			var record: Dictionary = _latest.own_component(kind)
			if record.has("speed_mm_s"):
				return float(record["speed_mm_s"]) / 1000.0
	return DEFAULT_SPEED


## How fast the body is drawn walking, metres per wall second: the world's speed × the time scale — the
## honest picture of a fast-forwarded world (`ARC-391`; `PROTOCOL.md` §6.2).
func drawn_speed() -> float:
	return world_speed() * float(maxi(1, time_scale))


## How fast the keys move the body, metres per wall second: as it is drawn walking, but no faster than its strides can
## be reported.
func key_speed(dt: float) -> float:
	return minf(drawn_speed(), MineWorldKeyReports.fastest(dt))


func _send(step: Dictionary, token: String) -> void:
	_token = token
	_step = step if token != "" else {}
	if token == "" and _pacing:
		_end_walk(false)


func _send_move(step: Dictionary) -> void:
	# Facing is the direction from the last position asked for, never from where the drawn body
	# happens to be this frame: a request must not depend on frame timing (step-13 I-5).
	var direction: Vector2 = (step["plan"] - _goal)
	if direction.length() > 0.001:
		_asked_facing = direction.normalized()
	var local: Dictionary = town.local_in(step["place"], step["plan"])
	step["kind"] = "stride"
	_since_report = 0.0
	_send(step, intents.move(step["place"], local, MineWorldSpace.yaw_from_2d_radians(_asked_facing.angle())))
	if _token != "":
		_goal = step["plan"]


## The keys: the body moves continuously and reports a `move` by the shared cadence or every REPORT_TURN_DEG,
## never letting it run more than a stride ahead of the last accepted position (the reporting rule).
func _walk_keys(screen_dir: Vector2, dt: float) -> void:
	var direction: Vector2 = projection.screen_dir_to_plan(screen_dir)
	facing = direction
	_asked_facing = direction
	if _reconcile_next:
		# A move was refused: asking again before the world has shown where I am would be refused again, at every answer.
		return
	# A step that would lead more than a stride ahead of the last accepted position ends there. At a fast time scale
	# one step is a good part of a stride: dropping it left the body short of the next report for good (#1050). A
	# millimetre short, so that rounding never puts it past the stride.
	var next := accepted_plan + (body_plan + direction * key_speed(dt) * dt - accepted_plan).limit_length(STRIDE_M - 0.001)
	if not _doors_armed and body_plan.distance_to(_crossed_at) > DOOR_REARM_M:
		_doors_armed = true
	_refused.moved(body_plan)
	if _doors_armed and _token == "":
		var door := _doorway_ahead(next)
		if not door.is_empty() and _refused.may_ask(door["to"], Time.get_ticks_msec()):
			if not _may_report():
				return
			if accepted_plan.distance_to(_point_of(door)) > STRIDE_M:
				# The world still has me more than a stride from the doorway: where I stand is reported first.
				_send_move({"place": body_place, "plan": body_plan, "crossing": false,
					"into": door["to"], "door": _point_of(door)})
			else:
				_ask_crossing(door)
			return
	if not _holds_at_a_door(next, direction):
		body_plan = next
		_goal = next
	if _may_report():
		var travelled := body_plan.distance_to(accepted_plan)
		var turned := rad_to_deg(absf(facing.angle_to(_reported_facing)))
		if travelled >= MineWorldKeyReports.travel_m(key_speed(dt), dt) or turned >= REPORT_TURN_DEG:
			_reported_facing = facing
			_send_move({"place": body_place, "plan": body_plan, "crossing": false})


## The disclosed doorway a step to `next` leads through, or {}: one the body walks onto (F-10), else the doorway,
## less than a stride away, of the place the step enters.
func _doorway_ahead(next: Vector2) -> Dictionary:
	var near := _doorway_near(next, DOOR_STEP_M)
	if not near.is_empty() or next.distance_to(accepted_plan) > STRIDE_M:
		return near
	var into: String = town.place_at(next, body_place)
	var through: Dictionary = town.passage(body_place, into) if into != body_place else {}
	if through.is_empty() or body_plan.distance_to(_point_of(through)) > STRIDE_M:
		return {}
	return through


## Where the doorway `door` of the body's place is, plan metres.
func _point_of(door: Dictionary) -> Vector2:
	return town.to_plan(body_place, {"x": door["here"].x, "y": door["here"].y})


## Asks to step through the disclosed doorway `door` of the body's place, to its `there`.
func _ask_crossing(door: Dictionary) -> void:
	crossings_asked += 1
	_send_move({"place": door["to"], "plan": town.to_plan(door["to"], {"x": door["there"].x, "y": door["there"].y}),
		"crossing": true, "into": door["to"], "door": _point_of(door)})


## Whether walking on to `next` would draw the body through a doorway that is not open to it: one whose crossing is
## being asked for and not answered yet, or one the world refused.
func _holds_at_a_door(next: Vector2, direction: Vector2) -> bool:
	var closed := _refused.points()
	if _step.has("door"):
		closed[_step["into"]] = _step["door"]
	for to in closed:
		var to_door: Vector2 = closed[to] - body_plan
		var enters: bool = town.place_at(next, body_place) == to and to_door.length() <= STRIDE_M
		# Past the doorway's point, slantwise: the way leads on from the door, and into the place all the same.
		if enters and town.place_at(body_plan, body_place) != to:
			return true
		if to_door.dot(direction) > 0.0 and (enters
				or next.distance_to(closed[to]) <= DOOR_STEP_M and absf(to_door.cross(direction)) < DOOR_WAY_IN_M):
			return true
	return false


## Which way the held keys walk, on the screen. A menu's entry that holds the keyboard focus takes the arrow keys, which
## move through the entries; the letters go on walking.
func _keys() -> Vector2:
	if typing:
		return Vector2.ZERO
	var held := _held_letter if get_viewport().gui_get_focus_owner() != null else Input.get_action_strength
	return Vector2(held.call("move_right") - held.call("move_left"), held.call("move_down") - held.call("move_up"))


## A press of the left button on the world gives the arrow keys back: a button that was pressed before, the notice board's for
## one, would keep the focus, and with it the arrows, as long as it is there. The other buttons and the wheel leave an
## open menu open, so they leave it the arrows too.
func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT and event.pressed \
			and get_viewport().gui_get_focus_owner() is BaseButton:
		get_viewport().gui_release_focus()


func _held_letter(action: String) -> float:
	return 1.0 if Input.is_physical_key_pressed(Controls2D.WALK[action][0]) else 0.0
