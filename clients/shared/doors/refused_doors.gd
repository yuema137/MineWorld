## The doorways the world would not let a held key through, and when they are asked for again (#858, #857).
##
## A player who holds a movement key into a doorway asks to cross it. When the world says no, asking again at every
## answer floods it; never asking again leaves the player standing at a door that may be open by now. So the held key
## repeats: AGAIN_MS after a refusal it asks again, and the player is shown the answer again.
##
##   forgotten   when the keys are released, the body went REARM_M farther from the doorway than it was, a crossing
##               was accepted, or the connection dropped (`forget`)
##
## Input repeat, not a rule: why the world refused is never looked at, and nothing here says who may enter. Both
## clients take it as `res://mineworld_doors`; how each keeps its drawn body out of the doorway is its own.
class_name MineWorldRefusedDoors
extends RefCounted

## How long held keys wait before they ask for a refused doorway again, wall milliseconds: about the life of the
## message that said no.
const AGAIN_MS := 5000
## How much farther from a refused doorway the body has to go before it is asked for as if for the first time.
const REARM_M := 1.0

## The place a refused doorway leads to -> `{at: Vector2, leaves_at: float, again_ms: int}`.
var _refused := {}


## The crossing to `place` through the doorway at `at` (metres on the floor) was refused at `now_ms`. `from` is
## everywhere the body stands or is about to be put: where it is drawn, and where the world has it.
func refused(place: String, at: Vector2, from: Array[Vector2], now_ms: int) -> void:
	var farthest := 0.0
	for point in from:
		farthest = maxf(farthest, point.distance_to(at))
	_refused[place] = {"at": at, "leaves_at": farthest + REARM_M, "again_ms": now_ms + AGAIN_MS}


## The body stands at `body` now: the doorways it has left are forgotten.
func moved(body: Vector2) -> void:
	for place in _refused.keys():
		if body.distance_to(_refused[place]["at"]) > float(_refused[place]["leaves_at"]):
			_refused.erase(place)


## The keys were released, a crossing was accepted, or the connection dropped.
func forget() -> void:
	_refused.clear()


## The refused doorways: the place each leads to -> its point.
func points() -> Dictionary:
	var out := {}
	for place in _refused:
		out[place] = _refused[place]["at"]
	return out


## Whether the crossing to `place` may be asked for at `now_ms`.
func may_ask(place: String, now_ms: int) -> bool:
	return not _refused.has(place) or now_ms >= int(_refused[place]["again_ms"])
