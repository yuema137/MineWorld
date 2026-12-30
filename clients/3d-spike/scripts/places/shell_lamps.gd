## The lamps of one plainly drawn room and its probe, burning while their light can be seen (#1150, C-9). A room stays drawn
## until the world changes, so without this thirty visited rooms would keep sixty lamps with their shadows.
##
## They burn while the camera is in the room, while it has a free line to the room's doorway, straight or through other
## doorways, and while it has one to the ground before the doorway as far as the lamps reach. Which way the camera looks does not
## count, so nothing springs on when it turns. They come and go over `fade_s`, and go only after `linger_s`
## unseen. Only the camera decides: people, sleep and opening hours do not.
class_name SliceShellLamps
extends Node3D

## A look every so many physics frames, each room at its own.
const LOOK_FRAMES := 6
## Where a doorway is looked at: across its width and up its height, as parts of them.
const ACROSS := [-0.45, 0.0, 0.45]
const UP := [0.05, 0.5, 0.95]
## Where the ground before a doorway is looked at: parts of the way the light reaches, and of that way to each side.
const OUT := [0.1, 0.3, 0.6, 0.95]
const ASIDE := [-0.5, 0.0, 0.5]
## A looked-at point stands this far off the ground.
const OFF_M := 0.05

var room := AABB()
var lamps: Array[OmniLight3D] = []
var probe: ReflectionProbe = null
var energy := 0.0
var reach_m := 0.0
var fade_s := 0.0
var linger_s := 0.0
## The room's doorways as rows of `SliceShells.ways`.
var doorways: Array = []
## How much of their light the lamps give, 0 to 1. The room one just came into is lit.
var level := 1.0
var _seen := true
var _unseen_s := 0.0


func _physics_process(delta: float) -> void:
	if (Engine.get_physics_frames() + get_instance_id()) % LOOK_FRAMES == 0:
		var camera := get_viewport().get_camera_3d()
		_seen = camera == null or sees(camera.global_position)
	_unseen_s = 0.0 if _seen else _unseen_s + delta
	var wanted := 1.0 if _seen or _unseen_s < linger_s else 0.0
	if level == wanted:
		return
	level = move_toward(level, wanted, delta / fade_s) if fade_s > 0.0 else wanted
	for lamp in lamps:
		lamp.light_energy = energy * level
		lamp.visible = level > 0.0
	if probe != null:
		probe.ambient_color_energy = SliceMain.INTERIOR_AMBIENT_ENERGY * level
		probe.visible = level > 0.0


## Whether light of this room can be seen from `eye`.
func sees(eye: Vector3) -> bool:
	return room.has_point(eye) or doorways.any(func(way: Array) -> bool: return _sees_way(eye, way))


func _sees_way(eye: Vector3, way: Array) -> bool:
	var sill: Vector3 = way[0]
	var out := Vector3(sin(float(way[1])), 0.0, cos(float(way[1])))
	var along := Vector3(out.z, 0.0, -out.x)
	if (eye - sill).dot(out) <= 0.0:
		return false   # behind the wall this doorway is in: whoever sees in, sees through another
	for x: float in ACROSS:
		for y: float in UP:
			if _free(eye, sill + along * (x * float(way[5])) + Vector3(0.0, y * float(way[6]), 0.0) + out * OFF_M):
				return true
	var reach := 0.0
	for lamp in lamps:
		reach = maxf(reach, reach_m - (lamp.global_position - sill).length())
	for x: float in OUT:
		for y: float in ASIDE:
			if reach > 0.0 and _free(eye, sill + (out * x + along * (x * y)) * reach + Vector3(0.0, OFF_M, 0.0)):
				return true
	return false


func _free(eye: Vector3, to: Vector3) -> bool:
	var q := PhysicsRayQueryParameters3D.create(eye, to, Build.LAYER_WORLD | Build.LAYER_ART)
	return get_world_3d().direct_space_state.intersect_ray(q).is_empty()
