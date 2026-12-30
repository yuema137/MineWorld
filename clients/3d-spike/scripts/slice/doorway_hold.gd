## The body at a doorway: it waits on the near side until the world has let it across (#857, `ARC-394`).
##
## Whether a door may be crossed is the server's answer. The body used to be drawn in the next place from the
## step that crossed until that answer came back, so at a refused door it stood inside for those frames. Now the
## step that would leave this place reports itself, as a crossing `move`, and is taken back; the body goes to
## where it had stepped when the crossing is accepted, and stays on this side when it is not.
##
## When held keys ask for a refused doorway again is both clients' one memory, `MineWorldRefusedDoors` (#858).
class_name DoorwayHold
extends RefCounted

## Where the body last stood on this side; Vector3.INF before that is known.
var _near := Vector3.INF
## The crossing asked for and not yet answered ("" for none), the place it leads to, where the body had stepped,
## how fast it was going, and whether the movement keys were released since.
var _token := ""
var _to := ""
var _stepped := Vector3.ZERO
var _going := Vector3.ZERO
var _released := false
## The place a crossing was accepted into, until the world is seen to put the body there.
var _through := ""
var _refused := MineWorldRefusedDoors.new()


## One physics step of the body, after it moved: `at` is the place it is in now ("" in a doorway's reveal) and
## `here` the one the world has it in. True when the step leads out of `here` and is not accepted yet.
func waits(player: Player, here: String, at: String) -> bool:
	if not player.wishes_to_move:
		_released = true
		_refused.forget()
	_refused.moved(_flat(player.global_position))
	if at == here or at == "":
		_near = player.global_position
		if at == here and _token == "":
			_through = ""
		return false
	return at != _through


## Whether the crossing to `at` is to be asked for now.
func asks(at: String) -> bool:
	return _token == "" and _refused.may_ask(at, Time.get_ticks_msec())


## The crossing was sent as `token`, reporting the body where it stands now.
func asked(token: String, at: String, player: Player) -> void:
	_token = token
	_to = at
	_stepped = player.global_position
	_going = player.velocity
	_released = false


## Takes the step back: the body stands where it last stood on this side, at the height it has.
func hold(player: Player) -> void:
	if _near != Vector3.INF:
		player.global_position = Vector3(_near.x, player.global_position.y, _near.z)
	player.velocity = Vector3(0.0, player.velocity.y, 0.0)


## A request was answered; `held_at` is where the world has the body. Nothing happens unless it is the crossing.
func answered(token: String, accepted: bool, player: Player, held_at: Vector3) -> void:
	if token != _token or token == "":
		return
	if accepted:
		_cross(player)
		return
	_token = ""
	if not _released:
		var stands := _flat(player.global_position)
		_refused.refused(_to, stands, [stands, _flat(held_at)], Time.get_ticks_msec())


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
	_refused.forget()


func _cross(player: Player) -> void:
	_token = ""
	_through = _to
	_refused.forget()
	player.correct_to(Vector3(_stepped.x, player.global_position.y, _stepped.z))
	player.velocity = Vector3(_going.x, player.velocity.y, _going.z)


static func _flat(p: Vector3) -> Vector2:
	return Vector2(p.x, p.z)
