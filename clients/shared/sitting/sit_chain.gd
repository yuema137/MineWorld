## The walk-then-sit chain, shared by both reference clients (S34-e §5.2; I-e-3, I-S34-5): "click a seat"
## and "look at a seat and press E" send the same intents, because each client calls these functions.
##
## It names no action type: the client gives the two it composes (`MineWorldSitChain.new(sit_type,
## stand_type)`), as the trade module takes its table from its client. It reads one server verdict,
## `too_far_away` or posture's `way-blocked` on the offer of the point, to choose "walk there first" (something
## between the person and the seat is walked round by the world's own route). It measures no distance,
## retries nothing, and sends each offer exactly as it was offered. Its answers say what the client does:
##
##   {}                          nothing to send, nothing to walk
##   {walk: {place, local}}      walk to `local` (the point's disclosed `at`, mm, in `place`); then report
##                               [method walk_ended]
##   {submit: affordance}        send this complete affordance as offered; the server answers
class_name MineWorldSitChain
extends RefCounted

## The component a place discloses its sit points in (the posture pack's `sit-points`). Named here, in the
## sitting module, so no client script outside it holds the literal (I-e-4).
const DISCLOSED := "sit-points"
## The component that says where a person sits (the posture pack's `posture-state`), named here for the same reason.
const POSTURE := "posture-state"
## Posture's own refusal: the point is free and in reach, and something is in the straight way to it.
const WAY_BLOCKED := "way-blocked"

var sit_type: String
var stand_type: String
## The point whose walk is under way: {place, point}, or {} when none is.
var _walking: Dictionary = {}


func _init(the_sit_type: String, the_stand_type: String) -> void:
	sit_type = the_sit_type
	stand_type = the_stand_type


## A click on, or E at, the sit point `point` of the observer's place.
func choose(observation, point: String) -> Dictionary:
	_walking = {}
	var offer := _offer_for(observation, point)
	var reason: Variant = offer.get("unavailable_reason")
	# A disclosed point outside the server's offer window still supplies a walk destination
	# (Q-S34c3-3). No client distance test substitutes for that server answer.
	if offer.is_empty() or _walks_first(reason):
		var at: Variant = _disclosed_at(observation, point)
		if at != null:
			_walking = {"place": observation.place(), "point": point}
			return {"walk": {"place": observation.place(), "local": at}}
	return {} if offer.is_empty() else {"submit": offer}


## The walk started by [method choose] ended. Once it completed, in the same place, the newest offer of that
## point is sent, whatever its verdict now: one try, never a retry (INV-6).
func walk_ended(observation, completed: bool) -> Dictionary:
	var walking := _walking
	_walking = {}
	if walking.is_empty() or not completed or observation.place() != String(walking["place"]):
		return {}
	var offer := _offer_for(observation, String(walking["point"]))
	return {} if offer.is_empty() else {"submit": offer}


## Whether the observer is seated at `point` now (its disclosed `posture-state`). A click on that seat is a no-op:
## standing up only to sit down again would churn two requests for nothing.
func is_current_seat(observation, point: String) -> bool:
	var posture: Variant = observation.component_value(observation.observer(), POSTURE)
	if typeof(posture) != TYPE_DICTIONARY or typeof(posture.get("seated")) != TYPE_DICTIONARY:
		return false
	return String(posture["seated"].get("point", "")) == point


## The player leaves the seat: the offered complete stand, if the frame has one.
func leave(observation) -> Dictionary:
	var offered: Array = observation.complete_affordances(stand_type, "")
	return {} if offered.is_empty() else {"submit": offered[0]}


## Forgets any remembered walk (a floor click, a walk key, another choice, a place change, a lost connection).
func cancel() -> void:
	_walking = {}


## Whether walking to the point may help: the world's `too_far_away`, or a System's own refusal (a dictionary, which
## GDScript cannot compare with a word) with the code [constant WAY_BLOCKED].
static func _walks_first(reason: Variant) -> bool:
	if typeof(reason) == TYPE_DICTIONARY and typeof(reason.get("system")) == TYPE_DICTIONARY:
		return str(reason["system"].get("code", "")) == WAY_BLOCKED
	return typeof(reason) == TYPE_STRING and reason == "too_far_away"


## The newest complete target-less offer of sit_type whose payload names `point`, or {}.
func _offer_for(observation, point: String) -> Dictionary:
	for offered in observation.complete_affordances(sit_type, ""):
		var payload: Variant = offered.get("payload")
		if typeof(payload) == TYPE_DICTIONARY and String(payload.get("point", "")) == point:
			return offered
	return {}


## The disclosed position of `point` in the observer's place (`{x, y}`, mm), or null when it is not disclosed.
func _disclosed_at(observation, point: String) -> Variant:
	var disclosed: Variant = observation.component_value(observation.place(), DISCLOSED)
	if typeof(disclosed) != TYPE_ARRAY:
		return null
	for p in disclosed:
		if typeof(p) == TYPE_DICTIONARY and String(p.get("key", "")) == point and typeof(p.get("at")) == TYPE_DICTIONARY:
			return p["at"]
	return null
