import re
p="mineworld-slice"; s=open(p).read()
a='args+=("--slice-shell-door"); scripted=1; headless=1; continue ;;'; assert s.count(a)==1
open(p,"w").write(s.replace(a,'args+=("--slice-shell-door"); scripted=1; ontop=1; continue ;;'))
p="clients/3d-spike/scripts/slice/slice_probe_shell.gd"; s=open(p).read()
def r(a,b):
    global s
    assert s.count(a)==1,(a,s.count(a)); s=s.replace(a,b)
r("	for place in behind:\n","	behind = behind.filter(func(p: String) -> bool: return p in [\"1\", \"3\"])\n	for place in behind:\n")
r('			break\n	print("places ','			break\n		await _film_out(link, place)\n	print("places ')
r('		_fail("I-4", "no far field is drawn while standing in the shell")\n','		_fail("I-4", "no far field is drawn while standing in the shell")\n	await _film_in(link, place)\n')
s+='''

func _walls(place: String, on: bool) -> void:
	for b in slice.world.find_child("ShellWalls_%s" % place, true, false).find_children("*", "StaticBody3D", true, false):
		(b as StaticBody3D).collision_layer = Build.LAYER_ART if on else 0


func _pair(place: String, name: String, yaw: float, pitch := -0.12) -> void:
	player.rotation.y = yaw
	player.rig.pitch = pitch
	for on in [true]:
		_walls(place, on)
		await _hold(1.2)
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("%s/%s_%s_%s.png" % [OS.get_environment("FILM"), place, name, "pr" if on else "main"])
		var cam: Vector3 = player.rig.third_rear.global_position
		print("FILM %s %s %s body %s camera %s boom %.2f pointing %s" % [place, name, "pr" if on else "main", player.global_position, cam, player.rig._rear_len, _pointed()])


## What the ray from the first-person eye meets, as the pointing ray does.
func _pointed() -> String:
	var cam: Camera3D = player.rig.first_person
	var from := cam.global_position
	var q := PhysicsRayQueryParameters3D.create(from, from - cam.global_basis.z * 8.0, SliceTargeting.RAY_MASK)
	q.exclude = [player.get_rid()]
	var hit := player.get_world_3d().direct_space_state.intersect_ray(q)
	return "nothing in 8 m" if hit.is_empty() else "%.2f m %s" % [from.distance_to(hit["position"]), (hit["collider"] as Node).get_path()]


func _sweep(place: String, name: String) -> void:
	for on in [false, true]:
		_walls(place, on)
		await _hold(0.8)
		var last: float = player.rig._rear_len
		var was: Vector3 = player.rig.third_rear.global_position
		var start := player.rotation.y
		var t := 0.0
		var pulls := []
		var lens := []
		var shot := 0
		while t < 6.0:
			await get_tree().physics_frame
			t += 1.0 / Engine.physics_ticks_per_second
			player.rotation.y = start + TAU * t / 6.0
			var now: float = player.rig._rear_len
			lens.append(snappedf(now, 0.01))
			if last - now > 0.25:
				pulls.append("%.2f->%.2f at %d deg" % [last, now, roundi(360.0 * t / 6.0)])
			last = now
			if int(t * 2.0) >= shot:
				await RenderingServer.frame_post_draw
				get_viewport().get_texture().get_image().save_png("%s/%s_%s_%s_%02d.png" % [OS.get_environment("FILM"), place, name, "pr" if on else "main", shot])
				shot += 1
		print("SWEEP %s %s %s shortest %.2f longest %.2f pulls over 0.25 m in a tick %d: %s" % [place, name, "pr" if on else "main", lens.min(), lens.max(), pulls.size(), pulls])


func _film_in(link: SliceLink, place: String) -> void:
	player.set_camera(CameraRig.Mode.THIRD_REAR)
	var room := link.shells.interior(place)
	var door := link.layout.door_of(place)
	var outward := Vector3(sin(float(door[1])), 0.0, cos(float(door[1])))
	var along := Vector3(outward.z, 0.0, -outward.x)
	# beside the door, a metre inside the front wall, on the side of the window
	var side := 2.4 if place == "1" else -3.0
	await _walk_to(SliceLayout.in_point(door) - outward * 1.2, 6.0)
	await _walk_to(SliceLayout.in_point(door) - outward * 0.8 + along * side, 6.0)
	await _pair(place, "in_front", atan2(outward.x, outward.z))
	await _pair(place, "in_turned", atan2(outward.x, outward.z) + 0.6)
	await _pair(place, "in_facing_door", atan2(-outward.x, -outward.z))
	# as far into the corner as the furniture lets the body go
	await _walk_to(SliceLayout.in_point(door) - outward * 0.8 + along * signf(side) * room.size.x, 6.0)
	await _pair(place, "in_corner", atan2(outward.x, outward.z) + PI * 0.25 * signf(side))
	_walls(place, true)
	await _walk_to(SliceLayout.in_point(door) - outward * 1.2, 8.0)


func _film_out(link: SliceLink, place: String) -> void:
	player.set_camera(CameraRig.Mode.THIRD_REAR)
	var door := link.layout.door_of(place)
	var outward := Vector3(sin(float(door[1])), 0.0, cos(float(door[1])))
	var along := Vector3(outward.z, 0.0, -outward.x)
	var side := 2.6 if place == "1" else -6.0
	await _route_to(link, link.to_world(link.layout.street, SliceLayout.out_point(door) + outward * 0.6 + along * side), 20.0, true)
	# the back to the window: the camera stands between the body and the house, or in it
	await _pair(place, "out_back", atan2(-outward.x, -outward.z))
	await _pair(place, "out_slant", atan2(-outward.x, -outward.z) + 0.6)
	player.set_camera(CameraRig.Mode.FIRST_PERSON)
	await _pair(place, "out_facing", atan2(outward.x, outward.z), 0.0)
	_walls(place, true)
	player.set_camera(CameraRig.Mode.THIRD_REAR)
'''
open(p,"w").write(s)
