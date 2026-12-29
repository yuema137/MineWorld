## The body at a doorway: it waits on the near side until the world has let it across (#857, `ARC-394`).
##
## Whether a door may be crossed is the server's answer. The body used to be drawn in the next place from the
## step that crossed until that answer came back, so at a refused door it stood inside for those frames. Now the
## step that would leave this place reports itself, as a crossing `move`, and is taken back; the body goes to
## where it had stepped when the crossing is accepted, and stays on this side when it is not.
##
## A crossing is asked for once: again only after the movement keys were released, or the body went REARM_M away
## from that doorway (the 2D client's rule, #858). The reason of a refusal is never looked at.
class_name DoorwayHold
extends RefCounted

## How far from a refused doorway the body has to go before the same held keys ask again (2D's DOOR_REARM_M).
const REARM_M := 1.0

## Where the body last stood on this side; Vector3.INF before that is known.
var _near := Vector3.INF
## The crossing asked for and not yet answered ("" for none), the place it leads to, where the body had stepped,
## and how fast it was going.
var _token := ""
var _to := ""
var _stepped := Vector3.ZERO
var _going := Vector3.ZERO
## The place a crossing was accepted into, until the world is seen to put the body there.
var _through := ""
## The place whose doorway refused, and where the body stood.
var _refused := ""
var _refused_at := Vector3.ZERO


## One physics step of the body, after it moved: `at` is the place it is in now ("" in a doorway's reveal) and
## `here` the one the world has it in. True when the step leads out of `here` and is not accepted yet.
func waits(player: Player, here: String, at: String) -> bool:
	var stands := player.global_position
	if _refused != "" and (not player.wishes_to_move or stands.distance_to(_refused_at) > REARM_M):
		_refused = ""
	if at == here or at == "":
		_near = stands
		if at == here and _token == "":
			_through = ""
		return false
	return at != _through


## Whether the crossing to `at` is to be asked for now.
func asks(at: String) -> bool:
	return _token == "" and at != _refused


## The crossing was sent as `token`, reporting the body where it stands now.
func asked(token: String, at: String, player: Player) -> void:
	_token = token
	_to = at
	_stepped = player.global_position
	_going = player.velocity


## Takes the step back: the body stands where it last stood on this side, at the height it has.
func hold(player: Player) -> void:
	if _near != Vector3.INF:
		player.global_position = Vector3(_near.x, player.global_position.y, _near.z)
	player.velocity = Vector3(0.0, player.velocity.y, 0.0)


## A request was answered. Nothing happens unless it is the crossing.
func answered(token: String, accepted: bool, player: Player) -> void:
	if token != _token or token == "":
		return
	if accepted:
		_cross(player)
		return
	_token = ""
	_refused = _to
	_refused_at = player.global_position


## The world has the body in `place` now. When that is the answer to the crossing, arriving before the answer
## itself, the body steps across.
func moved_to(place: String, player: Player) -> void:
	if _token != "" and place == _to:
		_cross(player)
	forget()


## Nothing is known or asked for: the connection dropped, or the body was put somewhere.
func forget() -> void:
	_near = Vector3.INF
	_token = ""
	_through = ""
	_refused = ""


func _cross(player: Player) -> void:
	_token = ""
	_through = _to
	player.correct_to(Vector3(_stepped.x, player.global_position.y, _stepped.z))
	player.velocity = Vector3(_going.x, player.velocity.y, _going.z)
