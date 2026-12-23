## A typed line the world is not ready to hear yet, shared by both reference clients (PR CC-d §4.4,
## Q-CCd-6 (A), `ARC-393`): the 2D client's talk and the 3D client's talk line.
##
## While a line is being said, the speaker holds the floor: the server offers the talk action by them, or to
## them, unavailable `busy`. A line the player types while the world offers talking to that person
## unavailable `busy` is **held**, and the client shows it as waiting. It is let go — and the client sends it
## exactly as typed — at the first observation whose offer of that action to that person no longer says
## `busy`:
##
## ```text
## the offer is available again        the usual case: the line in flight ended
## the offer is unavailable otherwise  sent anyway; the server answers with its reason, shown as any answer
## the action is no longer offered     sent anyway; likewise
## ```
##
## It names no action type: the client gives the one it composes (`MineWorldHeldLine.new(talk_type)`), as the
## sit chain takes its types. It reads the server's verdict on one offer and nothing else. It evaluates no floor
## rule, reads no clock and never compares the disclosed `speaking { until }` with a time to decide anything:
## `until` is read only for the wording "still speaking until T" ([method speaker]). It retries nothing:
## a held line is sent once, and a `busy` answer the server still gives is shown as today's refusal.
class_name MineWorldHeldLine
extends RefCounted

## The kernel's closed reason the floor is refused with (`Rejection::Busy`, `PROTOCOL.md` §6).
const BUSY := "busy"
## The component conversation discloses about a person while their line is being said (CC-d §4.2), and its
## one field. Named here, in the shared module, so no client script holds the literals.
const SPEAKING := "speaking"
const UNTIL := "until"

var action_type: String
## target → the line held for them, exactly as typed. One per person: a newer line replaces the waiting one.
var _held: Dictionary = {}


func _init(the_action_type: String) -> void:
	action_type = the_action_type


## Whether a line typed now for `target` is held: the newest observation offers the action to `target`
## unavailable `busy`. Without an observation nothing is held (the line is sent; the server answers).
func holds(observation, target: String) -> bool:
	if observation == null:
		return false
	var offer: Dictionary = observation.affordance(action_type, target)
	return not offer.is_empty() and not bool(offer.get("available", false)) \
		and offer.get("unavailable_reason") == BUSY


## Holds `line` for `target`, replacing a line already waiting for them.
func hold(target: String, line: String) -> void:
	_held[target] = line


## Whether a line waits for `target`.
func waiting(target: String) -> bool:
	return _held.has(target)


## The people a line waits for, in the order they were first held.
func targets() -> PackedStringArray:
	return PackedStringArray(_held.keys())


## The held lines `observation` lets go, each `{target, line}`, forgotten as they are returned: every target
## whose offer no longer says `busy`. The caller sends each exactly as typed.
func due(observation) -> Array:
	var out: Array = []
	if observation == null:
		return out
	for target: String in _held.keys():
		if not holds(observation, target):
			out.append({"target": target, "line": String(_held[target])})
			_held.erase(target)
	return out


## Every held line, forgotten and returned, never sent: the connection dropped (a line is never replayed
## into a world that may have moved on, `INV-6`).
func clear() -> Array:
	var out: Array = []
	for target: String in _held.keys():
		out.append({"target": target, "line": String(_held[target])})
	_held.clear()
	return out


## How a held line is shown, as a catalog key and its arguments: `ui.talk.waiting` ("Waiting to say to
## {target}"), or, while `observation` discloses who holds the floor, `ui.talk.waiting-speaking` ("…: {who} is
## still speaking until {time}") or `ui.talk.waiting-speaking-self` ("…: you are …"). `target` and `who` stay
## entity ids, for the client to name as it names everyone; `time` is the disclosed end, worded by the clock
## setting. Wording only.
static func waiting_words(observation, target: String) -> Dictionary:
	var holder := speaker(observation, target)
	if holder.is_empty():
		return {"key": "ui.talk.waiting", "args": {"target": target}}
	var time := MineWorldClockFormat.time_of_day(posmod(int(holder["until"]), 86400))
	if holder["who"] == observation.observer():
		return {"key": "ui.talk.waiting-speaking-self", "args": {"target": target, "time": time}}
	return {"key": "ui.talk.waiting-speaking", "args": {"target": target, "who": holder["who"], "time": time}}


## For wording only: who holds the floor and until when, as `observation` discloses it — the `speaking
## { until }` record about `target`, else about the observer — as `{who, until}` (an entity id, world
## seconds), or `{}` when neither is disclosed. Nothing decides on it.
static func speaker(observation, target: String) -> Dictionary:
	if observation == null:
		return {}
	for who in [target, observation.observer()]:
		var until: Variant = observation.component(String(who), SPEAKING).get(UNTIL)
		if typeof(until) == TYPE_INT or (typeof(until) == TYPE_FLOAT and until == floorf(until)):
			return {"who": String(who), "until": int(until)}
	return {}
