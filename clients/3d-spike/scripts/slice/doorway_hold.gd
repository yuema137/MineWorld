## The body at a doorway: it waits on the near side until the world has let it across (#857, `ARC-394`).
##
## Whether a door may be crossed is the server's answer. The body used to be drawn in the next place from the
## step that crossed until that answer came back, so at a refused door it stood inside for those frames. Now the
## step that would leave this place reports itself, as a crossing `move`, and is taken back; the body goes to
## where it had stepped when the crossing is accepted, and stays on this side when it is not.
##
## Two plainly drawn places stand one wall apart (`DoorwayGap`, #1026). The crossing between them is asked for at this
## floor's edge; let across, the body walks through the strip between the floors and belongs to the place it goes to.
## Turning round in the strip asks for the crossing back. The world knows no strip: a body in it is reported at the
## nearest point where it fits on the floor of the place it belongs to.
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
## The place the body has just come from through a strip it is still in ("" for none), and how near it has come to its
## new floor, metres.
var _came_from := ""
var _nearest := INF
## Let across, but the body may not walk on yet: its new place is not seen, and there is no floor to walk on to.
var _stays := false
## This far back is turning round, metres: more than a standing body moves, less than one step.
const TURNED_M := 0.02


## The place a body at `p` belongs to while it is past the edge of the floor of `here` at a doorway with a strip; ""
## anywhere else.
func in_strip(layout: SliceLayout, here: String, p: Vector3) -> String:
	_stays = false
	for g in layout.gaps(here):
		var local := layout.to_metres(here, p)
		if not g.beside(local):
			continue
		var past := g.past(local)
		if past <= 0.0:
			continue
		if _through == g.to:
			_stays = past > PlaceWall.thickness or not layout.in_line(here, g)
			if not _stays:
				_near = p
			return g.to
		if _came_from != g.to:
			return g.to
		_nearest = minf(_nearest, past)
		return g.to if past > _nearest + TURNED_M else here
	_came_from = ""
	_nearest = INF
	return ""


## Whether the body has to stay where it last stood, although it was let across.
func stays() -> bool:
	return _stays


## Where the body at `p` is reported in `place`, that place's frame, mm; `here` is the place the world has it in.
static func reported(layout: SliceLayout, here: String, place: String, p: Vector3) -> Dictionary:
	var local := layout.to_metres(here, p)
	for g in layout.gaps(here):
		if place == here:
			local = g.on_floor(local)
		elif g.to == place and g.beside(local):
			return MineWorldSpace.from_3d(SliceLayout._across(g.across(local)))
	return MineWorldSpace.from_3d(SliceLayout._across(local)) if place == here else layout.to_world(place, p)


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
## Refused in a strip, the body goes back to the floor it belongs to.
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
	if _came_from != "":
		player.correct_to(held_at)


## The world has the body in `place` now, which it reached from `from`. When that is the answer to the crossing,
## arriving before the answer itself, the body steps across.
func moved_to(place: String, player: Player, from: String) -> void:
	if _token != "" and place == _to:
		_cross(player)
	forget()
	_came_from = from


## Nothing is known or asked for: the connection dropped, or the body was put somewhere.
func forget() -> void:
	_near = Vector3.INF
	_token = ""
	_through = ""
	_came_from = ""
	_nearest = INF
	_refused.forget()


func _cross(player: Player) -> void:
	_token = ""
	_through = _to
	_refused.forget()
	player.correct_to(Vector3(_stepped.x, player.global_position.y, _stepped.z))
	player.velocity = Vector3(_going.x, player.velocity.y, _going.z)


static func _flat(p: Vector3) -> Vector2:
	return Vector2(p.x, p.z)
