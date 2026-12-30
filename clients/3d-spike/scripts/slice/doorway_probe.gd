## Harness (#857): holds the walk key into a doorway of the place the body is in and samples every drawn frame.
##
## `{"hold_into_doorway": {"tag": t, "seconds": s}}`: walks to START_M in front of the doorway that leads to a
## place tagged `t`, faces it and holds "walk forward" for `s` seconds. Prints one line,
## `EVIDENCE {"door_hold": {place, to, frames, frames_waiting, past_edge_waiting_m, past_edge_on_accept_m,
## closest_other_m, in_solids, crossings_asked, crossings_accepted, observed_place}}`:
##
##   past_edge_waiting_m  the farthest the drawn body or the body itself came past this place's disclosed floor
##                        edge at that doorway, over the frames before a crossing was accepted
##   past_edge_on_accept_m  the same for the body once the client has handled the answer that let it across
##   in_solids            on how many frames the drawn body stood in a collider of a wall, a solid or a person
##
## It measures only: the edge is the world's disclosure and an accepted crossing is the server's answer, both read
## here from the wire, never from what the link concluded.
class_name DoorwayProbe
extends RefCounted

const START_M := 1.5
## Shrinks the capsule asked with, so that touching is not standing in.
const TOUCH_M := 0.02

var _here := ""
var _asked := {}
var _accepted := 0
var _edge_at := Vector2.ZERO
var _out := Vector2.ZERO
## How far past the edge the body stood when the answer that let it across had been handled.
var _stepped := 0.0
var _link: SliceLink
var _player: Player


func hold(link: SliceLink, player: Player, walk_to: Callable, tag: String, seconds: float) -> String:
	_here = link.here
	_link = link
	_player = player
	var door: Dictionary = {}
	for p in link.layout.passages.get(_here, []):
		if tag in p["to_tags"]:
			door = p
	var shape: Variant = link.client.latest.component_value(_here, "place-shape")
	if door.is_empty() or typeof(shape) != TYPE_DICTIONARY:
		return "%s discloses no doorway to a place tagged %s, or no floor" % [_here, tag]
	_out = SliceShells.outward(shape, door["here"])
	var at := Vector2(door["here"]["x"], door["here"]["y"]) / 1000.0
	_edge_at = _edge(shape["floor"], _out)
	var before := at - _out * START_M
	await walk_to.call(link.to_scene(_here, {"x": before.x * 1000.0, "y": before.y * 1000.0}), 20.0)
	var aim := link.to_scene(_here, {"x": (at + _out).x * 1000.0, "y": (at + _out).y * 1000.0}) - player.global_position
	player.rotation.y = atan2(-aim.x, -aim.z)
	link.client.submitted_request.connect(_on_sent)
	link.client.resolved.connect(_on_answered)
	var frames := 0
	var waiting := 0
	var past := -INF
	var closest := INF
	var in_solids := 0
	Input.action_press("move_forward")
	var until := Time.get_ticks_msec() + int(seconds * 1000.0)
	while Time.get_ticks_msec() < until:
		await player.get_tree().process_frame
		frames += 1
		var drawn := player.drawn_at()
		if _accepted == 0 and link.here == _here:
			waiting += 1
			for point in [drawn, player.global_position]:
				past = maxf(past, _past(point))
		for id in link.figures:
			var other: Vector3 = (link.figures[id] as Node3D).global_position
			closest = minf(closest, Vector2(other.x - drawn.x, other.z - drawn.z).length())
		in_solids += 1 if _stands_in_something(player, drawn) else 0
	Input.action_release("move_forward")
	await player.get_tree().create_timer(1.0).timeout
	link.client.submitted_request.disconnect(_on_sent)
	link.client.resolved.disconnect(_on_answered)
	print("EVIDENCE ", JSON.stringify({"door_hold": {"place": _here, "to": door["to"], "frames": frames,
		"frames_waiting": waiting, "past_edge_waiting_m": past, "past_edge_on_accept_m": _stepped,
		"closest_other_m": -1.0 if closest == INF else closest,
		"in_solids": in_solids, "crossings_asked": _asked.size(), "crossings_accepted": _accepted,
		"observed_place": link.client.latest.place()}}))
	return ""


## A point of the floor's edge that `out` leaves by, metres, place frame.
static func _edge(floor_d: Dictionary, out: Vector2) -> Vector2:
	var corner: Dictionary = floor_d["max"] if out.x + out.y > 0.0 else floor_d["min"]
	return Vector2(corner["x"], corner["y"]) / 1000.0


func _on_sent(token: String, request: Dictionary) -> void:
	var at: Variant = request.get("actor_location")
	if _accepted == 0 and typeof(at) == TYPE_DICTIONARY and String(at["place"]["entity"]) != _here:
		_asked[token] = true


func _on_answered(token: String, _action: String, result: Dictionary) -> void:
	if _asked.has(token) and result.has("accepted"):
		_accepted += 1
		_stepped = _past(_player.global_position)


## How far scene point `p` lies past this place's floor edge at the doorway, metres.
func _past(p: Vector3) -> float:
	var local := _link.to_world(_here, p)
	return (Vector2(local["x"], local["y"]) / 1000.0 - _edge_at).dot(_out)


static func _stands_in_something(player: Player, drawn: Vector3) -> bool:
	var capsule := CapsuleShape3D.new()
	capsule.radius = Player.CAPSULE_RADIUS - TOUCH_M
	capsule.height = 1.4
	var asked := PhysicsShapeQueryParameters3D.new()
	asked.shape = capsule
	asked.transform = Transform3D(Basis.IDENTITY, drawn + Vector3(0.0, 1.0, 0.0))
	asked.collision_mask = player.collision_mask
	asked.exclude = [player.get_rid()]
	return not player.get_world_3d().direct_space_state.intersect_shape(asked, 1).is_empty()
