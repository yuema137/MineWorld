## The lamp behind a closed shop's window (`town.gd`) throws no shadow, so it shone through the wall into a plainly drawn room next
## to it (#1150, C-10). It reaches only as far as the nearest such room; one it stands in itself is its own.
class_name SliceWindowLamps
extends RefCounted

const GROUP := "window_lamps"
## The lamp's own range, kept on it.
const OWN := "own_range"


## Gives every lamp of the group under `top` its own range, or less: up to the nearest of `rooms` (scene boxes).
static func limit(top: Node, rooms: Array[AABB]) -> void:
	for lamp: OmniLight3D in top.find_children("*", "OmniLight3D", true, false):
		if not lamp.is_in_group(GROUP):
			continue
		if not lamp.has_meta(OWN):
			lamp.set_meta(OWN, lamp.omni_range)
		var range_m: float = lamp.get_meta(OWN)
		var at := lamp.global_position
		for room in rooms:
			if not room.has_point(at):
				range_m = minf(range_m, at.distance_to(at.clamp(room.position, room.end)))
		lamp.omni_range = range_m
