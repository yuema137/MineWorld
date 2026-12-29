extends SceneTree

## The walk-then-sit chain, headless, over hand-built frames (`clients/shared/sitting/sit_chain.gd`; S34-e C1).
##
##   godot --headless --path clients/shared --script res://checks/sit_chain_check.gd
##
## The chain names no action: the client's types are neutral (`act-sit`, `act-stand`). Each case builds the
## frame the server would send and checks the chain's one answer. Prints `[FAIL]` lines and
## `sit_chain_check: PASS|FAIL`; exits non-zero on a failure.

const SIT := "act-sit"
const STAND := "act-stand"
const PLACE := "p-cafe"
const AT := {"x": 3648, "y": 3060}

var _fails := 0


func _init() -> void:
	_check_pose()
	var chain := MineWorldSitChain.new(SIT, STAND)
	var near := _frame(PLACE, [_sit("stool-1", true, "")], [])
	var choice := chain.choose(near, "stool-1")
	_check(choice.has("submit") and choice["submit"] == near.complete_affordances(SIT, "")[0],
		"in reach: the offer is sent exactly as offered", str(choice))

	var far := _frame(PLACE, [_sit("stool-1", false, "too_far_away")], [])
	choice = chain.choose(far, "stool-1")
	_check(choice.has("walk") and choice["walk"]["place"] == PLACE and choice["walk"]["local"] == AT,
		"too far: walk to the point's disclosed position, not a sit", str(choice))

	var arrived := _frame(PLACE, [_sit("stool-1", true, "")], [])
	choice = chain.walk_ended(arrived, true)
	_check(choice.has("submit") and choice["submit"] == arrived.complete_affordances(SIT, "")[0],
		"walk completed in the same place: the newest offer is sent", str(choice))

	chain.choose(far, "stool-1")
	_check(chain.walk_ended(arrived, false).is_empty(), "walk stopped short: nothing is sent")

	chain.choose(far, "stool-1")
	var elsewhere := _frame("p-street", [_sit("stool-1", true, "")], [])
	_check(chain.walk_ended(elsewhere, true).is_empty(), "walk ended in another place: nothing is sent")

	chain.choose(far, "stool-1")
	chain.cancel()
	_check(chain.walk_ended(arrived, true).is_empty(), "cancelled walk: nothing is sent")

	var busy := _frame(PLACE, [_sit("stool-1", false, "busy")], [])
	choice = chain.choose(busy, "stool-1")
	_check(choice.has("submit") and not choice.has("walk"), "another refusal: sent, never walked to", str(choice))

	var none := _frame(PLACE, [_sit("stool-2", true, "")], [])
	choice = chain.choose(none, "stool-1")
	_check(choice.has("walk") and choice["walk"]["local"] == AT,
		"disclosed point without an offer: walk first", str(choice))
	_check(chain.choose(none, "unknown").is_empty(), "undisclosed point without an offer: nothing")
	_check(chain.walk_ended(arrived, true).is_empty(), "a new choice cancels the previous walk")
	chain.choose(far, "stool-1")
	choice = chain.walk_ended(busy, true)
	_check(choice.get("submit", {}) == busy.complete_affordances(SIT, "")[0],
		"arrival sends the newest refused offer unchanged", str(choice))
	_check(chain.walk_ended(arrived, true).is_empty(), "a completed chain is consumed: no retry")

	var blocked := _frame(PLACE, [_sit("stool-1", false, {"system": {"code": "way-blocked", "detail": null}})], [])
	choice = chain.choose(blocked, "stool-1")
	_check(choice.has("walk") and choice["walk"]["local"] == AT, "something in the way: walk round first", str(choice))
	choice = chain.walk_ended(blocked, true)
	_check(choice.get("submit", {}) == blocked.complete_affordances(SIT, "")[0],
		"still something in the way after the walk: the offer is sent once, no second walk", str(choice))
	_check(chain.walk_ended(blocked, true).is_empty(), "after that one try, nothing")
	var other := _frame(PLACE, [_sit("stool-1", false, {"system": {"code": "no-such-code", "detail": null}})], [])
	_check(not chain.choose(other, "stool-1").has("walk"), "another System's code is not walked on")

	var seated := _frame(PLACE, [_sit("stool-1", true, "")], [_stand(true)])
	choice = chain.leave(seated)
	_check(choice.has("submit") and choice["submit"]["action_type"] == STAND, "leave: the offered stand is sent", str(choice))
	_check(chain.leave(near).is_empty(), "leave with no offered stand: nothing")

	# Another seat clicked while seated (S34-e follow-up): the client sends the offered stand first, then the
	# chain walks, since a seated observer is offered no sit; arrival, standing, sends that point's offer.
	var seated_only := _frame(PLACE, [], [_stand(true)])
	choice = chain.leave(seated_only)
	_check(choice.get("submit", {}).get("action_type", "") == STAND, "reseat: the offered stand goes first", str(choice))
	choice = chain.choose(seated_only, "stool-1")
	_check(choice.has("walk") and choice["walk"]["local"] == AT and not choice.has("submit"),
		"reseat: seated, no sit is offered, so the chain walks to the point", str(choice))
	choice = chain.walk_ended(arrived, true)
	_check(choice.get("submit", {}) == arrived.complete_affordances(SIT, "")[0],
		"reseat: arrival, now standing, sends the point's newest offer", str(choice))

	# The seat one already sits on: no stand, no walk, no sit (a no-op, not a churn).
	var on_stool := _frame(PLACE, [], [_stand(true)])
	on_stool.frame["entities"][1]["components"] = [{"component_type": MineWorldSitChain.POSTURE,
		"payload": {"seated": {"place": PLACE, "point": "stool-1", "since": 90}}}]
	_check(chain.is_current_seat(on_stool, "stool-1"), "own seat: recognised from the disclosed posture")
	_check(not chain.is_current_seat(on_stool, "stool-2"), "another seat is not one's own")
	_check(not chain.is_current_seat(seated_only, "stool-1"), "no disclosed posture: not one's own seat")

	print("sit_chain_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	quit(0 if _fails == 0 else 1)


func _check_pose() -> void:
	var rule := MineWorldSitRule.new()
	rule.points = [{"tags": PackedStringArray(["room"]), "point": "bench", "at": Vector2(100, 200),
		"facing": 0, "seat_offset_m": 0.25, "seat_height_m": 0.47, "prop": "wood"}]
	var tags := PackedStringArray(["room"])
	var fallback := rule.pose_of(tags, null, "bench")
	_check(fallback["pelvis"].is_equal_approx(Vector2(100, -50)), "fallback pelvis moves against facing")
	var points := [{"key": "bench", "at": {"x": 1000, "y": 2000}, "facing": 90000}]
	var posed := rule.pose_of(tags, points, "bench")
	_check(posed["pelvis"].is_equal_approx(Vector2(750, 2000)), "disclosure replaces fallback position/facing")
	var plain := rule.pose_of(PackedStringArray(), points, "bench")
	_check(not plain["depicted"] and plain["pelvis"] == Vector2(1000, 2000), "undepicted point uses disclosed position")
	_check(rule.pose_of(tags, null, "missing").is_empty(), "unknown point has no pose")


## A complete sit offer of point `point`: reachable, or refused with `reason`.
func _sit(point: String, available: bool, reason: Variant) -> Dictionary:
	var offer := {"action_type": SIT, "target": null, "payload": {"point": point}, "available": available}
	if typeof(reason) != TYPE_STRING or reason != "":
		offer["unavailable_reason"] = reason
	return offer


func _stand(available: bool) -> Dictionary:
	return {"action_type": STAND, "target": null, "payload": {}, "available": available}


## A stand-in for `MineWorldObservation`: the three calls the chain makes, over one frame (this project cannot
## see the protocol module; `clients/2d` runs the same chain over the real reader).
class Seen:
	extends RefCounted
	var frame: Dictionary

	func _init(the_frame: Dictionary) -> void:
		frame = the_frame

	func observer() -> String:
		return String(frame["observer"])

	func place() -> String:
		return String(frame["self_location"]["place"]["entity"])

	func component_value(id: String, component_type: String) -> Variant:
		for entity in frame["entities"]:
			if String(entity["id"]) == id:
				for record in entity.get("components", []):
					if String(record["component_type"]) == component_type:
						return record["payload"]
		return null

	## Every complete affordance of `action_type`, directed at `target` ("" is nobody), in list order.
	func complete_affordances(action_type: String, target: String = "") -> Array:
		var found := []
		for offered in frame["affordances"]:
			var against: Variant = offered.get("target")
			var directed := "" if against == null else String(against)
			if String(offered["action_type"]) == action_type and directed == target and offered.has("payload"):
				found.append(offered)
		return found


## A frame of one observer at `place`, with the place's disclosed sit points, and `offers` (plus `extra`).
func _frame(place: String, sits: Array, extra: Array) -> Seen:
	var points := [{"key": "stool-1", "at": AT, "facing": 81406}]
	var frame := {"observer": "1", "at": 100,
		"self_location": {"place": {"entity": place}, "local": {"x": 3000, "y": 3000}},
		"entities": [
			{"id": place, "entity_type": "place", "tags": ["fixture-room"],
				"components": [{"component_type": MineWorldSitChain.DISCLOSED, "payload": points}]},
			{"id": "1", "entity_type": "person", "location": {"place": {"entity": place}, "local": {"x": 3000, "y": 3000}}},
		],
		"affordances": sits + extra}
	return Seen.new(frame)


func _check(ok: bool, what: String, detail: String = "") -> void:
	if not ok:
		_fails += 1
		print("[FAIL] %s  %s" % [what, detail])
